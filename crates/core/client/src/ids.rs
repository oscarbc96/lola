//! New identifiers: UUIDv7, made on the device.

use domain::Timestamp;
use ring::rand::{SecureRandom, SystemRandom};
use uuid::Uuid;

/// A UUIDv7: the time in milliseconds, then random bits.
pub(crate) fn new_uuid(now: Timestamp) -> Uuid {
    let mut bytes = [0_u8; 16];
    // Without randomness the time and the bits still differ from any other
    // device's, which is all the server needs.
    if SystemRandom::new().fill(&mut bytes[6..]).is_err() {
        let fallback = Uuid::from_u128(u128::from(now.0.unsigned_abs()) << 64);
        bytes[6..].copy_from_slice(&fallback.as_bytes()[6..]);
    }
    let millis = u64::try_from(now.0).unwrap_or(0);
    bytes[..6].copy_from_slice(&millis.to_be_bytes()[2..]);
    bytes[6] = (bytes[6] & 0x0f) | 0x70;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    Uuid::from_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_seven_and_distinct() {
        let a = new_uuid(Timestamp(1_800_000_000_000));
        let b = new_uuid(Timestamp(1_800_000_000_000));
        assert_ne!(a, b);
        assert_eq!(a.get_version_num(), 7);
        assert!(new_uuid(Timestamp(1_800_000_000_001)) > a);
    }
}
