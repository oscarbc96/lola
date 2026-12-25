use domain::{
    ArticleId, Command, CommandEnvelope, CommandId, DeviceId, Event, Rejection, Role, SectionId,
    SittingId, StaffId, State, Station, Table, TableId, TableKind, Timestamp,
};
use protocol::{
    ClientMessage, CommandOutcome, Credential, DeviceStatus, ErrorCode, NumberedEvent,
    PROTOCOL_VERSION, PairingCode, Secret, ServerMessage,
};
use serde::{Serialize, de::DeserializeOwned};
use uuid::Uuid;

fn id(n: u128) -> Uuid {
    Uuid::from_u128(n)
}

/// The JSON of a frame, after checking that it reads back the same.
fn json<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(message: &T) -> String {
    let text = serde_json::to_string(message).unwrap();
    assert_eq!(&serde_json::from_str::<T>(&text).unwrap(), message);
    serde_json::to_string_pretty(message).unwrap()
}

fn envelope() -> CommandEnvelope {
    CommandEnvelope {
        id: CommandId(id(1)),
        device: DeviceId(id(2)),
        staff: Some(StaffId(id(3))),
        taken_at: Timestamp(1_800_000_000_000),
        command: Command::March {
            sitting: SittingId(id(4)),
            section: SectionId(id(5)),
        },
    }
}

fn table() -> Table {
    Table {
        id: TableId(id(6)),
        name: "1".to_owned(),
        kind: TableKind::Inside,
        position: 0,
    }
}

fn opened() -> Event {
    Event::SittingOpened {
        sitting: SittingId(id(4)),
        table: TableId(id(6)),
        device: DeviceId(id(2)),
        at: Timestamp(1_800_000_000_000),
    }
}

#[test]
fn client_hello() {
    insta::assert_snapshot!(json(&ClientMessage::Hello {
        protocol: PROTOCOL_VERSION,
        app_version: "0.0.1".to_owned(),
        device_time: Timestamp(1_800_000_000_000),
    }));
}

#[test]
fn client_authenticate_with_pairing_code() {
    insta::assert_snapshot!(json(&ClientMessage::Authenticate {
        credential: Credential::Pairing {
            code: Secret::new("12345678"),
            name: "Phone 1".to_owned(),
        },
    }));
}

#[test]
fn client_authenticate_with_key() {
    insta::assert_snapshot!(json(&ClientMessage::Authenticate {
        credential: Credential::Key {
            device: DeviceId(id(2)),
            key: Secret::new("invented-key"),
        },
    }));
}

#[test]
fn client_start_shift() {
    insta::assert_snapshot!(json(&ClientMessage::StartShift {
        staff: StaffId(id(3)),
        pin: Secret::new("0000"),
    }));
}

#[test]
fn client_send_command() {
    insta::assert_snapshot!(json(&ClientMessage::SendCommand {
        command: envelope()
    }));
}

#[test]
fn client_events_from() {
    insta::assert_snapshot!(json(&ClientMessage::EventsFrom {
        seq: Some(1234),
        epoch: None,
    }));
}

#[test]
fn client_events_from_nothing() {
    insta::assert_snapshot!(json(&ClientMessage::EventsFrom {
        seq: None,
        epoch: None,
    }));
}

#[test]
fn client_change_role() {
    insta::assert_snapshot!(json(&ClientMessage::ChangeRole {
        role: Role::Bar,
        pin: None,
    }));
}

#[test]
fn client_change_role_to_admin() {
    insta::assert_snapshot!(json(&ClientMessage::ChangeRole {
        role: Role::Admin,
        pin: Some(Secret::new("0000")),
    }));
}

#[test]
fn client_set_admin_pin() {
    insta::assert_snapshot!(json(&ClientMessage::SetAdminPin {
        pin: Secret::new("0000"),
    }));
}

#[test]
fn client_set_staff_pin() {
    insta::assert_snapshot!(json(&ClientMessage::SetStaffPin {
        staff: StaffId(id(3)),
        pin: Secret::new("0000"),
    }));
}

#[test]
fn client_create_pairing() {
    insta::assert_snapshot!(json(&ClientMessage::CreatePairing {
        role: Role::Kitchen,
    }));
}

#[test]
fn client_list_devices() {
    insta::assert_snapshot!(json(&ClientMessage::ListDevices));
}

#[test]
fn client_unlink_device() {
    insta::assert_snapshot!(json(&ClientMessage::UnlinkDevice {
        device: DeviceId(id(2)),
    }));
}

#[test]
fn client_set_wifi() {
    insta::assert_snapshot!(json(&ClientMessage::SetWifi {
        name: "Demo".to_owned(),
        password: Some(Secret::new("invented-password")),
    }));
}

#[test]
fn server_hello() {
    insta::assert_snapshot!(json(&ServerMessage::Hello {
        protocol: PROTOCOL_VERSION,
        server_version: "0.0.1".to_owned(),
        server_time: Timestamp(1_800_000_600_000),
    }));
}

#[test]
fn server_authenticated_after_pairing() {
    insta::assert_snapshot!(json(&ServerMessage::Authenticated {
        device: DeviceId(id(2)),
        role: Role::Waiter,
        key: Some(Secret::new("invented-key")),
    }));
}

#[test]
fn server_authenticated_with_key() {
    insta::assert_snapshot!(json(&ServerMessage::Authenticated {
        device: DeviceId(id(2)),
        role: Role::Kitchen,
        key: None,
    }));
}

#[test]
fn server_shift_started() {
    insta::assert_snapshot!(json(&ServerMessage::ShiftStarted {
        staff: StaffId(id(3))
    }));
}

#[test]
fn server_command_accepted() {
    insta::assert_snapshot!(json(&ServerMessage::CommandResult {
        id: CommandId(id(1)),
        outcome: CommandOutcome::Accepted { seq: 1235 },
    }));
}

#[test]
fn server_command_rejected() {
    insta::assert_snapshot!(json(&ServerMessage::CommandResult {
        id: CommandId(id(1)),
        outcome: CommandOutcome::Rejected {
            rejection: Rejection::SittingClosed,
        },
    }));
}

#[test]
fn server_command_failed() {
    insta::assert_snapshot!(json(&ServerMessage::CommandResult {
        id: CommandId(id(1)),
        outcome: CommandOutcome::Failed {
            error: ErrorCode::StorageFull,
        },
    }));
}

#[test]
fn server_events() {
    insta::assert_snapshot!(json(&ServerMessage::Events {
        events: vec![NumberedEvent {
            seq: 1235,
            event: opened(),
        }],
    }));
}

#[test]
fn server_snapshot() {
    let mut state = State::default();
    state.evolve(&Event::TableUpserted(table()));
    state.evolve(&opened());
    insta::assert_snapshot!(json(&ServerMessage::Snapshot {
        seq: 1234,
        epoch: "epoch-a".to_owned(),
        state: Box::new(state),
    }));
}

#[test]
fn server_station_presence() {
    insta::assert_snapshot!(json(&ServerMessage::StationPresence {
        station: Station::Kitchen,
        connected: false,
    }));
}

#[test]
fn server_sold_out() {
    insta::assert_snapshot!(json(&ServerMessage::SoldOut {
        article: ArticleId(id(7)),
        left: Some(0),
    }));
}

#[test]
fn server_update_offered() {
    insta::assert_snapshot!(json(&ServerMessage::UpdateOffered {
        app_version: "0.0.2".to_owned(),
        url: "https://192.0.2.10:7420/app.apk".to_owned(),
    }));
}

#[test]
fn server_role_changed() {
    insta::assert_snapshot!(json(&ServerMessage::RoleChanged { role: Role::Bar }));
}

#[test]
fn server_done() {
    insta::assert_snapshot!(json(&ServerMessage::Done));
}

#[test]
fn server_pairing_created() {
    insta::assert_snapshot!(json(&ServerMessage::PairingCreated {
        pairing: PairingCode {
            wifi_name: "Demo".to_owned(),
            wifi_password: Secret::new("invented-password"),
            server: "192.0.2.10:7420".to_owned(),
            fingerprint: "00ff".to_owned(),
            code: Secret::new("12345678"),
            role: Role::Kitchen,
        },
        expires_at: Timestamp(1_800_000_600_000),
    }));
}

#[test]
fn server_devices() {
    insta::assert_snapshot!(json(&ServerMessage::Devices {
        devices: vec![
            DeviceStatus {
                device: DeviceId(id(2)),
                name: "Phone 1".to_owned(),
                role: Role::Waiter,
                connected: true,
                clock_drift: Some(-180_000),
                last_seen: None,
            },
            DeviceStatus {
                device: DeviceId(id(8)),
                name: "Kitchen".to_owned(),
                role: Role::Kitchen,
                connected: false,
                clock_drift: None,
                last_seen: Some(Timestamp(1_800_000_000_000)),
            },
        ],
        wifi: Some("Demo wifi".to_owned()),
    }));
}

#[test]
fn a_device_list_from_before_still_reads() {
    let text = r#"{"type":"devices","devices":[{"device":"00000000-0000-0000-0000-000000000002",
        "name":"Phone 1","role":"Waiter","connected":true,"clock_drift":null}]}"#;
    let ServerMessage::Devices { devices, wifi } = serde_json::from_str(text).unwrap() else {
        panic!("not a device list");
    };
    assert_eq!((devices[0].last_seen, wifi), (None, None));
}

#[test]
fn server_error() {
    insta::assert_snapshot!(json(&ServerMessage::Error {
        code: ErrorCode::UnsupportedVersion,
    }));
}

#[test]
fn secrets_not_in_debug_output() {
    let secret = || Secret::new("s3cr3t");
    let from_client = [
        ClientMessage::StartShift {
            staff: StaffId(id(3)),
            pin: secret(),
        },
        ClientMessage::Authenticate {
            credential: Credential::Key {
                device: DeviceId(id(2)),
                key: secret(),
            },
        },
        ClientMessage::Authenticate {
            credential: Credential::Pairing {
                code: secret(),
                name: "Phone 1".to_owned(),
            },
        },
        ClientMessage::ChangeRole {
            role: Role::Admin,
            pin: Some(secret()),
        },
        ClientMessage::SetAdminPin { pin: secret() },
        ClientMessage::SetStaffPin {
            staff: StaffId(id(3)),
            pin: secret(),
        },
        ClientMessage::SetWifi {
            name: "Demo".to_owned(),
            password: Some(secret()),
        },
    ];
    let from_server = [
        ServerMessage::Authenticated {
            device: DeviceId(id(2)),
            role: Role::Waiter,
            key: Some(secret()),
        },
        ServerMessage::PairingCreated {
            pairing: PairingCode {
                wifi_name: "Demo".to_owned(),
                wifi_password: secret(),
                server: "192.0.2.10:7420".to_owned(),
                fingerprint: "00ff".to_owned(),
                code: secret(),
                role: Role::Kitchen,
            },
            expires_at: Timestamp(0),
        },
    ];
    let outputs = from_client
        .iter()
        .map(|message| format!("{message:?}"))
        .chain(from_server.iter().map(|message| format!("{message:?}")));
    for output in outputs {
        assert!(!output.contains("s3cr3t"), "{output}");
    }
}

#[test]
fn events_from_with_an_epoch_reads_back() {
    let message = ClientMessage::EventsFrom {
        seq: Some(7),
        epoch: Some("epoch-a".to_owned()),
    };
    let text = json(&message);
    assert!(text.contains("\"epoch\": \"epoch-a\""), "{text}");
    // An older app does not send it.
    let old: ClientMessage = serde_json::from_str(r#"{"type":"events_from","seq":7}"#).unwrap();
    assert_eq!(
        old,
        ClientMessage::EventsFrom {
            seq: Some(7),
            epoch: None
        }
    );
}

#[test]
fn backup_frames_read_back() {
    json(&ClientMessage::BackupStatus);
    json(&ClientMessage::BackupNow);
    json(&ServerMessage::BackupStatus {
        last_ok: Some(Timestamp(1_800_000_000_000)),
        failed_at: None,
    });
}
