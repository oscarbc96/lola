//! The bridge against a real server in this process.

use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use lola_ffi::{
    ActResult, Action, Allergen, AllergenLevel, Article, CoreListener, Course, DailyMenu,
    ErrorCode, LinkState, LolaCore, MenuCourse, MenuDish, PairingError, PairingOffer, Presence,
    Refusal, Release, RequestError, Role, SendState, ShownAllergies, Staff, Station, Table,
    TableKind, TileStatus, Topic, Variation, VariationOption, catalog_text, merged_allergens,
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
        let (stop, thread, address) = Self::serve(&dir, "127.0.0.1:0");
        Self {
            stop: Some(stop),
            thread: Some(thread),
            address,
            dir,
        }
    }

    fn serve(
        dir: &tempfile::TempDir,
        listen: &str,
    ) -> (oneshot::Sender<()>, JoinHandle<()>, String) {
        let server = Server::bind(Config {
            data: dir.path().to_owned(),
            listen: listen.parse().expect("address"),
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
        (stop, thread, address)
    }

    /// The same house again, where the devices know it.
    fn start_again(&mut self) {
        let (stop, thread, _) = Self::serve(&self.dir, &self.address);
        self.stop = Some(stop);
        self.thread = Some(thread);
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
    add_table_of(core, position, TableKind::Inside)
}

fn add_table_of(core: &LolaCore, position: u32, kind: TableKind) -> String {
    let id = core.new_id();
    queued(
        core,
        Action::UpsertTable {
            table: Table {
                id: id.clone(),
                name: position.to_string(),
                kind,
                position,
            },
        },
    );
    id
}

fn queued(core: &LolaCore, action: Action) {
    let result = core.act(action);
    assert!(matches!(result, ActResult::Queued { .. }), "{result:?}");
}

/// Asks the server and waits for its answer.
fn answer_to(core: &LolaCore, action: Action) {
    let answers = core.session().answers;
    assert_eq!(core.act(action), ActResult::Requested);
    eventually("answered", || core.session().answers > answers);
}

fn server_error(core: &LolaCore) -> Option<RequestError> {
    core.session().error.map(|failure| failure.error)
}

fn pairing_for(admin: &LolaCore, role: Role) -> PairingOffer {
    answer_to(admin, Action::CreatePairing { role });
    assert_eq!(server_error(admin), None);
    admin.session().pairing.expect("a pairing")
}

fn special(core: &LolaCore, table: &str, text: &str) {
    let added = core.act(Action::DraftAddSpecial {
        table: table.into(),
        text: text.into(),
        station: Station::Bar,
        price: None,
        course: None,
    });
    assert_eq!(added, ActResult::Done);
    queued(
        core,
        Action::SendDraft {
            table: table.into(),
            release: Release::All,
        },
    );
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
fn what_is_done_offline_is_unsent_until_the_server_has_it() {
    let mut house = House::new();
    let dir = tempfile::tempdir().expect("tempdir");
    let core = admin(&house, &dir);
    core.set_locale("ca".into());
    let table = add_table_of(&core, 1, TableKind::Bar);
    eventually("sent", || core.connection().sending == 0);
    // Administration takes no orders: the bar does, at its own table.
    answer_to(
        &core,
        Action::ChangeRole {
            role: Role::Bar,
            pin: None,
        },
    );
    special(&core, &table, "one");
    eventually("sent", || core.connection().sending == 0);
    let view = core.table(table.clone()).expect("table");
    let sitting = view.sitting.expect("sitting");
    house.stop();
    eventually("offline", || core.connection().link != LinkState::Online);

    queued(
        &core,
        Action::SetTableAllergies {
            sitting,
            allergies: vec![Allergen::Gluten],
            note: "menú 2".into(),
            seen: view.shown_allergies,
        },
    );
    let view = core.table(table.clone()).expect("table");
    assert_eq!(view.send, SendState::Unsent);
    assert_eq!(view.send_label.as_deref(), Some("No enviada"));
    assert_eq!(view.now[0].send, SendState::Sent);
    assert_eq!(view.now[0].send_label, None);
    let tile = core.tables().tables.remove(0);
    assert_eq!(
        (tile.send, tile.status, tile.label.as_str()),
        (SendState::Unsent, TileStatus::Unsent, "No enviada")
    );

    special(&core, &table, "two");
    let view = core.table(table.clone()).expect("table");
    let unit = view
        .now
        .iter()
        .find(|unit| unit.name == "two")
        .expect("unit");
    assert_eq!(unit.send, SendState::Unsent);
    assert_eq!(unit.send_label.as_deref(), Some("No enviada"));
    assert_eq!(view.send, SendState::Unsent);

    house.start_again();
    eventually("sent", || {
        core.table(table.clone()).expect("table").send == SendState::Sent
    });
    let view = core.table(table).expect("table");
    assert_eq!(view.send_label, None);
    assert!(view.now.iter().all(|unit| unit.send == SendState::Sent));
    assert_eq!(view.allergies, vec![Allergen::Gluten]);
    assert_eq!(view.shown_allergies.note, "menú 2");
    let mark = &view.shown_allergies.allergies[0];
    assert_eq!(mark.allergen, Allergen::Gluten);
    assert!(mark.added_by.is_some());
    assert_eq!(core.tables().tables[0].send, SendState::Sent);
}

#[test]
fn a_pairing_asked_for_can_be_read_and_used_and_refusals_say_why() {
    let house = House::new();
    let dir = tempfile::tempdir().expect("tempdir");
    let core = admin(&house, &dir);
    let waiter_id = core.new_id();
    queued(
        &core,
        Action::UpsertStaff {
            staff: Staff {
                id: waiter_id.clone(),
                name: "Demo".into(),
            },
        },
    );
    eventually("sent", || core.connection().sending == 0);
    answer_to(
        &core,
        Action::SetStaffPin {
            staff: waiter_id.clone(),
            pin: "1111".into(),
        },
    );
    answer_to(&core, Action::SetAdminPin { pin: "2222".into() });
    assert_eq!(server_error(&core), None);

    assert!(core.session().backup.is_none());
    answer_to(&core, Action::BackupStatus);
    assert_eq!(server_error(&core), None);
    let backup = core.session().backup.expect("the state of the backups");
    assert_eq!(backup.failed_at, None);

    answer_to(
        &core,
        Action::ChangeRole {
            role: Role::Admin,
            pin: Some("9999".into()),
        },
    );
    let failure = core.session().error.expect("refused");
    assert_eq!(
        failure.error,
        RequestError::Server {
            reason: ErrorCode::WrongPin
        }
    );
    assert_eq!(failure.message, "Wrong PIN.");

    let offer = pairing_for(&core, Role::Waiter);
    assert_eq!(offer.role, Role::Waiter);
    assert!(!offer.code.is_empty());
    assert!(offer.expires_at > 0);
    assert!(offer.qr.starts_with("lola:1:"));
    let other = tempfile::tempdir().expect("tempdir");
    let waiter = open(&other);
    waiter.pair(offer.qr, "Waiter".into()).expect("pair");
    eventually("online", || waiter.connection().link == LinkState::Online);

    answer_to(
        &waiter,
        Action::StartShift {
            staff: waiter_id,
            pin: "9999".into(),
        },
    );
    assert_eq!(
        server_error(&waiter),
        Some(RequestError::Server {
            reason: ErrorCode::WrongPin
        })
    );

    answer_to(
        &waiter,
        Action::UnlinkDevice {
            device: waiter.new_id(),
        },
    );
    let failure = waiter.session().error.expect("refused");
    assert_eq!(
        failure.error,
        RequestError::Server {
            reason: ErrorCode::Forbidden
        }
    );
    assert_eq!(failure.message, "This device is not allowed to do that.");
}

#[test]
fn says_how_long_ago_in_the_locale() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    core.set_locale("ca".into());
    assert_eq!(core.ago(0), core.ago(1));
    assert!(core.ago(0).starts_with("fa "));
    assert_eq!(core.ago(i64::MAX), "ara mateix");
    assert_eq!(core.device_id(), None);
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

#[test]
fn a_typed_price_is_read_as_cents() {
    let dir = tempfile::tempdir().expect("dir");
    let core = open(&dir);
    for (typed, cents) in [("13,50", 1350), ("6", 600), (" 6.5 ", 650), ("0", 0)] {
        assert_eq!(core.parse_money(typed.to_owned()), Some(cents), "{typed}");
    }
    for typed in [
        "",
        "abc",
        "1,234",
        "-1",
        "1,2,3",
        ",",
        "999999999999999999999",
    ] {
        assert_eq!(core.parse_money(typed.to_owned()), None, "{typed}");
    }
}

#[test]
fn catalan_elides_de_before_a_section_that_starts_with_a_vowel() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    core.set_locale("ca".into());
    let moved = |from: &str| {
        let args = [
            ("table", "T"),
            ("name", "N"),
            ("from", from),
            ("to", "segons"),
        ];
        let args = args.map(|(key, value)| (key.to_owned(), value.to_owned()));
        core.localize("station-moved".into(), args.into())
    };
    for (from, said) in [
        ("primers", "de primers"),
        ("primer de tot", "de primer de tot"),
        ("extra", "d'extra"),
        ("postres", "de postres"),
    ] {
        assert_eq!(moved(from), format!("T: N passa {said} a segons"));
    }
}

#[test]
fn catalan_elides_de_before_a_name_that_starts_with_a_vowel_or_h() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    core.set_locale("ca".into());
    let say = |id: &str, key: &str, value: &str| {
        core.localize(id.into(), [(key.to_owned(), value.to_owned())].into())
    };
    for (allergen, said) in [
        ("gluten", "de gluten"),
        ("crustaceans", "de crustacis"),
        ("eggs", "d'ous"),
        ("fish", "de peix"),
        ("peanuts", "de cacauets"),
        ("soybeans", "de soja"),
        ("milk", "de llet"),
        ("nuts", "de fruits secs"),
        ("celery", "d'api"),
        ("mustard", "de mostassa"),
        ("sesame", "de sèsam"),
        ("sulphites", "de sulfits"),
        ("lupin", "de tramussos"),
        ("molluscs", "de mol·luscs"),
    ] {
        let name = core
            .localize(format!("allergen-{allergen}"), Default::default())
            .to_lowercase();
        let traces = say("station-traces", "names", &name);
        assert_eq!(traces, format!("Traces {said}"));
    }
    let traces = |names| say("station-traces", "names", names);
    assert_eq!(traces("ous, llet"), "Traces d'ous, llet");
    assert_eq!(traces("llet, ous"), "Traces de llet, ous");
    let shift = |name| say("shift-on", "name", name);
    assert_eq!(shift("Àngels"), "Torn d'Àngels");
    assert_eq!(shift("Hèctor"), "Torn d'Hèctor");
    assert_eq!(shift("Berta"), "Torn de Berta");
}

fn option(name: &str, allergens: &[AllergenLevel]) -> VariationOption {
    VariationOption {
        name: name.into(),
        supplement: 0,
        allergens: allergens.to_vec(),
    }
}

#[test]
fn what_is_added_by_hand_joins_what_the_components_hold() {
    let level = |allergen, presence| AllergenLevel { allergen, presence };
    let milk = level(Allergen::Milk, Presence::Contains);
    let cheese = vec![milk.clone()];
    assert_eq!(
        merged_allergens(Vec::new(), vec![cheese.clone(), Vec::new()]),
        std::slice::from_ref(&milk)
    );
    let gluten = level(Allergen::Gluten, Presence::Traces);
    let traces = level(Allergen::Milk, Presence::Traces);
    assert_eq!(
        merged_allergens(vec![traces, gluten.clone()], vec![cheese]),
        [gluten, milk]
    );
    assert_eq!(merged_allergens(Vec::new(), Vec::new()), []);
}

#[test]
fn the_wifi_of_the_venue_says_that_it_is_found_alone() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    for (locale, said) in [
        ("ca", "Es detecta sol. No cal internet."),
        ("es", "Se detecta solo. No hace falta internet."),
        ("en", "It is found on its own. No internet needed."),
    ] {
        core.set_locale(locale.into());
        let shown = core.localize("admin-wifi-detected".into(), Default::default());
        assert_eq!(shown, said);
    }
}

#[test]
fn a_scanned_code_says_its_wifi_server_and_role_before_linking() {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = open(&dir);
    let text = concat!(
        r#"lola:1:{"wifi_name":"Demo","wifi_password":"invented","#,
        r#""server":"192.0.2.7:7420","fingerprint":"00","code":"00000000","role":"Waiter"}"#
    );
    let code = core.read_qr(text.into()).expect("a Lola code");
    assert_eq!(code.wifi_name, "Demo");
    assert_eq!(code.wifi_password, "invented");
    assert_eq!(code.server, "192.0.2.7:7420");
    assert_eq!(code.role, Role::Waiter);
    assert_eq!(
        core.read_qr("https://example.org".into()).err(),
        Some(PairingError::BadCode)
    );
}

#[test]
fn it_says_which_server_it_is_linked_to() {
    let house = House::new();
    let dir = tempfile::tempdir().expect("tempdir");
    assert!(open(&dir).server().is_none());
    let core = admin(&house, &dir);
    let server = core.server().expect("linked");
    assert_eq!(server.address, house.address);
    assert_eq!(server.fingerprint.len(), 64);
}

/// Saves an article with these allergens; `None` if nobody checked them.
fn add_article(core: &LolaCore, name: &str, allergens: Option<&[(Allergen, Presence)]>) -> String {
    let id = core.new_id();
    let article = Article {
        id: id.clone(),
        name: name.into(),
        category: "Carta".into(),
        position: 1,
        price: 500,
        station: Station::Kitchen,
        course: None,
        variations: Vec::new(),
        components: Vec::new(),
        reviewed: allergens.is_some(),
        added_allergens: allergens
            .unwrap_or_default()
            .iter()
            .map(|&(allergen, presence)| AllergenLevel { allergen, presence })
            .collect(),
        usual: false,
    };
    queued(core, Action::UpsertArticle { article });
    id
}

#[test]
fn the_menu_names_the_allergens_that_clash() {
    use Presence::{Contains, Traces};
    let house = House::new();
    let dir = tempfile::tempdir().expect("tempdir");
    let core = admin(&house, &dir);
    core.set_locale("ca".into());
    let table = add_table(&core, 1);
    let both = [(Allergen::Gluten, Contains), (Allergen::Milk, Contains)];
    let mixed = [(Allergen::Gluten, Contains), (Allergen::Eggs, Traces)];
    let said = [
        ("Pasta", Some(&both[..]), Some("Conté gluten, llet")),
        ("Pa", Some(&mixed[..]), Some("Conté gluten. Traces d'ous")),
        (
            "Amanida",
            Some(&[(Allergen::Eggs, Traces)][..]),
            Some("Traces d'ous"),
        ),
        (
            "Batut",
            Some(&[(Allergen::Milk, Traces)][..]),
            Some("Traces de llet"),
        ),
        ("Peix", Some(&[(Allergen::Fish, Contains)][..]), None),
        ("Sopa", None, Some("Falten al·lèrgens")),
    ];
    let dishes = said
        .iter()
        .map(|(name, allergens, _)| MenuDish {
            article: add_article(&core, name, *allergens),
            course: MenuCourse::Main,
            supplement: 0,
        })
        .collect();
    let menu = DailyMenu {
        id: core.new_id(),
        name: "Menú".into(),
        full: 1500,
        half: 1000,
        extra_dish: 500,
        dishes,
    };
    queued(&core, Action::UpsertDailyMenu { menu });
    let told = core.act(Action::DraftAllergies {
        table: table.clone(),
        allergies: vec![Allergen::Gluten, Allergen::Milk, Allergen::Eggs],
        note: String::new(),
        seen: ShownAllergies {
            allergies: Vec::new(),
            note: String::new(),
        },
    });
    assert_eq!(told, ActResult::Done);

    let view = core.menu(table.clone()).expect("menu");
    for (name, _, label) in said {
        let tile = view.categories[0].articles.iter().find(|a| a.name == name);
        let label = label.map(str::to_owned);
        assert_eq!(tile.expect("tile").clash_label, label, "{name}");
        let dish = view.menus[0].dishes.iter().find(|d| d.name == name);
        assert_eq!(dish.expect("dish").clash_label, label, "{name}");
        let found = core.search(table.clone(), name.into());
        let found = found.iter().find(|a| a.name == name);
        assert_eq!(found.expect("found").clash_label, label, "{name}");
    }
}

/// Bread with gluten and a filling to choose, one of them with milk.
fn sandwich(core: &LolaCore) -> Article {
    let level = |allergen| AllergenLevel {
        allergen,
        presence: Presence::Contains,
    };
    let article = Article {
        id: core.new_id(),
        name: "Entrepà".into(),
        category: "Carta".into(),
        position: 1,
        price: 500,
        station: Station::Kitchen,
        course: None,
        variations: vec![Variation {
            name: "Farcit".into(),
            required: true,
            options: vec![
                option("Tomàquet", &[]),
                option("Formatge", &[level(Allergen::Milk)]),
            ],
        }],
        components: Vec::new(),
        reviewed: true,
        added_allergens: vec![level(Allergen::Gluten)],
        usual: false,
    };
    let stored = article.clone();
    queued(core, Action::UpsertArticle { article });
    stored
}

#[test]
fn an_option_says_its_allergens_on_every_screen() {
    let house = House::new();
    let dir = tempfile::tempdir().expect("tempdir");
    let core = admin(&house, &dir);
    let table = add_table(&core, 1);
    let article = sandwich(&core);
    assert_eq!(core.admin_articles(), std::slice::from_ref(&article));
    let held = &core.admin_allergens()[&article.id];
    let held: Vec<_> = held.iter().map(|level| level.allergen).collect();
    assert_eq!(held, [Allergen::Gluten, Allergen::Milk]);

    let told = core.act(Action::DraftAllergies {
        table: table.clone(),
        allergies: vec![Allergen::Milk],
        note: String::new(),
        seen: ShownAllergies {
            allergies: Vec::new(),
            note: String::new(),
        },
    });
    assert_eq!(told, ActResult::Done);
    for (locale, said) in [
        ("ca", "Segons l'opció: llet"),
        ("es", "Según la opción: leche"),
        ("en", "Depending on the option: milk"),
    ] {
        core.set_locale(locale.into());
        let tile = core.search(table.clone(), "entrepa".into()).remove(0);
        assert_eq!(tile.clash_label.as_deref(), Some(said));
        assert_eq!(tile.clash_allergens, [Allergen::Milk]);
        assert_eq!(tile.option_allergens, [Allergen::Milk]);
    }

    core.set_locale("ca".into());
    for choice in ["Formatge", "Tomàquet"] {
        let added = core.act(Action::DraftAdd {
            table: table.clone(),
            article: article.id.clone(),
            choices: vec![choice.into()],
            removed: Vec::new(),
            note: String::new(),
        });
        assert_eq!(added, ActResult::Done);
    }
    let review = core.review(table).expect("review");
    let lines: Vec<_> = review
        .sections
        .into_iter()
        .flat_map(|section| section.lines)
        .map(|line| (line.clash_label, line.clash_allergens))
        .collect();
    assert_eq!(
        lines,
        [
            (Some("Conté llet".to_owned()), vec![Allergen::Milk]),
            (None, Vec::new()),
        ]
    );
}

/// How the bar heads a ticket with a line of each of `courses`, in ca, es and en.
fn ticket_heading(courses: &[Option<Course>]) -> [String; 3] {
    let house = House::new();
    let dir = tempfile::tempdir().expect("tempdir");
    let core = admin(&house, &dir);
    let table = add_table_of(&core, 1, TableKind::Bar);
    eventually("sent", || core.connection().sending == 0);
    // Administration takes no orders: the bar does, at its own table.
    answer_to(
        &core,
        Action::ChangeRole {
            role: Role::Bar,
            pin: None,
        },
    );
    for (index, &course) in courses.iter().enumerate() {
        let added = core.act(Action::DraftAddSpecial {
            table: table.clone(),
            text: format!("Line {index}"),
            station: Station::Bar,
            price: None,
            course,
        });
        assert_eq!(added, ActResult::Done);
    }
    queued(
        &core,
        Action::SendDraft {
            table,
            release: Release::All,
        },
    );
    ["ca", "es", "en"].map(|locale| {
        core.set_locale(locale.into());
        let mut tickets = core.station(Station::Bar).tickets;
        assert_eq!(tickets.len(), 1);
        let ticket = tickets.remove(0);
        assert_eq!(ticket.lines.len(), courses.len());
        ticket.lines_title
    })
}

#[test]
fn a_ticket_of_several_courses_is_not_headed_as_drinks() {
    let heading = ticket_heading(&[Some(Course::Starters), Some(Course::Mains)]);
    assert_eq!(heading, ["Ara", "Ahora", "Now"]);
}

#[test]
fn a_ticket_of_dishes_and_drinks_is_not_headed_as_drinks() {
    for courses in [[None, Some(Course::Mains)], [Some(Course::Mains), None]] {
        assert_eq!(ticket_heading(&courses), ["Ara", "Ahora", "Now"]);
    }
}

#[test]
fn a_ticket_of_drinks_is_headed_as_drinks() {
    let heading = ticket_heading(&[None, None]);
    assert_eq!(heading, ["Begudes", "Bebidas", "Drinks"]);
}

#[test]
fn a_ticket_of_one_course_names_it() {
    let heading = ticket_heading(&[Some(Course::Mains), Some(Course::Mains)]);
    assert_eq!(heading, ["Ara: segons", "Ahora: segundos", "Now: mains"]);
}

#[test]
fn the_catalog_speaks_without_a_core() {
    let text = |id: &str, code: &str| catalog_text(id.into(), code.into());
    assert_eq!(text("undo", "ca_ES"), "Desfer");
    assert_eq!(text("undo", "en"), "Undo");
    assert_eq!(text("undo", "??"), "Undo");
    assert_eq!(text("no-such-text", "ca"), "no-such-text");
}
