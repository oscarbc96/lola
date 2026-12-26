//! A server with an invented restaurant, for the emulator tests of CI:
//! `demo_house <data dir> <port> <code file>`. It serves until it is killed and
//! writes, once everything is set up, one code to link a device by hand, and
//! beside it the same code as a QR: its text in `.qr`, drawn in `.terminal`.
//! `no-pin` sets up a house whose administration has no PIN yet.
//! Every name, PIN and code here is made up.

use std::{
    collections::BTreeMap,
    error::Error,
    path::PathBuf,
    time::{Duration, Instant},
};

use client::{ActResult, Action, Client, LinkState, Options};
use domain::{
    Allergen, Article, ArticleId, Cents, Command, Component, ComponentId, Course, DailyMenu,
    MenuCourse, MenuDish, MenuId, Presence, Release, Role, Staff, StaffId, Station, Table, TableId,
    TableKind, UnitState, Variation, VariationOption,
};
use protocol::{PairingCode, Secret};
use server::{Clocks, Config, Server, link_admin, terminal_qr};
use uuid::Uuid;

/// Invented for the tests.
const PIN: &str = "111213";
const ADMIN_PIN: &str = "141516";

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let (Some(data), Some(port), Some(out)) = (args.next(), args.next(), args.next()) else {
        return Err("usage: demo_house <data dir> <port> <code file> [serve|no-bar|no-pin]".into());
    };
    // `serve` brings back a house that was already set up.
    // `no-bar` sets up a house whose bar table nobody added yet.
    let mode = args.next();
    let again = mode.as_deref() == Some("serve");
    let bar = mode.as_deref() != Some("no-bar");
    let admin_pin = mode.as_deref() != Some("no-pin");
    // What the server says goes to the log CI keeps; INFO, as the program does.
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();
    let data = PathBuf::from(data);
    // An app newer than any: the devices are told about it.
    let apk = data.join("apk");
    std::fs::create_dir_all(&apk)?;
    std::fs::write(apk.join("lola-999.0.0.apk"), vec![0_u8; 100_000])?;
    let server = Server::bind(Config {
        data: data.join("server"),
        listen: format!("0.0.0.0:{port}").parse()?,
        address: None,
        clocks: Clocks::default(),
        apk_dir: Some(apk),
        backup_usb: None,
    })?;
    let serving = std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("a runtime");
        runtime.block_on(server.run(std::future::pending()))
    });
    if again {
        std::fs::write(out, "serving")?;
        serving.join().map_err(|_| "the server stopped")??;
        return Ok(());
    }
    let address = format!("127.0.0.1:{port}");
    let link = || link_admin(&data.join("server"), &address, None, &Clocks::default());

    let admin = device(&data.join("admin"), &link()?.0)?;
    let table = |n: u128| TableId(Uuid::from_u128(n));
    for n in 1..=35_u32 {
        let kind = if n <= 15 {
            TableKind::Inside
        } else {
            TableKind::Terrace
        };
        ok(
            &admin,
            Action::Admin(Command::UpsertTable(Table {
                id: table(n.into()),
                name: n.to_string(),
                kind,
                position: n,
            })),
        )?;
    }
    if bar {
        ok(
            &admin,
            Action::Admin(Command::UpsertTable(Table {
                id: table(36),
                name: "Bar".to_owned(),
                kind: TableKind::Bar,
                position: 36,
            })),
        )?;
    }
    for article in articles() {
        ok(&admin, Action::Admin(Command::UpsertArticle(article)))?;
    }
    ok(
        &admin,
        Action::Admin(Command::UpsertDailyMenu(daily_menu())),
    )?;
    let beer = article_id(1);
    let dish = article_id(6);
    let staff = StaffId(Uuid::from_u128(1));
    ok(
        &admin,
        Action::Admin(Command::UpsertStaff(Staff {
            id: staff,
            name: "Demo".to_owned(),
        })),
    )?;
    wait("the menu to be saved", || admin.queued() == 0)?;
    request(
        &admin,
        Action::SetStaffPin {
            staff,
            pin: Secret::new(PIN),
        },
    )?;

    if admin_pin {
        request(
            &admin,
            Action::SetAdminPin {
                pin: Secret::new(ADMIN_PIN),
            },
        )?;
    }

    // A waiter leaves an order on table 3, so the screens have something.
    request(&admin, Action::CreatePairing { role: Role::Waiter })?;
    let code = admin
        .look(|look| look.session.pairing.clone())
        .ok_or("no pairing code")?;
    let waiter = device(
        &data.join("waiter"),
        &PairingCode {
            server: address.clone(),
            ..code
        },
    )?;
    request(
        &waiter,
        Action::StartShift {
            staff,
            pin: Secret::new(PIN),
        },
    )?;
    for (article, choices) in [(beer, vec![]), (dish, vec!["Al punt".to_owned()])] {
        ok(
            &waiter,
            Action::DraftAdd {
                table: table(3),
                article,
                choices,
                removed: Vec::new(),
                note: String::new(),
            },
        )?;
    }
    ok(
        &waiter,
        Action::SendDraft {
            table: table(3),
            release: Release::Hold,
        },
    )?;
    wait("the order to be saved", || waiter.queued() == 0)?;
    // Only the house of the waiter's tests: those of the stations count their tickets.
    if bar {
        start_cooking(&data, &admin, &waiter, &address, table(31))?;
    }
    drop((waiter, admin));

    // The QR as text and as the server draws it, for the scanner of the app.
    let code = link()?.0;
    let qr = PairingCode {
        wifi_name: "Demo".to_owned(),
        wifi_password: Secret::new("invented"),
        ..code.clone()
    }
    .to_qr();
    std::fs::write(format!("{out}.qr"), &qr)?;
    std::fs::write(format!("{out}.terminal"), terminal_qr(&qr)?)?;
    std::fs::write(out, code.code.expose())?;
    serving.join().map_err(|_| "the server stopped")??;
    Ok(())
}

/// A dish the kitchen has started, so cancelling it asks first.
fn start_cooking(
    data: &std::path::Path,
    admin: &Client,
    waiter: &Client,
    address: &str,
    table: TableId,
) -> Result<(), Box<dyn Error>> {
    request(
        admin,
        Action::CreatePairing {
            role: Role::Kitchen,
        },
    )?;
    let code = admin
        .look(|look| look.session.pairing.clone())
        .ok_or("no pairing code")?;
    let kitchen = device(
        &data.join("kitchen"),
        &PairingCode {
            server: address.to_owned(),
            ..code
        },
    )?;
    ok(
        waiter,
        Action::DraftAdd {
            table,
            article: article_id(11),
            choices: Vec::new(),
            removed: Vec::new(),
            note: String::new(),
        },
    )?;
    ok(
        waiter,
        Action::SendDraft {
            table,
            release: Release::First,
        },
    )?;
    let item = || {
        kitchen.look(|look| {
            client::views::station(look, Station::Kitchen)
                .queue
                .iter()
                .find(|item| item.table == table)
                .map(|item| (item.sitting, item.unit, item.state))
        })
    };
    wait("the dish reaches the kitchen", || item().is_some())?;
    let (sitting, unit, _) = item().ok_or("no dish")?;
    ok(&kitchen, Action::Tap { sitting, unit })?;
    wait("the dish to be cooking", || {
        matches!(item(), Some((.., UnitState::Preparing))) && kitchen.queued() == 0
    })
}

fn article_id(n: u128) -> ArticleId {
    ArticleId(Uuid::from_u128(n))
}

/// An invented menu: what the screens need, with and without allergen data.
fn articles() -> Vec<Article> {
    let part = |n: u128, name: &str, allergen: Option<Allergen>| Component {
        id: ComponentId(Uuid::from_u128(n)),
        name: name.to_owned(),
        allergens: allergen
            .map(|a| (a, Presence::Contains))
            .into_iter()
            .collect(),
    };
    let pick = |name: &str, required, options: &[(&str, i64)]| Variation {
        name: name.to_owned(),
        required,
        options: options
            .iter()
            .map(|(name, supplement)| VariationOption {
                name: (*name).to_owned(),
                supplement: Cents(*supplement),
                allergens: BTreeMap::new(),
            })
            .collect(),
    };
    let plain = |n: u128, name: &str, category: &str, price, course| Article {
        id: article_id(n),
        name: name.to_owned(),
        category: category.to_owned(),
        position: u32::try_from(n).unwrap_or(0),
        price: Cents(price),
        station: if category == "Begudes" {
            Station::Bar
        } else {
            Station::Kitchen
        },
        course,
        variations: Vec::new(),
        components: Vec::new(),
        reviewed: true,
        added_allergens: BTreeMap::new(),
        usual: false,
    };
    let starter = Some(Course::Starters);
    // What is picked at goes out before the starters.
    let picked = Some(Course::First);
    let main = Some(Course::Mains);
    let dessert = Some(Course::Desserts);
    let mut coffee = plain(4, "Cafè", "Begudes", 150, None);
    coffee.variations = vec![pick(
        "Com el volen",
        false,
        &[("Descafeïnat", 0), ("Curt", 0), ("Amb gel", 0)],
    )];
    let mut burger = plain(6, "Hamburguesa", "Carta", 1350, main);
    burger.added_allergens = [(Allergen::Eggs, Presence::Traces)].into();
    burger.variations = vec![
        pick(
            "Punt",
            true,
            &[("Poc fet", 0), ("Al punt", 0), ("Molt fet", 0)],
        ),
        pick("Extres", false, &[("Bacó", 150), ("Ou ferrat", 150)]),
    ];
    burger.variations[1].options[1].allergens = [(Allergen::Eggs, Presence::Contains)].into();
    burger.components = vec![
        part(1, "Pa", Some(Allergen::Gluten)),
        part(2, "Ceba", None),
        part(3, "Formatge", Some(Allergen::Milk)),
    ];
    let mut salad = plain(7, "Amanida verda", "Carta", 780, starter);
    salad.reviewed = false;
    let mut bread = plain(9, "Pa amb tomàquet", "Picar", 350, picked);
    bread.components = vec![part(4, "Pa de pagès", Some(Allergen::Gluten))];
    let mut pasta = plain(10, "Macarrons", "Menú del dia", 900, starter);
    pasta.added_allergens = [(Allergen::Gluten, Presence::Contains)].into();
    vec![
        plain(1, "Canya", "Begudes", 220, None),
        plain(2, "Cola", "Begudes", 260, None),
        plain(3, "Aigua", "Begudes", 180, None),
        coffee,
        plain(5, "Croquetes", "Picar", 850, picked),
        burger,
        salad,
        plain(8, "Crema catalana", "Carta", 550, dessert),
        bread,
        pasta,
        plain(11, "Llenties", "Menú del dia", 900, starter),
        plain(12, "Vedella guisada", "Menú del dia", 1100, main),
        plain(13, "Lluç al forn", "Menú del dia", 1100, main),
        plain(14, "Flam", "Menú del dia", 450, dessert),
    ]
}

fn daily_menu() -> DailyMenu {
    let dish = |n, course| MenuDish {
        article: article_id(n),
        course,
        supplement: Cents(0),
    };
    DailyMenu {
        id: MenuId(Uuid::from_u128(1)),
        name: "Menú del dia".to_owned(),
        full: Cents(1600),
        half: Cents(1200),
        extra_dish: Cents(500),
        dishes: vec![
            dish(10, MenuCourse::Starter),
            dish(11, MenuCourse::Starter),
            dish(12, MenuCourse::Main),
            dish(13, MenuCourse::Main),
            dish(14, MenuCourse::Dessert),
            dish(3, MenuCourse::Drink),
        ],
    }
}

fn device(dir: &std::path::Path, code: &PairingCode) -> Result<Client, Box<dyn Error>> {
    let client = Client::open(dir, Options::default())?;
    client.pair_with(code, "Demo")?;
    wait("the link", || {
        client.look(|look| look.session.link) == LinkState::Online
    })?;
    Ok(client)
}

fn ok(client: &Client, action: Action) -> Result<(), Box<dyn Error>> {
    match client.act(action) {
        ActResult::Refused(why) => Err(format!("refused: {why:?}").into()),
        ActResult::Done | ActResult::Queued(_) | ActResult::Requested => Ok(()),
    }
}

/// Something only the server answers: waits for the answer.
fn request(client: &Client, action: Action) -> Result<(), Box<dyn Error>> {
    let before = client.look(|look| look.session.answers);
    ok(client, action)?;
    wait("an answer", || {
        client.look(|look| look.session.answers) > before
    })?;
    match client.look(|look| look.session.last_error) {
        Some(error) => Err(format!("{error:?}").into()),
        None => Ok(()),
    }
}

fn wait(what: &str, check: impl Fn() -> bool) -> Result<(), Box<dyn Error>> {
    let start = Instant::now();
    while !check() {
        if start.elapsed() > Duration::from_secs(60) {
            return Err(format!("never: {what}").into());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}
