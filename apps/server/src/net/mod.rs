//! The network: `wss://<host>:7420/v1/ws`.

use std::{
    net::SocketAddr,
    path::{Path, PathBuf},
};

use domain::Timestamp;
use protocol::{PairingCode, Secret};

use crate::{Clocks, Error};

pub struct Config {
    /// The directory of the database and the keys.
    pub data: PathBuf,
    pub listen: SocketAddr,
    /// What the pairing QR says instead of the address of this machine.
    pub address: Option<String>,
    pub clocks: Clocks,
}

pub struct Server {
    addr: SocketAddr,
}

impl Server {
    pub fn bind(_config: Config) -> Result<Self, Error> {
        Err(not_yet())
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub async fn run(self, shutdown: impl Future<Output = ()>) -> std::io::Result<()> {
        shutdown.await;
        Ok(())
    }
}

pub fn link_admin(
    _data: &Path,
    _address: &str,
    _wifi: Option<(&str, &Secret)>,
    _clocks: &Clocks,
) -> Result<(PairingCode, Timestamp), Error> {
    Err(not_yet())
}

fn not_yet() -> Error {
    std::io::Error::from(std::io::ErrorKind::Unsupported).into()
}
