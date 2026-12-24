use domain::Role;
use protocol::{PairingCode, PairingError, Secret};

const PASSWORD: &str = "example wifi password";

fn pairing(wifi_name: &str) -> PairingCode {
    PairingCode {
        wifi_name: wifi_name.to_owned(),
        wifi_password: Secret::new(PASSWORD),
        server: "192.0.2.10:7420".to_owned(),
        fingerprint: "ab".repeat(32),
        code: Secret::new("12345678"),
        role: Role::Waiter,
    }
}

#[test]
fn qr_round_trip() {
    for name in [
        "Bar",
        "Cafè del Racó àéíòúïüçñ",
        r#"the "good" wifi \ 'really'"#,
        "one;two:three,four;;",
        "🍷 terrassa 👩‍🍳",
        " spaces around ",
        "",
    ] {
        let mut code = pairing(name);
        code.wifi_password = Secret::new(format!("{PASSWORD};\"é🔑{name}"));
        assert_eq!(PairingCode::from_qr(&code.to_qr()), Ok(code), "{name}");
    }
}

#[test]
fn qr_text_is_pinned() {
    insta::assert_snapshot!(pairing("Racó; \"1\" 🍷").to_qr());
}

#[test]
fn wifi_password_not_in_debug_output() {
    let code = pairing("Bar");
    for output in [format!("{code:?}"), format!("{code:#?}")] {
        assert!(!output.contains(PASSWORD), "{output}");
        assert!(!output.contains("12345678"), "{output}");
    }
}

#[test]
fn wifi_password_not_in_pairing_errors() {
    let qr = pairing("Bar")
        .to_qr()
        .replace("\"Waiter\"", &format!("\"{PASSWORD}\""));
    let error = PairingCode::from_qr(&qr).unwrap_err();
    assert!(!format!("{error} {error:?}").contains(PASSWORD));
}

#[test]
fn foreign_and_broken_codes_are_refused() {
    for text in ["", "WIFI:S:x;P:y;;", "https://example.com"] {
        assert_eq!(PairingCode::from_qr(text), Err(PairingError::NotLola));
    }
    assert_eq!(
        PairingCode::from_qr("lola:2:{}"),
        Err(PairingError::UnsupportedVersion)
    );
    for text in ["lola:1:", "lola:1:{", "lola:1:{}"] {
        assert_eq!(PairingCode::from_qr(text), Err(PairingError::Malformed));
    }
}
