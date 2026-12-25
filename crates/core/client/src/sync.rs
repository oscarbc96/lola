//! The link: connects with the certificate of the pairing only, sends the queue
//! in order, follows the events from the last one it has and connects again
//! with a growing wait when the connection goes.

use std::{
    collections::BTreeSet,
    io::{self, BufRead, BufReader, ErrorKind, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use domain::{CommandId, DeviceId, Event, Role, Station};
use protocol::{
    ClientMessage, CommandOutcome, Credential, ErrorCode, NumberedEvent, PROTOCOL_VERSION,
    PairingCode, Secret, ServerMessage,
};
use ring::digest;
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme, StreamOwned,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, verify_tls12_signature, verify_tls13_signature},
    pki_types::{CertificateDer, ServerName, UnixTime},
};
use tungstenite::{HandshakeError, Message, WebSocket};

use crate::{
    BackupState, Inner, LinkState, PairError, Pairing, Problem, RequestError, Shared, Topic, Why,
};

/// How long to wait for the server to answer the greeting.
const GREETING: Duration = Duration::from_secs(10);
const CONNECT: Duration = Duration::from_secs(5);
const MAX_HEAD: u64 = 16 * 1024;
/// How long the link listens before looking at the queue again.
const POLL: Duration = Duration::from_millis(20);
/// How long events can keep coming before the copy is written all the same. It
/// holds the whole menu, so it is written when they stop and not for each one.
pub(crate) const SAVE_AFTER: Duration = Duration::from_secs(1);
/// A jump of the device clock this big makes the link say hello again, so the
/// server measures the clock again.
const CLOCK_JUMP_MILLIS: i64 = 30_000;

/// A way to reach the server. The app uses [`Tls`]; tests wrap it.
pub trait Transport: Send + Sync {
    fn connect(&self, server: &str, fingerprint: &str)
    -> Result<Box<dyn Connection>, ConnectError>;

    /// Starts to read the file at `path`, only from the linked server.
    fn download(
        &self,
        server: &str,
        fingerprint: &str,
        path: &str,
    ) -> Result<Download, ConnectError>;
}

/// A file on its way: the size the server announced and the bytes.
pub struct Download {
    pub length: u64,
    pub body: Box<dyn Read + Send>,
}

/// One open connection, one message per frame.
pub trait Connection: Send {
    fn send(&mut self, message: &ClientMessage) -> io::Result<()>;
    /// The next message, or `None` if nothing came within `wait`.
    fn recv(&mut self, wait: Duration) -> io::Result<Option<ServerMessage>>;
}

#[derive(Debug, thiserror::Error)]
pub enum ConnectError {
    /// The certificate is not the one of the pairing.
    #[error("another server")]
    WrongServer,
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// A WebSocket over TLS that accepts only the certificate whose SHA-256 the
/// pairing gave.
pub struct Tls;

impl Transport for Tls {
    fn connect(
        &self,
        server: &str,
        fingerprint: &str,
    ) -> Result<Box<dyn Connection>, ConnectError> {
        TimedTls::default().connect(server, fingerprint)
    }

    fn download(
        &self,
        server: &str,
        fingerprint: &str,
        path: &str,
    ) -> Result<Download, ConnectError> {
        TimedTls::default().download(server, fingerprint, path)
    }
}

/// [`Tls`] with other limits, so tests do not take real minutes.
#[derive(Debug, Clone, Copy)]
pub struct TimedTls {
    /// A link with nothing from the server for this long, not even a ping, is
    /// lost.
    pub silence: Duration,
    /// A write that takes this long ends the link.
    pub send: Duration,
}

impl Default for TimedTls {
    fn default() -> Self {
        Self {
            // Three pings of the server.
            silence: Duration::from_secs(15),
            send: Duration::from_secs(10),
        }
    }
}

impl Transport for TimedTls {
    fn connect(
        &self,
        server: &str,
        fingerprint: &str,
    ) -> Result<Box<dyn Connection>, ConnectError> {
        let tcp = dial(server)?;
        tcp.set_write_timeout(Some(self.send))?;
        let refused = Arc::new(AtomicBool::new(false));
        let tls = tls_client(Some(fingerprint), Arc::clone(&refused))?;
        let stream = StreamOwned::new(tls, Wire::new(tcp));
        match tungstenite::client("wss://lola.local/v1/ws", stream) {
            Ok((socket, _)) => Ok(Box::new(Socket {
                socket,
                silence: self.silence,
            })),
            Err(_) if refused.load(Ordering::SeqCst) => Err(ConnectError::WrongServer),
            Err(HandshakeError::Failure(error)) => Err(io::Error::other(error).into()),
            Err(HandshakeError::Interrupted(_)) => Err(io::Error::from(ErrorKind::TimedOut).into()),
        }
    }

    /// A plain `GET` over the same TLS as the link.
    fn download(
        &self,
        server: &str,
        fingerprint: &str,
        path: &str,
    ) -> Result<Download, ConnectError> {
        let mut tcp = dial(server)?;
        let refused = Arc::new(AtomicBool::new(false));
        let mut tls = tls_client(Some(fingerprint), Arc::clone(&refused))?;
        while tls.is_handshaking() {
            if let Err(error) = tls.complete_io(&mut tcp) {
                return Err(if refused.load(Ordering::SeqCst) {
                    ConnectError::WrongServer
                } else {
                    error.into()
                });
            }
        }
        let mut stream = StreamOwned::new(tls, tcp);
        // HTTP/1.0: the answer is never chunked.
        write!(stream, "GET {path} HTTP/1.0\r\nHost: lola.local\r\n\r\n")?;
        stream.flush()?;
        let mut body = BufReader::new(stream);
        let length = content_length(&mut body)?;
        Ok(Download {
            length,
            body: Box::new(body.take(length)),
        })
    }
}

/// Reads the head of an HTTP answer: the size of a file that is there.
fn content_length(answer: &mut impl BufRead) -> io::Result<u64> {
    let invalid = || io::Error::from(ErrorKind::InvalidData);
    let mut head = answer.take(MAX_HEAD);
    let mut line = String::new();
    head.read_line(&mut line)?;
    if line.split_whitespace().nth(1) != Some("200") {
        return Err(invalid());
    }
    let mut length = None;
    loop {
        line.clear();
        if head.read_line(&mut line)? == 0 {
            return Err(invalid());
        }
        if line.trim_end().is_empty() {
            return length.ok_or_else(invalid);
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().ok();
        }
    }
}

fn dial(server: &str) -> io::Result<TcpStream> {
    let addr = server
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| io::Error::from(ErrorKind::NotFound))?;
    let tcp = TcpStream::connect_timeout(&addr, CONNECT)?;
    tcp.set_nodelay(true)?;
    tcp.set_read_timeout(Some(GREETING))?;
    Ok(tcp)
}

fn tls_client(fingerprint: Option<&str>, refused: Arc<AtomicBool>) -> io::Result<ClientConnection> {
    let config = only_this(fingerprint, refused);
    let name = ServerName::try_from("lola.local").map_err(io::Error::other)?;
    ClientConnection::new(config, name).map_err(io::Error::other)
}

/// The SHA-256 of the certificate `server` shows, for a pairing typed by hand:
/// there is nothing to compare it with, so this first contact is trusted.
pub(crate) fn first_fingerprint(server: &str) -> io::Result<String> {
    let mut tcp = dial(server)?;
    let mut tls = tls_client(None, Arc::default())?;
    while tls.is_handshaking() {
        tls.complete_io(&mut tcp)?;
    }
    tls.peer_certificates()
        .and_then(|chain| chain.first())
        .map(|certificate| sha256(certificate))
        .ok_or_else(|| io::Error::from(ErrorKind::InvalidData))
}

#[expect(
    deprecated,
    reason = "it only lacks the key exchange that resists quantum computers"
)]
fn only_this(fingerprint: Option<&str>, refused: Arc<AtomicBool>) -> Arc<ClientConfig> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = OnlyThis {
        fingerprint: fingerprint.map(str::to_ascii_lowercase),
        provider: Arc::clone(&provider),
        refused,
    };
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap_or_else(|_| unreachable!("ring supports the default versions"))
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    Arc::new(config)
}

#[derive(Debug)]
struct OnlyThis {
    /// `None` takes any certificate, to learn its fingerprint.
    fingerprint: Option<String>,
    provider: Arc<CryptoProvider>,
    refused: Arc<AtomicBool>,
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
        if self
            .fingerprint
            .as_ref()
            .is_none_or(|wanted| sha256(end_entity) == *wanted)
        {
            Ok(ServerCertVerified::assertion())
        } else {
            self.refused.store(true, Ordering::SeqCst);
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

/// The TCP stream of a link. It notes when bytes last came, part of a frame
/// included, and gives up for good on a write that does not go through.
struct Wire {
    tcp: TcpStream,
    heard: Instant,
    stuck: bool,
}

impl Wire {
    fn new(tcp: TcpStream) -> Self {
        Self {
            tcp,
            heard: Instant::now(),
            stuck: false,
        }
    }
}

impl Read for Wire {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.tcp.read(buffer)?;
        if read > 0 {
            self.heard = Instant::now();
        }
        Ok(read)
    }
}

impl Write for Wire {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        // TLS and the WebSocket keep what did not go out and would try again.
        if self.stuck {
            return Err(ErrorKind::BrokenPipe.into());
        }
        self.tcp.write(buffer).inspect_err(|error| {
            self.stuck = matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut);
        })
    }

    fn flush(&mut self) -> io::Result<()> {
        self.tcp.flush()
    }
}

struct Socket {
    socket: WebSocket<StreamOwned<ClientConnection, Wire>>,
    silence: Duration,
}

impl Socket {
    fn wire(&self) -> &Wire {
        &self.socket.get_ref().sock
    }
}

impl Connection for Socket {
    fn send(&mut self, message: &ClientMessage) -> io::Result<()> {
        let text = serde_json::to_string(message).map_err(io::Error::other)?;
        self.socket
            .send(Message::from(text))
            .map_err(io::Error::other)?;
        // TLS hides a failed write until the next one.
        if self.wire().stuck {
            return Err(ErrorKind::TimedOut.into());
        }
        Ok(())
    }

    fn recv(&mut self, wait: Duration) -> io::Result<Option<ServerMessage>> {
        let wait = wait.max(Duration::from_millis(1));
        self.socket
            .get_mut()
            .sock
            .tcp
            .set_read_timeout(Some(wait))?;
        loop {
            match self.socket.read() {
                // A frame of a newer server that this app does not know is skipped.
                Ok(Message::Text(text)) => {
                    if let Ok(message) = serde_json::from_str(&text) {
                        return Ok(Some(message));
                    }
                }
                Ok(Message::Close(_)) => return Err(ErrorKind::ConnectionAborted.into()),
                Ok(_) => {}
                Err(tungstenite::Error::Io(error))
                    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
                {
                    // Also a write of its own, as a pong, can end up here.
                    let wire = self.wire();
                    if wire.stuck || wire.heard.elapsed() >= self.silence {
                        return Err(ErrorKind::TimedOut.into());
                    }
                    return Ok(None);
                }
                Err(error) => return Err(io::Error::other(error)),
            }
        }
    }
}

/// The next message within `wait`, skipping what does not matter yet.
fn expect(conn: &mut dyn Connection, wait: Duration) -> Result<ServerMessage, io::Error> {
    let start = Instant::now();
    loop {
        let left = wait.saturating_sub(start.elapsed());
        if left.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        match conn.recv(left)? {
            Some(ServerMessage::StationPresence { .. } | ServerMessage::UpdateOffered { .. })
            | None => {}
            Some(message) => return Ok(message),
        }
    }
}

fn hello(shared: &Shared, conn: &mut dyn Connection) -> Result<(), Greeting> {
    let sent = shared.now();
    conn.send(&ClientMessage::Hello {
        protocol: PROTOCOL_VERSION,
        app_version: shared.app_version.clone(),
        device_time: sent,
    })?;
    match expect(conn, GREETING)? {
        ServerMessage::Hello { server_time, .. } => {
            // The server's own formula, so the times of this device's commands
            // are corrected the same way here and there.
            let offset = server_time.0.saturating_sub(sent.0);
            let mut inner = shared.lock();
            // Every connection offers again what there is then.
            inner.session.update = None;
            if inner.offset != offset {
                inner.offset = offset;
                let _ = inner.store.save_offset(offset);
                inner.rebuild();
            }
            shared.notify(inner);
            Ok(())
        }
        ServerMessage::Error { code } => Err(Greeting::Refused(code)),
        _ => Err(Greeting::Protocol),
    }
}

enum Greeting {
    Io,
    Refused(ErrorCode),
    Protocol,
}

impl From<io::Error> for Greeting {
    fn from(_: io::Error) -> Self {
        Self::Io
    }
}

/// Links a new device: the one-use code buys a key.
pub(crate) fn pair(
    shared: &Shared,
    code: &PairingCode,
    name: &str,
) -> Result<(DeviceId, Role, Secret), PairError> {
    let mut conn = shared
        .transport
        .connect(&code.server, &code.fingerprint)
        .map_err(|error| match error {
            ConnectError::WrongServer => PairError::WrongServer,
            ConnectError::Io(_) => PairError::Unreachable,
        })?;
    let refused = |greeting| match greeting {
        Greeting::Io => PairError::Unreachable,
        Greeting::Refused(code) => PairError::Refused(code),
        Greeting::Protocol => PairError::Protocol,
    };
    hello(shared, conn.as_mut()).map_err(refused)?;
    conn.send(&ClientMessage::Authenticate {
        credential: Credential::Pairing {
            code: code.code.clone(),
            name: name.to_owned(),
        },
    })
    .map_err(|_| PairError::Unreachable)?;
    match expect(conn.as_mut(), GREETING).map_err(|_| PairError::Unreachable)? {
        ServerMessage::Authenticated {
            device,
            role,
            key: Some(key),
        } => Ok((device, role, key)),
        ServerMessage::Error { code } => Err(PairError::Refused(code)),
        _ => Err(PairError::Protocol),
    }
}

/// How a connection ended.
enum End {
    Stopped,
    /// Never got in.
    Failed,
    WrongServer,
    Unlinked,
    /// Was in and lost it. `steady` if it had caught up and stayed up for
    /// the longest wait: only then the wait starts small again.
    Lost {
        steady: bool,
    },
    /// The server could not save a command: wait longer each time.
    Retry,
    /// Starts again at once: a new pairing or a clock jump.
    Again,
}

/// The thread of the link, until the client is dropped.
pub(crate) fn run(shared: &Shared) {
    let mut wait = shared.backoff.first;
    loop {
        let Some((pairing, generation)) = wait_for_pairing(shared) else {
            return;
        };
        set_link(shared, LinkState::Connecting);
        let end = connect(shared, &pairing, generation);
        fail_requests(shared);
        match end {
            End::Stopped => return,
            End::Again => continue,
            End::Unlinked => set_link(shared, LinkState::Unlinked),
            End::WrongServer => {
                set_link(shared, LinkState::WrongServer);
                sleep(shared, wait, generation);
                wait = (wait * 2).min(shared.backoff.max);
            }
            End::Failed | End::Retry | End::Lost { steady: false } => {
                set_link(shared, LinkState::Offline);
                sleep(shared, wait, generation);
                wait = (wait * 2).min(shared.backoff.max);
            }
            End::Lost { steady: true } => {
                set_link(shared, LinkState::Offline);
                wait = shared.backoff.first;
                sleep(shared, wait, generation);
            }
        }
    }
}

/// Blocks while there is no pairing to use. `None` when the client is dropped.
fn wait_for_pairing(shared: &Shared) -> Option<(Pairing, u64)> {
    let mut inner = shared.lock();
    loop {
        if shared.stopped() {
            return None;
        }
        if inner.session.link != LinkState::Unlinked
            && let Some(pairing) = inner.pairing.clone()
        {
            return Some((pairing, inner.generation));
        }
        inner = shared
            .wake
            .wait(inner)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
}

/// Waits `wait`, or less if the client is dropped or paired again.
fn sleep(shared: &Shared, wait: Duration, generation: u64) {
    let until = Instant::now() + wait;
    let mut inner = shared.lock();
    while !shared.stopped() && inner.generation == generation {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return;
        }
        inner = shared
            .wake
            .wait_timeout(inner, left)
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .0;
    }
}

fn set_link(shared: &Shared, link: LinkState) {
    let mut inner = shared.lock();
    if inner.session.link != link {
        inner.session.link = link;
        if link != LinkState::Online {
            inner.session.kitchen_connected = false;
            inner.session.bar_connected = false;
        }
        inner.touch(&[Topic::Connection, Topic::Tables, Topic::Orders]);
    }
    shared.notify(inner);
}

/// Requests without an answer end with the connection.
fn fail_requests(shared: &Shared) {
    let mut inner = shared.lock();
    let left = inner.requests.len();
    inner.requests.clear();
    end_requests(&mut inner, left, RequestError::Offline);
    shared.notify(inner);
}

fn end_requests(inner: &mut Inner, count: usize, error: RequestError) {
    if count > 0 {
        inner.session.answers += u64::try_from(count).unwrap_or(u64::MAX);
        inner.session.last_error = Some(error);
        inner.touch(&[Topic::Session, Topic::Admin]);
    }
}

/// One connection, from the greeting to its end.
fn connect(shared: &Shared, pairing: &Pairing, generation: u64) -> End {
    let mut conn = match shared
        .transport
        .connect(&pairing.server, &pairing.fingerprint)
    {
        Ok(conn) => conn,
        Err(ConnectError::WrongServer) => return End::WrongServer,
        Err(ConnectError::Io(_)) => return End::Failed,
    };
    if hello(shared, conn.as_mut()).is_err() {
        return End::Failed;
    }
    let login = ClientMessage::Authenticate {
        credential: Credential::Key {
            device: pairing.device,
            key: pairing.key.clone(),
        },
    };
    if conn.send(&login).is_err() {
        return End::Failed;
    }
    let role = match expect(conn.as_mut(), GREETING) {
        Ok(ServerMessage::Authenticated { role, .. }) => role,
        Ok(ServerMessage::Error {
            code: ErrorCode::Unlinked | ErrorCode::BadCredentials,
        }) => return End::Unlinked,
        _ => return End::Failed,
    };
    let (seq, epoch) = {
        let mut inner = shared.lock();
        if take_role(&mut inner, role) {
            inner.save_session();
        }
        let from = (inner.session.seq, inner.epoch.clone());
        shared.notify(inner);
        from
    };
    if conn
        .send(&ClientMessage::EventsFrom { seq, epoch })
        .is_err()
    {
        return End::Failed;
    }
    serve(shared, conn.as_mut(), generation)
}

/// What the connection has to do after a message.
enum Next {
    Go,
    /// The events had a gap: ask again from what the copy has.
    Resubscribe,
    /// The server could not save a command: try later.
    Retry,
    Unlinked,
}

fn serve(shared: &Shared, conn: &mut dyn Connection, generation: u64) -> End {
    let started = (shared.now(), Instant::now());
    let mut written: BTreeSet<CommandId> = BTreeSet::new();
    let mut asked = 0_usize;
    let mut synced: Option<Instant> = None;
    let lost = |synced: Option<Instant>| End::Lost {
        steady: synced.is_some_and(|at| at.elapsed() >= shared.backoff.max),
    };
    let ended = loop {
        if shared.stopped() {
            break End::Stopped;
        }
        let (commands, requests) = {
            let mut inner = shared.lock();
            if inner.generation != generation {
                break End::Again;
            }
            let commands: Vec<_> = inner
                .queue
                .unanswered()
                .filter(|envelope| !written.contains(&envelope.id))
                .cloned()
                .collect();
            let requests: Vec<_> = inner.requests.drain(..).collect();
            (commands, requests)
        };
        let mut sent = Ok(());
        for command in commands {
            let id = command.id;
            sent = conn.send(&ClientMessage::SendCommand { command });
            if sent.is_err() {
                break;
            }
            written.insert(id);
        }
        for request in requests {
            if sent.is_err() {
                // Counted as asked, so it ends as unanswered.
                asked += 1;
                continue;
            }
            sent = conn.send(&request);
            asked += 1;
        }
        if sent.is_err() {
            break lost(synced);
        }
        let message = match conn.recv(POLL) {
            Ok(message) => message,
            Err(_) => break lost(synced),
        };
        {
            let mut inner = shared.lock();
            if message.is_none() || inner.save_is_late() {
                inner.save_copy();
            }
        }
        if let Some(message) = message {
            // Online once the copy has caught up, so a screen never shows
            // "online" with tables it has not heard of yet.
            let catchup = matches!(
                message,
                ServerMessage::Events { .. } | ServerMessage::Snapshot { .. }
            );
            let next = handle(shared, message, &mut asked);
            if catchup && synced.is_none() {
                synced = Some(Instant::now());
                set_link(shared, LinkState::Online);
            }
            match next {
                Next::Go => {}
                Next::Resubscribe => {
                    let (seq, epoch) = {
                        let inner = shared.lock();
                        (inner.session.seq, inner.epoch.clone())
                    };
                    if conn
                        .send(&ClientMessage::EventsFrom { seq, epoch })
                        .is_err()
                    {
                        break lost(synced);
                    }
                }
                Next::Retry => break End::Retry,
                Next::Unlinked => break End::Unlinked,
            }
        }
        let wall = shared.now().millis_since(started.0);
        let steady = i64::try_from(started.1.elapsed().as_millis()).unwrap_or(i64::MAX);
        if (wall - steady).abs() > CLOCK_JUMP_MILLIS {
            break End::Again;
        }
    };
    let mut inner = shared.lock();
    inner.save_copy();
    end_requests(&mut inner, asked, RequestError::Offline);
    shared.notify(inner);
    ended
}

/// The role the server gives. With another role it ends the shift, so the phone
/// does too: orders of a shift that is over would be refused. `false` if it is
/// the same one.
fn take_role(inner: &mut Inner, role: Role) -> bool {
    if inner.session.role == Some(role) {
        return false;
    }
    inner.session.role = Some(role);
    inner.session.staff = None;
    true
}

/// Counts the answer to the oldest request. `false` if none was asked.
fn answered(inner: &mut Inner, asked: &mut usize) -> bool {
    if *asked == 0 {
        return false;
    }
    *asked -= 1;
    inner.session.answers += 1;
    inner.session.last_error = None;
    inner.touch(&[Topic::Session, Topic::Admin]);
    true
}

fn handle(shared: &Shared, message: ServerMessage, asked: &mut usize) -> Next {
    let mut inner = shared.lock();
    let mut next = Next::Go;
    match message {
        ServerMessage::Events { events } => {
            if !apply_events(&mut inner, &events) {
                next = Next::Resubscribe;
            }
        }
        ServerMessage::Snapshot { seq, epoch, state } => {
            // Another history, as after a restore: what the old one had taken
            // is in the snapshot or nowhere. Before the epoch is saved.
            if inner.epoch.as_ref().is_some_and(|have| *have != epoch) {
                for id in inner.queue.forget_accepted() {
                    let _ = inner.store.remove(id);
                }
            }
            inner.confirmed = *state;
            inner.session.seq = Some(seq);
            caught_up(&mut inner, seq);
            // Before the epoch, that names it.
            inner.save_copy();
            // Not saved: the next opening takes one snapshot more.
            let _ = inner.store.save_epoch(&epoch);
            inner.epoch = Some(epoch);
            inner.touch(&[Topic::Menu, Topic::Admin]);
        }
        ServerMessage::CommandResult { id, outcome } => {
            next = answer(&mut inner, id, outcome);
        }
        ServerMessage::StationPresence { station, connected } => {
            match station {
                Station::Kitchen => inner.session.kitchen_connected = connected,
                Station::Bar => inner.session.bar_connected = connected,
            }
            inner.touch(&[Topic::Connection]);
        }
        ServerMessage::SoldOut { .. } => inner.touch(&[Topic::Menu]),
        ServerMessage::UpdateOffered { app_version, url } => {
            inner.session.update = Some((app_version, url));
            inner.touch(&[Topic::Session, Topic::Connection]);
        }
        ServerMessage::RoleChanged { role } => {
            if answered(&mut inner, asked) {
                take_role(&mut inner, role);
                inner.save_session();
            }
        }
        ServerMessage::ShiftStarted { staff } => {
            if answered(&mut inner, asked) {
                inner.session.staff = Some(staff);
                inner.save_session();
            }
        }
        ServerMessage::PairingCreated {
            pairing,
            expires_at,
        } => {
            if answered(&mut inner, asked) {
                inner.session.pairing = Some(pairing);
                inner.session.pairing_expires = Some(expires_at);
            }
        }
        ServerMessage::Devices { devices, wifi } => {
            if answered(&mut inner, asked) {
                inner.session.devices = devices;
                inner.session.wifi = wifi;
            }
        }
        ServerMessage::Done => {
            answered(&mut inner, asked);
        }
        ServerMessage::Error { code } => {
            if code == ErrorCode::Unlinked {
                next = Next::Unlinked;
            } else if *asked > 0 {
                *asked -= 1;
                end_requests(&mut inner, 1, RequestError::Server(code));
            }
        }
        ServerMessage::BackupStatus { last_ok, failed_at } => {
            if answered(&mut inner, asked) {
                inner.session.backup = Some(BackupState { last_ok, failed_at });
            }
        }
        ServerMessage::Hello { .. } | ServerMessage::Authenticated { .. } => {}
    }
    shared.notify(inner);
    next
}

/// Adds the events to the confirmed copy. `false` if one is missing.
fn apply_events(inner: &mut Inner, events: &[NumberedEvent]) -> bool {
    let mut seq = inner.session.seq.unwrap_or(0);
    let mut topics: BTreeSet<Topic> = BTreeSet::new();
    for numbered in events {
        if numbered.seq <= seq {
            continue;
        }
        if numbered.seq != seq + 1 {
            return false;
        }
        inner.confirmed.evolve(&numbered.event);
        topics.extend(topics_of(&numbered.event).iter().copied());
        seq = numbered.seq;
    }
    if inner.session.seq != Some(seq) && !(seq == 0 && inner.session.seq.is_none()) {
        inner.session.seq = Some(seq);
        inner.changed.extend(topics);
        caught_up(inner, seq);
    }
    true
}

/// Drops from the queue what the confirmed copy now has. The disk follows with
/// [`Inner::save_copy`].
fn caught_up(inner: &mut Inner, seq: u64) {
    inner.unsaved.get_or_insert_with(Instant::now);
    for id in inner.queue.caught_up(seq) {
        inner.settle(id);
    }
    inner.rebuild();
}

fn topics_of(event: &Event) -> &'static [Topic] {
    match event {
        Event::ArticleUpserted(_)
        | Event::ArticleRemoved(_)
        | Event::DailyMenuUpserted(_)
        | Event::CategoryColourSet { .. }
        | Event::StockSet { .. } => &[Topic::Menu, Topic::Admin, Topic::Station],
        Event::TableUpserted(_) | Event::TableRemoved(_) => &[Topic::Tables, Topic::Admin],
        Event::StaffUpserted(_) | Event::StaffRemoved(_) => &[Topic::Admin, Topic::Session],
        _ => &[Topic::Tables, Topic::Orders, Topic::Station],
    }
}

fn answer(inner: &mut Inner, id: CommandId, outcome: CommandOutcome) -> Next {
    let Some(entry) = inner.queue.find(id).cloned() else {
        // Answered before: a repeat changes nothing.
        return Next::Go;
    };
    if entry.accepted.is_some() {
        return Next::Go;
    }
    let why = match outcome {
        CommandOutcome::Accepted { seq } => {
            if inner.session.seq.is_some_and(|have| have >= seq) {
                inner.queue.remove(id);
                inner.settle(id);
            } else {
                inner.queue.accept(id, seq);
                let _ = inner.store.accept(id, seq);
            }
            inner.touch(&[Topic::Tables, Topic::Orders, Topic::Connection]);
            return Next::Go;
        }
        CommandOutcome::Failed {
            error: ErrorCode::StorageFull | ErrorCode::Internal,
        } => return Next::Retry,
        CommandOutcome::Failed {
            error: ErrorCode::Unlinked,
        } => return Next::Unlinked,
        CommandOutcome::Rejected { rejection } => Why::Rejected(rejection),
        CommandOutcome::Failed { error } => Why::Failed(error),
    };
    inner.queue.remove(id);
    let _ = inner.store.remove(id);
    let command = entry.envelope.command.clone();
    crate::act::give_back(inner, &command);
    let problem = Problem {
        envelope: entry.envelope,
        why,
    };
    let _ = inner.store.add_problem(&problem);
    inner.problems.push(problem);
    inner.rebuild();
    crate::act::move_back(inner, &command);
    Next::Go
}

#[cfg(test)]
mod tests {
    use domain::{Command, CommandEnvelope, SittingId, Staff, StaffId, Timestamp};
    use uuid::Uuid;

    use super::*;
    use crate::{Client, Entry, Options, store::Store};

    /// The copy holds the whole menu: writing it for each event kept the disk
    /// busy and the taps waiting. What the server took stays in the queue on
    /// disk until the copy with it is there, so nothing is lost in between.
    #[test]
    fn events_do_not_write_the_copy_and_the_queue_waits_for_it() {
        let dir = tempfile::tempdir().unwrap();
        let client = Client::open(dir.path(), Options::default()).unwrap();
        let mut inner = client.shared.lock();
        let id = CommandId(Uuid::from_u128(1));
        let envelope = CommandEnvelope {
            id,
            device: DeviceId(Uuid::from_u128(2)),
            staff: None,
            taken_at: Timestamp(0),
            command: Command::CloseSitting {
                sitting: SittingId(Uuid::from_u128(3)),
            },
        };
        let entry = Entry {
            envelope: envelope.clone(),
            accepted: None,
        };
        inner.store.push(&entry).unwrap();
        inner.queue.push(envelope);
        answer(&mut inner, id, CommandOutcome::Accepted { seq: 1 });

        let event = Event::StaffUpserted(Staff {
            id: StaffId(Uuid::from_u128(4)),
            name: "Anna".to_owned(),
        });
        assert!(apply_events(&mut inner, &[NumberedEvent { seq: 1, event }]));
        assert_eq!(inner.queue.entries(), []);

        let on_disk = Store::open(dir.path()).unwrap().load().unwrap();
        assert_eq!(on_disk.seq, None);
        assert_eq!(on_disk.queue.len(), 1);

        inner.save_copy();
        let on_disk = Store::open(dir.path()).unwrap().load().unwrap();
        assert_eq!(on_disk.seq, Some(1));
        assert_eq!(on_disk.confirmed, inner.confirmed);
        assert_eq!(on_disk.queue, []);
    }

    #[test]
    fn fingerprint_is_lowercase_hex() {
        assert_eq!(
            sha256(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}
