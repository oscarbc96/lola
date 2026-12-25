//! The three send states of spec section 6: "sent" only once the server has it.

use client::{Action, LinkState, Look, SendState, views};
use domain::{Allergen, Command, Course, Release, TableId, TableKind};
use uuid::Uuid;

use crate::support::{ANNA, BEER, House, Phone, STEAK, T1, eventually, table_named, units_at};

fn shown(phone: &Phone) -> SendState {
    let units = phone.look(|look| units_at(look, T1));
    assert_eq!(units.len(), 1);
    let tile = phone.look(|look| {
        views::tables(look)
            .tables
            .into_iter()
            .find(|tile| tile.id == T1)
            .unwrap()
            .send
    });
    assert_eq!(tile, units[0].send, "the tile and the table disagree");
    units[0].send
}

#[test]
fn unsent_is_never_shown_as_sent() {
    let mut house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);

    // Without a link.
    waiter.offline();
    waiter.order(T1, &[STEAK]);
    assert_eq!(shown(&waiter), SendState::Unsent);
    assert_eq!(waiter.look(|look| views::connection(look).unsent), 1);

    // The link comes back, but not the server.
    house.stop();
    waiter.gate.open();
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(waiter.link(), LinkState::Offline);
    assert_eq!(shown(&waiter), SendState::Unsent);

    // The server is back, but its answers get lost.
    waiter.gate.swallow_answers(true);
    house.restart();
    eventually("online", || waiter.link() == LinkState::Online);
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(shown(&waiter), SendState::Sending);
    assert_eq!(waiter.client.queued(), 1);

    // The answer arrives after a new connection.
    waiter.gate.swallow_answers(false);
    waiter.gate.cut();
    waiter.idle();
    assert_eq!(shown(&waiter), SendState::Sent);
    assert_eq!(waiter.look(|look| views::connection(look).unsent), 0);
}

const T3: TableId = TableId(Uuid::from_u128(3));
const T4: TableId = TableId(Uuid::from_u128(4));

/// What the tile and the table screen say.
fn table_send(look: &Look, table: TableId) -> (SendState, SendState) {
    let tile = views::tables(look)
        .tables
        .into_iter()
        .find(|tile| tile.id == table)
        .unwrap()
        .send;
    (tile, views::table(look, table).unwrap().send)
}

/// `action`, taken offline, shows unsent at `table` until the link is back.
fn unsent_until_back(waiter: &Phone, table: TableId, action: Action) {
    waiter.offline();
    waiter.ok(action);
    assert_eq!(
        waiter.look(|look| table_send(look, table)),
        (SendState::Unsent, SendState::Unsent)
    );
    waiter.gate.open();
    waiter.idle();
    assert_eq!(
        waiter.look(|look| table_send(look, table)),
        (SendState::Sent, SendState::Sent)
    );
}

#[test]
fn table_changes_are_never_shown_as_sent() {
    let house = House::new();
    let admin = house.admin();
    for table in [T3, T4] {
        admin.ok(Action::Admin(Command::UpsertTable(table_named(
            table,
            TableKind::Inside,
        ))));
    }
    admin.idle();
    let waiter = Phone::waiter(&admin, ANNA);
    eventually("the new tables", || {
        waiter.look(|look| look.state.tables.contains_key(&T4))
    });

    // A table whose only unit was cancelled: nothing on it to be unsent.
    let beer = waiter.order(T1, &[BEER]).remove(0);
    waiter.ok(Action::CancelUnit {
        sitting: beer.sitting,
        unit: beer.unit,
    });
    waiter.idle();
    assert!(waiter.look(|look| units_at(look, T1)).is_empty());
    unsent_until_back(
        &waiter,
        T1,
        Action::SetTableAllergies {
            sitting: beer.sitting,
            allergies: vec![Allergen::Milk],
            note: String::new(),
            seen: client::ShownAllergies::default(),
        },
    );

    // Moving everybody to another table.
    let steak = waiter.send(T3, &[STEAK], Release::Hold).remove(0);
    waiter.idle();
    unsent_until_back(
        &waiter,
        T4,
        Action::MoveSitting {
            sitting: steak.sitting,
            table: T4,
        },
    );

    // A new section, empty for now: the section shows it too.
    waiter.offline();
    waiter.ok(Action::AddSection {
        sitting: steak.sitting,
        course: Course::Desserts,
    });
    let desserts = |look: &Look| {
        views::table(look, T4)
            .unwrap()
            .sections
            .into_iter()
            .find(|section| section.course == Course::Desserts)
            .map(|section| section.send)
    };
    assert_eq!(waiter.look(desserts), Some(SendState::Unsent));
    assert_eq!(
        waiter.look(|look| table_send(look, T4)),
        (SendState::Unsent, SendState::Unsent)
    );
    waiter.gate.open();
    waiter.idle();
    assert_eq!(waiter.look(desserts), Some(SendState::Sent));
    assert_eq!(
        waiter.look(|look| table_send(look, T4)),
        (SendState::Sent, SendState::Sent)
    );
}
