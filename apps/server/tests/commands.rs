//! The program as it is installed: what it prints and what it logs.

use std::{
    io::{BufRead, BufReader, Read, Write},
    net::SocketAddr,
    path::Path,
    process::{Child, Command as Process, Stdio},
    sync::mpsc,
    thread::JoinHandle,
    time::Duration,
};

use domain::{Command, Role, Staff, StaffId, Timestamp};
use protocol::{ClientMessage, ErrorCode, PairingCode, Secret, ServerMessage};
use server::terminal_qr;
use uuid::Uuid;

use crate::{
    client::*,
    support::{START, STEAK, article},
};

const ANNA: StaffId = StaffId(Uuid::from_u128(1));

fn lola(data: &Path) -> Process {
    let mut process = Process::new(env!("CARGO_BIN_EXE_lola-server"));
    process.arg("--dades").arg(data);
    process
}

/// Runs `vincula-admin` and returns what it prints.
fn print_pairing(data: &Path, address: &str) -> String {
    let mut child = lola(data)
        .args(["vincula-admin", "--adreca", address, "--wifi", WIFI])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let password = format!("{WIFI_PASSWORD}\n");
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(password.as_bytes()).unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

/// What is printed for those who cannot scan the QR.
fn read_pairing(printed: &str) -> PairingCode {
    let value = |name: &str| {
        let line = printed.lines().find_map(|line| line.strip_prefix(name));
        line.unwrap_or_else(|| panic!("no {name}"))
            .trim()
            .to_owned()
    };
    PairingCode {
        wifi_name: WIFI.to_owned(),
        wifi_password: Secret::new(WIFI_PASSWORD),
        server: value("Address:"),
        fingerprint: value("Fingerprint:"),
        code: Secret::new(value("Code:")),
        role: Role::Admin,
    }
}

#[test]
fn vincula_admin_prints_a_qr() {
    let dir = tempfile::tempdir().unwrap();
    let printed = print_pairing(dir.path(), "192.0.2.10:7420");
    let pairing = read_pairing(&printed);
    assert_eq!(pairing.server, "192.0.2.10:7420");
    assert_eq!(pairing.code.expose().len(), 8);

    let qr = terminal_qr(&pairing.to_qr()).unwrap();
    assert!(qr.lines().count() > 20, "{qr}");
    assert!(printed.contains(&qr), "the QR says the same as the text");
    // Only inside the QR.
    assert!(!printed.contains(WIFI_PASSWORD));
}

/// `lola-server serveix` with everything it logs.
struct Running {
    child: Child,
    addr: SocketAddr,
    log: JoinHandle<String>,
}

fn serve(data: &Path) -> Running {
    let mut child = lola(data)
        .args(["serveix", "--port", "0"])
        // As much as it could be asked to say.
        .env("RUST_LOG", "trace")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stderr = BufReader::new(child.stderr.take().unwrap());
    let (found, port) = mpsc::channel();
    let log = std::thread::spawn(move || {
        let mut log = String::new();
        loop {
            let mut line = String::new();
            if stderr.read_line(&mut line).unwrap() == 0 {
                return log;
            }
            if let Some((_, addr)) = line.split_once("listening on ") {
                let addr: SocketAddr = addr.trim().parse().unwrap();
                let _ = found.send(addr.port());
            }
            log.push_str(&line);
        }
    });
    let port = port.recv_timeout(Duration::from_secs(30)).unwrap();
    Running {
        child,
        addr: SocketAddr::from(([127, 0, 0, 1], port)),
        log,
    }
}

impl Running {
    fn connect(&self, pairing: &PairingCode) -> Client {
        let mut client = Client::open(self.addr, &pairing.fingerprint);
        // Its clock is years ahead: that is not a reason to keep it out.
        client.hello(Timestamp(START.0 * 2));
        client
    }

    fn stop(mut self) -> String {
        self.child.kill().unwrap();
        self.child.wait().unwrap();
        self.log.join().unwrap()
    }
}

fn key_of(answer: ServerMessage) -> (domain::DeviceId, Secret) {
    match answer {
        ServerMessage::Authenticated {
            device,
            key: Some(key),
            ..
        } => (device, key),
        other => panic!("{other:?}"),
    }
}

#[test]
fn logs_have_no_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let running = serve(dir.path());
    let address = running.addr.to_string();
    let pairing = read_pairing(&print_pairing(dir.path(), &address));

    // A code that is not good, one that is, and a login with the key.
    let wrong = Secret::new("00000000");
    let answer = running.connect(&pairing).pair(&wrong);
    assert_eq!(answer, error(ErrorCode::BadPairingCode));
    let mut client = running.connect(&pairing);
    let (id, key) = key_of(client.pair(&pairing.code));
    let mut admin = Device { id, key, client };

    admin.ok(article(STEAK, 500));
    admin.ok(Command::UpsertStaff(Staff {
        id: ANNA,
        name: "Demo".to_owned(),
    }));
    admin.done(&ClientMessage::SetAdminPin {
        pin: Secret::new(ADMIN_PIN),
    });
    admin.done(&ClientMessage::SetStaffPin {
        staff: ANNA,
        pin: Secret::new(STAFF_PIN),
    });
    admin.done(&ClientMessage::SetWifi {
        name: WIFI.to_owned(),
        password: Some(Secret::new(WIFI_PASSWORD)),
    });
    // A PIN sent as a number: the error of the parser repeats it.
    let bad_pin = 73_519_264;
    let bad = format!(r#"{{"type":"set_admin_pin","pin":{bad_pin}}}"#);
    admin.client.send_text(&bad);
    assert_eq!(admin.client.answer(), Some(error(ErrorCode::BadFrame)));

    let new = admin.create_pairing(Role::Waiter);
    let (id, key) = key_of(running.connect(&new).pair(&new.code));
    let mut client = running.connect(&new);
    let wrong_key = Secret::new("invented-wrong-key");
    let answer = running.connect(&new).log_in(id, &wrong_key);
    assert_eq!(answer, error(ErrorCode::BadCredentials));
    client.log_in(id, &key);
    let wrong_pin = "86420975";
    for (pin, expected) in [
        (wrong_pin, error(ErrorCode::WrongPin)),
        (STAFF_PIN, ServerMessage::ShiftStarted { staff: ANNA }),
    ] {
        let answer = client.ask(&ClientMessage::StartShift {
            staff: ANNA,
            pin: Secret::new(pin),
        });
        assert_eq!(answer, expected);
    }
    admin.done(&ClientMessage::UnlinkDevice { device: id });

    let log = running.stop();
    assert!(log.contains("device linked"), "nothing logged: {log}");
    assert!(log.contains("unreadable frame"), "nothing logged: {log}");
    let bad_pin = bad_pin.to_string();
    let secrets = [
        ("PIN of administration", ADMIN_PIN),
        ("PIN of a waiter", STAFF_PIN),
        ("wrong PIN", wrong_pin),
        ("PIN as a number", &bad_pin),
        ("key of administration", admin.key.expose()),
        ("key of a phone", key.expose()),
        ("wrong key", wrong_key.expose()),
        ("wifi password", WIFI_PASSWORD),
        ("pairing code", pairing.code.expose()),
        ("second pairing code", new.code.expose()),
    ];
    for (name, secret) in secrets {
        // Without repeating it here, where it would end up in a log as well.
        assert!(!log.contains(secret), "the log has the {name}");
    }
}

#[test]
fn a_command_line_error_is_not_a_success() {
    let mut child = lola(Path::new("unused"))
        .arg("desconegut")
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut said = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut said)
        .unwrap();
    assert!(!child.wait().unwrap().success());
    assert!(said.contains("vincula-admin") || said.contains("desconegut"));
}
