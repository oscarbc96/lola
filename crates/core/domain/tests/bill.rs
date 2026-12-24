//! Spec section 8, "Compte i cobrament".

use domain::{
    Cents, Command, Event, ItemShare, LineItem, OrderLine, PaymentId, Rejection, Release, Split,
    Station, UnitState, bill,
};
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::*;

fn costing(n: u128, cents: i64) -> OrderLine {
    let mut line = line(n, BEER, None);
    if let LineItem::Article { price, .. } = &mut line.item {
        *price = Cents(cents);
    }
    line
}

/// A drink off the menu: out at once, so it can be served.
fn drink(n: u128, cents: i64) -> OrderLine {
    let mut line = special(n, Station::Bar, Some(Cents(cents)));
    line.section = None;
    line
}

fn due(house: &House) -> i64 {
    bill(&house.state, S1).due.0
}

fn amounts(house: &House) -> Vec<i64> {
    let mut payments: Vec<_> = house.sitting().payments.values().collect();
    payments.sort_by_key(|payment| payment.id);
    payments.iter().map(|payment| payment.amount.0).collect()
}

fn close() -> Command {
    Command::CloseSitting { sitting: S1 }
}

fn reopen() -> Command {
    Command::ReopenSitting { sitting: S1 }
}

fn undo(n: u128) -> Command {
    Command::UndoPayment {
        sitting: S1,
        payment: PaymentId(Uuid::from_u128(n)),
    }
}

fn price(n: u128, cents: i64) -> Command {
    Command::SetSpecialPrice {
        sitting: S1,
        unit: unit(n),
        price: Cents(cents),
    }
}

fn strike(n: u128) -> Command {
    Command::RemoveServed {
        sitting: S1,
        unit: unit(n),
    }
}

#[test]
fn leftover_cents_go_first() {
    let mut house = House::with(vec![costing(1, 1001)]);
    for parts in [3, 2, 1] {
        house.pay_equal(parts).unwrap();
    }
    assert_eq!(amounts(&house), [334, 334, 333]);

    let mut house = House::with(vec![costing(1, 1001)]);
    for _ in 0..3 {
        house.pay_items(&[(1, 1, 3)]).unwrap();
    }
    assert_eq!(amounts(&house), [334, 334, 333]);
}

#[test]
fn a_bottle_is_shared_by_four() {
    let mut house = House::with(vec![costing(1, 1802), costing(2, 200)]);
    house.pay_items(&[(1, 1, 4), (2, 1, 1)]).unwrap();
    house.pay_items(&[(1, 3, 4)]).unwrap();
    assert_eq!(amounts(&house), [651, 1351]);
    assert_eq!(due(&house), 0);
    let lines = bill(&house.state, S1).lines;
    assert!(lines.iter().all(|line| line.shares_paid == line.shares));
}

#[test]
fn shares_cannot_be_overpaid_or_redivided() {
    let mut house = House::with(vec![costing(1, 1000), costing(2, 1000)]);
    house.pay_items(&[(1, 1, 2)]).unwrap();
    assert_eq!(house.pay_items(&[(1, 2, 2)]), Err(Rejection::AlreadyPaid));
    assert_eq!(house.pay_items(&[(1, 1, 3)]), Err(Rejection::BadShare));
    assert_eq!(house.pay_items(&[(2, 0, 1)]), Err(Rejection::BadShare));
    assert_eq!(house.pay_items(&[(2, 1, 0)]), Err(Rejection::BadShare));
    assert_eq!(house.pay_items(&[]), Err(Rejection::BadShare));
    assert_eq!(
        house.pay_items(&[(2, 1, 2), (2, 1, 2)]),
        Err(Rejection::BadShare)
    );
    assert_eq!(house.pay_items(&[(9, 1, 1)]), Err(Rejection::UnknownUnit));
    assert_eq!(house.pay_equal(0), Err(Rejection::BadShare));
}

#[test]
fn an_undone_share_keeps_the_sum_right() {
    let mut house = House::with(vec![costing(1, 1001)]);
    house.pay_items(&[(1, 1, 2)]).unwrap();
    house.pay_items(&[(1, 1, 2)]).unwrap();
    house.ok(undo(1));
    house.pay_items(&[(1, 1, 2)]).unwrap();
    assert_eq!(due(&house), 0);
    assert_eq!(house.ok(undo(1)), []);
}

#[test]
fn paid_parts_do_not_change_when_adding() {
    let mut house = House::with(vec![costing(1, 900)]);
    house.pay_equal(3).unwrap();
    house.send(vec![costing(2, 201)]);
    assert_eq!(due(&house), 801);
    house.pay_equal(2).unwrap();
    house.pay_equal(1).unwrap();
    assert_eq!(amounts(&house), [300, 401, 400]);
}

#[test]
fn the_split_changes_halfway() {
    // Own dish first, the rest divided.
    let mut house = House::with(vec![costing(1, 800), costing(2, 200)]);
    house.pay_items(&[(2, 1, 1)]).unwrap();
    house.pay_equal(2).unwrap();
    house.pay_equal(1).unwrap();
    assert_eq!(amounts(&house), [200, 400, 400]);

    // A part first, then a dish that costs more than what is left.
    let mut house = House::with(vec![costing(1, 800), costing(2, 200)]);
    house.pay_equal(2).unwrap();
    house.pay_items(&[(1, 1, 1)]).unwrap();
    assert_eq!(amounts(&house), [500, 500]);
    assert_eq!(due(&house), 0);
    assert_eq!(house.pay_items(&[(2, 1, 1)]), Err(Rejection::NothingDue));
    assert_eq!(house.pay_equal(1), Err(Rejection::NothingDue));
    house.ok(close());
}

#[test]
fn second_payment_is_already_paid() {
    let mut house = House::with(vec![costing(1, 1000)]);
    // Both phones saw the same bill.
    let pay = |n: u128| Command::Pay {
        sitting: S1,
        payment: PaymentId(Uuid::from_u128(n)),
        split: Split::Equal { parts: 2 },
        amount: Cents(500),
        due: Cents(1000),
    };
    house.ok(pay(1));
    house.device = OTHER_PHONE;
    assert_eq!(house.refused(pay(2)), Rejection::AlreadyPaid);
    assert_eq!(house.refused(pay(1)), Rejection::AlreadyPaid);
    assert_eq!(due(&house), 500);
}

#[test]
fn a_bill_that_grew_has_to_be_read_again() {
    let mut house = House::with(vec![costing(1, 1000)]);
    let pay = |amount, due| Command::Pay {
        sitting: S1,
        payment: PaymentId(Uuid::from_u128(1)),
        split: Split::Equal { parts: 1 },
        amount: Cents(amount),
        due: Cents(due),
    };
    house.send(vec![costing(2, 100)]);
    assert_eq!(house.refused(pay(1000, 1000)), Rejection::BillChanged);
    assert_eq!(house.refused(pay(1000, 1100)), Rejection::BillChanged);
}

#[test]
fn special_without_price_blocks_payment() {
    let mut house = House::with(vec![costing(1, 500), special(2, Station::Kitchen, None)]);
    let missing = Rejection::MissingPrice(unit(2));
    assert_eq!(house.pay_equal(1), Err(missing));
    assert_eq!(house.pay_items(&[(1, 1, 1)]), Err(missing));
    assert_eq!(house.refused(close()), missing);
    house.ok(price(2, 300));
    assert_eq!(due(&house), 800);
    assert_eq!(house.ok(price(2, 300)), []);
    house.pay_equal(1).unwrap();
    house.ok(close());
}

#[test]
fn zero_price_is_on_the_house() {
    let mut house = House::with(vec![special(1, Station::Kitchen, Some(Cents(0)))]);
    assert_eq!(due(&house), 0);
    house.ok(close());

    let mut house = House::with(vec![special(1, Station::Kitchen, None)]);
    house.ok(price(1, 0));
    house.ok(close());
}

#[test]
fn only_special_orders_get_a_price() {
    let mut house = House::with(vec![costing(1, 500), special(2, Station::Kitchen, None)]);
    assert_eq!(house.refused(price(1, 100)), Rejection::NotSpecial(unit(1)));
    assert_eq!(
        house.refused(price(2, -1)),
        Rejection::NegativePrice(unit(2))
    );
    house.cancel(2);
    assert_eq!(house.refused(price(2, 100)), Rejection::UnitCancelled);
}

#[test]
fn paid_unit_needs_undo_before_removal() {
    let mut house = House::with(vec![drink(1, 500), costing(2, 500)]);
    house.tap(1, 1);
    house.serve(1).unwrap();
    house.pay_items(&[(1, 1, 2)]).unwrap();
    house.pay_items(&[(2, 1, 1)]).unwrap();
    assert_eq!(house.refused(strike(1)), Rejection::UnitPaid);
    assert_eq!(house.refused(price(1, 100)), Rejection::UnitPaid);
    let cancel = Command::CancelUnit {
        sitting: S1,
        unit: unit(2),
    };
    assert_eq!(house.refused(cancel.clone()), Rejection::UnitPaid);
    house.ok(undo(1));
    house.ok(undo(2));
    house.ok(strike(1));
    house.ok(cancel);
    assert_eq!(due(&house), 0);
}

#[test]
fn equal_parts_already_paid_cannot_be_left_uncovered() {
    let mut house = House::with(vec![costing(1, 600), costing(2, 400)]);
    house.pay_equal(2).unwrap();
    // 400 left would not cover the 500 already charged.
    let cancel = |n| Command::CancelUnit {
        sitting: S1,
        unit: unit(n),
    };
    assert_eq!(house.refused(cancel(1)), Rejection::UnitPaid);
    house.ok(cancel(2));
    assert_eq!(due(&house), 100);
    house.ok(undo(1));
    house.ok(cancel(1));
    assert_eq!(due(&house), 0);
}

#[test]
fn equal_parts_also_hold_a_special_price_and_a_served_unit() {
    let mut house = House::with(vec![drink(1, 1000)]);
    house.tap(1, 1);
    house.serve(1).unwrap();
    house.pay_equal(2).unwrap();
    assert_eq!(house.refused(price(1, 499)), Rejection::UnitPaid);
    assert_eq!(house.refused(strike(1)), Rejection::UnitPaid);
    house.ok(price(1, 500));
    assert_eq!(due(&house), 0);
}

#[test]
fn a_served_unit_leaves_the_bill_and_says_who_took_it_off() {
    let mut house = House::with(vec![costing(1, 500), costing(2, 300)]);
    assert_eq!(
        house.refused(strike(1)),
        Rejection::InvalidTransition {
            from: UnitState::ToPrepare,
            to: UnitState::Cancelled
        }
    );
    house.tap(1, 1);
    house.serve(1).unwrap();
    house.ok(strike(1));
    assert_eq!(house.unit(1).state, UnitState::Cancelled);
    let taken_off = house.unit(1).taken_off.expect("it says who");
    assert_eq!(taken_off.staff, Some(WAITER));
    assert_eq!(taken_off.at.0, house.now);
    assert_eq!(due(&house), 300);
    assert_eq!(house.ok(strike(1)), []);
}

#[test]
fn a_sitting_closes_only_at_zero() {
    let mut house = House::with(vec![costing(1, 500)]);
    assert_eq!(house.refused(close()), Rejection::NotSettled);
    house.pay_equal(1).unwrap();
    // Unserved dishes do not stop it: the screen asks first.
    house.ok(close());
    assert_eq!(house.state.occupied.get(&T1), None);
    assert_eq!(house.ok(close()), []);
    assert_eq!(house.pay_equal(1), Err(Rejection::SittingClosed));
    assert_eq!(house.refused(undo(1)), Rejection::SittingClosed);
}

#[test]
fn an_empty_sitting_can_be_closed() {
    let mut house = House::new();
    house.ok(Command::SetSoldOut {
        article: BEER,
        availability: domain::Availability::SoldOut,
    });
    house.send(vec![costing(1, 500)]);
    assert!(house.sitting().units.is_empty());
    assert!(house.state.occupied.contains_key(&T1));
    house.ok(close());
    assert!(house.state.occupied.is_empty());
}

#[test]
fn a_sitting_reopens_until_the_table_is_used_again() {
    let mut house = House::with(vec![costing(1, 500)]);
    assert_eq!(house.ok(reopen()), []);
    house.pay_equal(1).unwrap();
    house.now += 1_000;
    house.ok(close());
    house.ok(reopen());
    assert_eq!(house.state.occupied[&T1], S1);
    assert_eq!(house.sitting().closed_at, None);
    // The payment can be undone again.
    house.ok(undo(1));
    house.pay_equal(1).unwrap();

    house.now += 1_000;
    house.ok(close());
    house.now += 1_000;
    house.ok(order(T1, S2, vec![costing(2, 100)], Release::First));
    assert_eq!(house.refused(reopen()), Rejection::TableOccupied);
    house.ok(Command::MoveSitting {
        sitting: S2,
        table: T2,
    });
    assert_eq!(house.refused(reopen()), Rejection::TableReused);
}

#[test]
fn a_removed_table_cannot_be_reopened() {
    let mut house = House::with(vec![costing(1, 500)]);
    house.pay_equal(1).unwrap();
    house.ok(close());
    house.ok(Command::RemoveTable(T1));
    assert_eq!(house.refused(reopen()), Rejection::UnknownTable);
}

#[test]
fn an_unknown_sitting_has_an_empty_bill() {
    let house = House::new();
    assert_eq!(bill(&house.state, S1), domain::Bill::default());
    let mut house = House::new();
    assert_eq!(house.refused(close()), Rejection::UnknownSitting);
}

#[derive(Clone, Copy, Debug)]
enum Way {
    Items,
    Equal,
    Mixed,
}

#[derive(Clone, Debug)]
struct Turn {
    pick: prop::sample::Index,
    shares: u32,
    of: u32,
    parts: u32,
    equal: bool,
    undo: bool,
}

fn turn() -> impl Strategy<Value = Turn> {
    (
        any::<prop::sample::Index>(),
        1..5u32,
        1..5u32,
        1..6u32,
        any::<bool>(),
        prop::bool::weighted(0.15),
    )
        .prop_map(|(pick, shares, of, parts, equal, undo)| Turn {
            pick,
            shares,
            of,
            parts,
            equal,
            undo,
        })
}

/// Pays some shares of one line that still has some left.
fn pay_a_line(house: &mut House, turn: &Turn) {
    let open: Vec<_> = bill(&house.state, S1)
        .lines
        .into_iter()
        .filter(|line| line.shares_paid < line.shares)
        .collect();
    if open.is_empty() {
        // Every line was taken while equal parts covered some of it.
        return house.pay_equal(turn.parts).map(drop).unwrap();
    }
    let line = &open[turn.pick.index(open.len())];
    let of = if line.shares_paid == 0 {
        turn.of
    } else {
        line.shares
    };
    let shares = turn.shares.min(of - line.shares_paid);
    let split = vec![ItemShare {
        unit: line.unit,
        shares,
        of,
    }];
    house.pay_split(Split::Items(split)).unwrap();
}

proptest! {
    #[test]
    fn parts_always_sum_to_total(
        prices in vec(0..3_000i64, 1..6),
        way in prop_oneof![Just(Way::Items), Just(Way::Equal), Just(Way::Mixed)],
        turns in vec(turn(), 1..30),
    ) {
        let lines = prices.iter().enumerate().map(|(n, cents)| costing(n as u128 + 1, *cents));
        let mut house = House::with(lines.collect());
        let total: i64 = prices.iter().sum();

        for turn in &turns {
            if due(&house) == 0 {
                break;
            }
            if turn.undo {
                if let Some(payment) = house.sitting().payments.keys().next().copied() {
                    house.ok(Command::UndoPayment { sitting: S1, payment });
                }
                continue;
            }
            let equal = match way {
                Way::Items => false,
                Way::Equal => true,
                Way::Mixed => turn.equal,
            };
            if equal {
                house.pay_equal(turn.parts).unwrap();
            } else {
                pay_a_line(&mut house, turn);
            }
            let bill = bill(&house.state, S1);
            prop_assert_eq!(bill.paid.0, amounts(&house).iter().sum::<i64>());
            prop_assert_eq!(bill.total.0, total);
            prop_assert_eq!(bill.due.0, total - bill.paid.0);
            prop_assert!(bill.due.0 >= 0);
        }
        // Whatever the way, what is left can always be charged.
        if due(&house) > 0 {
            house.pay_equal(1).unwrap();
        }
        prop_assert_eq!(amounts(&house).iter().sum::<i64>(), total);
        let negative = house.log.iter().any(|event| {
            matches!(event, Event::PaymentRecorded { payment, .. } if payment.amount.0 < 0)
        });
        prop_assert!(!negative);
        house.ok(close());
    }
}
