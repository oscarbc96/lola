//! What sections, marching and serving need from the views.

use client::{ActResult, Action, views};
use domain::{Course, Release, Role, UnitState};

use crate::support::*;

fn add(phone: &Phone, course: Option<Course>, article: domain::ArticleId) {
    let added = phone.act(Action::DraftAdd {
        table: T1,
        article,
        choices: Vec::new(),
        removed: Vec::new(),
        note: String::new(),
    });
    assert_eq!(added, ActResult::Done);
    let unit = phone.look(|look| views::draft(look, T1).lines.last().unwrap().unit);
    let set = phone.act(Action::DraftSetCourse {
        table: T1,
        unit,
        course,
    });
    assert_eq!(set, ActResult::Done);
}

/// Each section of the review and whether sending sends it out at once.
fn goes_out(phone: &Phone) -> Vec<(Option<Course>, bool)> {
    phone
        .look(|look| views::review(look, T1))
        .sections
        .into_iter()
        .map(|section| (section.course, section.goes_out))
        .collect()
}

#[test]
fn the_review_says_which_sections_go_out_when_sent() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);

    add(&waiter, None, BEER);
    add(&waiter, Some(Course::Starters), STEAK);
    add(&waiter, Some(Course::Mains), STEAK);
    assert_eq!(
        goes_out(&waiter),
        [
            (None, true),
            (Some(Course::Starters), true),
            (Some(Course::Mains), false),
        ]
    );
    waiter.ok(Action::SendDraft {
        table: T1,
        release: Release::First,
    });
    waiter.idle();

    // Mains still wait at the table, so a dessert waits behind them.
    add(&waiter, Some(Course::Starters), STEAK);
    add(&waiter, Some(Course::Desserts), STEAK);
    assert_eq!(
        goes_out(&waiter),
        [
            (Some(Course::Starters), true),
            (Some(Course::Desserts), false),
        ]
    );
}

#[test]
fn a_unit_says_whether_it_moves_and_whether_cancelling_it_asks_first() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    let kitchen = Phone::new();
    kitchen
        .client
        .pair_with(&admin.pairing(Role::Kitchen), "Kitchen")
        .unwrap();
    kitchen.idle();

    let sent = waiter.send(T1, &[STEAK], Release::First);
    waiter.idle();
    let (sitting, unit) = (sent[0].sitting, sent[0].unit);
    let steak = || waiter.look(|look| units_at(look, T1)).remove(0);
    assert!(steak().can_move);
    assert!(!steak().confirm_cancel);

    eventually("the ticket reaches the kitchen", || {
        !kitchen
            .look(|look| views::station(look, domain::Station::Kitchen))
            .tickets
            .is_empty()
    });
    kitchen.ok(Action::Tap { sitting, unit });
    eventually("being cooked", || steak().state == UnitState::Preparing);
    assert!(steak().confirm_cancel);

    kitchen.ok(Action::Tap { sitting, unit });
    eventually("ready", || steak().state == UnitState::Ready);
    assert!(steak().confirm_cancel);

    waiter.ok(Action::MarkServed { sitting, unit });
    assert!(!steak().can_move);
}
