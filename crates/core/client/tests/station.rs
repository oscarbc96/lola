//! What the kitchen, the bar and the sold out screens paint.

use std::collections::BTreeMap;

use client::{
    ActResult, Action, AlertKind, LinkState, PendingState, Refusal, ShownAllergies, views,
};
use domain::{
    Allergen, Article, ArticleId, Availability, Cents, Command, Course, Presence, Release, Role,
    Station, UnitState,
};
use uuid::Uuid;

use crate::support::*;

const CAKE: ArticleId = ArticleId(Uuid::from_u128(9_001));

struct Stations {
    _house: House,
    admin: Phone,
    waiter: Phone,
    kitchen: Phone,
}

fn stations() -> Stations {
    let house = House::new();
    let admin = house.admin();
    admin.ok(Action::Admin(Command::UpsertArticle(Article {
        id: CAKE,
        name: "Cake".to_owned(),
        category: "Desserts".to_owned(),
        position: 1,
        price: Cents(300),
        station: Station::Kitchen,
        course: Some(Course::Desserts),
        variations: Vec::new(),
        components: Vec::new(),
        reviewed: true,
        added_allergens: BTreeMap::from([(Allergen::Gluten, Presence::Contains)]),
        usual: false,
    })));
    admin.idle();
    let waiter = Phone::waiter(&admin, ANNA);
    let kitchen = Phone::new();
    kitchen
        .client
        .pair_with(&admin.pairing(Role::Kitchen), "Kitchen")
        .unwrap();
    kitchen.idle();
    Stations {
        _house: house,
        admin,
        waiter,
        kitchen,
    }
}

fn kitchen_view(phone: &Phone) -> views::StationView {
    phone.look(|look| views::station(look, Station::Kitchen))
}

#[test]
fn tickets_age_from_the_march_and_show_what_waits() {
    let Stations {
        waiter,
        kitchen,
        _house,
        ..
    } = stations();
    waiter.send(T1, &[STEAK], Release::Hold);
    waiter.send(T2, &[STEAK, STEAK], Release::First);
    waiter.idle();
    eventually("both tables", || {
        let view = kitchen_view(&kitchen);
        view.tickets.len() == 1 && view.upcoming.len() == 1
    });
    let view = kitchen_view(&kitchen);
    assert_eq!(view.upcoming[0].table, T1);
    assert_eq!(view.upcoming[0].later[0].name, "Steak");
    // Two equal dishes are one line.
    assert_eq!(view.tickets[0].lines.len(), 1);
    assert_eq!(view.tickets[0].lines[0].units.len(), 2);
    assert_eq!(view.tickets[0].finish.len(), 2);
    assert_eq!(view.tickets[0].staff.as_deref(), Some("Anna"));
    assert_eq!(view.tickets[0].minutes, 0);
    assert_eq!(view.tickets[0].late_taken_at, None);

    // Marched after table 2 was sent: it goes after it.
    let (sitting, section) = waiter.look(|look| {
        let view = views::table(look, T1).unwrap();
        (view.sitting.unwrap(), view.sections[0].id)
    });
    waiter.ok(Action::March { sitting, section });
    waiter.idle();
    eventually("marched", || kitchen_view(&kitchen).tickets.len() == 2);
    let tables: Vec<_> = kitchen_view(&kitchen)
        .tickets
        .iter()
        .map(|ticket| ticket.table)
        .collect();
    assert_eq!(tables, [T2, T1]);
}

#[test]
fn ready_units_move_apart_and_allergies_and_late_orders_show() {
    let Stations {
        waiter,
        kitchen,
        _house,
        ..
    } = stations();
    waiter.offline();
    waiter
        .skew
        .store(-180_000, std::sync::atomic::Ordering::SeqCst);
    waiter.send(T1, &[CAKE], Release::All);
    waiter.skew.store(0, std::sync::atomic::Ordering::SeqCst);
    waiter.gate.open();
    waiter.idle();
    eventually("the kitchen has it", || {
        kitchen_view(&kitchen).tickets.len() == 1
    });
    assert!(kitchen_view(&kitchen).tickets[0].late_taken_at.is_some());

    let sitting = kitchen_view(&kitchen).tickets[0].sitting;
    waiter.ok(Action::SetTableAllergies {
        sitting,
        allergies: vec![Allergen::Gluten],
        note: String::new(),
        seen: ShownAllergies::default(),
    });
    waiter.idle();
    eventually("the allergy and its notice", || {
        let view = kitchen_view(&kitchen);
        !view.alerts.is_empty() && view.tickets[0].allergies == [Allergen::Gluten]
    });
    let view = kitchen_view(&kitchen);
    assert_eq!(view.tickets[0].lines[0].marks.contains, [Allergen::Gluten]);
    assert!(matches!(view.alerts[0].kind, AlertKind::Allergies { .. }));
    assert_eq!(view.alerts[0].table_name, "1");

    kitchen.ok(Action::AcknowledgeNotice {
        notice: view.alerts[0].id,
    });
    for state in [UnitState::Preparing, UnitState::Ready] {
        let unit = kitchen_view(&kitchen).tickets[0].lines[0].units[0];
        kitchen.ok(Action::Tap { sitting, unit });
        kitchen.idle();
        eventually("tapped", || {
            kitchen.state().sitting(sitting).unwrap().units[&unit].state == state
        });
    }
    let view = kitchen_view(&kitchen);
    assert!(view.alerts.is_empty());
    assert!(view.tickets.is_empty());
    assert_eq!(view.ready[0].lines[0].state, UnitState::Ready);
}

#[test]
fn sold_out_names_the_tables_still_waiting_for_it() {
    let Stations {
        waiter,
        kitchen,
        _house,
        ..
    } = stations();
    waiter.send(T1, &[STEAK], Release::First);
    waiter.idle();
    eventually("the kitchen has it", || {
        kitchen_view(&kitchen).tickets.len() == 1
    });
    let steak = |phone: &Phone| {
        phone
            .look(views::sold_out)
            .items
            .into_iter()
            .find(|item| item.article == STEAK)
            .unwrap()
    };
    assert_eq!(steak(&kitchen).tables, ["1"]);
    kitchen.ok(Action::SetSoldOut {
        article: STEAK,
        availability: Availability::Left(3),
    });
    kitchen.idle();
    eventually("the waiter sees it", || {
        steak(&waiter).availability == Availability::Left(3)
    });
}

#[test]
fn the_bar_sees_what_is_left_to_charge() {
    let Stations {
        admin,
        waiter,
        _house,
        ..
    } = stations();
    let bar = Phone::new();
    bar.client
        .pair_with(&admin.pairing(Role::Bar), "Bar")
        .unwrap();
    bar.idle();
    waiter.send(T1, &[BEER], Release::First);
    waiter.idle();
    let pending = |phone: &Phone| phone.look(views::pending).tables;
    eventually("the bar has it", || pending(&bar).len() == 1);
    let table = pending(&bar)[0].clone();
    assert_eq!((table.total, table.due), (Cents(500), Cents(500)));
    assert_eq!(table.state, PendingState::Preparing);
    assert!(table.unserved);

    let sitting = table.sitting;
    bar.ok(Action::Pay {
        sitting,
        split: domain::Split::Equal { parts: 1 },
        amount: Cents(500),
        due: Cents(500),
    });
    bar.ok(Action::CloseSitting { sitting });
    bar.idle();
    eventually("closed", || pending(&bar).is_empty());
}

fn bar_phone(admin: &Phone) -> Phone {
    let bar = Phone::new();
    bar.client
        .pair_with(&admin.pairing(Role::Bar), "Bar")
        .unwrap();
    bar.idle();
    bar
}

#[test]
fn undoing_a_charge_undoes_only_the_payment_it_made() {
    let Stations {
        admin,
        waiter,
        _house,
        ..
    } = stations();
    let bar = bar_phone(&admin);
    waiter.send(T1, &[BEER, BEER], Release::First);
    waiter.idle();
    let pending = || bar.look(views::pending).tables;
    eventually("the bar has it", || pending().len() == 1);
    let sitting = pending()[0].sitting;
    bar.ok(Action::Pay {
        sitting,
        split: domain::Split::Equal { parts: 2 },
        amount: Cents(500),
        due: Cents(1000),
    });
    bar.ok(Action::Charge { sitting });
    bar.idle();
    eventually("closed", || pending().is_empty());

    // Without the server nothing is taken back.
    bar.offline();
    assert_eq!(
        bar.act(Action::UndoCharge { sitting }),
        ActResult::Refused(Refusal::Offline)
    );
    assert!(pending().is_empty());

    bar.gate.open();
    eventually("online again", || bar.link() == LinkState::Online);
    bar.ok(Action::UndoCharge { sitting });
    bar.idle();
    eventually("open again", || pending().len() == 1);
    eventually("the first part stays", || {
        let table = &pending()[0];
        (table.paid, table.due) == (Cents(500), Cents(500))
    });
}

#[test]
fn ready_is_absolute_so_a_second_press_does_nothing() {
    let Stations {
        waiter,
        kitchen,
        _house,
        ..
    } = stations();
    waiter.send(T1, &[STEAK, STEAK], Release::First);
    waiter.idle();
    eventually("the kitchen has it", || {
        kitchen_view(&kitchen).tickets.len() == 1
    });
    let ticket = kitchen_view(&kitchen).tickets[0].clone();
    let ready = Action::Ready {
        sitting: ticket.sitting,
        units: ticket.finish.clone(),
    };
    kitchen.ok(ready.clone());
    assert_eq!(kitchen.act(ready), ActResult::Done);
    kitchen.idle();
    let view = kitchen_view(&kitchen);
    assert!(view.tickets.is_empty());
    assert_eq!(view.ready[0].lines[0].units.len(), 2);
    assert_eq!(view.ready[0].lines[0].state, UnitState::Ready);
    assert!(!view.ready[0].stale);

    kitchen
        .skew
        .store(300_000, std::sync::atomic::Ordering::SeqCst);
    let view = kitchen_view(&kitchen);
    assert_eq!(view.ready[0].minutes, 5);
    assert!(view.ready[0].stale);
}

#[test]
fn a_march_and_a_cancellation_mark_the_ticket() {
    let Stations {
        waiter,
        kitchen,
        _house,
        ..
    } = stations();
    waiter.send(T1, &[STEAK], Release::Hold);
    waiter.idle();
    eventually("waiting", || kitchen_view(&kitchen).upcoming.len() == 1);
    let (sitting, section, unit) = waiter.look(|look| {
        let view = views::table(look, T1).unwrap();
        (
            view.sitting.unwrap(),
            view.sections[0].id,
            view.sections[0].units[0].unit,
        )
    });
    waiter.ok(Action::March { sitting, section });
    waiter.idle();
    eventually("marched", || kitchen_view(&kitchen).tickets.len() == 1);
    assert_eq!(
        kitchen_view(&kitchen).tickets[0].marched,
        Some(Course::Mains)
    );
    assert!(kitchen_view(&kitchen).tickets[0].cancelled.is_empty());

    kitchen.ok(Action::Tap { sitting, unit });
    kitchen.idle();
    assert_eq!(kitchen_view(&kitchen).tickets[0].marched, None);
    waiter.ok(Action::CancelUnit { sitting, unit });
    waiter.idle();
    // The ticket stays, struck through, until somebody has seen it.
    eventually("cancelled", || {
        let view = kitchen_view(&kitchen);
        view.tickets.len() == 1 && !view.tickets[0].cancelled.is_empty()
    });
    let ticket = kitchen_view(&kitchen).tickets[0].clone();
    assert_eq!(ticket.lines[0].state, UnitState::Cancelled);
    assert!(ticket.finish.is_empty());
    for notice in ticket.cancelled {
        kitchen.ok(Action::AcknowledgeNotice { notice });
    }
    kitchen.idle();
    eventually("gone", || kitchen_view(&kitchen).tickets.is_empty());
}

#[test]
fn the_kitchen_sees_the_allergies_of_two_phones_and_the_note() {
    use Allergen::{Gluten, Milk};
    let Stations {
        admin,
        waiter,
        kitchen,
        _house,
    } = stations();
    let other = Phone::waiter(&admin, BERTA);
    let steak = waiter.send(T1, &[STEAK], Release::All).remove(0);
    waiter.idle();
    eventually("the other phone has the table", || {
        other.look(|look| views::table(look, T1)).unwrap().sitting == Some(steak.sitting)
    });
    other.offline();
    for (phone, allergen, note) in [(&other, Milk, "menu 2"), (&waiter, Gluten, "")] {
        phone.ok(Action::SetTableAllergies {
            sitting: steak.sitting,
            allergies: vec![allergen],
            note: note.to_owned(),
            seen: ShownAllergies::default(),
        });
    }
    waiter.idle();
    other.gate.open();
    other.idle();
    eventually("both allergies and the note", || {
        let view = kitchen_view(&kitchen);
        view.tickets.first().is_some_and(|ticket| {
            ticket.allergies == [Gluten, Milk] && ticket.allergy_note == "menu 2"
        })
    });
    let said = kitchen_view(&kitchen).alerts;
    assert!(said.iter().any(|alert| {
        matches!(&alert.kind, AlertKind::AllergyNote { note } if note == "menu 2")
    }));
}
