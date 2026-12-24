//! The QR code that links a device: `lola:1:` and a JSON object, so any text in
//! a wifi name or password goes through untouched.

use domain::Role;
use serde::{Deserialize, Serialize};

use crate::{PairingError, Secret};

const SCHEME: &str = "lola:";
const VERSION: &str = "1:";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairingCode {
    pub wifi_name: String,
    /// Empty for an open network.
    pub wifi_password: Secret,
    /// Host and port.
    pub server: String,
    /// SHA-256 of the server certificate, the only one the device accepts.
    pub fingerprint: String,
    /// Good for one device.
    pub code: Secret,
    pub role: Role,
}

impl PairingCode {
    /// The text of the QR. It holds the wifi password: never log it.
    pub fn to_qr(&self) -> String {
        let json = serde_json::to_string(self).expect("strings and a unit enum always serialize");
        format!("{SCHEME}{VERSION}{json}")
    }

    pub fn from_qr(text: &str) -> Result<Self, PairingError> {
        let rest = text.strip_prefix(SCHEME).ok_or(PairingError::NotLola)?;
        let json = rest
            .strip_prefix(VERSION)
            .ok_or(PairingError::UnsupportedVersion)?;
        serde_json::from_str(json).map_err(|_| PairingError::Malformed)
    }
}
