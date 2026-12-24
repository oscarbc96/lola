//! Linking devices.

/// The QR, to print in a terminal.
pub fn terminal_qr(_text: &str) -> Result<String, qrcode::types::QrError> {
    Ok(String::new())
}
