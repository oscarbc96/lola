//! The key of the device in a vault, and a server that changes address.

use std::{
    io,
    sync::{Arc, Mutex},
};

use client::{Client, KeyVault, LinkState, Options, PairError};
use protocol::Secret;

use crate::support::{House, Phone, eventually};

#[derive(Default)]
struct Drawer(Mutex<Option<Secret>>);

impl KeyVault for Drawer {
    fn save(&self, key: &Secret) -> io::Result<()> {
        *self.0.lock().unwrap() = Some(key.clone());
        Ok(())
    }

    fn load(&self) -> io::Result<Option<Secret>> {
        Ok(self.0.lock().unwrap().clone())
    }
}

fn open(dir: &tempfile::TempDir, vault: &Arc<Drawer>) -> Client {
    let vault: Arc<dyn KeyVault> = vault.clone();
    Client::open(
        dir.path(),
        Options {
            vault: Some(vault),
            ..Options::default()
        },
    )
    .unwrap()
}

fn online(client: &Client) {
    eventually("online", || {
        client.look(|look| look.session.link) == LinkState::Online
    });
}

#[test]
fn the_key_stays_in_the_vault_and_never_in_the_files() {
    let house = House::new();
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Drawer::default());
    let client = open(&dir, &vault);
    client.pair_with(&house.admin_pairing(), "Vault").unwrap();
    online(&client);
    drop(client);

    let key = vault.load().unwrap().expect("a key in the vault");
    let key = key.expose().as_bytes();
    for file in std::fs::read_dir(dir.path()).unwrap() {
        let bytes = std::fs::read(file.unwrap().path()).unwrap();
        assert!(!bytes.windows(key.len()).any(|part| part == key));
    }

    online(&open(&dir, &vault));
}

#[test]
fn without_its_key_the_device_has_to_be_linked_again() {
    let house = House::new();
    let dir = tempfile::tempdir().unwrap();
    let vault = Arc::new(Drawer::default());
    let client = open(&dir, &vault);
    client.pair_with(&house.admin_pairing(), "Vault").unwrap();
    drop(client);

    *vault.0.lock().unwrap() = None;
    let client = open(&dir, &vault);
    assert_eq!(client.look(|look| look.session.link), LinkState::Unpaired);
}

#[test]
fn it_only_moves_to_an_address_where_its_own_server_is() {
    let house = House::new();
    let phone = Phone::new();
    let pairing = house.admin_pairing();
    phone.client.pair_with(&pairing, "Moves").unwrap();
    online(&phone.client);
    assert_eq!(
        phone.client.server(),
        Some((pairing.server.clone(), pairing.fingerprint.clone()))
    );

    let stranger = House::new().admin_pairing().server;
    assert_eq!(
        phone.client.move_to(&stranger),
        Err(PairError::Unreachable),
        "that house is gone"
    );
    let other = House::new();
    assert_eq!(
        phone.client.move_to(&other.admin_pairing().server),
        Err(PairError::WrongServer)
    );
    assert_eq!(phone.client.server().unwrap().0, pairing.server);

    let port = pairing.server.rsplit(':').next().unwrap();
    let moved = format!("localhost:{port}");
    phone.client.move_to(&moved).unwrap();
    online(&phone.client);
    let phone = phone.reopen();
    assert_eq!(phone.client.server().unwrap().0, moved);
    online(&phone.client);
}

#[test]
fn a_device_that_is_not_linked_has_nowhere_to_move() {
    let phone = Phone::new();
    assert_eq!(phone.client.server(), None);
    assert!(phone.client.move_to("127.0.0.1:1").is_err());
}
