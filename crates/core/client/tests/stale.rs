//! An order written and not sent is only for the people it was written for.

use client::{ActResult, Action, Refusal, views};
use domain::{Release, SittingId, TableId};
use serde_json::Value;

use crate::support::{ANNA, BEER, BERTA, House, Phone, STEAK, T1, T2, eventually};

fn write(phone: &Phone, table: TableId) {
    let add = Action::DraftAdd {
        table,
        article: BEER,
        choices: Vec::new(),
        removed: Vec::new(),
        note: String::new(),
    };
    assert_eq!(phone.act(add), ActResult::Done);
}

fn written(phone: &Phone, table: TableId) -> usize {
    phone.look(|look| views::draft(look, table).lines.len())
}

fn send(phone: &Phone, table: TableId) -> ActResult {
    phone.act(Action::SendDraft {
        table,
        release: Release::First,
    })
}

fn asked(phone: &Phone, table: TableId) {
    let lines = written(phone, table);
    assert_eq!(
        send(phone, table),
        ActResult::Refused(Refusal::TableChanged)
    );
    assert_eq!(written(phone, table), lines, "the draft stays");
}

fn sent(phone: &Phone, table: TableId) {
    let result = send(phone, table);
    assert!(matches!(result, ActResult::Queued(_)), "{result:?}");
}

fn open_at(phone: &Phone, table: TableId) -> Option<SittingId> {
    phone.look(|look| look.state.occupied.get(&table).copied())
}

fn seen(phone: &Phone, table: TableId, sitting: Option<SittingId>) {
    eventually("the table as it is", || open_at(phone, table) == sitting);
}

/// The house with two waiters.
fn two() -> (House, Phone, Phone) {
    let house = House::new();
    let admin = house.admin();
    let first = Phone::waiter(&admin, ANNA);
    let second = Phone::waiter(&admin, BERTA);
    (house, first, second)
}

/// `phone` seats people at table 1; `other` sees them.
fn seated(phone: &Phone, other: &Phone) -> SittingId {
    let sitting = phone.send(T1, &[STEAK], Release::First)[0].sitting;
    phone.idle();
    seen(other, T1, Some(sitting));
    sitting
}

fn leaves(phone: &Phone, other: &Phone, sitting: SittingId) {
    phone.ok(Action::Charge { sitting });
    phone.idle();
    seen(other, T1, None);
}

#[test]
fn an_order_for_people_who_left_is_asked_about() {
    let (_house, first, second) = two();
    let sitting = seated(&first, &second);
    write(&second, T1);
    leaves(&first, &second, sitting);
    asked(&second, T1);
    // Nor after closing the app.
    let second = second.reopen();
    second.idle();
    asked(&second, T1);

    let next = seated(&first, &second);
    asked(&second, T1);
    assert_eq!(second.act(Action::DraftKeep { table: T1 }), ActResult::Done);
    assert_eq!(open_at(&second, T1), Some(next));
    sent(&second, T1);
}

#[test]
fn it_is_asked_and_answered_without_the_server() {
    let (_house, first, second) = two();
    let sitting = seated(&first, &second);
    write(&second, T1);
    leaves(&first, &second, sitting);
    second.offline();
    asked(&second, T1);
    assert_eq!(second.act(Action::DraftKeep { table: T1 }), ActResult::Done);
    sent(&second, T1);
}

#[test]
fn the_same_people_get_it_without_a_question() {
    let (_house, first, second) = two();
    let sitting = seated(&first, &second);
    write(&second, T1);
    // Closed by mistake and opened again.
    leaves(&first, &second, sitting);
    first.ok(Action::ReopenSitting { sitting });
    first.idle();
    seen(&second, T1, Some(sitting));
    sent(&second, T1);
}

#[test]
fn two_waiters_start_at_a_free_table() {
    let (_house, first, second) = two();
    write(&second, T1);
    seated(&first, &second);
    sent(&second, T1);
}

#[test]
fn a_free_table_that_was_used_in_between_is_asked_about() {
    let (_house, first, second) = two();
    write(&second, T1);
    let sitting = seated(&first, &second);
    leaves(&first, &second, sitting);
    asked(&second, T1);
}

#[test]
fn people_seated_and_gone_while_the_phone_was_away() {
    let (_house, first, second) = two();
    write(&second, T1);
    second.offline();
    let sitting = first.send(T1, &[STEAK], Release::First)[0].sitting;
    first.idle();
    first.ok(Action::Charge { sitting });
    first.idle();
    second.gate.open();
    eventually("all of it", || {
        second
            .state()
            .sittings
            .get(&sitting)
            .is_some_and(|found| found.closed_at.is_some())
    });
    asked(&second, T1);
}

#[test]
fn an_order_follows_a_table_moved_from_the_same_phone() {
    let (_house, first, second) = two();
    write(&second, T1);
    let sitting = seated(&first, &second);
    second.ok(Action::MoveSitting { sitting, table: T2 });
    second.idle();
    sent(&second, T2);
}

#[test]
fn people_who_moved_away_are_not_followed_by_somebody_else() {
    let (_house, first, second) = two();
    let sitting = seated(&first, &second);
    write(&second, T1);
    first.ok(Action::MoveSitting { sitting, table: T2 });
    first.idle();
    seen(&second, T1, None);
    asked(&second, T1);
}

#[test]
fn a_quick_charge_drops_the_order_of_this_phone() {
    let (_house, first, _second) = two();
    let sitting = first.send(T1, &[STEAK], Release::First)[0].sitting;
    first.idle();
    let unsent = |phone: &Phone| phone.look(|look| views::pending(look).tables[0].unsent);
    assert!(!unsent(&first));
    write(&first, T1);
    assert!(unsent(&first));
    first.ok(Action::Charge { sitting });
    assert_eq!(written(&first, T1), 0);
    first.idle();
    assert_eq!(written(&first.reopen(), T1), 0);
}

/// A draft saved before drafts said who they were for.
fn made_old(phone: Phone) -> Phone {
    let path = phone.dir().join("client.db");
    let database = rusqlite::Connection::open(path).unwrap();
    let text: String = database
        .query_row("SELECT draft FROM drafts", [], |row| row.get(0))
        .unwrap();
    let mut saved: Value = serde_json::from_str(&text).unwrap();
    saved[1].as_object_mut().unwrap().remove("started");
    database
        .execute("UPDATE drafts SET draft = ?1", [saved.to_string()])
        .unwrap();
    drop(database);
    phone.reopen()
}

#[test]
fn an_old_draft_is_asked_about_only_if_the_table_was_closed_since() {
    let (_house, first, second) = two();
    let sitting = seated(&first, &second);
    write(&second, T1);
    let second = made_old(second);
    second.idle();
    sent(&second, T1);
    second.idle();

    write(&second, T1);
    let second = made_old(second);
    second.idle();
    seen(&first, T1, Some(sitting));
    leaves(&first, &second, sitting);
    asked(&second, T1);
}
