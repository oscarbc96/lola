//! Spec section 7, "Estat de cada unitat".

use domain::{Rejection, Station, UnitState::*};

use crate::support::*;

#[test]
fn a_unit_goes_from_waiting_to_served() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    let mut seen = vec![house.unit(2).state];
    house.march(MAINS);
    seen.push(house.unit(2).state);
    house.tap(2, 1);
    seen.push(house.unit(2).state);
    house.tap(2, 1);
    seen.push(house.unit(2).state);
    house.serve(2).unwrap();
    seen.push(house.unit(2).state);
    assert_eq!(seen, [Waiting, ToPrepare, Preparing, Ready, Served]);
}

#[test]
fn kitchen_taps_preparing_ready_and_undo() {
    let mut house = House::with(vec![line(1, SOUP, Some(STARTERS))]);
    for expected in [Preparing, Ready, ToPrepare] {
        house.tap(1, 1);
        assert_eq!(house.unit(1).state, expected);
    }
}

#[test]
fn bar_taps_once_for_ready() {
    let mut house = House::with(vec![line(1, BEER, None)]);
    house.tap(1, 1);
    assert_eq!(house.unit(1).state, Ready);
    house.tap(1, 1);
    assert_eq!(house.unit(1).state, ToPrepare);
}

#[test]
fn the_same_tap_on_two_tablets_is_noop() {
    let mut house = House::with(vec![line(1, SOUP, Some(STARTERS))]);
    house.set(1, Preparing).unwrap();
    assert_eq!(house.set(1, Preparing), Ok(vec![]));
}

#[test]
fn a_waiting_unit_cannot_be_prepared() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    assert_eq!(
        house.set(2, Preparing),
        Err(Rejection::InvalidTransition {
            from: Waiting,
            to: Preparing
        })
    );
}

#[test]
fn a_station_cannot_serve_or_cancel_with_a_tap() {
    let mut house = House::with(vec![line(1, SOUP, Some(STARTERS))]);
    house.tap(1, 2);
    for to in [Served, Cancelled, Waiting] {
        assert_eq!(
            house.set(1, to),
            Err(Rejection::InvalidTransition { from: Ready, to })
        );
    }
}

#[test]
fn ready_units_wait_to_be_served() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, SOUP, Some(STARTERS)),
    ]);
    assert_eq!(house.sitting().to_serve().len(), 0);
    house.tap(1, 2);
    assert_eq!(house.sitting().to_serve(), [house.unit(1)]);
    house.serve(1).unwrap();
    assert_eq!(house.sitting().to_serve().len(), 0);
    assert_eq!(house.serve(1), Ok(vec![]));
}

#[test]
fn only_ready_units_can_be_served() {
    let mut house = House::with(vec![line(1, SOUP, Some(STARTERS))]);
    assert_eq!(
        house.serve(1),
        Err(Rejection::InvalidTransition {
            from: ToPrepare,
            to: Served
        })
    );
}

#[test]
fn stations_see_the_oldest_first() {
    let mut house = House::with(vec![line(9, SOUP, Some(STARTERS))]);
    house.now += 1_000;
    house.send(vec![line(1, SOUP, Some(STARTERS))]);
    let queue = house.state.station_queue(Station::Kitchen);
    assert_eq!(queue, [house.unit(9), house.unit(1)]);
}

#[test]
fn a_marched_section_ages_from_the_march() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    house.now += 1_000;
    house.ok(order(
        T2,
        S2,
        vec![line(3, SOUP, Some(STARTERS))],
        domain::Release::First,
    ));
    house.now += 1_000;
    house.march(MAINS);
    let queue: Vec<_> = house
        .state
        .station_queue(Station::Kitchen)
        .iter()
        .map(|unit| unit.id)
        .collect();
    assert_eq!(queue, [unit(1), unit(3), unit(2)]);
}
