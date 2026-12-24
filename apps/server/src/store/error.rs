use protocol::ErrorCode;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("cannot use the data directory or the network: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Open(#[from] sqlite::Error),
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("unreadable data: {0}")]
    Data(#[from] serde_json::Error),
    #[error("cannot make a certificate: {0}")]
    Certificate(#[from] rcgen::Error),
    #[error("cannot use the certificate: {0}")]
    Tls(#[from] rustls::Error),
    /// Says what happened, never the secret.
    #[error("{0}")]
    Secrets(&'static str),
}

impl Error {
    /// What the device is told.
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Sqlite(error)
                if error.sqlite_error_code() == Some(rusqlite::ErrorCode::DiskFull) =>
            {
                ErrorCode::StorageFull
            }
            _ => ErrorCode::Internal,
        }
    }
}
