//! Spec section 7, "Articles": sold out, special orders and copied prices.

use domain::{
    Audience, Availability, Cents, Command, LineItem, NoticeKind, Rejection, Release, SkipReason,
    SkippedLine, Station, UnitState::*,
};

use crate::support::*;

fn left(article: domain::ArticleId, availability: Availability) -> Command {
    Command::SetSoldOut {
        article,
        availability,
    }
}

fn skipped(house: &House) -> Vec<NoticeKind> {
    house.notices(Audience::Device(PHONE))
}

#[test]
fn a_sold_out_line_is_left_out_and_the_waiter_knows() {
    let mut house = House::new();
    house.ok(left(SOUP, Availability::SoldOut));
    let lost = line(1, SOUP, Some(STARTERS));
    house.send(vec![lost.clone(), line(2, STEAK, Some(MAINS))]);
    assert_eq!(house.sitting().units.len(), 1);
    assert_eq!(
        skipped(&house),
        [NoticeKind::LinesSkipped {
            lines: vec![SkippedLine {
                line: lost,
                reason: SkipReason::SoldOut
            }]
        }]
    );
    // The mains do not jump ahead: the starter still has to be changed.
    assert_eq!(house.unit(2).state, Waiting);
    house.send(vec![line(3, OLIVES, Some(STARTERS))]);
    assert_eq!(house.unit(3).state, ToPrepare);
}

#[test]
fn the_remaining_count_goes_down_to_sold_out() {
    let mut house = House::new();
    house.ok(left(SOUP, Availability::Left(3)));
    house.send(vec![
        line(1, SOUP, Some(STARTERS)),
        line(2, SOUP, Some(STARTERS)),
    ]);
    assert_eq!(house.state.stock[&SOUP], 1);
    assert!(!house.state.is_sold_out(SOUP));
    house.send(vec![
        line(3, SOUP, Some(STARTERS)),
        line(4, SOUP, Some(STARTERS)),
    ]);
    assert!(house.state.is_sold_out(SOUP));
    assert_eq!(house.sitting().units.len(), 3);
    assert_eq!(skipped(&house).len(), 1);
}

#[test]
fn sold_out_stays_until_somebody_changes_it() {
    let mut house = House::new();
    house.ok(left(SOUP, Availability::Left(1)));
    house.send(vec![line(1, SOUP, Some(STARTERS))]);
    house.cancel(1);
    assert!(house.state.is_sold_out(SOUP));
    house.ok(left(SOUP, Availability::Available));
    assert!(!house.state.is_sold_out(SOUP));
    house.send(vec![line(2, SOUP, Some(STARTERS))]);
    assert_eq!(house.sitting().units.len(), 2);
}

#[test]
fn an_article_taken_off_the_menu_is_left_out() {
    let mut house = House::new();
    house.ok(Command::RemoveArticle(SOUP));
    house.send(vec![line(1, SOUP, Some(STARTERS)), line(2, BEER, None)]);
    assert_eq!(house.sitting().units.len(), 1);
    assert!(matches!(
        &skipped(&house)[..],
        [NoticeKind::LinesSkipped { lines }] if lines[0].reason == SkipReason::Removed
    ));
    assert_eq!(
        house.refused(left(SOUP, Availability::SoldOut)),
        Rejection::UnknownArticle
    );
}

#[test]
fn name_and_price_are_copied_when_sent() {
    let mut house = House::with(vec![line(1, SOUP, Some(STARTERS))]);
    let mut soup = house.state.articles[&SOUP].clone();
    soup.name = "Cold soup".to_owned();
    soup.price = Cents(900);
    house.ok(Command::UpsertArticle(soup));
    assert_eq!(house.unit(1).name, "Soup");
    assert_eq!(house.unit(1).price, Some(Cents(500)));
    // The waiter had not seen the new price yet: the one shown counts.
    house.send(vec![line(2, SOUP, Some(STARTERS))]);
    assert_eq!(house.unit(2).name, "Cold soup");
    assert_eq!(house.unit(2).price, Some(Cents(500)));
}

#[test]
fn a_special_order_goes_to_its_station() {
    let mut house = House::new();
    house.ok(order(
        T1,
        S1,
        vec![
            special(1, Station::Kitchen, None),
            special(2, Station::Bar, Some(Cents(0))),
        ],
        Release::First,
    ));
    assert_eq!(house.unit(1).name, "Off the menu");
    assert_eq!(house.unit(1).article, None);
    assert_eq!(house.unit(1).price, None);
    assert_eq!(house.unit(2).price, Some(Cents(0)));
    assert_eq!(house.state.station_queue(Station::Bar), [house.unit(2)]);
}

#[test]
fn a_special_order_needs_text() {
    let mut house = House::new();
    let mut empty = special(1, Station::Kitchen, None);
    if let LineItem::Special { text, .. } = &mut empty.item {
        *text = "  ".to_owned();
    }
    assert_eq!(
        house.refused(order(T1, S1, vec![empty], Release::First)),
        Rejection::EmptySpecial(unit(1))
    );
}

#[test]
fn a_negative_price_is_refused() {
    let mut house = House::new();
    let command = order(
        T1,
        S1,
        vec![special(1, Station::Kitchen, Some(Cents(-1)))],
        Release::First,
    );
    assert_eq!(house.refused(command), Rejection::NegativePrice(unit(1)));
}

#[test]
fn menu_dishes_are_not_supported_yet() {
    let mut house = House::new();
    let mut dish = line(1, SOUP, Some(STARTERS));
    dish.item = LineItem::MenuDish {
        menu: domain::MenuId(uuid::Uuid::from_u128(1)),
        group: unit(1),
        article: SOUP,
        choices: Vec::new(),
        removed: Vec::new(),
    };
    assert_eq!(
        house.refused(order(T1, S1, vec![dish], Release::First)),
        Rejection::Unsupported
    );
}
