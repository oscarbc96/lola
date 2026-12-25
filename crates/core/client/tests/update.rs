//! The app the server offers, and its download.

use std::{fs, path::Path};

use client::{DownloadError, LinkState, views};
use tempfile::TempDir;

use crate::support::{House, Phone, eventually};

/// Invented bytes, more than one read of them.
fn apk() -> Vec<u8> {
    (0..=u8::MAX).cycle().take(300_000).collect()
}

/// A server that offers `lola-<version>.apk`.
fn house(version: &str) -> (House, TempDir) {
    let apks = tempfile::tempdir().unwrap();
    fs::write(apks.path().join(format!("lola-{version}.apk")), apk()).unwrap();
    let mut house = House::new();
    house.apk = Some(apks.path().to_owned());
    house.restart();
    (house, apks)
}

/// Linked, and with what the server says after the greeting read.
fn linked(house: &House) -> Phone {
    let phone = Phone::new();
    phone
        .client
        .pair_with(&house.admin_pairing(), "Demo")
        .unwrap();
    eventually("caught up", || {
        phone
            .client
            .look(|look| look.session.link == LinkState::Online && look.session.seq.is_some())
    });
    phone
}

fn offered(phone: &Phone) -> Option<String> {
    phone
        .client
        .look(views::connection)
        .update
        .map(|(version, _)| version)
}

/// Every file under `dir` whose name has `apk` in it.
fn apps(dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            found.extend(apps(&entry.path()));
        } else if entry.file_name().to_string_lossy().contains("apk") {
            found.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    found
}

#[test]
fn an_older_app_is_offered_the_newer_one() {
    // The tests say they are version 0.0.1.
    let (house, _apks) = house("0.0.2");
    let phone = linked(&house);
    eventually("the offer", || offered(&phone).as_deref() == Some("0.0.2"));
}

#[test]
fn the_same_version_is_silent() {
    let (house, _apks) = house("0.0.1");
    let phone = linked(&house);
    assert_eq!(offered(&phone), None);
}

#[test]
fn the_app_downloads_whole_into_the_data_of_the_device() {
    let (house, _apks) = house("0.0.2");
    let phone = linked(&house);
    let file = phone.client.download_update().unwrap();
    assert!(file.starts_with(phone.dir()), "{file:?}");
    assert_eq!(fs::read(&file).unwrap(), apk());
    assert_eq!(apps(phone.dir()), ["lola.apk"]);
}

#[test]
fn a_download_cut_halfway_leaves_nothing_to_install() {
    let (house, _apks) = house("0.0.2");
    let phone = linked(&house);
    // What an earlier download left goes too.
    phone.client.download_update().unwrap();
    phone.gate.cut_downloads();
    assert_eq!(
        phone.client.download_update(),
        Err(DownloadError::Incomplete)
    );
    assert_eq!(apps(phone.dir()), Vec::<String>::new());
}

/// The phone turns while it downloads, and the button is tapped again.
#[test]
fn two_downloads_at_once_both_end_whole() {
    let (house, _apks) = house("0.0.2");
    let phone = linked(&house);
    std::thread::scope(|scope| {
        let downloads: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| phone.client.download_update()))
            .collect();
        for download in downloads {
            assert!(matches!(download.join().unwrap(), Ok(file) if file.ends_with("lola.apk")));
        }
    });
    assert_eq!(apps(phone.dir()), ["lola.apk"]);
    assert_eq!(
        fs::read(phone.client.download_update().unwrap()).unwrap(),
        apk()
    );
}

#[test]
fn a_server_with_another_certificate_is_refused() {
    let (mut house, _apks) = house("0.0.2");
    let phone = linked(&house);
    house.replace();
    assert_eq!(
        phone.client.download_update(),
        Err(DownloadError::WrongServer)
    );
    assert_eq!(apps(phone.dir()), Vec::<String>::new());
}
