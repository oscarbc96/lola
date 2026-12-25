//! The conflict table of spec section 6, a test per row.

use std::sync::Barrier;

use domain::{
    Allergen, Audience, Availability, Cents, Command, NoticeKind, Rejection, Release, SeenAllergy,
    SkipReason, Station, UnitState, bill,
};
use protocol::CommandOutcome;

use crate::support::*;

#[test]
fn of_two_payments_at_once_only_the_first_counts() {
    let server = Server::new();
    server.ok(steak(S1, 1));
    let payments = [
        server.envelope(PHONE, server.payment(S1, 1)),
        server.envelope(OTHER_PHONE, server.payment(S1, 2)),
    ];
    let (server, together) = (&server, &Barrier::new(2));
    let outcomes = std::thread::scope(|scope| {
        payments
            .map(|payment| {
                scope.spawn(move || {
                    together.wait();
                    server.submit(payment)
                })
            })
            .map(|thread| thread.join().unwrap())
    });
    let paid = outcomes
        .iter()
        .filter(|outcome| matches!(outcome, CommandOutcome::Accepted { .. }))
        .count();
    assert_eq!(paid, 1, "{outcomes:?}");
    assert!(outcomes.contains(&rejected(Rejection::AlreadyPaid)));
    assert_eq!(bill(&server.state(), S1).paid, Cents(500));
}

#[test]
fn a_queued_order_for_a_closed_table_is_not_applied() {
    let server = Server::new();
    server.ok(steak(S1, 1));
    let queued = server.envelope(OTHER_PHONE, steak(S1, 2));
    server.wait(MINUTE);
    server.close(S1);
    // New people are already there.
    server.ok(steak(S2, 3));

    let before = server.state();
    assert_eq!(server.submit(queued), rejected(Rejection::SittingClosed));
    assert_eq!(server.state(), before);
}

#[test]
fn a_queued_order_for_a_closed_table_can_open_it_again() {
    let server = Server::new();
    server.ok(steak(S1, 1));
    let queued = server.envelope(OTHER_PHONE, steak(S1, 2));
    server.close(S1);
    assert_eq!(server.submit(queued), rejected(Rejection::SittingClosed));
    server.wait(MINUTE);
    // The waiter chooses to open the table with it.
    server.ok(steak(S2, 2));
    assert_eq!(server.state().occupied[&T1], S2);
}

#[test]
fn a_queued_article_that_sold_out_stays_out_and_the_rest_gets_in() {
    let server = Server::new();
    let lines = [(1, STEAK), (2, BEER)];
    let queued = server.envelope(PHONE, order(S1, &lines, Release::All));
    let sold_out = Command::SetSoldOut {
        article: STEAK,
        availability: Availability::SoldOut,
    };
    let outcome = server.run_from(OTHER_PHONE, sold_out);
    assert!(matches!(outcome, CommandOutcome::Accepted { .. }));

    let outcome = server.submit(queued);
    assert!(matches!(outcome, CommandOutcome::Accepted { .. }));
    let state = server.state();
    let sent: Vec<_> = state.sittings[&S1].units.keys().copied().collect();
    assert_eq!(sent, [unit(2)]);
    let [notice] = state.notices.as_slice() else {
        panic!("{:?}", state.notices);
    };
    assert_eq!(notice.audience, Audience::Device(PHONE));
    let NoticeKind::LinesSkipped { lines } = &notice.kind else {
        panic!("{notice:?}");
    };
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].line.unit, unit(1));
    assert_eq!(lines[0].reason, SkipReason::SoldOut);
}

#[test]
fn a_queued_order_keeps_the_price_the_waiter_saw() {
    let server = Server::new();
    let queued = server.envelope(PHONE, steak(S1, 1));
    server.ok(article(STEAK, 900));
    let outcome = server.submit(queued);
    assert!(matches!(outcome, CommandOutcome::Accepted { .. }));
    assert_eq!(bill(&server.state(), S1).total, Cents(500));
}

#[test]
fn marching_a_section_already_marched_does_nothing() {
    let server = Server::new();
    server.ok(order(S1, &[(1, STEAK)], Release::Hold));
    let march = Command::March {
        sitting: S1,
        section: MAINS,
    };
    server.ok(march.clone());
    let (seq, state) = (server.seq(), server.state());
    assert_eq!(
        server.run_from(OTHER_PHONE, march),
        CommandOutcome::Accepted { seq }
    );
    assert_eq!(server.seq(), seq);
    assert_eq!(server.state(), state);
}

#[test]
fn cancelling_a_dish_being_prepared_is_accepted_and_the_kitchen_is_told() {
    let server = Server::new();
    server.ok(steak(S1, 1));
    server.ok(Command::SetUnitState {
        sitting: S1,
        unit: unit(1),
        state: UnitState::Preparing,
    });
    server.ok(Command::CancelUnit {
        sitting: S1,
        unit: unit(1),
    });
    let state = server.state();
    assert_eq!(
        state.sittings[&S1].units[&unit(1)].state,
        UnitState::Cancelled
    );
    let [notice] = state.notices.as_slice() else {
        panic!("{:?}", state.notices);
    };
    assert_eq!(notice.audience, Audience::Station(Station::Kitchen));
    assert_eq!(notice.kind, NoticeKind::UnitCancelled { unit: unit(1) });
}

#[test]
fn two_changes_of_the_allergies_never_erase_each_other() {
    use Allergen::{Eggs, Milk, Nuts};
    let server = Server::new();
    server.ok(steak(S1, 1));
    let change = |added: &[Allergen], removed: &[SeenAllergy]| Command::SetTableAllergies {
        sitting: S1,
        added: added.to_vec(),
        removed: removed.to_vec(),
        note: None,
    };
    let known = || -> Vec<Allergen> {
        let state = server.state();
        state
            .sitting(S1)
            .unwrap()
            .allergies
            .iter()
            .copied()
            .collect()
    };
    // Each phone wrote its own without seeing the other's.
    let offline = server.envelope(OTHER_PHONE, change(&[Milk], &[]));
    server.ok(change(&[Nuts], &[]));
    let first = server.submit(offline.clone());
    assert!(matches!(first, CommandOutcome::Accepted { .. }));
    assert_eq!(known(), [Milk, Nuts]);

    let state = server.state();
    let marks = &state.sitting(S1).unwrap().allergy_marks;
    let nuts = SeenAllergy {
        allergen: Nuts,
        added_by: marks.get(&Nuts).copied(),
    };
    let removal = server.envelope(OTHER_PHONE, change(&[], &[nuts]));
    server.ok(change(&[Eggs], &[]));
    let removed = server.submit(removal.clone());
    assert_eq!(known(), [Eggs, Milk]);

    // Sent again after the answer got lost.
    let before = server.state();
    assert_eq!(server.submit(offline), first);
    assert_eq!(server.submit(removal), removed);
    assert_eq!(server.state(), before);
}
