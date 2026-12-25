//! The daily menu, spec section 7 "Menú del dia".

use std::collections::BTreeMap;

use domain::{
    ArticleId, Audience, Cents, Command, DailyMenu, ItemShare, LineItem, MenuCourse, MenuDish,
    MenuId, MenuPick, NoticeKind, OrderLine, PaymentId, Rejection, Release, SectionId, SkipReason,
    Split, Station, UnitId, UnitState, Variation, VariationOption, bill, menu_price,
};
use uuid::Uuid;

use crate::support::*;

const MENU: MenuId = MenuId(Uuid::from_u128(1));

fn menu() -> DailyMenu {
    let dish = |article, course, supplement| MenuDish {
        article,
        course,
        supplement: Cents(supplement),
    };
    DailyMenu {
        id: MENU,
        name: "Daily menu".to_owned(),
        full: Cents(1500),
        half: Cents(1000),
        extra_dish: Cents(400),
        dishes: vec![
            dish(SOUP, MenuCourse::Starter, 0),
            dish(OLIVES, MenuCourse::Starter, 0),
            dish(STEAK, MenuCourse::Main, 250),
            dish(CAKE, MenuCourse::Dessert, 0),
            dish(BEER, MenuCourse::Drink, 0),
        ],
    }
}

fn price(dishes: &[ArticleId]) -> i64 {
    let picks: Vec<_> = dishes.iter().map(|&article| MenuPick { article }).collect();
    menu_price(&menu(), &picks).0
}

#[test]
fn half_menu() {
    assert_eq!(price(&[SOUP]), 1000);
    assert_eq!(price(&[SOUP, CAKE, BEER]), 1000);
    assert_eq!(price(&[]), 0);
}

#[test]
fn full_menu() {
    assert_eq!(price(&[SOUP, OLIVES]), 1500);
    assert_eq!(price(&[SOUP, OLIVES, CAKE, BEER]), 1500);
}

#[test]
fn third_dish_adds_extra() {
    assert_eq!(price(&[SOUP, OLIVES, SOUP]), 1900);
}

#[test]
fn supplement_is_added() {
    assert_eq!(price(&[STEAK]), 1250);
    assert_eq!(price(&[SOUP, STEAK]), 1750);
}

fn dish(n: u128, article: ArticleId, section: Option<SectionId>) -> OrderLine {
    OrderLine {
        unit: unit(n),
        item: LineItem::MenuDish {
            menu: MENU,
            group: unit(1),
            article,
            choices: Vec::new(),
            removed: Vec::new(),
        },
        section,
        note: String::new(),
    }
}

fn with_menu() -> House {
    let mut house = House::new();
    house.ok(Command::UpsertDailyMenu(menu()));
    house.send(vec![
        dish(1, SOUP, Some(STARTERS)),
        dish(2, STEAK, Some(MAINS)),
        dish(3, BEER, None),
    ]);
    house
}

#[test]
fn every_menu_dish_is_a_unit_for_its_station() {
    let house = with_menu();
    assert_eq!(
        house.states(),
        [
            UnitState::ToPrepare,
            UnitState::Waiting,
            UnitState::ToPrepare
        ]
    );
    assert_eq!(house.unit(2).name, "Steak");
    assert_eq!(house.unit(2).station, Station::Kitchen);
    assert_eq!(house.unit(3).station, Station::Bar);
    let kept = house.unit(2).menu.as_ref().expect("part of a menu");
    assert_eq!(kept.group, unit(1));
    assert_eq!(kept.course, MenuCourse::Main);
    assert_eq!(kept.supplement, Cents(250));
}

#[test]
fn menu_dish_can_be_cancelled_alone() {
    let mut house = with_menu();
    house.cancel(2);
    assert_eq!(
        house.states(),
        [
            UnitState::ToPrepare,
            UnitState::Cancelled,
            UnitState::ToPrepare
        ]
    );
    assert_eq!(
        house.notices(Audience::Station(Station::Kitchen)),
        [NoticeKind::UnitCancelled { unit: unit(2) }]
    );
}

#[test]
fn a_dish_that_is_not_on_the_menu_is_left_out() {
    let mut house = House::new();
    house.ok(Command::UpsertDailyMenu(DailyMenu {
        dishes: menu().dishes.into_iter().take(1).collect(),
        ..menu()
    }));
    house.send(vec![
        dish(1, SOUP, Some(STARTERS)),
        dish(2, STEAK, Some(MAINS)),
    ]);
    assert_eq!(house.sitting().units.len(), 1);
    let notices = house.notices(Audience::Device(PHONE));
    let [NoticeKind::LinesSkipped { lines }] = notices.as_slice() else {
        panic!("{notices:?}");
    };
    assert_eq!(lines[0].reason, SkipReason::Removed);
}

fn lines(house: &House) -> Vec<(UnitId, String, i64)> {
    bill(&house.state, S1)
        .lines
        .into_iter()
        .map(|line| (line.unit, line.name, line.price.expect("priced").0))
        .collect()
}

fn pay_menu(house: &mut House) {
    house.ok(Command::Pay {
        sitting: S1,
        payment: PaymentId(Uuid::from_u128(1)),
        split: Split::Items(vec![ItemShare {
            unit: unit(1),
            shares: 1,
            of: 1,
        }]),
        amount: Cents(1750),
        due: Cents(1750),
    });
}

#[test]
fn a_menu_is_one_line_in_the_bill() {
    let mut house = with_menu();
    assert_eq!(lines(&house), [(unit(1), "Daily menu".to_owned(), 1750)]);
    house.send(vec![line(4, BEER, None)]);
    assert_eq!(bill(&house.state, S1).total, Cents(2250));
}

#[test]
fn the_menu_line_follows_what_is_left_of_it() {
    let mut house = with_menu();
    house.cancel(1);
    // The line keeps its name even without the first dish.
    assert_eq!(lines(&house), [(unit(1), "Daily menu".to_owned(), 1250)]);
    house.cancel(2);
    house.cancel(3);
    assert!(lines(&house).is_empty());
}

#[test]
fn a_new_menu_price_does_not_change_the_bill() {
    let mut house = with_menu();
    house.ok(Command::UpsertDailyMenu(DailyMenu {
        full: Cents(9900),
        ..menu()
    }));
    assert_eq!(bill(&house.state, S1).total, Cents(1750));
}

#[test]
fn the_dishes_of_a_paid_menu_stay() {
    let mut house = with_menu();
    pay_menu(&mut house);
    assert_eq!(bill(&house.state, S1).due, Cents(0));
    assert_eq!(bill(&house.state, S1).lines[0].shares_paid, 1);
    for n in [1, 2] {
        let refused = house.refused(Command::CancelUnit {
            sitting: S1,
            unit: unit(n),
        });
        assert_eq!(refused, Rejection::UnitPaid);
    }
}

fn pay_all_in_equal_parts(house: &mut House) {
    house.ok(Command::Pay {
        sitting: S1,
        payment: PaymentId(Uuid::from_u128(1)),
        split: Split::Equal { parts: 1 },
        amount: Cents(1750),
        due: Cents(1750),
    });
}

fn cancel(n: u128) -> Command {
    Command::CancelUnit {
        sitting: S1,
        unit: unit(n),
    }
}

#[test]
fn cancel_after_equal_parts_never_goes_below_what_was_paid() {
    let mut house = with_menu();
    pay_all_in_equal_parts(&mut house);
    assert_eq!(house.refused(cancel(1)), Rejection::UnitPaid);
    assert_eq!(house.refused(cancel(2)), Rejection::UnitPaid);
    // The drink is included: the price stays without it.
    house.ok(cancel(3));
    assert_eq!(bill(&house.state, S1).due, Cents(0));
}

#[test]
fn remove_served_after_equal_parts_never_goes_below_what_was_paid() {
    let mut house = with_menu();
    house.tap(1, 2);
    house.serve(1).expect("the soup is served");
    pay_all_in_equal_parts(&mut house);
    let refused = house.refused(Command::RemoveServed {
        sitting: S1,
        unit: unit(1),
    });
    assert_eq!(refused, Rejection::UnitPaid);
}

#[test]
fn negative_menu_prices_are_refused() {
    let negative = Cents(-1);
    let mut dishes = menu().dishes;
    dishes[0].supplement = negative;
    for wrong in [
        DailyMenu {
            full: negative,
            ..menu()
        },
        DailyMenu {
            half: negative,
            ..menu()
        },
        DailyMenu {
            extra_dish: negative,
            ..menu()
        },
        DailyMenu { dishes, ..menu() },
    ] {
        let mut house = House::new();
        let refused = house.refused(Command::UpsertDailyMenu(wrong));
        assert_eq!(refused, Rejection::NegativePrice(None));
    }
}

fn send(lines: Vec<OrderLine>) -> Command {
    order(T1, S1, lines, Release::First)
}

#[test]
fn a_group_cannot_be_an_ordinary_unit() {
    let ordinary = || line(1, BEER, None);
    let in_group_1 = || dish(2, SOUP, Some(STARTERS));
    let refused = Rejection::BadGroup(unit(1));
    let mut house = House::new();
    house.ok(Command::UpsertDailyMenu(menu()));
    assert_eq!(house.refused(send(vec![ordinary(), in_group_1()])), refused);
    house.send(vec![ordinary()]);
    assert_eq!(house.refused(send(vec![in_group_1()])), refused);

    // Nor the other way round, when the first dish of the group did not get in.
    let mut house = House::new();
    house.ok(Command::UpsertDailyMenu(menu()));
    house.send(vec![in_group_1()]);
    assert_eq!(house.refused(send(vec![ordinary()])), refused);
}

#[test]
fn one_group_holds_one_menu() {
    let other = MenuId(Uuid::from_u128(2));
    let from_other = |n| {
        let mut line = dish(n, STEAK, Some(MAINS));
        if let LineItem::MenuDish { menu, .. } = &mut line.item {
            *menu = other;
        }
        line
    };
    let mut house = House::new();
    house.ok(Command::UpsertDailyMenu(menu()));
    house.ok(Command::UpsertDailyMenu(DailyMenu {
        id: other,
        ..menu()
    }));
    let refused = Rejection::BadGroup(unit(1));
    let both = vec![dish(1, SOUP, Some(STARTERS)), from_other(2)];
    assert_eq!(house.refused(send(both)), refused);
    house.send(vec![dish(1, SOUP, Some(STARTERS))]);
    assert_eq!(house.refused(send(vec![from_other(2)])), refused);
}

#[test]
fn a_later_dish_keeps_the_prices_of_its_group() {
    let mut house = House::new();
    house.ok(Command::UpsertDailyMenu(menu()));
    house.send(vec![dish(5, SOUP, Some(STARTERS))]);
    house.ok(Command::UpsertDailyMenu(DailyMenu {
        name: "Renamed".to_owned(),
        full: Cents(100),
        ..menu()
    }));
    // A lower identifier than the first one, as a phone with a slow clock sends.
    house.send(vec![dish(2, OLIVES, Some(STARTERS))]);
    assert_eq!(lines(&house), [(unit(1), "Daily menu".to_owned(), 1500)]);
}

#[test]
fn a_second_dish_never_lowers_the_price() {
    let cheap = DailyMenu {
        full: Cents(500),
        ..menu()
    };
    let picks = [SOUP, OLIVES].map(|article| MenuPick { article });
    assert_eq!(menu_price(&cheap, &picks), Cents(1000));
}

/// Two sizes and two sauces; the plain ones cost nothing.
fn with_variations(large: i64, sauce: i64) -> House {
    let option = |name: &str, supplement| VariationOption {
        name: name.to_owned(),
        supplement: Cents(supplement),
        allergens: BTreeMap::new(),
    };
    let variation = |name: &str, options| Variation {
        name: name.to_owned(),
        required: false,
        options,
    };
    let mut steak = article(STEAK, "Steak", Station::Kitchen, None);
    steak.variations = vec![
        variation("Size", vec![option("Normal", 0), option("Large", large)]),
        variation("Sauce", vec![option("None", 0), option("Pepper", sauce)]),
    ];
    let mut house = House::new();
    house.ok(Command::UpsertDailyMenu(menu()));
    house.ok(Command::UpsertArticle(steak));
    house
}

fn chosen(n: u128, options: &[&str]) -> OrderLine {
    let mut line = dish(n, STEAK, Some(MAINS));
    if let LineItem::MenuDish { choices, .. } = &mut line.item {
        *choices = options.iter().map(|&option| option.to_owned()).collect();
    }
    line
}

#[test]
fn a_variation_is_charged_on_top_of_the_menu() {
    for (options, extra) in [
        (vec!["Normal"], 0),
        (vec!["Large"], 300),
        (vec!["Large", "Pepper", "Not in the catalog"], 350),
    ] {
        let mut house = with_variations(300, 50);
        house.send(vec![dish(1, SOUP, Some(STARTERS)), chosen(2, &options)]);
        assert_eq!(bill(&house.state, S1).total, Cents(1750 + extra));
    }
}

#[test]
fn a_variation_price_is_copied_when_sent() {
    let mut house = with_variations(300, 50);
    house.send(vec![chosen(1, &["Large"])]);
    house.ok(Command::UpsertArticle(article(
        STEAK,
        "Steak",
        Station::Kitchen,
        None,
    )));
    assert_eq!(bill(&house.state, S1).total, Cents(1000 + 250 + 300));
}

#[test]
fn a_cheaper_variation_never_leaves_a_negative_bill() {
    let mut house = with_variations(-5000, 0);
    house.send(vec![dish(1, SOUP, Some(STARTERS))]);
    house.pay(1);
    house.send(vec![chosen(2, &["Large"])]);
    let bill = bill(&house.state, S1);
    assert_eq!(bill.total, Cents(1500));
    assert_eq!(bill.due, Cents(500));
}
