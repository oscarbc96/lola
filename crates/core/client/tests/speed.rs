//! Spec section 13: a tap answers in 100 ms without waiting for the network,
//! with 35 tables, 20 devices and 300 articles.

use std::time::{Duration, Instant};

use client::{ActResult, Action, views};
use domain::{ArticleId, Command, Release, Role, TableId, TableKind};
use uuid::Uuid;

use crate::support::{ANNA, House, Phone, article, table_named};

const TABLES: u128 = 35;
const DEVICES: usize = 20;
const ARTICLES: u128 = 300;
/// The limit of the spec, for 95 taps of every 100.
const LIMIT: Duration = Duration::from_millis(100);
/// Every tap writes to disk and waits for it: a shared disk can be late once.
const SLOWEST: Duration = Duration::from_millis(500);

fn table(n: u128) -> TableId {
    TableId(Uuid::from_u128(100 + n))
}

fn dish(n: u128) -> ArticleId {
    ArticleId(Uuid::from_u128(1_000 + n))
}

fn timed(phone: &Phone, action: Action) -> Duration {
    let start = Instant::now();
    let result = phone.act(action);
    let took = start.elapsed();
    assert!(
        matches!(result, ActResult::Queued(_) | ActResult::Done),
        "{result:?}"
    );
    took
}

#[test]
fn act_returns_without_network() {
    let house = House::new();
    let admin = house.admin();
    for n in 0..TABLES {
        let kind = [TableKind::Inside, TableKind::Terrace][usize::from(n >= 15)];
        admin.ok(Action::Admin(Command::UpsertTable(table_named(
            table(n),
            kind,
        ))));
    }
    for n in 0..ARTICLES {
        admin.ok(Action::Admin(article(dish(n))));
    }
    admin.idle();

    // Administration and 19 waiters.
    let waiters: Vec<Phone> = (1..DEVICES).map(|_| Phone::waiter(&admin, ANNA)).collect();
    let _kitchen = admin.pairing(Role::Kitchen);
    for n in 0..TABLES {
        let waiter = &waiters[usize::try_from(n).unwrap() % waiters.len()];
        let dishes: Vec<_> = (0..5).map(|k| dish((n * 7 + k) % ARTICLES)).collect();
        waiter.send(table(n), &dishes, Release::Hold);
    }
    for waiter in &waiters {
        waiter.idle();
    }

    let phone = &waiters[0];
    phone.offline();
    let mut taps = Vec::new();
    for n in 0..TABLES {
        let at = table(n);
        taps.push(timed(
            phone,
            Action::DraftAdd {
                table: at,
                article: dish(n),
                choices: Vec::new(),
                removed: Vec::new(),
                note: String::new(),
            },
        ));
        taps.push(timed(
            phone,
            Action::SendDraft {
                table: at,
                release: Release::Hold,
            },
        ));
        let (sitting, section) = phone.look(|look| {
            let view = views::table(look, at).unwrap();
            (view.sitting.unwrap(), view.sections[0].id)
        });
        taps.push(timed(phone, Action::March { sitting, section }));
        let start = Instant::now();
        phone.look(|look| {
            views::tables(look);
            views::table(look, at);
        });
        taps.push(start.elapsed());
    }
    assert_eq!(phone.client.queued(), usize::try_from(TABLES * 2).unwrap());
    taps.sort_unstable();
    let p95 = taps[(taps.len() * 95).div_ceil(100) - 1];
    let slowest = taps[taps.len() - 1];
    assert!(p95 < LIMIT, "95 taps of 100 took up to {p95:?}");
    assert!(slowest < SLOWEST, "the slowest tap took {slowest:?}");
}
