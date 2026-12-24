use std::fmt;

use serde::{Deserialize, Serialize};

macro_rules! error_codes {
    ($($(#[$doc:meta])* $name:ident => $code:literal),* $(,)?) => {
        /// Why the server refused a frame or could not serve it. The text codes
        /// are part of the protocol: never rename one. Refusals of the rules of
        /// the house are [`domain::Rejection`] instead.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub enum ErrorCode {
            $($(#[$doc])* #[serde(rename = $code)] $name,)*
        }

        impl ErrorCode {
            pub const ALL: &[Self] = &[$(Self::$name),*];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$name => $code,)*
                }
            }
        }
    };
}

error_codes! {
    /// The app is older than the previous version, or newer than the server.
    UnsupportedVersion => "unsupported_version",
    /// The frame could not be read, or came out of turn.
    BadFrame => "bad_frame",
    NotAuthenticated => "not_authenticated",
    /// Unknown device or wrong key.
    BadCredentials => "bad_credentials",
    /// Wrong, used, expired or voided pairing code.
    BadPairingCode => "bad_pairing_code",
    /// The device was unlinked by administration.
    Unlinked => "unlinked",
    WrongPin => "wrong_pin",
    /// Nobody has set that PIN yet.
    NoPin => "no_pin",
    /// A new PIN has to be 4 to 8 digits.
    InvalidPin => "invalid_pin",
    /// Too many wrong PINs in a row: wait before the next one.
    TooManyAttempts => "too_many_attempts",
    /// A waiter has to start a shift first.
    NoShift => "no_shift",
    /// The administration session expired: enter the PIN again.
    NoAdminSession => "no_admin_session",
    /// The role of the device does not allow it.
    Forbidden => "forbidden",
    /// The server could not save it: it did not happen.
    StorageFull => "storage_full",
    Internal => "internal",
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a scanned text is not a pairing code. Carries nothing of the text, which
/// holds the wifi password.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PairingError {
    #[error("not a Lola pairing code")]
    NotLola,
    #[error("the pairing code is from another version")]
    UnsupportedVersion,
    #[error("the pairing code is damaged")]
    Malformed,
}
