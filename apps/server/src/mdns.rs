//! Says on the local network where the server is, for the devices that knew it
//! at another address.

use mdns_sd::{ServiceDaemon, ServiceInfo};

const SERVICE: &str = "_lola._tcp.local.";
/// Also what the pairing QR says when the machine has no address yet.
pub(crate) const HOST: &str = "lola.local";

/// Announced until it is dropped.
pub struct Announcement(ServiceDaemon);

impl Announcement {
    /// The fingerprint goes with it, so a device can tell its server from
    /// another one. It proves nothing: the certificate does.
    pub fn start(port: u16, fingerprint: &str) -> Result<Self, mdns_sd::Error> {
        let daemon = ServiceDaemon::new()?;
        daemon.register(service(port, fingerprint)?)?;
        Ok(Self(daemon))
    }
}

impl Drop for Announcement {
    fn drop(&mut self) {
        // It says goodbye on its own thread, if there is time.
        let _ = self.0.shutdown();
    }
}

fn service(port: u16, fingerprint: &str) -> Result<ServiceInfo, mdns_sd::Error> {
    let properties = [("fingerprint", fingerprint)];
    let host = format!("{HOST}.");
    Ok(ServiceInfo::new(SERVICE, "Lola", &host, (), port, &properties[..])?.enable_addr_auto())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_where_and_which() {
        let fingerprint = "0f".repeat(32);
        let service = service(7420, &fingerprint).unwrap();
        assert_eq!(service.get_type(), "_lola._tcp.local.");
        assert_eq!(service.get_fullname(), "Lola._lola._tcp.local.");
        assert_eq!(service.get_hostname(), "lola.local.");
        assert_eq!(service.get_port(), 7420);
        assert_eq!(
            service.get_property_val_str("fingerprint"),
            Some(fingerprint.as_str())
        );
    }
}
