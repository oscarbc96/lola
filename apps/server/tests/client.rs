//! A device: speaks to the server through a real TLS WebSocket and accepts only
//! the certificate of the QR.

use std::{
    io::{ErrorKind, Read, Write},
    net::{SocketAddr, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicI64, AtomicU64, Ordering::SeqCst},
    },
    thread::JoinHandle,
    time::Duration,
};

use domain::{Command, CommandEnvelope, CommandId, DeviceId, Role, StaffId, Timestamp};
use protocol::{
    ClientMessage, CommandOutcome, Credential, ErrorCode, PROTOCOL_VERSION, PairingCode, Secret,
    ServerMessage,
};
use ring::digest;
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme, StreamOwned,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use server::{Clocks, Config, Server, link_admin};
use tempfile::TempDir;
use tokio::sync::oneshot;
use tungstenite::{Message, WebSocket};
use uuid::Uuid;

use crate::support::START;

/// Names and passwords invented for the tests.
pub const WIFI: &str = "Demo";
pub const WIFI_PASSWORD: &str = "invented-wifi-password";
pub const ADMIN_PIN: &str = "918273";
pub const STAFF_PIN: &str = "564738";

/// Long enough for a loaded machine: a test never waits this if it passes.
const PATIENCE: Duration = Duration::from_secs(30);

#[derive(Debug)]
struct OnlyThis {
    fingerprint: String,
    provider: Arc<CryptoProvider>,
}

impl ServerCertVerifier for OnlyThis {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _: &[CertificateDer<'_>],
        _: &ServerName<'_>,
        _: &[u8],
        _: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if sha256(end_entity) == self.fingerprint {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(rustls::Error::General("another certificate".to_owned()))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls12_signature(message, cert, dss, algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        let algorithms = &self.provider.signature_verification_algorithms;
        verify_tls13_signature(message, cert, dss, algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.provider
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn sha256(bytes: &[u8]) -> String {
    digest::digest(&digest::SHA256, bytes)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The TLS connection of a device that accepts only `fingerprint`.
#[expect(
    deprecated,
    reason = "it only lacks the key exchange that resists quantum computers"
)]
fn tls(addr: SocketAddr, fingerprint: &str) -> StreamOwned<ClientConnection, TcpStream> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = OnlyThis {
        fingerprint: fingerprint.to_owned(),
        provider: Arc::clone(&provider),
    };
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    let name = ServerName::try_from("lola.local").unwrap();
    let tls = ClientConnection::new(Arc::new(config), name).unwrap();
    let tcp = TcpStream::connect(addr).unwrap();
    tcp.set_read_timeout(Some(PATIENCE)).unwrap();
    StreamOwned::new(tls, tcp)
}

/// A plain download: the head of the answer and the bytes after it.
pub fn https_get(addr: SocketAddr, fingerprint: &str, path: &str) -> (String, Vec<u8>) {
    let mut stream = tls(addr, fingerprint);
    let request = format!("GET {path} HTTP/1.1\r\nHost: lola.local\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).unwrap();
    let mut answer = Vec::new();
    // The server can close without saying so in TLS: the length check of the
    // caller sees a short answer.
    if let Err(error) = stream.read_to_end(&mut answer) {
        assert_eq!(error.kind(), ErrorKind::UnexpectedEof, "{error}");
    }
    let end = answer
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("no answer");
    let body = answer.split_off(end + 4);
    (String::from_utf8(answer).unwrap(), body)
}

pub struct Client {
    socket: WebSocket<StreamOwned<ClientConnection, TcpStream>>,
}

impl Client {
    /// Opens the connection and says nothing yet.
    pub fn open(addr: SocketAddr, fingerprint: &str) -> Self {
        let stream = tls(addr, fingerprint);
        let (socket, _) = tungstenite::client("wss://lola.local/v1/ws", stream).unwrap();
        Self { socket }
    }

    pub fn send(&mut self, message: &ClientMessage) {
        self.send_text(&serde_json::to_string(message).unwrap());
    }

    pub fn send_text(&mut self, text: &str) {
        self.socket.send(Message::from(text)).unwrap();
    }

    /// The next frame, or `None` when the server closed the connection.
    pub fn next(&mut self) -> Option<ServerMessage> {
        loop {
            match self.socket.read() {
                Ok(Message::Text(text)) => return Some(serde_json::from_str(&text).unwrap()),
                Ok(Message::Close(_)) => return None,
                Ok(_) => {}
                Err(tungstenite::Error::Io(error))
                    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
                {
                    panic!("the server says nothing");
                }
                Err(_) => return None,
            }
        }
    }

    /// The next frame that is not about the stations.
    pub fn answer(&mut self) -> Option<ServerMessage> {
        loop {
            match self.next() {
                Some(ServerMessage::StationPresence { .. }) => {}
                other => return other,
            }
        }
    }

    pub fn ask(&mut self, message: &ClientMessage) -> ServerMessage {
        self.send(message);
        self.answer().expect("the connection was closed")
    }

    pub fn hello(&mut self, device_time: Timestamp) -> ServerMessage {
        self.hello_as(device_time, "0.0.1")
    }

    pub fn hello_as(&mut self, device_time: Timestamp, version: &str) -> ServerMessage {
        self.ask(&ClientMessage::Hello {
            protocol: PROTOCOL_VERSION,
            app_version: version.to_owned(),
            device_time,
        })
    }

    pub fn pair(&mut self, code: &Secret) -> ServerMessage {
        self.ask(&ClientMessage::Authenticate {
            credential: Credential::Pairing {
                code: code.clone(),
                name: "Phone".to_owned(),
            },
        })
    }

    pub fn log_in(&mut self, device: DeviceId, key: &Secret) -> ServerMessage {
        self.ask(&ClientMessage::Authenticate {
            credential: Credential::Key {
                device,
                key: key.clone(),
            },
        })
    }
}

pub fn error(code: ErrorCode) -> ServerMessage {
    ServerMessage::Error { code }
}

/// A linked device and its connection.
pub struct Device {
    pub id: DeviceId,
    pub key: Secret,
    pub client: Client,
}

impl Device {
    pub fn ask(&mut self, message: &ClientMessage) -> ServerMessage {
        self.client.ask(message)
    }

    /// Asks for something that has to go well.
    pub fn done(&mut self, message: &ClientMessage) {
        assert_eq!(self.ask(message), ServerMessage::Done);
    }

    pub fn run_as(&mut self, staff: Option<StaffId>, command: Command) -> CommandOutcome {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = CommandId(Uuid::from_u128(NEXT.fetch_add(1, SeqCst).into()));
        let answer = self.ask(&ClientMessage::SendCommand {
            command: CommandEnvelope {
                id,
                device: self.id,
                staff,
                taken_at: START,
                command,
            },
        });
        match answer {
            ServerMessage::CommandResult { id: same, outcome } if same == id => outcome,
            other => panic!("{other:?}"),
        }
    }

    pub fn run(&mut self, command: Command) -> CommandOutcome {
        self.run_as(None, command)
    }

    pub fn ok(&mut self, command: Command) {
        let outcome = self.run(command);
        assert!(
            matches!(outcome, CommandOutcome::Accepted { .. }),
            "{outcome:?}"
        );
    }

    /// The QR to link another device.
    pub fn create_pairing(&mut self, role: Role) -> PairingCode {
        match self.ask(&ClientMessage::CreatePairing { role }) {
            ServerMessage::PairingCreated { pairing, .. } => pairing,
            other => panic!("{other:?}"),
        }
    }
}

struct Running {
    addr: SocketAddr,
    stop: oneshot::Sender<()>,
    thread: JoinHandle<()>,
}

/// A server in this process, on a free port, with clocks that only tests move.
pub struct House {
    running: Option<Running>,
    now: Arc<AtomicI64>,
    steady: Arc<AtomicU64>,
    dir: TempDir,
    /// A second folder for the backups, from the next start on.
    pub usb: Option<PathBuf>,
    /// Where the apps to offer are, from the next start on.
    pub apk: Option<PathBuf>,
}

impl House {
    pub fn new() -> Self {
        let mut house = Self {
            running: None,
            now: Arc::new(AtomicI64::new(START.0)),
            steady: Arc::new(AtomicU64::new(0)),
            dir: tempfile::tempdir().unwrap(),
            usb: None,
            apk: None,
        };
        house.restart();
        house
    }

    pub fn data(&self) -> &Path {
        self.dir.path()
    }

    fn clocks(&self) -> Clocks {
        let now = Arc::clone(&self.now);
        let steady = Arc::clone(&self.steady);
        Clocks {
            wall: Arc::new(move || Timestamp(now.load(SeqCst))),
            steady: Arc::new(move || Duration::from_millis(steady.load(SeqCst))),
        }
    }

    pub fn stop(&mut self) {
        if let Some(running) = self.running.take() {
            let _ = running.stop.send(());
            running.thread.join().unwrap();
        }
    }

    pub fn restart(&mut self) {
        self.stop();
        let server = Server::bind(Config {
            data: self.data().to_owned(),
            listen: "127.0.0.1:0".parse().unwrap(),
            address: None,
            clocks: self.clocks(),
            backup_usb: self.usb.clone(),
            apk_dir: self.apk.clone(),
        })
        .unwrap();
        let addr = server.addr();
        let (stop, stopped) = oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            let stopped = async {
                let _ = stopped.await;
            };
            runtime.block_on(server.run(stopped)).unwrap();
        });
        self.running = Some(Running { addr, stop, thread });
    }

    pub fn addr(&self) -> SocketAddr {
        self.running.as_ref().unwrap().addr
    }

    pub fn now(&self) -> Timestamp {
        Timestamp(self.now.load(SeqCst))
    }

    pub fn wait(&self, time: Duration) {
        let millis = u64::try_from(time.as_millis()).unwrap();
        self.steady.fetch_add(millis, SeqCst);
        self.now.fetch_add(i64::try_from(millis).unwrap(), SeqCst);
    }

    /// The QR that `lola-server vincula-admin` prints.
    pub fn admin_pairing(&self) -> PairingCode {
        let address = self.addr().to_string();
        let (pairing, _) = link_admin(self.data(), &address, None, &self.clocks()).unwrap();
        pairing
    }

    /// A connection that has said hello, with its clock right.
    pub fn connect(&self, fingerprint: &str) -> Client {
        self.connect_as(fingerprint, "0.0.1")
    }

    /// The same, for an app of another version.
    pub fn connect_as(&self, fingerprint: &str, version: &str) -> Client {
        let mut client = Client::open(self.addr(), fingerprint);
        let hello = client.hello_as(self.now(), version);
        assert!(matches!(hello, ServerMessage::Hello { .. }), "{hello:?}");
        client
    }

    /// Links a device with what the QR says.
    pub fn link(&self, pairing: &PairingCode) -> Device {
        let mut client = self.connect(&pairing.fingerprint);
        match client.pair(&pairing.code) {
            ServerMessage::Authenticated {
                device,
                role,
                key: Some(key),
            } => {
                assert_eq!(role, pairing.role);
                Device {
                    id: device,
                    key,
                    client,
                }
            }
            other => panic!("{other:?}"),
        }
    }

    pub fn admin(&self) -> Device {
        self.link(&self.admin_pairing())
    }

    /// The same device again, on a new connection.
    pub fn reconnect(&self, device: &Device, fingerprint: &str) -> Device {
        let mut client = self.connect(fingerprint);
        let answer = client.log_in(device.id, &device.key);
        assert!(
            matches!(&answer, ServerMessage::Authenticated { device: id, key: None, .. } if *id == device.id),
            "{answer:?}"
        );
        Device {
            id: device.id,
            key: device.key.clone(),
            client,
        }
    }
}

impl Drop for House {
    fn drop(&mut self) {
        if let Some(running) = self.running.take() {
            let _ = running.stop.send(());
            let _ = running.thread.join();
        }
    }
}
