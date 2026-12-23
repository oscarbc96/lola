//! Spec section 7, "Seccions i marxar".

use domain::{Audience, Command, Course, NoticeKind, Rejection, Release, Station, UnitState::*};

use crate::support::*;

fn add(section: domain::SectionId, course: Course) -> Command {
    Command::AddSection {
        sitting: S1,
        section,
        course,
    }
}

fn undo(house: &House, section: domain::SectionId) -> Command {
    Command::UndoMarch {
        sitting: S1,
        section,
        march: house.last_command(),
    }
}

#[test]
fn sections_follow_the_order_of_the_courses() {
    let mut house = House::with(vec![line(1, SOUP, Some(STARTERS))]);
    house.ok(add(EXTRA, Course::Extra));
    house.ok(add(EXTRA_2, Course::Extra));
    let ids: Vec<_> = house.sitting().sections.iter().map(|s| s.id).collect();
    assert_eq!(ids, [FIRST, STARTERS, MAINS, EXTRA, EXTRA_2, DESSERTS]);
}

#[test]
fn adding_a_section_twice_is_noop() {
    let mut house = House::with(vec![line(1, SOUP, Some(STARTERS))]);
    house.ok(add(EXTRA, Course::Extra));
    assert_eq!(house.ok(add(EXTRA, Course::Extra)), []);
}

#[test]
fn a_repeated_course_is_the_same_section() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    // Another phone calls the mains by another name.
    house.ok(add(EXTRA_2, Course::Mains));
    assert_eq!(house.sitting().sections.len(), SECTIONS.len());
    house.march(EXTRA_2);
    assert_eq!(house.states(), [ToPrepare, ToPrepare]);
}

#[test]
fn an_article_can_go_to_any_section_drinks_too() {
    let house = House::with(vec![
        line(1, STEAK, Some(STARTERS)),
        line(2, BEER, Some(MAINS)),
    ]);
    assert_eq!(house.unit(1).section, Some(STARTERS));
    assert_eq!(house.unit(2).section, Some(MAINS));
    assert_eq!(house.states(), [ToPrepare, Waiting]);
}

#[test]
fn loose_drinks_go_straight_to_the_bar() {
    let mut house = House::new();
    house.ok(order(
        T1,
        S1,
        vec![line(1, BEER, None), line(2, SOUP, Some(STARTERS))],
        Release::Hold,
    ));
    assert_eq!(house.states(), [ToPrepare, Waiting]);
    assert_eq!(house.state.station_queue(Station::Bar), [house.unit(1)]);
}

#[test]
fn dishes_need_a_section() {
    let mut house = House::new();
    let command = order(T1, S1, vec![line(1, SOUP, None)], Release::First);
    assert_eq!(house.refused(command), Rejection::NeedsSection(unit(1)));
}

#[test]
fn unknown_section_is_refused() {
    let mut house = House::new();
    let command = order(T1, S1, vec![line(1, SOUP, Some(EXTRA))], Release::First);
    assert_eq!(house.refused(command), Rejection::UnknownSection);
}

#[test]
fn sending_releases_only_the_first_section() {
    let house = House::with(vec![
        line(1, STEAK, Some(MAINS)),
        line(2, SOUP, Some(STARTERS)),
        line(3, CAKE, Some(DESSERTS)),
    ]);
    assert_eq!(house.states(), [Waiting, ToPrepare, Waiting]);
}

#[test]
fn first_section_on_hold_waits() {
    let mut house = House::new();
    house.ok(order(
        T1,
        S1,
        vec![line(1, SOUP, Some(STARTERS)), line(2, STEAK, Some(MAINS))],
        Release::Hold,
    ));
    assert_eq!(house.states(), [Waiting, Waiting]);
    assert_eq!(house.sitting().next_section().unwrap().id, STARTERS);
}

#[test]
fn all_together_sends_everything() {
    let mut house = House::new();
    house.ok(order(
        T1,
        S1,
        vec![line(1, SOUP, Some(STARTERS)), line(2, STEAK, Some(MAINS))],
        Release::All,
    ));
    assert_eq!(house.states(), [ToPrepare, ToPrepare]);
}

#[test]
fn with_sections_waiting_only_earlier_ones_go_out() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    house.send(vec![
        line(3, OLIVES, Some(FIRST)),
        line(4, SOUP, Some(STARTERS)),
        line(5, STEAK, Some(MAINS)),
        line(6, CAKE, Some(DESSERTS)),
    ]);
    assert_eq!(
        house.states(),
        [ToPrepare, Waiting, ToPrepare, ToPrepare, Waiting, Waiting]
    );
}

#[test]
fn with_sections_waiting_later_ones_wait() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    house.send(vec![line(3, CAKE, Some(DESSERTS))]);
    assert_eq!(house.states(), [ToPrepare, Waiting, Waiting]);
}

#[test]
fn only_drinks_with_one_for_now_keep_the_others_waiting() {
    let house = House::with(vec![line(1, BEER, None), line(2, BEER, Some(MAINS))]);
    assert_eq!(house.states(), [ToPrepare, Waiting]);
}

#[test]
fn only_drinks_in_sections_release_the_first() {
    let house = House::with(vec![
        line(1, BEER, Some(STARTERS)),
        line(2, BEER, Some(MAINS)),
    ]);
    assert_eq!(house.states(), [ToPrepare, Waiting]);
}

#[test]
fn march_sends_the_next_section() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
        line(3, CAKE, Some(DESSERTS)),
    ]);
    let next = house.sitting().next_section().unwrap().id;
    assert_eq!(next, MAINS);
    house.march(next);
    assert_eq!(house.states(), [ToPrepare, ToPrepare, Waiting]);
    assert_eq!(house.sitting().next_section().unwrap().id, DESSERTS);
}

#[test]
fn march_twice_is_noop() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
        line(3, CAKE, Some(DESSERTS)),
    ]);
    assert_eq!(house.march(MAINS).len(), 1);
    house.tap(2, 1);
    let before = house.state.clone();
    assert_eq!(house.march(MAINS), []);
    assert_eq!(house.state, before);
}

#[test]
fn undo_within_five_seconds_puts_the_section_back() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    house.march(MAINS);
    let command = undo(&house, MAINS);
    house.now += 5_000;
    house.ok(command);
    assert_eq!(house.states(), [ToPrepare, Waiting]);
    assert_eq!(house.unit(2).out_at, None);
    assert_eq!(house.state.notices, []);
}

#[test]
fn undo_after_five_seconds_is_refused() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    house.march(MAINS);
    let command = undo(&house, MAINS);
    house.now += 5_001;
    assert_eq!(house.refused(command), Rejection::UndoExpired);
    assert_eq!(house.unit(2).state, ToPrepare);
}

#[test]
fn undo_that_arrives_late_counts_from_the_tap() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    house.march(MAINS);
    let command = undo(&house, MAINS);
    house.taken_at = Some(house.now + 3_000);
    house.now += 60_000;
    house.ok(command);
    assert_eq!(house.unit(2).state, Waiting);
}

#[test]
fn undo_after_cooking_raises_notice() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
        line(3, STEAK, Some(MAINS)),
        line(4, BEER, Some(MAINS)),
    ]);
    house.march(MAINS);
    let command = undo(&house, MAINS);
    house.tap(2, 1);
    house.tap(4, 1);
    house.ok(command);
    assert_eq!(house.states(), [ToPrepare, Waiting, Waiting, Waiting]);
    assert_eq!(
        house.notices(Audience::Station(Station::Kitchen)),
        [NoticeKind::MarchUndone {
            units: vec![unit(2)]
        }]
    );
    assert_eq!(
        house.notices(Audience::Station(Station::Bar)),
        [NoticeKind::MarchUndone {
            units: vec![unit(4)]
        }]
    );
}

#[test]
fn undo_twice_is_noop() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    house.march(MAINS);
    let command = undo(&house, MAINS);
    house.ok(command.clone());
    assert_eq!(house.ok(command), []);
}

#[test]
fn undoing_a_march_that_did_nothing_leaves_the_first_one() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
    ]);
    house.march(MAINS);
    // Another waiter taps too late, and undoes.
    house.march(MAINS);
    let command = undo(&house, MAINS);
    assert_eq!(house.ok(command), []);
    assert_eq!(house.unit(2).state, ToPrepare);
}

#[test]
fn undo_leaves_served_cancelled_and_moved_units_alone() {
    let mut house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
        line(3, STEAK, Some(MAINS)),
        line(4, STEAK, Some(MAINS)),
        line(5, STEAK, Some(MAINS)),
    ]);
    house.march(MAINS);
    let command = undo(&house, MAINS);
    house.tap(2, 2);
    house.serve(2).unwrap();
    house.cancel(3);
    house.move_unit(4, Some(STARTERS));
    house.ok(command);
    assert_eq!(
        house.states(),
        [ToPrepare, Served, Cancelled, ToPrepare, Waiting]
    );
}

#[test]
fn sharing_dishes_go_out_before_the_rest() {
    let house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
        line(3, OLIVES, Some(FIRST)),
    ]);
    assert_eq!(house.states(), [Waiting, Waiting, ToPrepare]);
}

#[test]
fn stations_see_what_waits_apart() {
    let house = House::with(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, STEAK, Some(MAINS)),
        line(3, BEER, Some(MAINS)),
    ]);
    let kitchen = Station::Kitchen;
    assert_eq!(house.state.station_queue(kitchen), [house.unit(1)]);
    assert_eq!(house.state.station_waiting(kitchen), [house.unit(2)]);
    assert_eq!(house.state.station_waiting(Station::Bar), [house.unit(3)]);
}
