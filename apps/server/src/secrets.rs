//! Keys, digests and everything else that must not be readable in the database.

use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::Arc,
};

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use protocol::Secret;
use rcgen::{CertificateParams, DnType, KeyPair, PKCS_ECDSA_P256_SHA256};
use ring::{
    aead::{Aad, CHACHA20_POLY1305, LessSafeKey, NONCE_LEN, Nonce, UnboundKey},
    digest,
    rand::{SecureRandom, SystemRandom},
};
use rustls::{
    ServerConfig,
    crypto::CryptoProvider,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
};
use uuid::Uuid;

use crate::Error;

const IDENTITY: &str = "identity.key";
const WIFI_KEY: &str = "wifi.key";

pub(crate) fn random<const N: usize>() -> Result<[u8; N], Error> {
    let mut bytes = [0; N];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| Error::Secrets("the system gives no random numbers"))?;
    Ok(bytes)
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// SHA-256. Enough for a key of 256 random bits, not for a PIN.
pub(crate) fn digest(bytes: &[u8]) -> String {
    hex(digest::digest(&digest::SHA256, bytes).as_ref())
}

/// The key of a device, which only the device keeps.
pub(crate) fn new_key() -> Result<Secret, Error> {
    Ok(Secret::new(hex(&random::<32>()?)))
}

pub(crate) fn new_id() -> Result<Uuid, Error> {
    Ok(uuid::Builder::from_random_bytes(random()?).into_uuid())
}

/// Slow on purpose: call it without any lock.
pub(crate) fn hash_pin(pin: &Secret) -> Result<String, Error> {
    let hash: PasswordHash = Argon2::default()
        .hash_password(pin.expose().as_bytes())
        .map_err(|_| Error::Secrets("the PIN cannot be hashed"))?;
    Ok(hash.to_string())
}

/// Slow on purpose: call it without any lock.
pub(crate) fn is_pin(pin: &Secret, hash: &str) -> Result<bool, Error> {
    let hash = PasswordHash::new(hash).map_err(|_| Error::Secrets("damaged hash of a PIN"))?;
    Ok(Argon2::default()
        .verify_password(pin.expose().as_bytes(), &hash)
        .is_ok())
}

/// The certificate of the server, made the first time and never again: the
/// devices accept no other.
pub(crate) struct Identity {
    cert: CertificateDer<'static>,
    key: PrivatePkcs8KeyDer<'static>,
}

impl Identity {
    pub fn open(dir: &Path) -> Result<Self, Error> {
        // One file for both, so that a power cut cannot leave half of it: the
        // length of the certificate, the certificate and its key.
        let bytes = read_or_create(&dir.join(IDENTITY), || {
            let (cert, key) = new_certificate()?;
            let length = u32::try_from(cert.len())
                .map_err(|_| Error::Secrets("the certificate is too long"))?;
            Ok([&length.to_be_bytes()[..], &cert, &key].concat())
        })?;
        let (cert, key) = bytes
            .split_first_chunk::<4>()
            .and_then(|(length, rest)| {
                rest.split_at_checked(u32::from_be_bytes(*length).try_into().ok()?)
            })
            .ok_or(Error::Secrets("damaged certificate file"))?;
        Ok(Self {
            cert: CertificateDer::from(cert.to_vec()),
            key: PrivatePkcs8KeyDer::from(key.to_vec()),
        })
    }

    /// SHA-256 of the certificate, as the QR has it.
    pub fn fingerprint(&self) -> String {
        digest(&self.cert)
    }

    pub fn tls(self) -> Result<Arc<ServerConfig>, Error> {
        let mut config = ServerConfig::builder_with_provider(provider())
            .with_safe_default_protocol_versions()?
            .with_no_client_auth()
            .with_single_cert(vec![self.cert], PrivateKeyDer::Pkcs8(self.key))?;
        config.alpn_protocols = vec![b"http/1.1".to_vec()];
        Ok(Arc::new(config))
    }
}

#[expect(
    deprecated,
    reason = "only the key exchange that resists quantum computers is missing, and \
              the other provider brings a second C library"
)]
fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

fn new_certificate() -> Result<(Vec<u8>, Vec<u8>), Error> {
    let key = KeyPair::generate_for(&PKCS_ECDSA_P256_SHA256)?;
    let mut params = CertificateParams::new(vec!["lola.local".to_owned()])?;
    params
        .distinguished_name
        .push(DnType::CommonName, "lola.local");
    let cert = params.self_signed(&key)?;
    Ok((cert.der().to_vec(), key.serialize_der()))
}

/// Encrypts the wifi password. The key is in a file apart from the database, so
/// a copy of the database alone does not give it away.
pub(crate) struct WifiKey(LessSafeKey);

impl WifiKey {
    pub fn open(dir: &Path) -> Result<Self, Error> {
        let bytes = read_or_create(&dir.join(WIFI_KEY), || Ok(random::<32>()?.to_vec()))?;
        UnboundKey::new(&CHACHA20_POLY1305, &bytes)
            .map(|key| Self(LessSafeKey::new(key)))
            .map_err(|_| Error::Secrets("damaged key of the wifi password"))
    }

    /// A random nonce and what it encrypts.
    pub fn seal(&self, secret: &Secret) -> Result<Vec<u8>, Error> {
        let nonce = random::<NONCE_LEN>()?;
        let mut sealed = secret.expose().as_bytes().to_vec();
        self.0
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::empty(),
                &mut sealed,
            )
            .map_err(|_| Error::Secrets("the wifi password cannot be encrypted"))?;
        Ok([&nonce[..], &sealed].concat())
    }

    pub fn unseal(&self, sealed: &[u8]) -> Result<Secret, Error> {
        const DAMAGED: Error = Error::Secrets("the wifi password cannot be decrypted");
        let (nonce, sealed) = sealed.split_first_chunk().ok_or(DAMAGED)?;
        let mut bytes = sealed.to_vec();
        let plain = self
            .0
            .open_in_place(
                Nonce::assume_unique_for_key(*nonce),
                Aad::empty(),
                &mut bytes,
            )
            .map_err(|_| DAMAGED)?;
        let text = std::str::from_utf8(plain).map_err(|_| DAMAGED)?;
        Ok(Secret::new(text))
    }
}

/// The file at `path`, or what `make` gives, saved whole or not at all. If two
/// programs create it at once, both read the first one.
fn read_or_create(
    path: &Path,
    make: impl FnOnce() -> Result<Vec<u8>, Error>,
) -> Result<Vec<u8>, Error> {
    match fs::read(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        read => return Ok(read?),
    }
    let bytes = make()?;
    let draft = path.with_extension(new_id()?.to_string());
    sqlite::create_private_file(&draft)?;
    let linked = fs::OpenOptions::new()
        .write(true)
        .open(&draft)
        .and_then(|mut file| {
            file.write_all(&bytes)?;
            file.sync_all()?;
            fs::hard_link(&draft, path)
        });
    fs::remove_file(&draft)?;
    match linked {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => return Err(error.into()),
        _ => {}
    }
    if let Some(dir) = path.parent() {
        fs::File::open(dir)?.sync_all()?;
    }
    Ok(fs::read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wifi_password_opens_only_with_its_key() {
        let dir = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let secret = Secret::new("invented-wifi-password");
        let sealed = WifiKey::open(dir.path()).unwrap().seal(&secret).unwrap();
        let again = WifiKey::open(dir.path()).unwrap();
        assert_eq!(again.unseal(&sealed).unwrap(), secret);
        assert_ne!(again.seal(&secret).unwrap(), sealed);
        let wrong = WifiKey::open(other.path()).unwrap();
        assert!(wrong.unseal(&sealed).is_err());
        assert!(again.unseal(&sealed[..5]).is_err());
    }

    #[test]
    fn a_damaged_certificate_is_an_error_not_a_new_one() {
        let dir = tempfile::tempdir().unwrap();
        let fingerprint = Identity::open(dir.path()).unwrap().fingerprint();
        assert_eq!(
            Identity::open(dir.path()).unwrap().fingerprint(),
            fingerprint
        );
        assert_eq!(fingerprint.len(), 64);
        let files = fs::read_dir(dir.path()).unwrap().count();
        assert_eq!(files, 1, "no drafts left");
        fs::write(dir.path().join(IDENTITY), b"\0\0\xff\xff").unwrap();
        assert!(Identity::open(dir.path()).is_err());
    }
}
