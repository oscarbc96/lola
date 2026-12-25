//! Linking, permissions and presence through the network: spec sections 9 to 11.

use std::{path::Path, time::Duration};

use domain::{
    Availability, Command, DeviceId, Role, SittingId, Staff, StaffId, Station, Table, TableId,
    TableKind, Timestamp, UnitState,
};
use protocol::{
    ClientMessage, CommandOutcome, Credential, DeviceStatus, ErrorCode, PairingCode, Secret,
    ServerMessage,
};
use uuid::Uuid;

use crate::{
    client::*,
    support::{BEER, S1, S2, STEAK, T1, article, order, steak, unit},
};

const ANNA: StaffId = StaffId(Uuid::from_u128(1));
const BERTA: StaffId = StaffId(Uuid::from_u128(2));
const BAR: TableId = TableId(Uuid::from_u128(9));

const SECOND: Duration = Duration::from_secs(1);
const MINUTE: Duration = Duration::from_secs(60);

fn failed(error: ErrorCode) -> CommandOutcome {
    CommandOutcome::Failed { error }
}

fn accepted(outcome: CommandOutcome) {
    assert!(
        matches!(outcome, CommandOutcome::Accepted { .. }),
        "{outcome:?}"
    );
}

fn try_code(house: &House, pairing: &PairingCode, code: &Secret) -> ServerMessage {
    house.connect(&pairing.fingerprint).pair(code)
}

/// Eight digits that are not the code: number `n` of them.
fn wrong_code(pairing: &PairingCode, n: u32) -> Secret {
    let right: u32 = pairing.code.expose().parse().unwrap();
    Secret::new(format!("{:08}", (right + n) % 100_000_000))
}

/// Two tables, two articles and two waiters with their PIN.
fn set_up(admin: &mut Device) {
    for (id, kind) in [(T1, TableKind::Inside), (BAR, TableKind::Bar)] {
        admin.ok(Command::UpsertTable(Table {
            id,
            name: "Demo".to_owned(),
            kind,
            position: 0,
        }));
    }
    admin.ok(article(STEAK, 500));
    admin.ok(article(BEER, 500));
    for (staff, pin) in [(ANNA, STAFF_PIN), (BERTA, "1357")] {
        admin.ok(Command::UpsertStaff(Staff {
            id: staff,
            name: "Demo".to_owned(),
        }));
        admin.done(&ClientMessage::SetStaffPin {
            staff,
            pin: Secret::new(pin),
        });
    }
}

fn start_shift(staff: StaffId, pin: &str) -> ClientMessage {
    ClientMessage::StartShift {
        staff,
        pin: Secret::new(pin),
    }
}

fn enter_admin(pin: Option<&str>) -> ClientMessage {
    ClientMessage::ChangeRole {
        role: Role::Admin,
        pin: pin.map(Secret::new),
    }
}

fn change_role(role: Role) -> ClientMessage {
    ClientMessage::ChangeRole { role, pin: None }
}

#[test]
fn a_linked_device_comes_back_with_its_key() {
    let mut house = House::new();
    let pairing = house.admin_pairing();
    let admin = house.link(&pairing);
    house.reconnect(&admin, &pairing.fingerprint);

    let mut client = house.connect(&pairing.fingerprint);
    let answer = client.log_in(admin.id, &Secret::new("invented-key"));
    assert_eq!(answer, error(ErrorCode::BadCredentials));
    assert_eq!(client.answer(), None);

    // The certificate is the same after starting again.
    house.restart();
    house.reconnect(&admin, &pairing.fingerprint);
}

#[test]
fn expired_code_refused() {
    let house = House::new();
    let pairing = house.admin_pairing();
    house.wait(10 * MINUTE - SECOND);
    let other = house.admin_pairing();
    house.wait(SECOND);
    assert_eq!(
        try_code(&house, &pairing, &pairing.code),
        error(ErrorCode::BadPairingCode)
    );
    // The one from nine minutes later still works.
    house.link(&other);
}

#[test]
fn code_is_single_use() {
    let house = House::new();
    let pairing = house.admin_pairing();
    house.link(&pairing);
    assert_eq!(
        try_code(&house, &pairing, &pairing.code),
        error(ErrorCode::BadPairingCode)
    );
}

#[test]
fn five_wrong_codes_void_it() {
    let house = House::new();
    let bad = error(ErrorCode::BadPairingCode);

    let pairing = house.admin_pairing();
    for n in 1..=4 {
        assert_eq!(try_code(&house, &pairing, &wrong_code(&pairing, n)), bad);
    }
    house.link(&pairing);

    let pairing = house.admin_pairing();
    for n in 1..=5 {
        assert_eq!(try_code(&house, &pairing, &wrong_code(&pairing, n)), bad);
    }
    assert_eq!(try_code(&house, &pairing, &pairing.code), bad);
}

#[test]
fn administration_sees_the_wifi_name_and_when_a_device_was_here() {
    let house = House::new();
    let mut admin = house.admin();
    let list = |admin: &mut Device| match admin.ask(&ClientMessage::ListDevices) {
        ServerMessage::Devices { devices, wifi } => (devices, wifi),
        other => panic!("{other:?}"),
    };
    assert_eq!(list(&mut admin).1, None);
    set_up(&mut admin);
    admin.done(&ClientMessage::SetWifi {
        name: WIFI.to_owned(),
        password: Some(Secret::new(WIFI_PASSWORD)),
    });
    // Only the name: the password is not in the answer.
    let answer = admin.ask(&ClientMessage::ListDevices);
    assert!(
        !serde_json::to_string(&answer)
            .unwrap()
            .contains(WIFI_PASSWORD)
    );
    assert_eq!(list(&mut admin).1.as_deref(), Some(WIFI));

    let pairing = admin.create_pairing(Role::Kitchen);
    let kitchen = house.link(&pairing);
    house.wait(MINUTE);
    let id = kitchen.id;
    drop(kitchen);
    let left = house.now();
    let start = std::time::Instant::now();
    loop {
        let status = list(&mut admin).0.into_iter().find(|s| s.device == id);
        let status = status.expect("still linked");
        // When it left, not when it came in a minute before.
        let recent = |at: Timestamp| at.0 > left.0 - 30_000 && at <= left;
        if !status.connected && status.last_seen.is_some_and(recent) {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{status:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn unlinked_device_is_cut() {
    let house = House::new();
    let mut admin = house.admin();
    let pairing = admin.create_pairing(Role::Kitchen);
    let mut kitchen = house.link(&pairing);

    admin.done(&ClientMessage::UnlinkDevice { device: kitchen.id });
    assert_eq!(kitchen.client.answer(), Some(error(ErrorCode::Unlinked)));
    assert_eq!(kitchen.client.answer(), None);

    // Nor can it come back.
    let mut client = house.connect(&pairing.fingerprint);
    assert_eq!(
        client.log_in(kitchen.id, &kitchen.key),
        error(ErrorCode::Unlinked)
    );
    match admin.ask(&ClientMessage::ListDevices) {
        ServerMessage::Devices { devices, .. } => {
            assert!(devices.iter().all(|status| status.device != kitchen.id));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn pin_attempts_are_limited() {
    let house = House::new();
    let mut admin = house.admin();
    set_up(&mut admin);
    let mut phone = house.link(&admin.create_pairing(Role::Waiter));

    for _ in 0..5 {
        assert_eq!(
            phone.ask(&start_shift(ANNA, "0000")),
            error(ErrorCode::WrongPin)
        );
    }
    let locked = error(ErrorCode::TooManyAttempts);
    // Not even with the right one, nor from a new connection.
    assert_eq!(phone.ask(&start_shift(ANNA, STAFF_PIN)), locked);
    let mut phone = house.reconnect(&phone, &house.admin_pairing().fingerprint);
    assert_eq!(phone.ask(&start_shift(ANNA, STAFF_PIN)), locked);

    house.wait(5 * MINUTE);
    assert_eq!(
        phone.ask(&start_shift(ANNA, STAFF_PIN)),
        ServerMessage::ShiftStarted { staff: ANNA }
    );

    // Administration too.
    admin.done(&ClientMessage::SetAdminPin {
        pin: Secret::new(ADMIN_PIN),
    });
    for _ in 0..5 {
        assert_eq!(
            phone.ask(&enter_admin(Some("0000"))),
            error(ErrorCode::WrongPin)
        );
    }
    assert_eq!(phone.ask(&enter_admin(Some(ADMIN_PIN))), locked);
}

#[test]
fn a_waiter_needs_a_shift() {
    let house = House::new();
    let mut admin = house.admin();
    set_up(&mut admin);
    let mut phone = house.link(&admin.create_pairing(Role::Waiter));

    let no_shift = failed(ErrorCode::NoShift);
    assert_eq!(phone.run(steak(S1, 1)), no_shift);
    assert_eq!(phone.run_as(Some(ANNA), steak(S1, 1)), no_shift);

    phone.ask(&start_shift(ANNA, STAFF_PIN));
    assert_eq!(phone.run_as(Some(BERTA), steak(S1, 1)), no_shift);
    accepted(phone.run_as(Some(ANNA), steak(S1, 1)));

    // What Anna left in the queue still goes in her name.
    phone.ask(&start_shift(BERTA, "1357"));
    accepted(phone.run_as(Some(BERTA), steak(S1, 2)));
    accepted(phone.run_as(Some(ANNA), steak(S1, 3)));

    // Out of the team, out of the shift.
    admin.ok(Command::RemoveStaff(ANNA));
    assert_eq!(phone.run_as(Some(ANNA), steak(S1, 4)), no_shift);
}

#[test]
fn the_server_checks_the_role() {
    let house = House::new();
    let mut admin = house.admin();
    set_up(&mut admin);
    let mut phone = house.link(&admin.create_pairing(Role::Waiter));
    let mut bar = house.link(&admin.create_pairing(Role::Bar));
    phone.ask(&start_shift(ANNA, STAFF_PIN));
    accepted(phone.run_as(
        Some(ANNA),
        order(S1, &[(1, STEAK), (2, BEER)], domain::Release::First),
    ));

    let forbidden = failed(ErrorCode::Forbidden);
    let cancel = |n| Command::CancelUnit {
        sitting: S1,
        unit: unit(n),
    };
    assert_eq!(bar.run(cancel(1)), forbidden);
    accepted(bar.run(cancel(2)));
    assert_eq!(bar.run(steak(S2, 3)), forbidden);
    assert_eq!(
        phone.run_as(Some(ANNA), Command::RemoveTable(T1)),
        forbidden
    );
    // Nobody has a name at the bar.
    assert_eq!(bar.run_as(Some(ANNA), cancel(2)), forbidden);
    // Nor does administration take orders.
    assert_eq!(admin.run(steak(S2, 3)), forbidden);

    for message in [
        ClientMessage::ListDevices,
        ClientMessage::CreatePairing { role: Role::Admin },
        ClientMessage::UnlinkDevice { device: admin.id },
        ClientMessage::SetAdminPin {
            pin: Secret::new("0000"),
        },
        ClientMessage::SetStaffPin {
            staff: ANNA,
            pin: Secret::new("0000"),
        },
        ClientMessage::SetWifi {
            name: WIFI.to_owned(),
            password: Some(Secret::new(WIFI_PASSWORD)),
        },
    ] {
        assert_eq!(phone.ask(&message), error(ErrorCode::Forbidden));
    }
}

#[test]
fn the_role_changes_freely_but_for_administration() {
    let house = House::new();
    let mut admin = house.admin();
    set_up(&mut admin);
    let mut device = house.link(&admin.create_pairing(Role::Waiter));
    device.ask(&start_shift(ANNA, STAFF_PIN));
    accepted(device.run_as(Some(ANNA), steak(S1, 1)));

    assert_eq!(
        device.ask(&change_role(Role::Kitchen)),
        ServerMessage::RoleChanged {
            role: Role::Kitchen
        }
    );
    accepted(device.run(Command::SetUnitState {
        sitting: S1,
        unit: unit(1),
        state: UnitState::Preparing,
    }));
    // It is another shift when it comes back.
    device.ask(&change_role(Role::Waiter));
    assert_eq!(
        device.run_as(Some(ANNA), steak(S1, 2)),
        failed(ErrorCode::NoShift)
    );

    // Nobody can get in until there is a PIN.
    let none = error(ErrorCode::NoPin);
    assert_eq!(device.ask(&enter_admin(Some(ADMIN_PIN))), none);
    for bad in ["123", "123456789", "12a4", ""] {
        assert_eq!(
            admin.ask(&ClientMessage::SetAdminPin {
                pin: Secret::new(bad)
            }),
            error(ErrorCode::InvalidPin)
        );
    }
    admin.done(&ClientMessage::SetAdminPin {
        pin: Secret::new(ADMIN_PIN),
    });
    let wrong = error(ErrorCode::WrongPin);
    assert_eq!(device.ask(&enter_admin(None)), wrong);
    assert_eq!(device.ask(&enter_admin(Some("0000"))), wrong);
    assert_eq!(
        device.ask(&enter_admin(Some(ADMIN_PIN))),
        ServerMessage::RoleChanged { role: Role::Admin }
    );
    device.ok(Command::RemoveArticle(BEER));
}

#[test]
fn the_admin_session_ends_after_15_minutes_without_use() {
    let house = House::new();
    let mut admin = house.admin();
    admin.done(&ClientMessage::SetAdminPin {
        pin: Secret::new(ADMIN_PIN),
    });
    // Each use starts the count again.
    for _ in 0..3 {
        house.wait(14 * MINUTE);
        admin.ok(article(STEAK, 500));
    }
    house.wait(15 * MINUTE);
    assert_eq!(
        admin.run(article(STEAK, 600)),
        failed(ErrorCode::NoAdminSession)
    );
    assert_eq!(
        admin.ask(&ClientMessage::ListDevices),
        error(ErrorCode::NoAdminSession)
    );
    admin.ask(&enter_admin(Some(ADMIN_PIN)));
    admin.ok(article(STEAK, 600));
}

/// Frames until the one about `station`.
fn presence(device: &mut Device, station: Station) -> bool {
    loop {
        match device.client.next() {
            Some(ServerMessage::StationPresence {
                station: which,
                connected,
            }) if which == station => return connected,
            Some(ServerMessage::StationPresence { .. }) => {}
            other => panic!("{other:?}"),
        }
    }
}

fn is_connected(admin: &mut Device, device: DeviceId) -> bool {
    match admin.client.ask(&ClientMessage::ListDevices) {
        ServerMessage::Devices { devices, .. } => devices
            .iter()
            .any(|status| status.device == device && status.connected),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_station_is_missing_after_15_seconds() {
    let house = House::new();
    let mut admin = house.admin();
    assert!(!presence(&mut admin, Station::Kitchen));
    let pairing = admin.create_pairing(Role::Kitchen);
    let kitchen = house.link(&pairing);
    assert!(presence(&mut admin, Station::Kitchen));

    // A short cut is nobody's business: the next news is that it is missing,
    // and only when the clock says so.
    let (id, key) = (kitchen.id, kitchen.key.clone());
    drop(kitchen);
    // The clock moves once the server knows that it left.
    while is_connected(&mut admin, id) {
        std::thread::sleep(SECOND / 100);
    }
    house.wait(14 * SECOND);
    std::thread::sleep(3 * SECOND);
    assert!(matches!(
        admin.client.ask(&ClientMessage::ListDevices),
        ServerMessage::Devices { .. }
    ));
    house.wait(2 * SECOND);
    assert!(!presence(&mut admin, Station::Kitchen));

    let mut client = house.connect(&pairing.fingerprint);
    client.log_in(id, &key);
    assert!(presence(&mut admin, Station::Kitchen));
}

/// Out of the wifi or without battery: nobody closes the connection. It takes
/// the 15 seconds of the real clock.
#[test]
fn a_station_that_does_not_answer_is_missing() {
    let house = House::new();
    let mut admin = house.admin();
    let mut kitchen = house.link(&admin.create_pairing(Role::Kitchen));
    // It does not read, so it does not answer the pings either.
    house.wait(20 * SECOND);
    assert!(presence(&mut admin, Station::Kitchen));
    assert!(!presence(&mut admin, Station::Kitchen));
    while kitchen.client.next().is_some() {}
}

#[test]
fn a_wrong_clock_is_shown_to_administration() {
    let house = House::new();
    let mut admin = house.admin();
    let mut drifts = Vec::new();
    for ahead in [0, 120_000, 120_001, -300_000] {
        let pairing = admin.create_pairing(Role::Waiter);
        let mut client = Client::open(house.addr(), &pairing.fingerprint);
        client.hello(Timestamp(house.now().0 + ahead));
        let ServerMessage::Authenticated { device, .. } = client.pair(&pairing.code) else {
            panic!("not linked");
        };
        let ServerMessage::Devices { devices, .. } = admin.ask(&ClientMessage::ListDevices) else {
            panic!("no devices");
        };
        let status = devices.into_iter().find(|status| status.device == device);
        let Some(DeviceStatus {
            connected: true,
            clock_drift,
            role: Role::Waiter,
            ..
        }) = status
        else {
            panic!("{status:?}");
        };
        drifts.push(clock_drift);
    }
    assert_eq!(drifts, [None, None, Some(120_001), Some(-300_000)]);
}

#[test]
fn events_arrive_in_order_and_without_gaps() {
    let house = House::new();
    let mut admin = house.admin();
    let mut kitchen = house.link(&admin.create_pairing(Role::Kitchen));
    let ServerMessage::Snapshot { seq, state, .. } = kitchen.ask(&ClientMessage::EventsFrom {
        seq: None,
        epoch: None,
    }) else {
        panic!("not a snapshot");
    };
    set_up(&mut admin);

    let mut known = *state;
    let mut last = seq;
    // Two tables, two articles and their category's colour, and two waiters.
    while last < seq + 7 {
        match kitchen.client.answer() {
            Some(ServerMessage::Events { events }) => {
                for numbered in events {
                    last += 1;
                    assert_eq!(numbered.seq, last);
                    known.evolve(&numbered.event);
                }
            }
            other => panic!("{other:?}"),
        }
    }
    assert_eq!(known.staff.len(), 2);

    // The last ones again, and then nothing more.
    let ask = |seq| ClientMessage::EventsFrom {
        seq: Some(seq),
        epoch: None,
    };
    match kitchen.ask(&ask(last - 2)) {
        ServerMessage::Events { events } => {
            let numbers: Vec<_> = events.iter().map(|event| event.seq).collect();
            assert_eq!(numbers, [last - 1, last]);
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(
        kitchen.ask(&ask(last)),
        ServerMessage::Events { events: Vec::new() }
    );
}

#[test]
fn frames_out_of_turn_are_refused() {
    let house = House::new();
    let pairing = house.admin_pairing();
    let open = || Client::open(house.addr(), &pairing.fingerprint);
    let hello = |protocol| ClientMessage::Hello {
        protocol,
        app_version: "0.0.1".to_owned(),
        device_time: house.now(),
    };

    let mut client = open();
    assert_eq!(
        client.ask(&ClientMessage::ListDevices),
        error(ErrorCode::BadFrame)
    );
    assert_eq!(client.answer(), None);

    let mut client = open();
    assert_eq!(client.ask(&hello(2)), error(ErrorCode::UnsupportedVersion));
    assert_eq!(client.answer(), None);

    let mut client = house.connect(&pairing.fingerprint);
    assert_eq!(
        client.ask(&ClientMessage::ListDevices),
        error(ErrorCode::NotAuthenticated)
    );
    assert_eq!(client.answer(), None);

    // Once inside, a bad frame is only a bad frame.
    let mut admin = house.link(&pairing);
    for text in ["", "{}", r#"{"type":"set_admin_pin","pin":4321}"#] {
        admin.client.send_text(text);
        assert_eq!(admin.client.answer(), Some(error(ErrorCode::BadFrame)));
    }
    assert_eq!(admin.ask(&hello(1)), error(ErrorCode::BadFrame));
    admin.ok(article(STEAK, 500));
}

#[test]
fn a_device_has_one_connection() {
    let house = House::new();
    let pairing = house.admin_pairing();
    let mut old = house.link(&pairing);
    let mut new = house.reconnect(&old, &pairing.fingerprint);
    assert_eq!(old.client.answer(), None);
    new.ok(article(STEAK, 500));
}

#[test]
fn sold_out_from_anywhere() {
    let house = House::new();
    let mut admin = house.admin();
    set_up(&mut admin);
    let sold_out = || Command::SetSoldOut {
        article: STEAK,
        availability: Availability::SoldOut,
    };
    accepted(admin.run(sold_out()));
    for role in [Role::Kitchen, Role::Bar] {
        let mut device = house.link(&admin.create_pairing(role));
        accepted(device.run(sold_out()));
    }
}

/// Every file under `dir`, the backups included.
fn files(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else {
            let bytes = std::fs::read(&path).unwrap();
            found.push((path.display().to_string(), bytes));
        }
    }
    found
}

#[test]
fn renaming_the_wifi_keeps_the_password_until_the_network_is_open() {
    let house = House::new();
    let mut admin = house.admin();
    let wifi = |name: &str, password: Option<&str>| ClientMessage::SetWifi {
        name: name.to_owned(),
        password: password.map(Secret::new),
    };
    admin.done(&wifi(WIFI, Some(WIFI_PASSWORD)));
    admin.done(&wifi("Demo two", None));
    let pairing = admin.create_pairing(Role::Waiter);
    assert_eq!(pairing.wifi_name, "Demo two");
    assert_eq!(pairing.wifi_password.expose(), WIFI_PASSWORD);
    // An open network is said, with a password that is empty.
    admin.done(&wifi("Demo two", Some("")));
    let pairing = admin.create_pairing(Role::Waiter);
    assert_eq!(pairing.wifi_password.expose(), "");
}

#[test]
fn secrets_are_not_kept_as_they_are() {
    let mut house = House::new();
    let mut admin = house.admin();
    set_up(&mut admin);
    admin.done(&ClientMessage::SetAdminPin {
        pin: Secret::new(ADMIN_PIN),
    });
    admin.done(&ClientMessage::SetWifi {
        name: WIFI.to_owned(),
        password: Some(Secret::new(WIFI_PASSWORD)),
    });
    // It is all there after starting again: the QR has the wifi.
    house.restart();
    let fingerprint = house.admin_pairing().fingerprint;
    let mut admin = house.reconnect(&admin, &fingerprint);
    admin.ask(&enter_admin(Some(ADMIN_PIN)));
    let pairing = admin.create_pairing(Role::Waiter);
    assert_eq!(pairing.wifi_name, WIFI);
    assert_eq!(pairing.wifi_password.expose(), WIFI_PASSWORD);
    assert_eq!(pairing.server, house.addr().to_string());

    let secrets = [
        admin.key.expose(),
        ADMIN_PIN,
        STAFF_PIN,
        WIFI_PASSWORD,
        pairing.code.expose(),
    ];
    let files = files(house.data());
    assert!(files.len() >= 3, "a database and two files of keys");
    for (path, bytes) in &files {
        for secret in secrets {
            let found = bytes
                .windows(secret.len())
                .any(|window| window == secret.as_bytes());
            assert!(!found, "a secret in {path}");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(mode & 0o077, 0, "{path} is open to others");
        }
    }
}

/// A name for the device is needed, and it is not a place to leave a novel.
#[test]
fn the_name_of_a_device_is_short() {
    let house = House::new();
    let pairing = house.admin_pairing();
    for name in ["  ".to_owned(), "x".repeat(65)] {
        let mut client = house.connect(&pairing.fingerprint);
        let answer = client.ask(&ClientMessage::Authenticate {
            credential: Credential::Pairing {
                code: pairing.code.clone(),
                name,
            },
        });
        assert_eq!(answer, error(ErrorCode::BadFrame));
    }
    // The code is still good.
    house.link(&pairing);
}

/// Known sittings keep the bar out of the other tables.
#[test]
fn the_bar_takes_orders_only_at_its_table() {
    let house = House::new();
    let mut admin = house.admin();
    set_up(&mut admin);
    let mut bar = house.link(&admin.create_pairing(Role::Bar));
    let at_bar = SittingId(Uuid::from_u128(9));
    let mut command = steak(at_bar, 1);
    let Command::SendOrder { table, .. } = &mut command else {
        unreachable!()
    };
    *table = BAR;
    accepted(bar.run(command));
    assert_eq!(
        bar.run(Command::MoveSitting {
            sitting: at_bar,
            table: T1
        }),
        failed(ErrorCode::Forbidden)
    );
}
