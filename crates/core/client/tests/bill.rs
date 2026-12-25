//! What the bill screen paints and asks.

use client::{ActResult, Action, Refusal, views};
use domain::{Cents, ItemShare, Rejection, Release, SittingId, Split};

use crate::support::*;

/// The house, administration and a waiter with two beers and a steak on table 1.
fn served() -> (House, Phone, Phone, SittingId) {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.send(T1, &[BEER, BEER, STEAK], Release::First);
    waiter.idle();
    let sitting = waiter
        .look(|look| views::table(look, T1))
        .unwrap()
        .sitting
        .unwrap();
    (house, admin, waiter, sitting)
}

fn one(unit: domain::UnitId, shares: u32, of: u32) -> Split {
    Split::Items(vec![ItemShare { unit, shares, of }])
}

/// A payment of what the phone shows now.
fn pay(phone: &Phone, sitting: SittingId, split: Split) -> Action {
    phone.look(|look| Action::Pay {
        sitting,
        amount: views::quote(look, sitting, &split).unwrap(),
        due: views::bill(look, sitting).due,
        split,
    })
}

#[test]
fn what_reads_the_same_is_one_row_until_it_is_paid_or_shared() {
    let (_house, _admin, waiter, sitting) = served();
    let bill = || waiter.look(|look| views::bill(look, sitting));
    let rows = bill().rows;
    let beers = rows.iter().find(|row| row.name == "Beer").unwrap();
    assert_eq!((beers.units.len(), beers.price), (2, Some(Cents(500))));
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (bill().table, bill().table_name),
        (Some(T1), "1".to_owned())
    );

    // Half of one beer: it leaves the group of the other.
    waiter.ok(pay(&waiter, sitting, one(beers.units[0], 1, 2)));
    waiter.idle();
    let rows = bill().rows;
    let beers: Vec<_> = rows.iter().filter(|row| row.name == "Beer").collect();
    assert_eq!(beers.len(), 2);
    assert!(
        beers
            .iter()
            .any(|row| (row.shares, row.shares_paid) == (2, 1))
    );
    assert_eq!(bill().payments[0].names, ["Beer"]);
}

#[test]
fn equal_parts_and_a_selection_are_priced_by_the_core() {
    let (_house, _admin, waiter, sitting) = served();
    let bill = || waiter.look(|look| views::bill(look, sitting));
    assert_eq!((bill().people, bill().equal_paid), (None, 0));
    let split = |typed| waiter.look(|look| views::equal_split(look, sitting, typed));
    assert_eq!(split(Some("4")).parts, [Cents(375); 4]);
    assert_eq!((split(None).people, split(None).parts.len()), (Some(2), 2));
    for nothing in ["", "0"] {
        assert_eq!(
            (
                split(Some(nothing)).people,
                split(Some(nothing)).parts.len()
            ),
            (None, 0)
        );
    }
    let unit = bill().rows[0].units[0];
    assert_eq!(
        waiter.look(|look| views::quote(look, sitting, &one(unit, 1, 2))),
        Some(Cents(250))
    );

    waiter.ok(pay(&waiter, sitting, Split::Equal { parts: 4 }));
    waiter.idle();
    assert_eq!((bill().people, bill().equal_paid), (Some(4), 1));
    waiter.ok(pay(&waiter, sitting, Split::Equal { parts: 3 }));
    waiter.idle();
    assert_eq!((bill().people, bill().equal_paid), (Some(4), 2));
}

#[test]
fn closing_says_what_is_not_served_and_can_be_reopened() {
    let (_house, _admin, waiter, sitting) = served();
    let bill = || waiter.look(|look| views::bill(look, sitting));
    assert_eq!(
        bill().unserved,
        [(2, "Beer".to_owned()), (1, "Steak".to_owned())]
    );
    assert!(!bill().closed);
    waiter.ok(pay(&waiter, sitting, Split::Equal { parts: 1 }));
    waiter.ok(Action::CloseSitting { sitting });
    waiter.idle();
    assert!(bill().closed && bill().can_reopen);
    waiter.ok(Action::ReopenSitting { sitting });
    waiter.idle();
    assert!(!bill().closed);
}

/// 12,00 between four: undoing the first of two parts keeps the four.
#[test]
fn undoing_a_part_keeps_the_number_of_people() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.send(T1, &[STEAK], Release::First);
    waiter.idle();
    let sitting = waiter
        .look(|look| views::table(look, T1))
        .unwrap()
        .sitting
        .unwrap();
    let bill = || waiter.look(|look| views::bill(look, sitting));
    waiter.ok(pay(&waiter, sitting, Split::Equal { parts: 4 }));
    waiter.idle();
    let first = bill().payments[0].id;
    waiter.ok(pay(&waiter, sitting, Split::Equal { parts: 3 }));
    waiter.idle();
    waiter.ok(Action::UndoPayment {
        sitting,
        payment: first,
    });
    waiter.idle();
    assert_eq!((bill().people, bill().equal_paid), (Some(4), 1));
}

#[test]
fn a_part_shown_before_somebody_else_paid_it_is_not_charged_again() {
    let (_house, _admin, waiter, sitting) = served();
    let shown = pay(&waiter, sitting, Split::Equal { parts: 4 });
    waiter.ok(pay(&waiter, sitting, Split::Equal { parts: 4 }));
    assert_eq!(
        waiter.act(shown),
        ActResult::Refused(Refusal::Rules(Rejection::AlreadyPaid))
    );
}

#[test]
fn a_dish_that_arrives_is_not_charged_without_being_shown() {
    let (_house, _admin, waiter, sitting) = served();
    let shown = pay(&waiter, sitting, Split::Equal { parts: 4 });
    waiter.send(T1, &[BEER], Release::First);
    assert_eq!(
        waiter.act(shown),
        ActResult::Refused(Refusal::Rules(Rejection::BillChanged))
    );
}
