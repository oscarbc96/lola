//! The download of the app the server offers.

use crate::LolaCore;

/// The app to install, or why it is not there, in words.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum UpdateDownload {
    /// A whole file in the private data of the app.
    Ready {
        path: String,
    },
    Failed {
        message: String,
    },
}

#[uniffi::export]
impl LolaCore {
    /// Downloads the offered app from the linked server. Waits for it.
    pub fn download_update(&self) -> UpdateDownload {
        use client::DownloadError as Why;
        match self.client.download_update() {
            Ok(path) => UpdateDownload::Ready {
                path: path.to_string_lossy().into_owned(),
            },
            Err(error) => UpdateDownload::Failed {
                message: self.message(match error {
                    Why::WrongServer => "banner-wrong-server",
                    Why::Storage => "update-storage",
                    Why::NotPaired | Why::Unreachable | Why::Incomplete => "update-failed",
                }),
            },
        }
    }
}
