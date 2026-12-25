//! What taking an order needs from the views: search, options, repeating a
//! round and the daily menu.

use std::collections::BTreeMap;

use client::{ActResult, Action, Refusal, ShownAllergies, Why, views};
use domain::{
    Allergen, Article, ArticleId, Cents, Command, Component, ComponentId, Course, DailyMenu,
    MenuCourse, MenuDish, MenuId, Presence, Release, Role, Station, TableId, TableKind, Variation,
    VariationOption,
};
use protocol::{ErrorCode, Secret};
use uuid::Uuid;

use crate::support::{
    ANNA, BEER, BERTA, House, Phone, STEAK, T1, T2, article, eventually, table_named,
};

const BREAD: ArticleId = ArticleId(Uuid::from_u128(20));
const PANCAKES: ArticleId = ArticleId(Uuid::from_u128(21));
const ONION: ComponentId = ComponentId(Uuid::from_u128(1));
const MENU: MenuId = MenuId(Uuid::from_u128(1));

fn restaurant(house: &House) -> Phone {
    restaurant_and_admin(house).1
}

/// The restaurant with a waiter, and the device that set it up.
fn restaurant_and_admin(house: &House) -> (Phone, Phone) {
    let admin = house.admin();
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T1,
        TableKind::Inside,
    ))));
    admin.ok(Action::Admin(article(BEER)));
    admin.ok(Action::Admin(article(STEAK)));
    admin.ok(Action::Admin(Command::UpsertArticle(Article {
        id: BREAD,
        name: "Pà amb tomàquet".to_owned(),
        category: "Snacks".to_owned(),
        position: 0,
        price: Cents(350),
        station: Station::Kitchen,
        course: Some(Course::Starters),
        variations: vec![Variation {
            name: "Bread".to_owned(),
            required: true,
            options: vec![VariationOption {
                name: "Toasted".to_owned(),
                supplement: Cents(0),
                allergens: BTreeMap::new(),
            }],
        }],
        components: vec![Component {
            id: ONION,
            name: "Onion".to_owned(),
            allergens: BTreeMap::new(),
        }],
        reviewed: true,
        added_allergens: [(Allergen::Gluten, Presence::Contains)].into(),
        usual: false,
    })));
    admin.ok(Action::Admin(Command::UpsertDailyMenu(DailyMenu {
        id: MENU,
        name: "Menu".to_owned(),
        full: Cents(1800),
        half: Cents(1300),
        extra_dish: Cents(500),
        dishes: [(STEAK, MenuCourse::Main), (BREAD, MenuCourse::Starter)]
            .map(|(article, course)| MenuDish {
                article,
                course,
                supplement: Cents(0),
            })
            .to_vec(),
    })));
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T2,
        TableKind::Inside,
    ))));
    admin.idle();
    let waiter = Phone::waiter(&admin, ANNA);
    (admin, waiter)
}

fn done(phone: &Phone, action: Action) {
    let result = phone.act(action);
    assert!(
        matches!(result, ActResult::Done | ActResult::Queued(_)),
        "{result:?}"
    );
}

fn add(phone: &Phone, article: ArticleId) {
    done(
        phone,
        Action::DraftAdd {
            table: T1,
            article,
            choices: Vec::new(),
            removed: Vec::new(),
            note: String::new(),
        },
    );
}

fn send(phone: &Phone) {
    done(
        phone,
        Action::SendDraft {
            table: T1,
            release: Release::First,
        },
    );
    phone.idle();
}

fn draft_names(phone: &Phone) -> Vec<String> {
    let draft = phone.look(|look| views::draft(look, T1));
    draft.lines.into_iter().map(|line| line.name).collect()
}

#[test]
fn search_needs_no_accents_and_matches_the_start_of_words() {
    let house = House::new();
    let phone = restaurant(&house);
    let found = |query: &str| {
        phone
            .look(|look| views::search(look, T1, query))
            .into_iter()
            .map(|tile| tile.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(found("tomaquet"), [BREAD]);
    assert_eq!(found("PA amb"), [BREAD]);
    assert_eq!(found("omaquet"), []);
    assert_eq!(found("  "), []);
}

#[test]
fn tiles_carry_what_their_options_need() {
    let house = House::new();
    let phone = restaurant(&house);
    let menu = phone.look(|look| views::menu(look, T1));
    let bread = menu
        .categories
        .iter()
        .flat_map(|category| &category.articles)
        .find(|tile| tile.id == BREAD)
        .unwrap();
    let names: Vec<_> = menu.categories.iter().map(|c| c.name.as_str()).collect();
    // By the place of their first article, not by name.
    assert_eq!(names, ["Snacks", "Category 1", "Category 2"]);
    assert!(bread.needs_choice);
    assert_eq!(bread.variations[0].options[0].name, "Toasted");
    assert_eq!(bread.components[0].id, ONION);
    assert_eq!(
        bread.allergens,
        Some(vec![(Allergen::Gluten, Presence::Contains)])
    );
    let dish = &menu.menus[0].dishes[1];
    assert_eq!(dish.variations[0].name, "Bread");
    add(&phone, BREAD);
    let draft = phone.look(|look| views::draft(look, T1));
    assert_eq!(draft.lines[0].article, Some(BREAD));
}

#[test]
fn a_round_is_sent_again_or_opened_to_edit() {
    let house = House::new();
    let phone = restaurant(&house);
    add(&phone, BEER);
    add(&phone, BEER);
    add(&phone, STEAK);
    send(&phone);
    let round = |phone: &Phone| {
        phone
            .look(|look| views::table(look, T1))
            .unwrap()
            .last_round
            .into_iter()
            .map(|line| (line.name, line.count))
            .collect::<Vec<_>>()
    };
    assert_eq!(round(&phone), [("Beer".to_owned(), 2)]);

    // Something half written stays as it is.
    add(&phone, STEAK);
    done(&phone, Action::RepeatRound { table: T1 });
    phone.idle();
    assert_eq!(draft_names(&phone), ["Steak"]);
    let now = phone.look(|look| views::table(look, T1)).unwrap().now;
    assert_eq!(now.iter().filter(|unit| unit.name == "Beer").count(), 4);

    done(&phone, Action::DraftRepeat { table: T1 });
    assert_eq!(draft_names(&phone), ["Steak", "Beer", "Beer"]);
}

#[test]
fn a_menu_keeps_its_price_without_its_first_dish_and_copies_to_the_next() {
    let house = House::new();
    let phone = restaurant(&house);
    let dish = |person, article| Action::DraftAddMenuDish {
        table: T1,
        menu: MENU,
        person,
        article,
        choices: Vec::new(),
        removed: Vec::new(),
    };
    done(&phone, dish(None, BREAD));
    let first = phone.look(|look| views::draft(look, T1)).lines[0].unit;
    done(&phone, dish(Some(first), STEAK));
    let draft = phone.look(|look| views::draft(look, T1));
    assert_eq!(draft.total, Cents(1800));
    assert_eq!(draft.lines[0].half, Some(false));

    done(
        &phone,
        Action::DraftCopyPerson {
            table: T1,
            person: first,
        },
    );
    assert_eq!(phone.look(|look| views::draft(look, T1)).total, Cents(3600));

    done(
        &phone,
        Action::DraftRemove {
            table: T1,
            unit: first,
        },
    );
    let draft = phone.look(|look| views::draft(look, T1));
    assert_eq!(draft.total, Cents(1300 + 1800));
    assert_eq!(
        draft
            .lines
            .iter()
            .filter(|line| line.half == Some(true))
            .count(),
        1
    );
}

#[test]
fn a_line_is_written_once_more() {
    let house = House::new();
    let phone = restaurant(&house);
    add(&phone, BEER);
    let unit = phone.look(|look| views::draft(look, T1)).lines[0].unit;
    done(&phone, Action::DraftDuplicate { table: T1, unit });
    assert_eq!(draft_names(&phone), ["Beer", "Beer"]);
}

#[test]
fn a_half_written_order_moves_with_its_table() {
    let house = House::new();
    let phone = restaurant(&house);
    add(&phone, BEER);
    send(&phone);
    add(&phone, STEAK);
    let sitting = phone
        .look(|look| views::table(look, T1))
        .unwrap()
        .sitting
        .unwrap();

    done(&phone, Action::MoveSitting { sitting, table: T2 });
    phone.idle();

    assert!(draft_names(&phone).is_empty());
    let moved = phone.look(|look| views::draft(look, T2));
    assert_eq!(moved.lines.len(), 1);
}

#[test]
fn a_special_dish_for_the_kitchen_is_sent_without_choosing_a_course() {
    let house = House::new();
    let phone = restaurant(&house);
    done(
        &phone,
        Action::DraftAddSpecial {
            table: T1,
            text: "White rice".to_owned(),
            station: Station::Kitchen,
            price: None,
            course: None,
        },
    );
    send(&phone);
    let sections = phone.look(|look| views::table(look, T1)).unwrap().sections;
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].course, Course::Mains);
    assert_eq!(sections[0].units[0].name, "White rice");
}

/// A device of the bar, which orders only at its own table (T2 of the house).
fn bar(admin: &Phone) -> Phone {
    device(admin, Role::Bar, "Bar")
}

fn device(admin: &Phone, role: Role, name: &str) -> Phone {
    let pairing = admin.pairing(role);
    let phone = Phone::new();
    phone.client.pair_with(&pairing, name).unwrap();
    phone.idle();
    phone
}

fn add_at(phone: &Phone, table: TableId, article: ArticleId) {
    done(
        phone,
        Action::DraftAdd {
            table,
            article,
            choices: Vec::new(),
            removed: Vec::new(),
            note: String::new(),
        },
    );
}

#[test]
fn a_device_that_takes_no_orders_there_queues_nothing_and_keeps_the_draft() {
    let house = House::new();
    let admin = house.admin();
    let bar = bar(&admin);
    let kitchen = device(&admin, Role::Kitchen, "Kitchen");
    for (phone, table) in [(&admin, T1), (&admin, T2), (&bar, T1), (&kitchen, T2)] {
        add_at(phone, table, BEER);
        let result = phone.act(Action::SendDraft {
            table,
            release: Release::Hold,
        });
        assert_eq!(result, ActResult::Refused(Refusal::NotAllowed));
        assert_eq!(phone.client.queued(), 0);
        let draft = phone.look(|look| views::draft(look, table));
        assert_eq!(draft.lines.len(), 1);
        done(phone, Action::DraftClear { table });
    }
}

#[test]
fn an_order_the_server_refuses_goes_back_to_the_draft_and_says_so() {
    let house = House::new();
    let admin = house.admin();
    let bar = bar(&admin);
    bar.gate.close();
    add_at(&bar, T2, BEER);
    add_at(&bar, T2, STEAK);
    let before = bar.look(|look| views::draft(look, T2));
    done(
        &bar,
        Action::SendDraft {
            table: T2,
            release: Release::Hold,
        },
    );
    // While it was away, the table stopped being the bar's.
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T2,
        TableKind::Inside,
    ))));
    admin.idle();
    bar.gate.open();
    eventually("refused", || {
        !bar.look(views::connection).problems.is_empty()
    });

    assert_eq!(bar.look(|look| views::draft(look, T2)), before);
    let problem = bar.look(views::connection).problems[0].clone();
    assert_eq!(problem.why, Why::Failed(ErrorCode::Forbidden));
    assert_eq!(problem.table, Some(T2));
    assert!(problem.held);

    // Nothing of it left to send: nothing left to warn about.
    done(&bar, Action::DraftClear { table: T2 });
    assert!(!bar.look(views::connection).problems[0].held);
}

#[test]
fn a_refused_order_taken_again_leaves_no_second_copy_in_the_draft() {
    let house = House::new();
    let admin = house.admin();
    let bar = bar(&admin);
    bar.gate.close();
    add_at(&bar, T2, BEER);
    done(
        &bar,
        Action::SendDraft {
            table: T2,
            release: Release::Hold,
        },
    );
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T2,
        TableKind::Inside,
    ))));
    admin.idle();
    bar.gate.open();
    eventually("refused", || {
        !bar.look(views::connection).problems.is_empty()
    });
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T2,
        TableKind::Bar,
    ))));
    admin.idle();
    eventually("the table is the bar's again", || {
        bar.look(|look| look.state.tables[&T2].kind == TableKind::Bar)
    });

    let command = bar.look(views::connection).problems[0].command;
    done(&bar, Action::Retake { command });
    assert!(bar.look(|look| views::draft(look, T2)).lines.is_empty());
    assert!(bar.look(views::connection).problems.is_empty());
}

#[test]
fn sending_a_refused_order_again_from_the_draft_drops_its_problem() {
    let house = House::new();
    let admin = house.admin();
    let bar = bar(&admin);
    bar.gate.close();
    add_at(&bar, T2, BEER);
    done(
        &bar,
        Action::SendDraft {
            table: T2,
            release: Release::Hold,
        },
    );
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T2,
        TableKind::Inside,
    ))));
    admin.idle();
    bar.gate.open();
    eventually("refused", || {
        !bar.look(views::connection).problems.is_empty()
    });
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T2,
        TableKind::Bar,
    ))));
    admin.idle();
    eventually("the table is the bar's again", || {
        bar.look(|look| look.state.tables[&T2].kind == TableKind::Bar)
    });

    done(
        &bar,
        Action::SendDraft {
            table: T2,
            release: Release::Hold,
        },
    );
    assert!(bar.look(views::connection).problems.is_empty());
}

/// A sheet opened and saved at once: it saw what the screen shows.
fn allergies(phone: &Phone, table: TableId, list: &[Allergen]) {
    draft_sheet(phone, table, list, &sheet(phone, table));
}

/// What a sheet opened now shows.
fn sheet(phone: &Phone, table: TableId) -> ShownAllergies {
    phone.look(|look| views::draft(look, table)).shown_allergies
}

fn draft_sheet(phone: &Phone, table: TableId, list: &[Allergen], seen: &ShownAllergies) {
    done(
        phone,
        Action::DraftAllergies {
            table,
            allergies: list.to_vec(),
            note: seen.note.clone(),
            seen: seen.clone(),
        },
    );
}

/// Saves the sheet of an occupied table 1.
fn save(phone: &Phone, list: &[Allergen], note: &str, seen: &ShownAllergies) {
    let sitting = phone.look(|look| views::table(look, T1)).unwrap().sitting;
    done(
        phone,
        Action::SetTableAllergies {
            sitting: sitting.unwrap(),
            allergies: list.to_vec(),
            note: note.to_owned(),
            seen: seen.clone(),
        },
    );
}

/// What the order screen, the review and the table screen say about table 1.
fn shown(phone: &Phone) -> [Vec<Allergen>; 3] {
    phone.look(|look| {
        [
            views::draft(look, T1).allergies,
            views::review(look, T1).allergies,
            views::table(look, T1).unwrap().allergies,
        ]
    })
}

fn all(list: &[Allergen]) -> [Vec<Allergen>; 3] {
    [list.to_vec(), list.to_vec(), list.to_vec()]
}

/// The second waiter opens table 1 with these allergies, and the first sees it.
fn opened_by_another(admin: &Phone, first: &Phone, list: &[Allergen]) -> Phone {
    let second = Phone::waiter(admin, BERTA);
    if !list.is_empty() {
        allergies(&second, T1, list);
    }
    add(&second, BEER);
    send(&second);
    eventually("the order of the other waiter", || {
        first
            .look(|look| views::table(look, T1))
            .unwrap()
            .sitting
            .is_some()
    });
    second
}

#[test]
fn an_allergy_saved_on_an_occupied_table_shows_and_can_be_taken_back() {
    use Allergen::{Gluten, Milk};
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    allergies(&first, T1, &[Gluten]);
    opened_by_another(&admin, &first, &[]);
    assert_eq!(shown(&first), all(&[Gluten]));

    let save = |list: &[Allergen]| {
        save(&first, list, "", &sheet(&first, T1));
        first.idle();
    };
    save(&[Gluten, Milk]);
    assert_eq!(shown(&first), all(&[Gluten, Milk]));
    save(&[Milk]);
    assert_eq!(shown(&first), all(&[Milk]));
}

#[test]
fn no_allergy_saved_before_never_hides_the_one_of_another_waiter() {
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    allergies(&first, T1, &[]);
    opened_by_another(&admin, &first, &[Allergen::Gluten]);
    assert_eq!(shown(&first), all(&[Allergen::Gluten]));
    let bread = first
        .look(|look| views::search(look, T1, "pa"))
        .pop()
        .unwrap();
    assert_eq!(bread.clash, domain::Clash::Contains);
}

#[test]
fn the_allergies_of_two_waiters_add_up() {
    use Allergen::{Gluten, Milk};
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    allergies(&first, T1, &[Gluten]);
    let second = opened_by_another(&admin, &first, &[Milk]);
    assert_eq!(shown(&first), all(&[Gluten, Milk]));
    add(&first, BEER);
    send(&first);
    eventually("both allergies on the table", || {
        second
            .look(|look| views::table(look, T1))
            .unwrap()
            .allergies
            == [Gluten, Milk]
    });
}

#[test]
fn a_refused_order_keeps_its_allergies_over_a_later_none() {
    let house = House::new();
    let admin = house.admin();
    let bar = bar(&admin);
    bar.gate.close();
    allergies(&bar, T2, &[Allergen::Gluten]);
    add_at(&bar, T2, BEER);
    done(
        &bar,
        Action::SendDraft {
            table: T2,
            release: Release::Hold,
        },
    );
    allergies(&bar, T2, &[]);
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T2,
        TableKind::Inside,
    ))));
    admin.idle();
    bar.gate.open();
    eventually("refused", || {
        !bar.look(views::connection).problems.is_empty()
    });
    assert_eq!(
        bar.look(|look| views::draft(look, T2)).allergies,
        [Allergen::Gluten]
    );

    // A sheet opened before they came back does not take them away.
    draft_sheet(&bar, T2, &[], &ShownAllergies::default());
    assert_eq!(
        bar.look(|look| views::draft(look, T2)).allergies,
        [Allergen::Gluten]
    );
    draft_sheet(&bar, T2, &[], &sheet(&bar, T2));
    assert!(bar.look(|look| views::draft(look, T2)).allergies.is_empty());
}

#[test]
fn a_refused_move_brings_the_draft_back_and_says_so() {
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    add(&first, BEER);
    send(&first);
    add(&first, STEAK);
    let sitting = first
        .look(|look| views::table(look, T1))
        .unwrap()
        .sitting
        .unwrap();

    // The other waiter takes table 2 while this one cannot know.
    first.offline();
    let second = Phone::waiter(&admin, BERTA);
    add_at(&second, T2, BEER);
    done(
        &second,
        Action::SendDraft {
            table: T2,
            release: Release::First,
        },
    );
    second.idle();
    done(&first, Action::MoveSitting { sitting, table: T2 });
    first.gate.open();
    eventually("refused", || {
        !first.look(views::connection).problems.is_empty()
    });

    assert!(first.look(|look| views::draft(look, T2)).lines.is_empty());
    assert_eq!(draft_names(&first), ["Steak"]);
    let problem = first.look(views::connection).problems[0].clone();
    assert_eq!(problem.table, Some(T2));
    assert_eq!(problem.stayed_at, Some(T1));

    // Carrying on at its table is the answer to the message.
    send(&first);
    assert!(first.look(views::connection).problems.is_empty());
}

#[test]
fn saving_a_sheet_never_removes_an_allergy_that_came_after_it_opened() {
    use Allergen::{Eggs, Gluten, Milk};
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    let second = opened_by_another(&admin, &first, &[]);
    let save = |phone: &Phone, list: &[Allergen], seen: &ShownAllergies| {
        save(phone, list, "", seen);
        phone.idle();
    };
    let arrives = |phone: &Phone, list: &[Allergen]| {
        eventually("the allergies of the other waiter", || {
            phone.look(|look| views::table(look, T1)).unwrap().allergies == list
        });
    };

    // Opened with nothing on the table.
    let nothing = ShownAllergies::default();
    save(&second, &[Milk], &nothing);
    arrives(&first, &[Milk]);
    save(&first, &[Gluten], &nothing);
    assert_eq!(shown(&first), all(&[Gluten, Milk]));

    // "No allergy" on a sheet that did not see the last one.
    arrives(&second, &[Gluten, Milk]);
    let before = sheet(&first, T1);
    save(&second, &[Gluten, Eggs, Milk], &sheet(&second, T1));
    arrives(&first, &[Gluten, Eggs, Milk]);
    save(&first, &[], &before);
    assert_eq!(shown(&first), all(&[Eggs]));
    arrives(&second, &[Eggs]);
}

/// Both phones say these allergies and this note.
fn both_say(phones: [&Phone; 2], list: &[Allergen], note: &str) {
    for phone in phones {
        eventually("the same on both phones", || {
            let shown = sheet(phone, T1);
            let table = phone.look(|look| views::table(look, T1)).unwrap();
            table.allergies == list && shown == table.shown_allergies && shown.note == note
        });
    }
}

#[test]
fn of_two_phones_one_offline_each_adds_an_allergy_and_both_stay() {
    use Allergen::{Gluten, Milk};
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    let second = opened_by_another(&admin, &first, &[]);
    second.idle();
    second.offline();
    let nothing = ShownAllergies::default();
    save(&second, &[Milk], "", &nothing);
    save(&first, &[Gluten], "", &nothing);
    first.idle();
    second.gate.open();
    second.idle();
    both_say([&first, &second], &[Gluten, Milk], "");
}

#[test]
fn one_phone_removes_what_it_saw_while_the_other_adds() {
    use Allergen::{Gluten, Milk, Nuts};
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    let second = opened_by_another(&admin, &first, &[Gluten, Nuts]);
    second.idle();
    both_say([&first, &second], &[Gluten, Nuts], "");
    second.offline();
    save(&second, &[Nuts], "", &sheet(&second, T1));
    save(&first, &[Gluten, Milk, Nuts], "", &sheet(&first, T1));
    first.idle();
    second.gate.open();
    second.idle();
    both_say([&first, &second], &[Milk, Nuts], "");
}

#[test]
fn an_allergy_one_phone_removes_and_the_other_tells_stays() {
    use Allergen::Gluten;
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    let second = opened_by_another(&admin, &first, &[]);
    second.idle();
    second.offline();
    // The other waiter was told of the gluten too, and could not see it here.
    save(&first, &[Gluten], "", &ShownAllergies::default());
    first.idle();
    let seen = sheet(&first, T1);
    save(&second, &[Gluten], "", &ShownAllergies::default());
    second.gate.open();
    second.idle();
    save(&first, &[], "", &seen);
    first.idle();
    both_say([&first, &second], &[Gluten], "");
}

#[test]
fn a_note_is_never_erased_by_a_phone_that_did_not_see_it() {
    use Allergen::Gluten;
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    let second = opened_by_another(&admin, &first, &[]);
    second.idle();
    second.offline();
    save(&second, &[Gluten], "", &ShownAllergies::default());
    save(&first, &[], " menu 2 ", &ShownAllergies::default());
    first.idle();
    second.gate.open();
    second.idle();
    both_say([&first, &second], &[Gluten], "menu 2");

    // Seen, it can be changed and taken away.
    save(&second, &[Gluten], "the child", &sheet(&second, T1));
    second.idle();
    both_say([&first, &second], &[Gluten], "the child");
    save(&first, &[Gluten], "", &sheet(&first, T1));
    first.idle();
    both_say([&first, &second], &[Gluten], "");
}

#[test]
fn a_note_written_before_the_first_order_travels_with_it() {
    let house = House::new();
    let (admin, first) = restaurant_and_admin(&house);
    let second = Phone::waiter(&admin, BERTA);
    done(
        &first,
        Action::DraftAllergies {
            table: T1,
            allergies: Vec::new(),
            note: "menu 2".to_owned(),
            seen: sheet(&first, T1),
        },
    );
    assert_eq!(sheet(&first, T1).note, "menu 2");
    add(&first, BEER);
    send(&first);
    first.idle();
    both_say([&first, &second], &[], "menu 2");
}

/// The bar with people at table 2, then offline while administration makes
/// that table one it may not serve.
fn refused_change(send_first: bool) -> Phone {
    let house = House::new();
    let admin = house.admin();
    let bar = bar(&admin);
    let order = || {
        add_at(&bar, T2, BEER);
        done(
            &bar,
            Action::SendDraft {
                table: T2,
                release: Release::Hold,
            },
        );
    };
    if !send_first {
        order();
        bar.idle();
    }
    bar.offline();
    if send_first {
        order();
    }
    let sitting = bar
        .look(|look| views::table(look, T2))
        .unwrap()
        .sitting
        .unwrap();
    done(
        &bar,
        Action::SetTableAllergies {
            sitting,
            allergies: vec![Allergen::Gluten],
            note: "menu 2".to_owned(),
            seen: ShownAllergies::default(),
        },
    );
    admin.ok(Action::Admin(Command::UpsertTable(table_named(
        T2,
        TableKind::Inside,
    ))));
    admin.idle();
    bar.gate.open();
    eventually("refused", || {
        bar.look(views::connection).problems.len() == 1 + usize::from(send_first)
    });
    bar
}

fn kept_and_told(bar: &Phone) {
    assert_eq!(sheet(bar, T2).note, "menu 2");
    assert_eq!(
        bar.look(|look| views::draft(look, T2)).allergies,
        [Allergen::Gluten]
    );
    assert_eq!(
        bar.look(|look| views::review(look, T2)).allergies,
        [Allergen::Gluten]
    );
    assert!(
        bar.look(views::connection)
            .problems
            .iter()
            .any(|problem| problem.allergies_refused && problem.table == Some(T2))
    );
    // Saving the sheet again is the answer to the message.
    draft_sheet(bar, T2, &[Allergen::Gluten], &sheet(bar, T2));
    assert!(
        !bar.look(views::connection)
            .problems
            .iter()
            .any(|problem| problem.allergies_refused)
    );
}

#[test]
fn a_refused_allergy_change_stays_in_sight_and_says_so() {
    kept_and_told(&refused_change(false));
}

#[test]
fn a_refused_allergy_change_survives_the_refusal_of_the_order_before_it() {
    kept_and_told(&refused_change(true));
}

#[test]
fn administration_sees_what_components_and_additions_hold() {
    let house = House::new();
    let admin = house.admin();
    let levels = |held: &[Allergen]| -> BTreeMap<Allergen, Presence> {
        held.iter().map(|&a| (a, Presence::Contains)).collect()
    };
    let cases = [
        (21, true, levels(&[Allergen::Milk]), levels(&[])),
        (
            22,
            true,
            levels(&[Allergen::Milk]),
            levels(&[Allergen::Gluten]),
        ),
        (23, true, levels(&[]), levels(&[])),
        (24, false, levels(&[Allergen::Milk]), levels(&[])),
    ];
    let id = |n: u128| ArticleId(Uuid::from_u128(n));
    for (n, reviewed, component, added_allergens) in cases {
        admin.ok(Action::Admin(Command::UpsertArticle(Article {
            id: id(n),
            name: format!("Dish {n}"),
            category: "Snacks".to_owned(),
            position: 0,
            price: Cents(350),
            station: Station::Kitchen,
            course: Some(Course::Starters),
            variations: Vec::new(),
            components: vec![Component {
                id: ONION,
                name: "Cheese".to_owned(),
                allergens: component,
            }],
            reviewed,
            added_allergens,
            usual: false,
        })));
    }
    admin.idle();
    let seen = admin.look(views::admin_allergens);
    assert_eq!(seen.get(&id(21)), Some(&levels(&[Allergen::Milk])));
    assert_eq!(
        seen.get(&id(22)),
        Some(&levels(&[Allergen::Gluten, Allergen::Milk]))
    );
    assert_eq!(seen.get(&id(23)), Some(&levels(&[])));
    assert_eq!(seen.get(&id(24)), None);
}

#[test]
fn the_menu_has_the_usual_ones_and_the_colours() {
    let house = House::new();
    let (admin, phone) = restaurant_and_admin(&house);
    let menu = phone.look(|look| views::menu(look, T1));
    assert!(menu.usual.is_empty());

    let Command::UpsertArticle(beer) = article(BEER) else {
        unreachable!()
    };
    admin.ok(Action::Admin(Command::UpsertArticle(Article {
        usual: true,
        ..beer
    })));
    let category = menu
        .categories
        .iter()
        .find(|category| category.articles.iter().any(|tile| tile.id == BEER));
    admin.ok(Action::Admin(Command::SetCategoryColour {
        category: category.unwrap().name.clone(),
        colour: 9,
    }));
    eventually("the usual one, in its colour", || {
        let menu = phone.look(|look| views::menu(look, T1));
        let mut usual = menu.usual.iter().map(|tile| (tile.id, tile.colour));
        usual.next() == Some((BEER, 9))
    });
}

#[test]
fn administration_learns_the_wifi_name() {
    let house = House::new();
    let admin = house.admin();
    admin.request(Action::SetWifi {
        name: "Demo wifi".to_owned(),
        password: Some(Secret::new("invented-password")),
    });
    admin.request(Action::ListDevices);
    eventually("the name", || {
        admin.look(|look| look.session.wifi.as_deref() == Some("Demo wifi"))
    });
}

/// Pancakes that hold gluten, with traces of eggs, and a sauce to choose: one
/// of them has milk.
fn pancakes(admin: &Phone) {
    let option = |name: &str, allergens: &[(Allergen, Presence)]| VariationOption {
        name: name.to_owned(),
        supplement: Cents(0),
        allergens: allergens.iter().copied().collect(),
    };
    let Command::UpsertArticle(steak) = article(STEAK) else {
        unreachable!()
    };
    admin.ok(Action::Admin(Command::UpsertArticle(Article {
        id: PANCAKES,
        name: "Pancakes".to_owned(),
        station: Station::Kitchen,
        reviewed: true,
        added_allergens: [
            (Allergen::Gluten, Presence::Contains),
            (Allergen::Eggs, Presence::Traces),
        ]
        .into(),
        variations: vec![Variation {
            name: "Sauce".to_owned(),
            required: true,
            options: vec![
                option("Honey", &[]),
                option("Cream", &[(Allergen::Milk, Presence::Contains)]),
            ],
        }],
        ..steak
    })));
    admin.idle();
}

fn marks(contains: &[Allergen], traces: &[Allergen], options: &[Allergen]) -> views::Marks {
    views::Marks {
        contains: contains.to_vec(),
        traces: traces.to_vec(),
        options: options.to_vec(),
    }
}

#[test]
fn the_mark_of_an_article_counts_the_options_to_choose() {
    use Allergen::{Eggs, Gluten, Milk};
    let house = House::new();
    let (admin, waiter) = restaurant_and_admin(&house);
    pancakes(&admin);
    let tile = |told: &[Allergen]| {
        allergies(&waiter, T1, told);
        waiter
            .look(|look| views::search(look, T1, "pancakes"))
            .remove(0)
    };
    eventually("the pancakes", || {
        waiter.look(|look| views::search(look, T1, "pancakes").len()) == 1
    });
    let milk = tile(&[Milk]);
    assert_eq!(milk.clash, domain::Clash::Contains);
    assert_eq!(milk.marks, marks(&[], &[], &[Milk]));
    let all = tile(&[Gluten, Eggs, Milk]);
    assert_eq!(all.marks, marks(&[Gluten], &[Eggs], &[Milk]));
    assert_eq!(all.option_allergens, [Milk]);
}

#[test]
fn a_line_warns_of_the_option_it_has_until_the_kitchen() {
    use Allergen::Milk;
    let house = House::new();
    let (admin, waiter) = restaurant_and_admin(&house);
    pancakes(&admin);
    eventually("the pancakes", || {
        waiter.look(|look| views::search(look, T1, "pancakes").len()) == 1
    });
    allergies(&waiter, T1, &[Milk]);
    for choices in [vec!["Cream".to_owned()], vec!["Honey".to_owned()], vec![]] {
        done(
            &waiter,
            Action::DraftAdd {
                table: T1,
                article: PANCAKES,
                choices,
                removed: Vec::new(),
                note: String::new(),
            },
        );
    }
    let expected = |choices: &[String]| match choices.first().map(String::as_str) {
        Some("Cream") => (domain::Clash::Contains, marks(&[Milk], &[], &[])),
        Some(_) => (domain::Clash::None, marks(&[], &[], &[])),
        // Nobody chose the sauce: it may be the one with milk.
        None => (domain::Clash::Contains, marks(&[], &[], &[Milk])),
    };
    let lines = waiter.look(|look| views::draft(look, T1)).lines;
    assert_eq!(lines.len(), 3);
    for line in lines {
        assert_eq!((line.clash, line.marks), expected(&line.choices));
    }

    send(&waiter);
    let view = waiter.look(|look| views::table(look, T1)).unwrap();
    let units: Vec<_> = view.sections.into_iter().flat_map(|s| s.units).collect();
    assert_eq!(units.len(), 3);
    for unit in units {
        assert_eq!((unit.clash, unit.marks), expected(&unit.choices));
    }
    let view = waiter.look(|look| views::station(look, Station::Kitchen));
    let lines: Vec<_> = view.tickets.into_iter().flat_map(|t| t.lines).collect();
    assert_eq!(lines.len(), 3);
    for line in lines {
        assert_eq!((line.clash, line.marks), expected(&line.choices));
    }
}
