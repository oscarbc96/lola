//! What administration keeps so that less has to be typed.

use std::collections::BTreeMap;

use domain::{
    Article, Cents, Command, Course, DailyMenu, MenuCourse, MenuDish, MenuId, State, Station,
    Table, TableId, TableKind, new_table,
};
use uuid::Uuid;

use crate::support::*;

const MENU: MenuId = MenuId(Uuid::from_u128(1));

fn menu(dishes: &[domain::ArticleId]) -> DailyMenu {
    DailyMenu {
        id: MENU,
        name: "Daily menu".to_owned(),
        full: Cents(1500),
        half: Cents(1000),
        extra_dish: Cents(400),
        dishes: dishes
            .iter()
            .map(|&article| MenuDish {
                article,
                course: MenuCourse::Starter,
                supplement: Cents(0),
            })
            .collect(),
    }
}

/// The JSON of something as it was stored before these fields existed.
fn without<T: serde::Serialize + serde::de::DeserializeOwned>(value: &T, fields: &[&str]) -> T {
    let mut json = serde_json::to_value(value).unwrap();
    let object = json.as_object_mut().unwrap();
    for field in fields {
        assert!(object.remove(*field).is_some(), "no field {field}");
    }
    serde_json::from_value(json).unwrap()
}

#[test]
fn what_was_stored_before_still_loads() {
    let mut old = article(SOUP, "Soup", Station::Kitchen, Some(Course::Starters));
    old.usual = true;
    let old: Article = without(&old, &["usual"]);
    assert!(!old.usual);

    let state: State = without(&State::default(), &["replaced_menus", "category_colours"]);
    assert_eq!(state, State::default());
}

#[test]
fn the_menu_that_was_replaced_is_kept() {
    let mut house = House::new();
    house.ok(Command::UpsertDailyMenu(menu(&[SOUP])));
    assert!(house.state.replaced_menus.is_empty());
    house.ok(Command::UpsertDailyMenu(menu(&[OLIVES])));
    assert_eq!(house.state.replaced_menus[&MENU], menu(&[SOUP]));
    // Saving the same dishes again, at another price, does not lose it.
    house.ok(Command::UpsertDailyMenu(DailyMenu {
        full: Cents(1600),
        ..menu(&[OLIVES])
    }));
    assert_eq!(house.state.replaced_menus[&MENU], menu(&[SOUP]));
}

fn in_category(id: domain::ArticleId, category: &str, position: u32) -> Command {
    Command::UpsertArticle(Article {
        category: category.to_owned(),
        position,
        ..article(id, "Invented", Station::Kitchen, None)
    })
}

fn set_colour(category: &str, colour: u8) -> Command {
    Command::SetCategoryColour {
        category: category.to_owned(),
        colour,
    }
}

fn colours(house: &House) -> BTreeMap<&str, u8> {
    let colours = house.state.category_colours.iter();
    colours
        .map(|(name, &colour)| (name.as_str(), colour))
        .collect()
}

#[test]
fn a_category_keeps_its_colour() {
    let mut house = House::new();
    // Every article of the house is in the same category, with the first one.
    assert_eq!(colours(&house), BTreeMap::from([("Demo", 0)]));
    house.ok(in_category(SOUP, "Soups", 0));
    assert_eq!(colours(&house), BTreeMap::from([("Demo", 0), ("Soups", 1)]));
    house.ok(set_colour("Demo", 5));
    house.ok(in_category(OLIVES, "Snacks", 0));
    assert_eq!(
        colours(&house),
        BTreeMap::from([("Demo", 5), ("Soups", 1), ("Snacks", 0)])
    );
    // There are twelve.
    house.ok(set_colour("Soups", 14));
    assert_eq!(colours(&house)["Soups"], 2);
}

#[test]
fn setting_a_colour_keeps_what_the_others_show() {
    let mut house = House::new();
    house.ok(in_category(SOUP, "Soups", 0));
    // Data from before colours were kept: they are shown by their order.
    house.state.category_colours.clear();
    house.ok(set_colour("Demo", 5));
    assert_eq!(colours(&house), BTreeMap::from([("Demo", 5), ("Soups", 1)]));
}

#[test]
fn a_new_table_takes_a_number_nobody_has() {
    let table = |n: u128, name: &str, kind| Table {
        id: TableId(Uuid::from_u128(n)),
        name: name.to_owned(),
        kind,
        position: n as u32,
    };
    let id = TableId(Uuid::from_u128(9));
    let tables = [
        table(1, "1", TableKind::Inside),
        table(2, "2", TableKind::Inside),
        table(3, "3", TableKind::Terrace),
        table(4, "4", TableKind::Terrace),
    ];
    let new = |tables: &[Table], kind| new_table(tables, kind, id, "Bar").name;
    assert_eq!(new(&tables, TableKind::Inside), "5");
    assert_eq!(new(&tables, TableKind::Terrace), "5");
    assert_eq!(new(&tables[..2], TableKind::Terrace), "T3");
    assert_eq!(new(&[], TableKind::Terrace), "T1");
    assert_eq!(new(&[], TableKind::Inside), "1");
    assert_eq!(new(&tables, TableKind::Bar), "Bar");
    assert_eq!(new_table(&tables, TableKind::Inside, id, "Bar").position, 5);
    // The number counts, not the name: "16" and "T16" are the same one.
    let tables = [
        table(1, "15", TableKind::Inside),
        table(2, "T16", TableKind::Terrace),
    ];
    assert_eq!(new(&tables, TableKind::Inside), "17");
}
