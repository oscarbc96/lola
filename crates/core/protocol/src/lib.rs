//! What the app and the server say to each other: JSON frames over WebSocket,
//! one message per frame, and the QR code that links a device.

mod error;
mod message;
mod pairing;
mod secret;

pub use error::{ErrorCode, PairingError};
pub use message::{
    ClientMessage, CommandOutcome, Credential, DeviceStatus, NumberedEvent, PROTOCOL_VERSION,
    ServerMessage, is_accepted,
};
pub use pairing::PairingCode;
pub use secret::Secret;
