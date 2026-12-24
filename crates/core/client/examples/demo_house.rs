//! A server with an invented restaurant, for the emulator tests of CI:
//! `demo_house <data dir> <port> <code file>`. It serves until it is killed and
//! writes, once everything is set up, one code to link a device by hand, and
//! beside it the same code as a QR: its text in `.qr`, drawn in `.terminal`.
//! Every name, PIN and code here is made up.

use std::{
    collections::BTreeMap,
    error::Error,
    path::PathBuf,
    time::{Duration, Instant},
};

use client::{ActResult, Action, Client, LinkState, Options};
use domain::{
    Article, ArticleId, Cents, Command, Course, Release, Role, Staff, StaffId, Station, Table,
    TableId, TableKind,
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
        return Err("usage: demo_house <data dir> <port> <code file>".into());
    };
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
    let beer = ArticleId(Uuid::from_u128(1));
    let dish = ArticleId(Uuid::from_u128(2));
    for (id, name, station, course) in [
        (beer, "Demo lemonade", Station::Bar, None),
        (dish, "Demo omelette", Station::Kitchen, Some(Course::Mains)),
    ] {
        ok(
            &admin,
            Action::Admin(Command::UpsertArticle(Article {
                id,
                name: name.to_owned(),
                category: "Demo".to_owned(),
                position: 0,
                price: Cents(850),
                station,
                course,
                variations: Vec::new(),
                components: Vec::new(),
                reviewed: false,
                added_allergens: BTreeMap::new(),
            })),
        )?;
    }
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

    request(
        &admin,
        Action::SetAdminPin {
            pin: Secret::new(ADMIN_PIN),
        },
    )?;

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
    for article in [beer, dish] {
        ok(
            &waiter,
            Action::DraftAdd {
                table: table(3),
                article,
                choices: Vec::new(),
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
