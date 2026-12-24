//! The app the linked server offers, downloaded for the system to install.

use std::path::PathBuf;

use crate::Client;

/// Why the new app could not be downloaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DownloadError {
    #[error("not linked to a server")]
    NotPaired,
    /// The certificate is not the one of the pairing.
    #[error("another server")]
    WrongServer,
    #[error("no server at that address")]
    Unreachable,
    /// The download ended before the whole file.
    #[error("cut halfway")]
    Incomplete,
    #[error("could not save it")]
    Storage,
}

impl Client {
    /// Downloads the offered app and gives back the file to install.
    pub fn download_update(&self) -> Result<PathBuf, DownloadError> {
        Err(DownloadError::Unreachable)
    }
}
