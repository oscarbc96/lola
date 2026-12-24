//! The bridge against a real server in this process.

use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use lola_ffi::{
    ActResult, Action, CoreListener, LinkState, LolaCore, PairingError, Refusal, Release,
    SendState, Station, Table, TableKind, TileStatus, Topic,
};
use server::{Clocks, Config, Server, link_admin};
use tokio::sync::oneshot;

struct House {
    stop: Option<oneshot::Sender<()>>,
    thread: Option<JoinHandle<()>>,
    address: String,
    dir: tempfile::TempDir,
}

impl House {
    fn new() -> Self {
        let dir = tempfile::tempdir().expect("tempdir");
        let server = Server::bind(Config {
            data: dir.path().to_owned(),
            listen: "127.0.0.1:0".parse().expect("address"),
            address: None,
            clocks: Clocks::default(),
            apk_dir: None,
            backup_usb: None,
        })
        .expect("bind");
        let address = server.addr().to_string();
        let (stop, stopped) = oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().expect("runtime");
            let stopped = async {
                let _ = stopped.await;
            };
            runtime.block_on(server.run(stopped)).expect("serve");
        });
        Self {
            stop: Some(stop),
            thread: Some(thread),
            address,
            dir,
        }
    }

    /// The code `lola-server vincula-admin` prints.
    fn code(&self) -> String {
        let (pairing, _) =
            link_admin(self.dir.path(), &self.address, None, &Clocks::default()).expect("code");
        pairing.code.expose().to_owned()
    }

    fn stop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            thread.join().expect("server thread");
        }
    }
}

impl Drop for House {
    fn drop(&mut self) {
        self.stop();
    }
}

fn open(dir: &tempfile::TempDir) -> Arc<LolaCore> {
    LolaCore::new(dir.path().display().to_string()).expect("open core")
}

fn eventually(what: &str, check: impl Fn() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(start.elapsed() < Duration::from_secs(60), "never: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[derive(Default)]
struct Heard {
    topics: Mutex<Vec<Topic>>,
    calls: AtomicUsize,
}

struct Ear(Arc<Heard>);

impl CoreListener for Ear {
    fn on_changed(&self, topic: Topic) {
        self.0.topics.lock().expect("lock").push(topic);
        self.0.calls.fetch_add(1, SeqCst);
    }
}

fn admin(house: &House, dir: &tempfile::TempDir) -> Arc<LolaCore> {
    let core = open(dir);
    core.pair_typed(house.address.clone(), house.code(), "Admin".into())
        .expect("pair");
    eventually("online", || core.connection().link == LinkState::Online);
    core
}

fn add_table(core: &LolaCore, position: u32) -> String {
    let id = core.new_id();
    let result = core.act(Action::UpsertTable {
        table: Table {
            id: id.clone(),
            name: position.to_string(),
            kind: TableKind::Inside,
            position,
        },
    });
    assert!(matches!(result, ActResult::Queued { .. }), "{result:?}");
    id
}

#[test]
fn a_new_device_is_not_linked_and_has_no_tables() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    let connection = core.connection();
    assert_eq!(connection.link, LinkState::Unpaired);
    assert_eq!(connection.role, None);
    assert!(core.tables().tables.is_empty());
    assert!(core.serve().items.is_empty());
    assert!(core.station(Station::Kitchen).queue.is_empty());
    assert!(core.sold_out().items.is_empty());
    assert!(core.admin_articles().is_empty());
    assert!(core.admin_tables().is_empty());
    assert!(core.admin_staff().is_empty());
    assert!(core.admin_menus().is_empty());
    assert!(core.admin_devices().is_empty());
}

#[test]
fn a_bad_pairing_is_an_error_with_a_reason() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    assert!(matches!(
        core.pair("nonsense".into(), "x".into()),
        Err(PairingError::BadCode)
    ));
    assert!(matches!(
        core.pair_typed("127.0.0.1:1".into(), "00000000".into(), "x".into()),
        Err(PairingError::Unreachable)
    ));
}

#[test]
fn an_id_that_is_not_one_is_refused() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    let result = core.act(Action::DraftClear {
        table: "not an id".into(),
    });
    assert_eq!(
        result,
        ActResult::Refused {
            refusal: Refusal::Unknown
        }
    );
    assert_eq!(core.table("not an id".into()), None);
    let result = core.act(Action::SendDraft {
        table: core.new_id(),
        release: Release::First,
    });
    assert_eq!(
        result,
        ActResult::Refused {
            refusal: Refusal::EmptyDraft
        }
    );
}

#[test]
fn typed_pairing_shows_the_tables_and_tells_what_changed() {
    let house = House::new();
    let dir = tempfile::tempdir().expect("tempdir");
    let core = admin(&house, &dir);
    let heard = Arc::new(Heard::default());
    core.subscribe(Box::new(Ear(Arc::clone(&heard))));
    core.set_locale("ca".into());
    for position in 1..=35 {
        add_table(&core, position);
    }
    eventually("sent", || core.connection().sending == 0);
    let tables = core.tables().tables;
    assert_eq!(tables.len(), 35);
    assert_eq!(tables[0].name, "1");
    assert_eq!(tables[0].status, TileStatus::Free);
    assert_eq!(tables[0].label, "Lliure");
    let view = core.table(tables[0].id.clone()).expect("table");
    assert_eq!(view.name, "1");
    assert!(view.sections.is_empty());
    assert!(heard.topics.lock().expect("lock").contains(&Topic::Tables));
}

#[test]
fn what_is_not_sent_says_so_and_the_copy_survives_a_restart() {
    let mut house = House::new();
    let dir = tempfile::tempdir().expect("tempdir");
    let core = admin(&house, &dir);
    core.set_locale("ca".into());
    add_table(&core, 1);
    eventually("sent", || core.connection().sending == 0);
    drop(core);
    house.stop();

    let core = open(&dir);
    core.set_locale("ca".into());
    let tables = core.tables().tables;
    assert_eq!(tables.len(), 1);
    let connection = core.connection();
    assert_ne!(connection.link, LinkState::Online);
    assert_eq!(
        connection.banner.as_deref(),
        Some("Sense wifi. Continua: tot s'enviarà sol quan torni.")
    );
    assert_eq!(tables[0].send, SendState::Sent);
}

#[test]
fn money_is_formatted_for_the_locale() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    core.set_locale("ca".into());
    assert_eq!(core.money(850), "8,50 €");
    core.set_locale("en".into());
    assert_eq!(core.money(850), "€8.50");
    assert_eq!(core.money(5), "€0.05");
    assert_eq!(core.money(-850), "-€8.50");
}
