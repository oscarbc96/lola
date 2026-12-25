//! Spec section 13: a real server and 20 real devices, with 35 tables and 300
//! articles. What is sent reaches the kitchen in under a second, and a device
//! that was away catches up in under three.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use client::{ActResult, Action, Client, LinkState, Options, views};
use domain::{
    Article, ArticleId, Cents, Command, Course, Release, Role, Staff, StaffId, Station, Table,
    TableId, TableKind,
};
use protocol::{PairingCode, Secret};
use uuid::Uuid;

use crate::client::{House, STAFF_PIN};

const TABLES: u128 = 35;
const ARTICLES: u128 = 300;
const WAITERS: usize = 17;
/// Orders of each table: the p95 of 105 sends.
const ROUNDS: usize = 3;
const DISHES: usize = 3;
const SEND_LIMIT: Duration = Duration::from_secs(1);
const CATCH_UP_LIMIT: Duration = Duration::from_secs(3);
/// Long enough for a loaded machine: a test never waits this if it passes.
const PATIENCE: Duration = Duration::from_secs(60);

fn table(n: u128) -> TableId {
    TableId(Uuid::from_u128(100 + n))
}

fn dish(n: u128) -> ArticleId {
    ArticleId(Uuid::from_u128(1_000 + n % ARTICLES))
}

fn wait(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < PATIENCE, "never: {what}");
        thread::sleep(Duration::from_millis(5));
    }
}

fn ok(client: &Client, action: Action) {
    let result = client.act(action);
    assert!(!matches!(result, ActResult::Refused(_)), "{result:?}");
}

/// Something only the server answers: waits for the answer.
fn request(client: &Client, action: Action) {
    let before = client.look(|look| look.session.answers);
    ok(client, action);
    wait("an answer", || {
        client.look(|look| look.session.answers) > before
    });
    assert_eq!(client.look(|look| look.session.last_error), None);
}

fn open(dir: &Path) -> Client {
    Client::open(dir, Options::default()).unwrap()
}

fn online(client: &Client) {
    wait("the link", || {
        client.look(|look| look.session.link) == LinkState::Online
    });
}

fn device(dir: &Path, code: &PairingCode) -> Client {
    let client = open(dir);
    client.pair_with(code, "Phone").unwrap();
    online(&client);
    client
}

fn linked(house: &House, admin: &Client, dir: PathBuf, role: Role) -> Client {
    request(admin, Action::CreatePairing { role });
    let code = admin.look(|look| look.session.pairing.clone()).unwrap();
    device(
        &dir,
        &PairingCode {
            server: house.addr().to_string(),
            ..code
        },
    )
}

fn seq(client: &Client) -> Option<u64> {
    client.look(|look| look.session.seq)
}

fn draft(waiter: &Client, at: u128, round: usize) {
    for n in 0..DISHES {
        ok(
            waiter,
            Action::DraftAdd {
                table: table(at),
                article: dish(at * 9 + (round * DISHES + n) as u128),
                choices: Vec::new(),
                removed: Vec::new(),
                note: String::new(),
            },
        );
    }
}

/// The dishes of each table the device has. Read from its copy alone: building
/// the screen of the kitchen over and over would hold back what is measured.
fn dishes(device: &Client) -> BTreeMap<TableId, usize> {
    device.look(|look| {
        let state = look.state;
        state
            .occupied
            .iter()
            .map(|(table, sitting)| (*table, state.sittings[sitting].units.len()))
            .collect()
    })
}

#[test]
fn a_full_service_stays_fast() {
    let house = House::new();
    let dirs = tempfile::tempdir().unwrap();
    let admin = device(&dirs.path().join("admin"), &house.admin_pairing());
    for n in 0..TABLES {
        let kind = [TableKind::Inside, TableKind::Terrace][usize::from(n >= 15)];
        ok(
            &admin,
            Action::Admin(Command::UpsertTable(Table {
                id: table(n),
                name: (n + 1).to_string(),
                kind,
                position: u32::try_from(n).unwrap(),
            })),
        );
    }
    for n in 0..ARTICLES {
        ok(
            &admin,
            Action::Admin(Command::UpsertArticle(Article {
                id: dish(n),
                name: format!("Dish {n}"),
                category: format!("Family {}", n % 8),
                position: u32::try_from(n).unwrap(),
                price: Cents(500),
                station: Station::Kitchen,
                course: Some(Course::Starters),
                variations: Vec::new(),
                components: Vec::new(),
                reviewed: true,
                added_allergens: BTreeMap::new(),
                usual: false,
            })),
        );
    }
    let staff = StaffId(Uuid::from_u128(1));
    ok(
        &admin,
        Action::Admin(Command::UpsertStaff(Staff {
            id: staff,
            name: "Anna".to_owned(),
        })),
    );
    wait("the house to be saved", || admin.queued() == 0);
    request(
        &admin,
        Action::SetStaffPin {
            staff,
            pin: Secret::new(STAFF_PIN),
        },
    );

    // Administration, the kitchen, the bar and 17 waiters: 20 devices.
    let kitchen = linked(&house, &admin, dirs.path().join("kitchen"), Role::Kitchen);
    let _bar = linked(&house, &admin, dirs.path().join("bar"), Role::Bar);
    let mut waiters: Vec<Client> = (0..WAITERS)
        .map(|n| {
            let dir = dirs.path().join(format!("waiter{n}"));
            let waiter = linked(&house, &admin, dir, Role::Waiter);
            request(
                &waiter,
                Action::StartShift {
                    staff,
                    pin: Secret::new(STAFF_PIN),
                },
            );
            waiter
        })
        .collect();
    let all = seq(&admin);
    for waiter in &waiters {
        wait("the menu", || seq(waiter) >= all);
    }

    // The last waiter's phone leaves and misses the whole service.
    drop(waiters.pop());

    let (sent, arrived) = thread::scope(|scope| {
        let watcher = scope.spawn(|| {
            let mut arrived = BTreeMap::new();
            let last = TABLES as usize * ROUNDS;
            let start = Instant::now();
            while arrived.len() < last {
                assert!(start.elapsed() < PATIENCE, "{} arrived", arrived.len());
                for (at, count) in dishes(&kitchen) {
                    for round in 0..count / DISHES {
                        arrived.entry((at, round)).or_insert_with(Instant::now);
                    }
                }
                thread::sleep(Duration::from_millis(5));
            }
            arrived
        });
        let senders: Vec<_> = waiters
            .iter()
            .enumerate()
            .map(|(n, waiter)| {
                scope.spawn(move || {
                    let mut sent = Vec::new();
                    for round in 0..ROUNDS {
                        for at in (n as u128..TABLES).step_by(WAITERS - 1) {
                            draft(waiter, at, round);
                            // From the tap on "send", as the spec counts it.
                            let tapped = Instant::now();
                            ok(
                                waiter,
                                Action::SendDraft {
                                    table: table(at),
                                    release: Release::All,
                                },
                            );
                            wait("the order to be taken", || waiter.queued() == 0);
                            sent.push(((table(at), round), tapped, Instant::now()));
                        }
                    }
                    sent
                })
            })
            .collect();
        let sent: Vec<_> = senders
            .into_iter()
            .flat_map(|sender| sender.join().unwrap())
            .collect();
        (sent, watcher.join().unwrap())
    });

    let p95 = |mut times: Vec<Duration>| {
        times.sort_unstable();
        times[times.len() * 95 / 100]
    };
    let to_kitchen = p95(sent
        .iter()
        .map(|(key, tapped, _)| arrived[key].saturating_duration_since(*tapped))
        .collect());
    let answered = p95(sent
        .iter()
        .map(|(_, tapped, answered)| answered.duration_since(*tapped))
        .collect());
    println!("send to kitchen: p95 {to_kitchen:?}, answered in p95 {answered:?}");
    assert!(
        to_kitchen < SEND_LIMIT,
        "send to kitchen: p95 {to_kitchen:?}, the sender answered in p95 {answered:?}"
    );

    let now = seq(&admin);
    let start = Instant::now();
    let back = open(&dirs.path().join(format!("waiter{}", WAITERS - 1)));
    wait("the phone to catch up", || {
        back.look(|look| look.session.link == LinkState::Online && look.session.seq >= now)
    });
    let took = start.elapsed();
    println!("catch up: {took:?}");
    assert!(took < CATCH_UP_LIMIT, "catch up: {took:?}");
    assert_eq!(dishes(&back), dishes(&kitchen));
    let cooking = kitchen.look(|look| views::station(look, Station::Kitchen).queue.len());
    assert_eq!(cooking, TABLES as usize * ROUNDS * DISHES);
}
