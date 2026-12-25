//! A phone whose clock is off still agrees with the server about times.

use std::sync::atomic::Ordering::SeqCst;

use client::Action;
use domain::{Release, Role};

use crate::support::{ANNA, BEER, House, Phone, STEAK, T1, eventually, now};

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
    eventually("closed on the phone", || {
        waiter.look(|look| !look.state.occupied.contains_key(&T1))
    });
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
fn an_order_taken_before_the_table_closed_is_still_refused() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.skew.store(-FIVE_MINUTES, SeqCst);
    corrected(&waiter);
    let bar = bar_phone(&admin);
    waiter.send(T1, &[BEER], Release::First);
    waiter.idle();
    waiter.offline();
    waiter.order(T1, &[STEAK]);
    close_at_bar(&bar, &waiter);
    waiter.gate.open();
    waiter.idle();
    assert!(!admin.state().occupied.contains_key(&T1));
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
