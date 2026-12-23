//! Spec section 7, "Canvis després d'enviar".

use domain::{Audience, Cents, Command, NoticeKind, Rejection, Station, UnitState, UnitState::*};

use crate::support::*;

const KITCHEN: Audience = Audience::Station(Station::Kitchen);
const BAR: Audience = Audience::Station(Station::Bar);

fn two_courses() -> House {
    House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
        line(3, BEER, None),
    ])
}

fn try_move(house: &mut House, n: u128) -> Rejection {
    house.refused(Command::MoveUnit {
        sitting: S1,
        unit: unit(n),
        section: Some(DESSERTS),
    })
}

fn try_cancel(house: &mut House, n: u128) -> Rejection {
    house.refused(Command::CancelUnit {
        sitting: S1,
        unit: unit(n),
    })
}

#[test]
fn moving_a_sent_dish_tells_the_kitchen() {
    let mut house = two_courses();
    house.move_unit(1, Some(MAINS));
    assert_eq!(house.unit(1).section, Some(MAINS));
    assert_eq!(
        house.notices(KITCHEN),
        [NoticeKind::UnitMoved {
            unit: unit(1),
            from: Some(STARTERS),
            to: Some(MAINS)
        }]
    );
    assert_eq!(house.notices(BAR), []);
}

#[test]
fn moving_a_sent_drink_tells_the_bar() {
    let mut house = two_courses();
    house.move_unit(3, Some(MAINS));
    assert_eq!(house.unit(3).state, Waiting);
    assert_eq!(house.notices(BAR).len(), 1);
    assert_eq!(house.notices(KITCHEN), []);
}

#[test]
fn cancelling_a_sent_dish_tells_the_kitchen() {
    let mut house = two_courses();
    house.cancel(1);
    assert_eq!(house.unit(1).state, Cancelled);
    assert_eq!(
        house.notices(KITCHEN),
        [NoticeKind::UnitCancelled { unit: unit(1) }]
    );
    assert_eq!(house.notices(BAR), []);
}

#[test]
fn cancelling_a_sent_drink_tells_the_bar() {
    let mut house = two_courses();
    house.cancel(3);
    assert_eq!(
        house.notices(BAR),
        [NoticeKind::UnitCancelled { unit: unit(3) }]
    );
    assert_eq!(house.notices(KITCHEN), []);
}

#[test]
fn cancelling_a_dish_being_cooked_is_accepted_with_notice() {
    let mut house = two_courses();
    house.tap(1, 1);
    house.cancel(1);
    assert_eq!(house.unit(1).state, Cancelled);
    assert_eq!(house.notices(KITCHEN).len(), 1);
}

#[test]
fn a_notice_stays_until_acknowledged() {
    let mut house = two_courses();
    house.cancel(1);
    house.cancel(2);
    house.tap(3, 1);
    assert_eq!(house.notices(KITCHEN).len(), 2);
    let acknowledge = Command::AcknowledgeNotice {
        notice: house.state.notices[0].id,
    };
    house.ok(acknowledge.clone());
    assert_eq!(
        house.notices(KITCHEN),
        [NoticeKind::UnitCancelled { unit: unit(2) }]
    );
    assert_eq!(house.ok(acknowledge), []);
}

#[test]
fn a_served_unit_cannot_be_moved_or_cancelled() {
    let mut house = two_courses();
    house.tap(1, 2);
    house.serve(1).unwrap();
    assert_eq!(try_move(&mut house, 1), Rejection::UnitServed);
    assert_eq!(try_cancel(&mut house, 1), Rejection::UnitServed);
}

#[test]
fn a_paid_unit_cannot_be_moved_or_cancelled() {
    let mut house = two_courses();
    house.pay(1);
    assert_eq!(try_move(&mut house, 1), Rejection::UnitPaid);
    assert_eq!(try_cancel(&mut house, 1), Rejection::UnitPaid);
}

#[test]
fn any_waiter_can_change_the_order_of_another() {
    let mut house = two_courses();
    house.device = OTHER_PHONE;
    house.move_unit(1, Some(MAINS));
    house.cancel(2);
    assert_eq!(house.states(), [Waiting, Cancelled, ToPrepare]);
}

#[test]
fn cancelling_twice_is_noop() {
    let mut house = two_courses();
    house.cancel(1);
    assert_eq!(house.cancel(1), []);
    assert_eq!(try_move(&mut house, 1), Rejection::UnitCancelled);
}

#[test]
fn moving_to_the_same_section_is_noop() {
    let mut house = two_courses();
    assert_eq!(house.move_unit(1, Some(STARTERS)), []);
}

#[test]
fn moving_to_a_section_already_out_sends_the_unit() {
    let mut house = two_courses();
    house.now += 1_000;
    house.move_unit(2, Some(STARTERS));
    assert_eq!(house.unit(2).state, ToPrepare);
    assert_eq!(house.unit(2).out_at, Some(domain::Timestamp(house.now)));
}

#[test]
fn moving_between_sections_already_out_keeps_the_work() {
    let mut house = two_courses();
    house.march(MAINS);
    house.tap(2, 1);
    let out_at = house.unit(2).out_at;
    house.now += 1_000;
    house.move_unit(2, Some(STARTERS));
    assert_eq!(house.unit(2).state, Preparing);
    assert_eq!(house.unit(2).out_at, out_at);
}

#[test]
fn moving_to_an_empty_section_waits() {
    let mut house = two_courses();
    house.tap(1, 1);
    house.move_unit(1, Some(DESSERTS));
    assert_eq!(house.unit(1).state, Waiting);
    assert_eq!(house.unit(1).out_at, None);
}

#[test]
fn only_drinks_can_be_moved_to_now() {
    let mut house = two_courses();
    house.move_unit(3, Some(MAINS));
    house.move_unit(3, None);
    assert_eq!(house.unit(3).state, ToPrepare);
    let command = Command::MoveUnit {
        sitting: S1,
        unit: unit(2),
        section: None,
    };
    assert_eq!(house.refused(command), Rejection::NeedsSection(unit(2)));
}

#[test]
fn unknown_units_are_refused() {
    let mut house = two_courses();
    assert_eq!(try_cancel(&mut house, 99), Rejection::UnknownUnit);
    assert_eq!(house.set(99, UnitState::Ready), Err(Rejection::UnknownUnit));
}

#[test]
fn bill_menu_and_allergen_commands_are_not_supported_yet() {
    let mut house = two_courses();
    for command in [
        Command::SetTableAllergies {
            sitting: S1,
            allergies: Vec::new(),
        },
        Command::SetSpecialPrice {
            sitting: S1,
            unit: unit(1),
            price: Cents(0),
        },
        Command::RemoveServed {
            sitting: S1,
            unit: unit(1),
        },
        Command::CloseSitting { sitting: S1 },
        Command::ReopenSitting { sitting: S1 },
    ] {
        assert_eq!(house.refused(command), Rejection::Unsupported);
    }
}
