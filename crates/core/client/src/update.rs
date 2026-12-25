//! The app the linked server offers, downloaded for the system to install.

use std::{
    fs::{self, File},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::PoisonError,
};

use crate::{Client, ConnectError, Download};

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
    /// The file is only there when it is whole. Waits for the server.
    pub fn download_update(&self) -> Result<PathBuf, DownloadError> {
        // One at a time: a second one would take the file of the first from it.
        let _one = self
            .downloading
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let (server, fingerprint) = self.server().ok_or(DownloadError::NotPaired)?;
        let folder = self.dir.join("update");
        // Nothing of an earlier time is left to install.
        match fs::remove_dir_all(&folder) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(DownloadError::Storage);
            }
            _ => {}
        }
        fs::create_dir_all(&folder).map_err(|_| DownloadError::Storage)?;
        let download = self
            .shared
            .transport
            .download(&server, &fingerprint, "/v1/app.apk")
            .map_err(|error| match error {
                ConnectError::WrongServer => DownloadError::WrongServer,
                ConnectError::Io(_) => DownloadError::Unreachable,
            })?;
        let part = folder.join("lola.apk.part");
        let file = folder.join("lola.apk");
        let saved = save(download, &part)
            .and_then(|()| fs::rename(&part, &file).map_err(|_| DownloadError::Storage));
        if saved.is_err() {
            let _ = fs::remove_file(&part);
        }
        saved.map(|()| file)
    }
}

/// Writes the whole download to `path`, or says why not.
fn save(mut download: Download, path: &Path) -> Result<(), DownloadError> {
    let mut file = File::create(path).map_err(|_| DownloadError::Storage)?;
    let mut chunk = vec![0; 64 * 1024];
    let mut received = 0;
    loop {
        match download.body.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                file.write_all(&chunk[..read])
                    .map_err(|_| DownloadError::Storage)?;
                received += read as u64;
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(_) => return Err(DownloadError::Incomplete),
        }
    }
    if received != download.length {
        return Err(DownloadError::Incomplete);
    }
    file.sync_all().map_err(|_| DownloadError::Storage)
}
