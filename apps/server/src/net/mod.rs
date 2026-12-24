//! The network: `wss://<host>:7420/v1/ws`.

mod connection;
mod hub;

use std::{
    io,
    net::{Ipv4Addr, SocketAddr, TcpListener, UdpSocket},
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

use axum::{
    Router,
    extract::{State, WebSocketUpgrade},
    response::Response,
    routing::get,
};
use axum_server::tls_rustls::RustlsConfig;
use domain::{Role, Timestamp};
use protocol::{PairingCode, Secret};
use rustls::ServerConfig;

use crate::{Clocks, Engine, Error, auth::Access, mdns, secrets::Identity, store::DATABASE};

/// The longest frame a device can send. An order is far from it.
const MAX_FRAME: usize = 1024 * 1024;

/// How often the stations are looked at.
const TICK: Duration = Duration::from_secs(1);

pub struct Config {
    /// The directory of the database and the keys.
    pub data: PathBuf,
    pub listen: SocketAddr,
    /// What the pairing QR says instead of the address of this machine.
    pub address: Option<String>,
    pub clocks: Clocks,
}

/// What every connection shares.
struct Core {
    engine: Engine,
    access: Access,
    hub: Arc<hub::Hub>,
    clocks: Clocks,
    fingerprint: String,
    addr: SocketAddr,
    address: Option<String>,
}

impl Core {
    /// Where the devices find the server. Looked up every time: the machine can
    /// get its address after the server starts.
    fn address(&self) -> String {
        let address = self.address.clone();
        address.unwrap_or_else(|| local_address(self.addr))
    }
}

pub struct Server {
    listener: TcpListener,
    tls: Arc<ServerConfig>,
    core: Arc<Core>,
}

impl Server {
    /// Takes the port and opens the data, or creates it.
    pub fn bind(config: Config) -> Result<Self, Error> {
        let Config {
            data,
            listen,
            address,
            clocks,
        } = config;
        let listener = TcpListener::bind(listen)?;
        let addr = listener.local_addr()?;
        let wall = Arc::clone(&clocks.wall);
        let engine = Engine::open_with_clock(&data.join(DATABASE), Box::new(move || wall()))?;
        let access = Access::open(&data, clocks.clone())?;
        let identity = Identity::open(&data)?;
        let fingerprint = identity.fingerprint();
        Ok(Self {
            listener,
            tls: identity.tls()?,
            core: Arc::new(Core {
                engine,
                access,
                hub: Arc::new(hub::Hub::new(clocks.clone())),
                clocks,
                fingerprint,
                addr,
                address,
            }),
        })
    }

    pub fn addr(&self) -> SocketAddr {
        self.core.addr
    }

    /// SHA-256 of the certificate, as the QR has it.
    pub fn fingerprint(&self) -> &str {
        &self.core.fingerprint
    }

    /// Serves until `shutdown` ends. The connections end with the runtime.
    pub async fn run(self, shutdown: impl Future<Output = ()>) -> io::Result<()> {
        let Self {
            listener,
            tls,
            core,
        } = self;
        let addr = core.addr;
        let app = Router::new()
            .route("/v1/ws", get(upgrade))
            .with_state(Arc::clone(&core));
        let server = axum_server::from_tcp_rustls(listener, RustlsConfig::from_config(tls))?
            .first_request_timeout(connection::GREETING)
            .serve(app.into_make_service());
        tracing::info!("listening on {addr}");
        tokio::select! {
            ended = server => ended,
            () = watch_stations(&core.hub) => Ok(()),
            () = shutdown => Ok(()),
        }
    }
}

async fn upgrade(State(core): State<Arc<Core>>, upgrade: WebSocketUpgrade) -> Response {
    upgrade
        .max_message_size(MAX_FRAME)
        .max_frame_size(MAX_FRAME)
        .on_upgrade(move |socket| connection::serve(core, socket))
}

async fn watch_stations(hub: &hub::Hub) {
    let mut tick = tokio::time::interval(TICK);
    loop {
        tick.tick().await;
        hub.refresh();
    }
}

/// A pairing code for a device of administration, made next to the data and not
/// through the network: whoever can do it is already at the machine. The server
/// can be running or not. Also saves the wifi, if given.
pub fn link_admin(
    data: &Path,
    address: &str,
    wifi: Option<(&str, &Secret)>,
    clocks: &Clocks,
) -> Result<(PairingCode, Timestamp), Error> {
    let access = Access::open(data, clocks.clone())?;
    if let Some((name, password)) = wifi {
        access.set_wifi(name, password)?;
    }
    let fingerprint = Identity::open(data)?.fingerprint();
    access.create_pairing(Role::Admin, address.to_owned(), fingerprint)
}

/// The address the devices can use for a server that listens on `listen`.
pub fn local_address(listen: SocketAddr) -> String {
    if !listen.ip().is_unspecified() {
        return listen.to_string();
    }
    match outgoing_address() {
        Ok(addr) => SocketAddr::new(addr.ip(), listen.port()).to_string(),
        Err(_) => format!("{}:{}", mdns::HOST, listen.port()),
    }
}

/// The address this machine would send from. Nothing is sent: 192.0.2.1 is
/// reserved for documentation.
fn outgoing_address() -> io::Result<SocketAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9))?;
    socket.local_addr()
}
