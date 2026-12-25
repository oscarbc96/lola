//! What only the server answers: how many requests it has answered, why the
//! last one did not go well and the pairing administration asked for.

use crate::{ErrorCode, Role};

/// Why something only the server can answer did not go well.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum RequestError {
    Server {
        reason: ErrorCode,
    },
    /// The connection ended before the answer.
    Offline,
}

impl From<client::RequestError> for RequestError {
    fn from(value: client::RequestError) -> Self {
        match value {
            client::RequestError::Server(code) => Self::Server {
                reason: code.into(),
            },
            client::RequestError::Offline => Self::Offline,
        }
    }
}

impl RequestError {
    /// The message that says it.
    pub(crate) fn message_id(self) -> &'static str {
        match self {
            Self::Offline => "error-offline",
            Self::Server { reason } => match reason {
                ErrorCode::UnsupportedVersion => "error-unsupported-version",
                ErrorCode::BadFrame => "error-bad-frame",
                ErrorCode::NotAuthenticated => "error-not-authenticated",
                ErrorCode::BadCredentials => "error-bad-credentials",
                ErrorCode::BadPairingCode => "error-bad-pairing-code",
                ErrorCode::Unlinked => "error-unlinked",
                ErrorCode::WrongPin => "error-wrong-pin",
                ErrorCode::NoPin => "error-no-pin",
                ErrorCode::InvalidPin => "error-invalid-pin",
                ErrorCode::TooManyAttempts => "error-too-many-attempts",
                ErrorCode::NoShift => "error-no-shift",
                ErrorCode::NoAdminSession => "error-no-admin-session",
                ErrorCode::Forbidden => "error-forbidden",
                ErrorCode::StorageFull => "error-storage-full",
                ErrorCode::Internal => "error-internal",
            },
        }
    }
}

/// The last request that did not go well.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RequestFailure {
    pub error: RequestError,
    /// The same in words.
    pub message: String,
}

/// A code to link another device. It holds secrets: never log it, so it has no
/// `Debug`.
#[derive(Clone, uniffi::Record)]
pub struct PairingOffer {
    pub code: String,
    /// In milliseconds since 1970.
    pub expires_at: i64,
    /// The text of the QR.
    pub qr: String,
    pub role: Role,
}

/// How the backups of the server go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BackupView {
    /// The last time a backup worked, in milliseconds since 1970.
    pub last_ok: Option<i64>,
    /// Set while the latest backup failed, in milliseconds since 1970.
    pub failed_at: Option<i64>,
}

#[derive(Clone, uniffi::Record)]
pub struct SessionView {
    /// How many requests have been answered, well or not.
    pub answers: u64,
    pub error: Option<RequestFailure>,
    /// The last pairing code asked for.
    pub pairing: Option<PairingOffer>,
    /// The state of the backups, once asked for.
    pub backup: Option<BackupView>,
    /// The name of the saved wifi network, once the devices have been asked for.
    pub wifi: Option<String>,
}
