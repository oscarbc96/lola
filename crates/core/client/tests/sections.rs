//! What sections, marching and serving need from the views.

use std::collections::BTreeMap;

use client::{ActResult, Action, views};
use domain::{
    Allergen, Article, Cents, Command, Course, Presence, Release, Role, Station, UnitState,
};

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

/// The sections of table one, in the order they go out.
fn sections(phone: &Phone) -> Vec<views::SectionView> {
    phone.look(|look| views::table(look, T1).unwrap()).sections
}

/// Where the first unit of a section can go: each course and whether the
/// section is already there.
fn targets(phone: &Phone, section: usize) -> Vec<(Course, bool)> {
    sections(phone)[section].units[0]
        .targets
        .iter()
        .map(|target| (target.course, target.section.is_some()))
        .collect()
}

#[test]
fn only_an_order_that_has_not_left_stops_a_march() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    add(&waiter, Some(Course::Starters), STEAK);
    add(&waiter, Some(Course::Mains), STEAK);
    add(&waiter, Some(Course::Mains), STEAK);
    waiter.ok(Action::SendDraft {
        table: T1,
        release: Release::First,
    });
    waiter.idle();
    waiter.offline();

    let mains = || sections(&waiter).remove(1);
    let (sitting, section) = (mains().units[0].sitting, mains().id);
    assert!(mains().can_march);
    waiter.ok(Action::March { sitting, section });
    waiter.ok(Action::UndoMarch { sitting, section });
    assert!(mains().can_march);
    waiter.ok(Action::AddSection {
        sitting,
        course: Course::Extra,
    });
    let extra = sections(&waiter)
        .into_iter()
        .find(|section| section.course == Course::Extra)
        .unwrap()
        .id;
    waiter.ok(Action::MoveUnit {
        sitting,
        unit: mains().units[0].unit,
        section: Some(extra),
    });
    assert!(mains().can_march);

    // An order the server does not have stops it.
    add(&waiter, Some(Course::Desserts), STEAK);
    waiter.ok(Action::SendDraft {
        table: T1,
        release: Release::First,
    });
    assert!(!mains().can_march);
}

#[test]
fn a_section_that_has_gone_out_takes_nothing_to_wait() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    add(&waiter, Some(Course::Starters), STEAK);
    add(&waiter, Some(Course::Mains), STEAK);
    waiter.ok(Action::SendDraft {
        table: T1,
        release: Release::First,
    });
    waiter.idle();

    // Desserts are offered though none was ordered.
    assert_eq!(
        targets(&waiter, 0),
        [(Course::Mains, true), (Course::Desserts, false)]
    );
    assert_eq!(targets(&waiter, 1), [(Course::Desserts, false)]);
    let gone = |phone| -> Vec<bool> { sections(phone).iter().map(|found| found.gone).collect() };
    assert_eq!(gone(&waiter), [true, false]);

    let mains = sections(&waiter).remove(1);
    waiter.ok(Action::March {
        sitting: mains.units[0].sitting,
        section: mains.id,
    });
    assert_eq!(gone(&waiter), [true, true]);
    assert_eq!(targets(&waiter, 0), [(Course::Desserts, false)]);
}

#[test]
fn a_unit_names_what_clashes_with_the_table() {
    let house = House::new();
    let admin = house.admin();
    admin.ok(Action::Admin(Command::UpsertArticle(Article {
        id: STEAK,
        name: "Steak".to_owned(),
        category: "Meat".to_owned(),
        position: 1,
        price: Cents(500),
        station: Station::Kitchen,
        course: Some(Course::Mains),
        variations: Vec::new(),
        components: Vec::new(),
        reviewed: true,
        added_allergens: BTreeMap::from([(Allergen::Gluten, Presence::Contains)]),
        usual: false,
    })));
    admin.idle();
    let waiter = Phone::waiter(&admin, ANNA);
    let sent = waiter.send(T1, &[STEAK], Release::First);
    waiter.ok(Action::SetTableAllergies {
        sitting: sent[0].sitting,
        allergies: vec![Allergen::Gluten, Allergen::Milk],
        note: String::new(),
        seen: views::ShownAllergies::default(),
    });
    let unit = waiter.look(|look| units_at(look, T1)).remove(0);
    assert_eq!(unit.clash_allergens, [Allergen::Gluten]);
}

#[test]
fn an_empty_section_takes_a_dish_wherever_it_is() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    add(&waiter, Some(Course::Mains), STEAK);
    add(&waiter, Some(Course::Desserts), STEAK);
    waiter.ok(Action::SendDraft {
        table: T1,
        release: Release::First,
    });
    waiter.idle();
    let sitting = sections(&waiter)[0].units[0].sitting;
    waiter.ok(Action::AddSection {
        sitting,
        course: Course::Extra,
    });

    // Mains are out, desserts are next, and the empty extra sorts before them.
    let desserts = sections(&waiter)
        .iter()
        .position(|found| found.course == Course::Desserts)
        .unwrap();
    assert_eq!(targets(&waiter, desserts), [(Course::Extra, true)]);
}

#[test]
fn a_waiting_unit_can_join_the_last_section_that_went_out() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    add(&waiter, Some(Course::Starters), STEAK);
    add(&waiter, Some(Course::Mains), STEAK);
    waiter.ok(Action::SendDraft {
        table: T1,
        release: Release::Hold,
    });
    waiter.idle();
    let unit = |section: usize| sections(&waiter)[section].units[0].clone();

    // Nothing has gone out: there is nothing to join.
    assert_eq!(unit(0).send_now, None);
    assert_eq!(unit(1).send_now, None);

    let starters = sections(&waiter).remove(0);
    let sitting = starters.units[0].sitting;
    waiter.ok(Action::March {
        sitting,
        section: starters.id,
    });
    assert_eq!(unit(0).send_now, None);
    assert_eq!(unit(1).send_now, Some(starters.id));

    let steak = unit(1).unit;
    waiter.ok(Action::MoveUnit {
        sitting,
        unit: steak,
        section: unit(1).send_now,
    });
    let moved = sections(&waiter)
        .remove(0)
        .units
        .into_iter()
        .find(|found| found.unit == steak)
        .unwrap();
    assert_eq!(moved.state, UnitState::ToPrepare);
}
