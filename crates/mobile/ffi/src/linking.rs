//! What the app needs around linking: a place for the key of the device, what a
//! scanned code says and the server it is linked to.

use std::io;

use protocol::Secret;

use crate::Role;

/// The vault could not keep or read the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum VaultError {
    #[error("the vault failed")]
    Failed,
}

impl From<uniffi::UnexpectedUniFFICallbackError> for VaultError {
    fn from(_: uniffi::UnexpectedUniFFICallbackError) -> Self {
        Self::Failed
    }
}

/// Keeps the key of the device in the safe place of the system.
#[uniffi::export(callback_interface)]
pub trait KeyVault: Send + Sync {
    fn save(&self, key: String) -> Result<(), VaultError>;
    /// `None` if there is no key.
    fn load(&self) -> Result<Option<String>, VaultError>;
}

pub(crate) struct Vault(pub Box<dyn KeyVault>);

impl client::KeyVault for Vault {
    fn save(&self, key: &Secret) -> io::Result<()> {
        self.0
            .save(key.expose().to_owned())
            .map_err(io::Error::other)
    }

    fn load(&self) -> io::Result<Option<Secret>> {
        let key = self.0.load().map_err(io::Error::other)?;
        Ok(key.map(Secret::new))
    }
}

/// What a scanned code says. It holds the wifi password: never log it, so it
/// has no `Debug`.
#[derive(Clone, uniffi::Record)]
pub struct ScannedCode {
    /// Empty if the code has no wifi.
    pub wifi_name: String,
    pub wifi_password: String,
    pub server: String,
    pub role: Role,
}

impl From<protocol::PairingCode> for ScannedCode {
    fn from(code: protocol::PairingCode) -> Self {
        Self {
            wifi_name: code.wifi_name,
            wifi_password: code.wifi_password.expose().to_owned(),
            server: code.server,
            role: code.role.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct LinkedServer {
    pub address: String,
    pub fingerprint: String,
}
