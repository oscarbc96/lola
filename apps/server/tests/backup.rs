//! Backups, restoring them and updates: spec sections 10 to 12.

use std::{fs, path::Path};

use domain::{Command, Staff, StaffId, Timestamp};
use protocol::{ClientMessage, ServerMessage};
use rusqlite::Connection;
use server::{Backups, Engine, latest_apk, restore};
use uuid::Uuid;

use crate::{
    client::*,
    support::{DAY, MINUTE, START, Server},
};

fn staff(n: u128) -> Command {
    Command::UpsertStaff(Staff {
        id: StaffId(Uuid::from_u128(n)),
        name: "Demo".to_owned(),
    })
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map(|entries| {
            entries
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn restoring_brings_the_old_data_back() {
    let mut server = Server::new();
    server.ok(staff(1));
    let backups = Backups::new(&server.path(), None);
    backups.run(START).unwrap();

    server.ok(staff(2));
    assert_eq!(server.state().staff.len(), 2);

    let file = backups.newest().unwrap();
    server.stop();
    restore(&server.path(), &file).unwrap();
    server.restart();
    assert_eq!(server.state().staff.len(), 1);
    // And it keeps working.
    server.ok(staff(3));
    assert_eq!(server.state().staff.len(), 2);
}

#[test]
fn restoring_changes_the_epoch_and_a_restart_does_not() {
    let mut server = Server::new();
    let backups = Backups::new(&server.path(), None);
    backups.run(START).unwrap();
    let file = backups.newest().unwrap();

    let before = server.engine().epoch().to_owned();
    server.restart();
    assert_eq!(server.engine().epoch(), before);

    server.stop();
    restore(&server.path(), &file).unwrap();
    server.restart();
    assert_ne!(server.engine().epoch(), before);
}

#[test]
fn a_backup_keeps_thirty_days() {
    let server = Server::new();
    let backups = Backups::new(&server.path(), None);
    backups.run(Timestamp(START.0 - 31 * DAY)).unwrap();
    backups.run(Timestamp(START.0 - 29 * DAY)).unwrap();
    backups.run(START).unwrap();
    let dir = server.path().parent().unwrap().join("backups");
    assert_eq!(files(&dir).iter().filter(|n| n.ends_with(".db")).count(), 2);
    assert_eq!(backups.status().last_ok, Some(START));
}

#[test]
fn a_backup_also_goes_to_the_usb_folder() {
    let server = Server::new();
    let usb = tempfile::tempdir().unwrap();
    Backups::new(&server.path(), Some(usb.path().to_owned()))
        .run(START)
        .unwrap();
    assert_eq!(files(usb.path()).len(), 1);
}

#[test]
fn a_failed_backup_raises_the_warning_until_the_next_one_works() {
    let server = Server::new();
    // A file where the folder should be: the copy cannot be made.
    let not_a_folder = tempfile::NamedTempFile::new().unwrap();
    let broken = Backups::new(&server.path(), Some(not_a_folder.path().to_owned()));
    broken.run(START).unwrap_err();
    let status = broken.status();
    assert_eq!(status.failed_at, Some(START));

    // The warning is kept on the disk: it survives a restart.
    let later = Timestamp(START.0 + MINUTE);
    let again = Backups::new(&server.path(), None);
    assert_eq!(again.status().failed_at, Some(START));
    again.run(later).unwrap();
    let status = again.status();
    assert_eq!(status.failed_at, None);
    assert_eq!(status.last_ok, Some(later));
}

#[test]
fn the_night_backup_is_at_five() {
    let at_five = |now, offset| server::next_backup(Timestamp(now), offset).0;
    for offset in [0, 60, 120, -300] {
        for now in [
            START.0,
            START.0 + 5 * 60 * MINUTE,
            START.0 + 13 * 60 * MINUTE,
        ] {
            let next = at_five(now, offset);
            assert!(next > now && next <= now + DAY, "{now} {offset} {next}");
            let local = next + offset * MINUTE;
            assert_eq!(local.rem_euclid(DAY), 5 * 60 * MINUTE);
        }
    }
}

#[test]
fn a_backup_is_made_before_migrating() {
    let mut server = Server::new();
    let path = server.path();
    server.stop();
    // A database as the first version of the program left it.
    let old = path.with_file_name("old.db");
    let conn = Connection::open(&old).unwrap();
    conn.execute_batch(include_str!("../src/store/migrations/0001_init.sql"))
        .unwrap();
    conn.pragma_update(None, "user_version", 1).unwrap();
    drop(conn);
    fs::rename(&old, &path).unwrap();

    Engine::open(&path).unwrap();
    let dir = path.parent().unwrap().join("backups");
    let names = files(&dir);
    assert!(
        names
            .iter()
            .any(|name| name.starts_with("before-migration-1")),
        "{names:?}"
    );
}

#[test]
fn a_failed_backup_is_told_to_the_admin() {
    let mut house = House::new();
    let not_a_folder = tempfile::NamedTempFile::new().unwrap();
    house.usb = Some(not_a_folder.path().to_owned());
    house.restart();
    let mut admin = house.admin();

    let status = admin.ask(&ClientMessage::BackupStatus);
    assert!(
        matches!(
            status,
            ServerMessage::BackupStatus {
                failed_at: None,
                ..
            }
        ),
        "{status:?}"
    );
    let ServerMessage::BackupStatus { failed_at, .. } = admin.ask(&ClientMessage::BackupNow) else {
        panic!("not a status");
    };
    assert_eq!(failed_at, Some(house.now()));
}

#[test]
fn only_the_admin_sees_the_backups() {
    let house = House::new();
    let mut admin = house.admin();
    let mut kitchen = house.link(&admin.create_pairing(domain::Role::Kitchen));
    assert_eq!(
        kitchen.ask(&ClientMessage::BackupStatus),
        error(protocol::ErrorCode::Forbidden)
    );
}

#[test]
fn a_device_with_another_epoch_gets_a_snapshot() {
    let house = House::new();
    let mut admin = house.admin();
    let ServerMessage::Snapshot { seq, epoch, .. } = admin.ask(&ClientMessage::EventsFrom {
        seq: None,
        epoch: None,
    }) else {
        panic!("not a snapshot");
    };
    let ask = |seq, epoch: &str| ClientMessage::EventsFrom {
        seq: Some(seq),
        epoch: Some(epoch.to_owned()),
    };
    assert_eq!(
        admin.ask(&ask(seq, &epoch)),
        ServerMessage::Events { events: Vec::new() }
    );
    let other = admin.ask(&ask(seq, "another-history"));
    assert!(
        matches!(&other, ServerMessage::Snapshot { epoch: same, .. } if *same == epoch),
        "{other:?}"
    );
}

fn with_version(house: &House, version: &str) -> Device {
    let pairing = house.admin_pairing();
    let mut client = house.connect_as(&pairing.fingerprint, version);
    match client.pair(&pairing.code) {
        ServerMessage::Authenticated {
            device,
            key: Some(key),
            ..
        } => Device {
            id: device,
            key,
            client,
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_client_with_an_older_version_is_offered_the_apk() {
    let apks = tempfile::tempdir().unwrap();
    fs::write(apks.path().join("lola-0.2.0.apk"), b"demo").unwrap();
    fs::write(apks.path().join("lola-0.10.0.apk"), b"demo").unwrap();
    fs::write(apks.path().join("notes.txt"), b"demo").unwrap();
    let mut house = House::new();
    house.apk = Some(apks.path().to_owned());
    house.restart();

    let mut old = with_version(&house, "0.9.0");
    match old.client.answer() {
        Some(ServerMessage::UpdateOffered { app_version, url }) => {
            assert_eq!(app_version, "0.10.0");
            assert!(
                url.starts_with("https://") && url.ends_with("/v1/app.apk"),
                "{url}"
            );
        }
        other => panic!("{other:?}"),
    }

    // The current one is offered nothing: its next answer is its own.
    let mut current = with_version(&house, "0.10.0");
    let devices = current.ask(&ClientMessage::ListDevices);
    assert!(
        matches!(devices, ServerMessage::Devices { .. }),
        "{devices:?}"
    );
}

#[test]
fn the_newest_apk_is_found_by_version() {
    let apks = tempfile::tempdir().unwrap();
    assert!(latest_apk(apks.path()).is_none());
    fs::write(apks.path().join("lola-0.9.0.apk"), b"a").unwrap();
    fs::write(apks.path().join("lola-0.10.0.apk"), b"b").unwrap();
    let apk = latest_apk(apks.path()).unwrap();
    assert_eq!(apk.version, "0.10.0");
    assert_eq!(fs::read(apk.path).unwrap(), b"b");
}
