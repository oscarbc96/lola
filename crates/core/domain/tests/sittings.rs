//! Which people an order belongs to: spec sections 6 and 17.

use domain::{
    Allergen, Audience, Command, Event, NoticeKind, Rejection, Release, SittingId, State, TableId,
    Timestamp, UnitState::*,
};

use crate::support::*;

fn soup(table: TableId, sitting: SittingId, n: u128) -> Command {
    order(
        table,
        sitting,
        vec![line(n, SOUP, Some(STARTERS))],
        Release::First,
    )
}

fn relocate(table: TableId) -> Command {
    Command::MoveSitting { sitting: S1, table }
}

#[test]
fn the_first_order_opens_the_table() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    assert_eq!(house.state.occupied[&T1], S1);
    assert_eq!(house.sitting().table, T1);
}

/// What was saved before the bill kept among how many it is split.
#[test]
fn a_table_saved_without_its_people_still_opens() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    let saved = serde_json::to_string(&house.state).unwrap();
    assert!(!saved.contains("people"), "{saved}");
    let opened: State = serde_json::from_str(&saved).unwrap();
    assert_eq!(opened.sittings[&S1].people, None);
    assert_eq!(opened, house.state);
}

#[test]
fn two_phones_on_a_free_table_share_the_first_sitting() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.device = OTHER_PHONE;
    house.ok(soup(T1, S2, 2));
    assert_eq!(house.state.sittings.len(), 1);
    assert_eq!(house.states(), [ToPrepare, ToPrepare]);
    for phone in [PHONE, OTHER_PHONE] {
        assert_eq!(
            house.notices(Audience::Device(phone)),
            [NoticeKind::OrdersMerged]
        );
    }
    // The second phone goes on with the name it knows, without more notices.
    house.ok(soup(T1, S2, 3));
    assert_eq!(house.sitting().units.len(), 3);
    assert_eq!(house.state.notices.len(), 2);
}

#[test]
fn an_order_for_a_closed_sitting_never_reaches_the_next_one() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.close(S1);
    assert_eq!(house.refused(soup(T1, S1, 2)), Rejection::SittingClosed);
    house.now += 1_000;
    house.ok(soup(T1, S2, 3));
    assert_eq!(house.refused(soup(T1, S1, 2)), Rejection::SittingClosed);
    assert_eq!(house.state.sittings[&S2].units.len(), 1);
}

#[test]
fn an_order_taken_before_the_table_was_freed_is_for_the_people_who_left() {
    let mut house = House::new();
    let taken_at = house.now;
    house.now += 1_000;
    house.ok(soup(T1, S1, 1));
    house.now += 1_000;
    house.close(S1);
    let late = SittingId(uuid::Uuid::from_u128(9));
    // Both with the table free and with new people in it.
    house.taken_at = Some(taken_at);
    assert_eq!(house.refused(soup(T1, late, 2)), Rejection::SittingClosed);
    house.taken_at = None;
    house.now += 1_000;
    house.ok(soup(T1, S2, 3));
    house.taken_at = Some(taken_at);
    assert_eq!(house.refused(soup(T1, late, 2)), Rejection::SittingClosed);
    assert_eq!(house.state.sittings[&S2].units.len(), 1);
}

/// What the phone did at `taken_at` reaches the server at `house.now`.
fn late(house: &mut House, taken_at: i64, command: Command) {
    house.taken_at = Some(taken_at);
    house.ok(command);
    house.taken_at = None;
}

fn pay_all(house: &mut House) {
    house.pay_equal(1).expect("the rest can be charged");
}

#[test]
fn a_close_that_arrives_late_counts_from_when_it_was_taken() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.now += 1_000;
    pay_all(&mut house);
    house.now += 60_000;
    let taken_at = house.now - 30_000;
    late(&mut house, taken_at, Command::CloseSitting { sitting: S1 });
    assert_eq!(house.sitting().closed_at, Some(Timestamp(taken_at)));
    // The next people, taken in the same millisecond.
    late(&mut house, taken_at, soup(T1, S2, 2));
    assert_eq!(house.state.sittings[&S2].units.len(), 1);
}

#[test]
fn a_payment_and_a_new_sitting_keep_when_they_were_taken() {
    let mut house = House::new();
    let taken_at = house.now;
    house.now += 60_000;
    late(&mut house, taken_at, soup(T1, S1, 1));
    assert_eq!(house.sitting().opened_at, Timestamp(taken_at));
    house.taken_at = Some(taken_at);
    pay_all(&mut house);
    let paid_at: Vec<_> = house.sitting().payments.values().map(|p| p.at).collect();
    assert_eq!(paid_at, [Timestamp(taken_at)]);
}

#[test]
fn a_close_is_never_before_the_last_thing_of_the_sitting_nor_after_now() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.now += 1_000;
    let paid = house.now;
    pay_all(&mut house);
    house.now += 1_000;
    late(
        &mut house,
        paid - 500,
        Command::CloseSitting { sitting: S1 },
    );
    assert_eq!(house.sitting().closed_at, Some(Timestamp(paid)));

    house.ok(Command::ReopenSitting { sitting: S1 });
    let now = house.now;
    late(
        &mut house,
        now + 60_000,
        Command::CloseSitting { sitting: S1 },
    );
    assert_eq!(house.sitting().closed_at, Some(Timestamp(now)));
}

#[test]
fn a_move_that_arrives_late_frees_the_table_when_it_was_taken() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.now += 60_000;
    let taken_at = house.now - 30_000;
    late(&mut house, taken_at, relocate(T2));
    late(&mut house, taken_at, soup(T1, S2, 2));
    assert_eq!(house.state.sittings[&S2].units.len(), 1);
}

#[test]
fn a_late_move_never_takes_the_mark_of_a_table_back() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.now += 1_000;
    let before = house.now;
    house.now += 1_000;
    house.ok(soup(T2, S2, 2));
    house.close(S2);
    let freed = house.now;
    house.now += 1_000;
    late(&mut house, before, relocate(T2));
    house.now += 1_000;
    late(
        &mut house,
        before,
        Command::MoveSitting {
            sitting: S1,
            table: T1,
        },
    );
    assert_eq!(house.state.freed_at[&T2], Timestamp(freed));
}

#[test]
fn nothing_changes_in_a_closed_sitting() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.close(S1);
    let march = Command::March {
        sitting: S1,
        section: STARTERS,
    };
    assert_eq!(house.refused(march), Rejection::SittingClosed);
    assert_eq!(house.serve(1), Err(Rejection::SittingClosed));
    assert_eq!(house.refused(relocate(T2)), Rejection::SittingClosed);
}

#[test]
fn a_whole_sitting_moves_to_a_free_table() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    let before = house.sitting().units.clone();
    house.ok(relocate(T2));
    assert_eq!(house.sitting().table, T2);
    assert_eq!(house.sitting().units, before);
    assert_eq!(house.state.occupied.get(&T1), None);
    assert_eq!(house.ok(relocate(T2)), []);
    // An order in the queue follows them.
    house.ok(soup(T1, S1, 2));
    assert_eq!(house.sitting().units.len(), 2);
    assert_eq!(house.state.occupied.len(), 1);
}

#[test]
fn a_sitting_cannot_move_to_an_occupied_or_unknown_table() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.ok(soup(T2, S2, 2));
    assert_eq!(house.refused(relocate(T2)), Rejection::TableOccupied);
    let nowhere = TableId(uuid::Uuid::from_u128(99));
    assert_eq!(house.refused(relocate(nowhere)), Rejection::UnknownTable);
}

#[test]
fn the_bar_table_takes_orders() {
    let mut house = House::new();
    house.ok(order(
        COUNTER,
        S1,
        vec![line(1, BEER, None)],
        Release::First,
    ));
    let table = &house.state.tables[&house.sitting().table];
    assert_eq!(table.kind, domain::TableKind::Bar);
}

#[test]
fn an_occupied_table_cannot_be_removed() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    assert_eq!(
        house.refused(Command::RemoveTable(T1)),
        Rejection::TableOccupied
    );
    house.ok(Command::RemoveTable(T2));
    assert_eq!(house.refused(soup(T2, S2, 2)), Rejection::UnknownTable);
}

#[test]
fn a_unit_is_never_ordered_twice() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    let again = Rejection::DuplicateUnit(unit(1));
    assert_eq!(house.refused(soup(T1, S1, 1)), again);
    assert_eq!(house.refused(soup(T2, S2, 1)), again);
    let twice = vec![line(2, BEER, None), line(2, BEER, None)];
    assert_eq!(
        house.refused(order(T1, S1, twice, Release::First)),
        Rejection::DuplicateUnit(unit(2))
    );
}

#[test]
fn an_order_without_lines_is_refused() {
    let mut house = House::new();
    assert_eq!(
        house.refused(order(T1, S1, Vec::new(), Release::First)),
        Rejection::EmptyOrder
    );
}

#[test]
fn allergies_in_an_order_are_added_never_dropped() {
    let mut house = House::new();
    for (n, allergy) in [(1, Allergen::Milk), (2, Allergen::Nuts)] {
        let mut command = soup(T1, S1, n);
        if let Command::SendOrder { allergies, .. } = &mut command {
            allergies.push(allergy);
        }
        house.ok(command);
    }
    let known: Vec<_> = house.sitting().allergies.iter().copied().collect();
    assert_eq!(known, [Allergen::Milk, Allergen::Nuts]);
}

#[test]
fn events_for_unknown_things_are_ignored() {
    let mut house = House::new();
    let before = house.state.clone();
    house.apply(Event::SittingMoved {
        sitting: S1,
        table: T2,
        at: domain::Timestamp(0),
    });
    house.apply(Event::UnitCancelled {
        sitting: S1,
        unit: unit(1),
    });
    assert_eq!(house.state, before);
}

#[test]
fn after_reopening_an_order_from_before_the_close_joins_the_same_people() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    house.now += 10_000;
    let before = house.now;
    house.now += 10_000;
    house.close(S1);
    house.taken_at = Some(before);
    assert_eq!(house.refused(soup(T1, S2, 2)), Rejection::SittingClosed);

    house.taken_at = None;
    house.ok(Command::ReopenSitting { sitting: S1 });
    house.taken_at = Some(before);
    house.ok(soup(T1, S2, 2));
    assert_eq!(house.sitting().units.len(), 2);
}

#[test]
fn after_reopening_an_order_for_the_people_before_is_still_refused() {
    let mut house = House::new();
    house.ok(soup(T1, S1, 1));
    let before = house.now;
    house.now += 10_000;
    house.close(S1);
    house.now += 10_000;
    house.ok(soup(T1, S2, 2));
    house.close(S2);
    house.ok(Command::ReopenSitting { sitting: S2 });
    house.taken_at = Some(before);
    let late = SittingId(uuid::Uuid::from_u128(3));
    assert_eq!(house.refused(soup(T1, late, 3)), Rejection::SittingClosed);
}
