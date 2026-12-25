//! A phone whose clock is off still agrees with the server about times.

use std::sync::atomic::Ordering::SeqCst;

use client::{Action, views};
use domain::{Release, Role, Station};

use crate::support::{ANNA, BEER, BERTA, House, Phone, STEAK, T1, T2, eventually, now, units_at};

const FIVE_MINUTES: i64 = 5 * 60_000;

fn bar_phone(admin: &Phone) -> Phone {
    let bar = Phone::new();
    bar.client
        .pair_with(&admin.pairing(Role::Bar), "Bar")
        .unwrap();
    bar.idle();
    bar
}

/// The phone has measured its clock: what it shows is the time of the server.
fn corrected(phone: &Phone) {
    eventually("the clock is corrected", || {
        phone.look(|look| (look.now.0 - now().0).abs() < 5_000)
    });
}

fn close_at_bar(bar: &Phone, waiter: &Phone) {
    let sitting = waiter.look(|look| look.state.occupied[&T1]);
    bar.ok(Action::Pay {
        sitting,
        split: domain::Split::Equal { parts: 1 },
    });
    bar.ok(Action::Charge { sitting });
    bar.idle();
}

fn takes_an_order_at_once(skew: i64) {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.skew.store(skew, SeqCst);
    corrected(&waiter);
    let bar = bar_phone(&admin);
    waiter.send(T1, &[BEER], Release::First);
    waiter.idle();
    close_at_bar(&bar, &waiter);
    eventually("closed on the phone", || {
        waiter.look(|look| !look.state.occupied.contains_key(&T1))
    });

    waiter.order(T1, &[STEAK]);
    waiter.idle();
    let state = admin.state();
    let sitting = &state.sittings[&state.occupied[&T1]];
    assert_eq!(sitting.units.len(), 1);
}

#[test]
fn a_phone_behind_takes_an_order_at_a_table_just_closed() {
    takes_an_order_at_once(-FIVE_MINUTES);
}

#[test]
fn a_phone_ahead_takes_an_order_at_a_table_just_closed() {
    takes_an_order_at_once(FIVE_MINUTES);
}

#[test]
fn an_order_taken_before_somebody_sat_and_left_is_still_refused() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.skew.store(-FIVE_MINUTES, SeqCst);
    corrected(&waiter);
    let other = Phone::waiter(&admin, BERTA);
    let bar = bar_phone(&admin);
    // The table is free for Anna, who takes the order without the server.
    waiter.offline();
    waiter.order(T1, &[STEAK]);
    // Meanwhile others sit at the table and leave.
    other.send(T1, &[BEER], Release::First);
    other.idle();
    close_at_bar(&bar, &other);
    eventually("closed on the other phone", || {
        other.look(|look| !look.state.occupied.contains_key(&T1))
    });
    waiter.gate.open();
    waiter.idle();
    assert!(!admin.state().occupied.contains_key(&T1));
    eventually("gone from the phone", || {
        waiter.look(|look| !look.state.occupied.contains_key(&T1))
    });
}

#[test]
fn closing_and_ordering_on_one_phone_is_never_refused() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.skew.store(-FIVE_MINUTES, SeqCst);
    corrected(&waiter);
    for _ in 0..3 {
        let sent = waiter.order(T1, &[BEER]);
        let sitting = sent[0].sitting;
        waiter.idle();
        waiter.ok(Action::Pay {
            sitting,
            split: domain::Split::Equal { parts: 1 },
        });
        waiter.ok(Action::Charge { sitting });
        waiter.idle();
        eventually("closed", || {
            waiter.look(|look| !look.state.occupied.contains_key(&T1))
        });
    }
}

/// The network drops without the phone noticing: what it does arrives later,
/// all at once.
fn without_the_network(waiter: &Phone, act: impl FnOnce()) {
    waiter.gate.lose_commands(true);
    act();
    // So the server gets it clearly later than it was done.
    std::thread::sleep(std::time::Duration::from_millis(100));
    waiter.gate.lose_commands(false);
    waiter.gate.cut();
    waiter.idle();
}

/// One new steak at table 1, on the server and on the phone, and nothing
/// refused.
fn the_next_order_is_there(admin: &Phone, waiter: &Phone) {
    let state = admin.state();
    let sitting = &state.sittings[&state.occupied[&T1]];
    assert_eq!(sitting.units.len(), 1);
    eventually("on the phone too", || {
        waiter.look(|look| units_at(look, T1).len() == 1)
    });
    assert!(waiter.look(|look| views::connection(look).problems.is_empty()));
}

#[test]
fn closing_and_ordering_without_the_network_is_never_refused() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.skew.store(-FIVE_MINUTES, SeqCst);
    corrected(&waiter);
    without_the_network(&waiter, || {
        let sitting = waiter.order(T1, &[BEER])[0].sitting;
        waiter.ok(Action::Charge { sitting });
        waiter.order(T1, &[STEAK]);
    });
    the_next_order_is_there(&admin, &waiter);
}

#[test]
fn moving_and_ordering_without_the_network_is_never_refused() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    corrected(&waiter);
    let sitting = waiter.order(T1, &[BEER])[0].sitting;
    waiter.idle();
    without_the_network(&waiter, || {
        waiter.ok(Action::MoveSitting { sitting, table: T2 });
        waiter.order(T1, &[STEAK]);
    });
    the_next_order_is_there(&admin, &waiter);
}

#[test]
fn the_last_difference_is_used_after_a_restart_without_the_server() {
    let mut house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.skew.store(FIVE_MINUTES, SeqCst);
    corrected(&waiter);
    waiter.idle();
    house.stop();
    let waiter = waiter.reopen();
    assert!(waiter.look(|look| (look.now.0 - now().0).abs() < 5_000));
}

fn times_are_right_on_both_phones(skew: i64) {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    let kitchen = Phone::new();
    kitchen
        .client
        .pair_with(&admin.pairing(Role::Kitchen), "Kitchen")
        .unwrap();
    kitchen.idle();
    waiter.skew.store(skew, SeqCst);
    kitchen.skew.store(-skew, SeqCst);
    corrected(&waiter);
    corrected(&kitchen);

    let sent = waiter.send(T1, &[STEAK], Release::Hold);
    waiter.idle();
    let section = waiter.look(|look| views::table(look, T1)).unwrap().sections[0].id;
    waiter.ok(Action::March {
        sitting: sent[0].sitting,
        section,
    });
    waiter.idle();
    eventually("the ticket reaches the kitchen", || {
        !kitchen
            .look(|look| views::station(look, Station::Kitchen))
            .tickets
            .is_empty()
    });
    let view = kitchen.look(|look| views::station(look, Station::Kitchen));
    assert_eq!(view.tickets[0].minutes, 0);
    // The march can still be undone, and the server stamped the unit once.
    let table = waiter.look(|look| views::table(look, T1)).unwrap();
    assert!(table.sections.iter().any(|s| s.marched && s.can_undo));
    let state = admin.state();
    let sitting = &state.sittings[&state.occupied[&T1]];
    for unit in sitting.units.values() {
        assert!((unit.taken_at.0 - now().0).abs() < 5_000, "{unit:?}");
    }
    let shown = waiter.look(|look| units_at(look, T1));
    assert_eq!(shown.len(), 1);
}

#[test]
fn times_are_right_with_the_waiter_behind() {
    times_are_right_on_both_phones(-FIVE_MINUTES);
}

#[test]
fn times_are_right_with_the_waiter_ahead() {
    times_are_right_on_both_phones(FIVE_MINUTES);
}
