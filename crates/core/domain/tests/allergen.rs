//! Allergens of an article and of a table, spec section 7 "Al·lèrgens".

use std::collections::BTreeMap;

use domain::{
    Allergen, AllergenInfo, AllergyNote, Article, Audience, Cents, Clash, Command, CommandId,
    Component, ComponentId, Event, NoticeKind, Presence, Release, SeenAllergy, Station, Variation,
    VariationOption, allergens, clash, options_may_hold,
};
use uuid::Uuid;

use crate::support::*;

const NUTS: ComponentId = ComponentId(Uuid::from_u128(1));
const SAUCE: ComponentId = ComponentId(Uuid::from_u128(2));

fn component(id: ComponentId, holds: &[(Allergen, Presence)]) -> Component {
    Component {
        id,
        name: "Demo".to_owned(),
        allergens: holds.iter().copied().collect(),
    }
}

/// A salad with nuts and a sauce that may hold traces of them.
fn salad() -> Article {
    Article {
        components: vec![
            component(NUTS, &[(Allergen::Nuts, Presence::Contains)]),
            component(
                SAUCE,
                &[
                    (Allergen::Nuts, Presence::Traces),
                    (Allergen::Milk, Presence::Contains),
                ],
            ),
        ],
        reviewed: true,
        ..article(SOUP, "Salad", Station::Kitchen, None)
    }
}

fn known(holds: &[(Allergen, Presence)]) -> AllergenInfo {
    AllergenInfo::Known(holds.iter().copied().collect())
}

#[test]
fn contains_wins_over_traces() {
    assert_eq!(
        allergens(&salad(), &[], &[]),
        known(&[
            (Allergen::Milk, Presence::Contains),
            (Allergen::Nuts, Presence::Contains),
        ])
    );
}

#[test]
fn removing_a_component_removes_its_allergens() {
    assert_eq!(
        allergens(&salad(), &[], &[NUTS]),
        known(&[
            (Allergen::Milk, Presence::Contains),
            (Allergen::Nuts, Presence::Traces),
        ])
    );
    assert_eq!(allergens(&salad(), &[], &[NUTS, SAUCE]), known(&[]));
}

#[test]
fn manual_allergen_survives_component_removal() {
    let article = Article {
        added_allergens: BTreeMap::from([(Allergen::Nuts, Presence::Contains)]),
        ..salad()
    };
    assert_eq!(
        allergens(&article, &[], &[NUTS, SAUCE]),
        known(&[(Allergen::Nuts, Presence::Contains)])
    );
}

#[test]
fn unknown_is_never_safe() {
    let article = Article {
        reviewed: false,
        ..salad()
    };
    let info = allergens(&article, &[], &[NUTS, SAUCE]);
    assert_eq!(info, AllergenInfo::Unknown);
    assert_eq!(clash(&info, &[Allergen::Nuts]), Clash::Unknown);
    assert_eq!(clash(&info, &[]), Clash::Unknown);
}

/// The salad with its bread to choose, one of them with sesame, and an egg that
/// can be added.
fn salad_with_options() -> Article {
    let option = |name: &str, holds: &[(Allergen, Presence)]| VariationOption {
        name: name.to_owned(),
        supplement: Cents(0),
        allergens: holds.iter().copied().collect(),
    };
    let variation = |name: &str, required, options| Variation {
        name: name.to_owned(),
        required,
        options,
    };
    Article {
        variations: vec![
            variation(
                "Bread",
                true,
                vec![
                    option("Plain", &[]),
                    option("Seeded", &[(Allergen::Sesame, Presence::Contains)]),
                ],
            ),
            variation(
                "Extras",
                false,
                vec![option("Egg", &[(Allergen::Eggs, Presence::Contains)])],
            ),
        ],
        ..salad()
    }
}

fn chosen(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

#[test]
fn an_option_warns_only_when_it_is_chosen() {
    let salad = salad_with_options();
    let with = |names: &[&str]| {
        let info = allergens(&salad, &chosen(names), &[]);
        clash(&info, &[Allergen::Sesame])
    };
    assert_eq!(with(&["Seeded"]), Clash::Contains);
    assert_eq!(with(&["Plain"]), Clash::None);
    assert_eq!(with(&["Plain", "Egg"]), Clash::None);
}

#[test]
fn removing_a_component_keeps_what_the_option_brings() {
    let mut salad = salad_with_options();
    salad.variations[0].options[1].allergens = [(Allergen::Nuts, Presence::Contains)].into();
    assert_eq!(
        allergens(&salad, &chosen(&["Seeded"]), &[NUTS, SAUCE]),
        known(&[(Allergen::Nuts, Presence::Contains)])
    );
}

#[test]
fn an_option_does_not_make_an_article_reviewed() {
    let article = Article {
        reviewed: false,
        ..salad_with_options()
    };
    assert_eq!(
        allergens(&article, &chosen(&["Seeded"]), &[]),
        AllergenInfo::Unknown
    );
}

#[test]
fn an_option_that_is_no_longer_there_is_unknown() {
    assert_eq!(
        allergens(&salad_with_options(), &chosen(&["Rye"]), &[]),
        AllergenInfo::Unknown
    );
}

#[test]
fn what_is_still_to_choose_may_hold_what_any_option_holds() {
    let salad = salad_with_options();
    let held = |choices: Option<&[&str]>| {
        let choices = choices.map(chosen);
        options_may_hold(&salad, choices.as_deref())
            .into_keys()
            .collect::<Vec<_>>()
    };
    // On the menu, before any choice: every option counts.
    assert_eq!(held(None), [Allergen::Eggs, Allergen::Sesame]);
    // Once ordered, only a required choice that nobody made is open.
    assert_eq!(held(Some(&[])), [Allergen::Sesame]);
    assert_eq!(held(Some(&["Egg"])), [Allergen::Sesame]);
    assert_eq!(held(Some(&["Plain"])), []);
}

#[test]
fn an_option_in_two_choices_answers_only_one() {
    let mut salad = salad_with_options();
    let mut side = salad.variations[0].clone();
    side.name = "Side".to_owned();
    side.options[1].name = "Nutty".to_owned();
    side.options[1].allergens = [(Allergen::Nuts, Presence::Contains)].into();
    salad.variations.push(side);
    let held = |choices: &[&str]| {
        options_may_hold(&salad, Some(&chosen(choices)))
            .into_keys()
            .collect::<Vec<_>>()
    };
    // One "Plain": of the bread or of the side, the other is still open.
    assert_eq!(held(&["Plain"]), [Allergen::Nuts, Allergen::Sesame]);
    assert_eq!(held(&["Plain", "Plain"]), []);
    // The other name says which one "Plain" was for.
    assert_eq!(held(&["Plain", "Nutty"]), []);
    assert_eq!(held(&["Seeded"]), [Allergen::Nuts]);
}

#[test]
fn articles_from_before_the_allergens_of_an_option_still_load() {
    let mut now = salad_with_options();
    let mut stored = serde_json::to_value(&now).unwrap();
    for variation in stored["variations"].as_array_mut().unwrap() {
        for option in variation["options"].as_array_mut().unwrap() {
            option.as_object_mut().unwrap().remove("allergens").unwrap();
        }
    }
    for variation in &mut now.variations {
        for option in &mut variation.options {
            option.allergens.clear();
        }
    }
    let event = serde_json::json!({ "ArticleUpserted": stored });
    let event: Event = serde_json::from_value(event).expect("an old event loads");
    assert_eq!(event, Event::ArticleUpserted(now.clone()));
    let queued = serde_json::json!({ "UpsertArticle": stored });
    let queued: Command = serde_json::from_value(queued).expect("an old change loads");
    assert_eq!(queued, Command::UpsertArticle(now.clone()));
    let article: Article = serde_json::from_value(stored).expect("an old article loads");
    assert_eq!(article, now);
}

#[test]
fn the_worst_clash_with_the_table_counts() {
    let info = known(&[
        (Allergen::Milk, Presence::Traces),
        (Allergen::Nuts, Presence::Contains),
    ]);
    assert_eq!(clash(&info, &[Allergen::Fish]), Clash::None);
    assert_eq!(clash(&info, &[Allergen::Milk]), Clash::Traces);
    assert_eq!(
        clash(&info, &[Allergen::Milk, Allergen::Nuts]),
        Clash::Contains
    );
}

fn change(added: &[Allergen], removed: &[SeenAllergy]) -> Command {
    Command::SetTableAllergies {
        sitting: S1,
        added: added.to_vec(),
        removed: removed.to_vec(),
        note: None,
    }
}

fn add(allergies: &[Allergen]) -> Command {
    change(allergies, &[])
}

/// What a sheet opened now knows about an allergy.
fn seen(house: &House, allergen: Allergen) -> SeenAllergy {
    SeenAllergy {
        allergen,
        added_by: house.sitting().allergy_marks.get(&allergen).copied(),
    }
}

fn known_allergies(house: &House) -> Vec<Allergen> {
    house.sitting().allergies.iter().copied().collect()
}

fn note(text: &str, seen: &str) -> AllergyNote {
    AllergyNote {
        text: text.to_owned(),
        seen: seen.to_owned(),
    }
}

fn write(text: &str, seen: &str) -> Command {
    Command::SetTableAllergies {
        sitting: S1,
        added: Vec::new(),
        removed: Vec::new(),
        note: Some(note(text, seen)),
    }
}

fn added(allergies: &[Allergen]) -> NoticeKind {
    NoticeKind::AllergiesAdded {
        allergies: allergies.to_vec(),
    }
}

#[test]
fn allergy_set_after_sending_raises_notice() {
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS)), line(2, BEER, None)]);
    house.ok(add(&[Allergen::Nuts]));
    assert!(house.sitting().allergies.contains(&Allergen::Nuts));
    for station in [Station::Kitchen, Station::Bar] {
        assert_eq!(
            house.notices(Audience::Station(station)),
            [added(&[Allergen::Nuts])]
        );
    }
    // One that is there already warns nobody, nor does taking one away.
    house.ok(add(&[Allergen::Nuts]));
    let nuts = seen(&house, Allergen::Nuts);
    house.ok(change(&[], &[nuts]));
    assert!(house.sitting().allergies.is_empty());
    assert_eq!(house.state.notices.len(), 2);
}

#[test]
fn only_stations_with_something_left_are_warned() {
    let mut house = House::with(vec![
        line(1, STEAK, Some(MAINS)),
        line(2, BEER, None),
        line(3, SOUP, Some(STARTERS)),
    ]);
    house.tap(2, 1);
    house.serve(2).expect("the beer is served");
    house.cancel(1);
    house.cancel(3);
    house.ok(add(&[Allergen::Nuts]));
    for station in [Station::Kitchen, Station::Bar] {
        assert!(
            !house
                .notices(Audience::Station(station))
                .contains(&added(&[Allergen::Nuts]))
        );
    }
}

#[test]
fn an_allergy_sent_with_a_later_order_warns_about_the_earlier_units() {
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS))]);
    let mut command = order(T1, S1, vec![line(2, BEER, None)], Release::First);
    if let Command::SendOrder { allergies, .. } = &mut command {
        allergies.push(Allergen::Milk);
    }
    house.ok(command);
    assert_eq!(
        house.notices(Audience::Station(Station::Kitchen)),
        [added(&[Allergen::Milk])]
    );
    // The beer came with the allergy.
    assert!(house.notices(Audience::Station(Station::Bar)).is_empty());
}

#[test]
fn a_change_only_touches_what_it_names() {
    use Allergen::{Eggs, Milk, Nuts};
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS))]);
    house.ok(add(&[Milk, Nuts]));
    let milk = seen(&house, Milk);
    house.ok(add(&[Eggs]));
    house.ok(change(&[], &[milk]));
    assert_eq!(known_allergies(&house), [Eggs, Nuts]);
}

#[test]
fn an_allergy_told_again_survives_a_removal_that_did_not_know() {
    use Allergen::Milk;
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS))]);
    house.ok(add(&[Milk]));
    let old = seen(&house, Milk);
    // Whichever arrives first, the allergy stays.
    house.ok(add(&[Milk]));
    house.ok(change(&[], &[old]));
    assert_eq!(known_allergies(&house), [Milk]);
    let last = seen(&house, Milk);
    house.ok(change(&[], &[last]));
    assert!(known_allergies(&house).is_empty());
    house.ok(add(&[Milk]));
    assert_eq!(known_allergies(&house), [Milk]);
    // Nor in one change that says both.
    let now = seen(&house, Milk);
    house.ok(change(&[Milk], &[now]));
    assert_eq!(known_allergies(&house), [Milk]);
}

#[test]
fn an_order_that_tells_an_allergy_again_keeps_it_too() {
    use Allergen::{Milk, Nuts};
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS))]);
    house.ok(add(&[Milk, Nuts]));
    let (milk, nuts) = (seen(&house, Milk), seen(&house, Nuts));
    let mut command = order(T1, S1, vec![line(2, BEER, None)], Release::First);
    if let Command::SendOrder {
        allergies, told, ..
    } = &mut command
    {
        // The nuts only travel with it: nobody told them again.
        *allergies = vec![Milk, Nuts];
        *told = vec![Milk];
    }
    house.ok(command);
    house.ok(change(&[], &[milk, nuts]));
    assert_eq!(known_allergies(&house), [Milk]);
}

#[test]
fn the_same_change_twice_gives_the_same_result() {
    use Allergen::{Eggs, Milk};
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS))]);
    house.ok(add(&[Milk]));
    let milk = seen(&house, Milk);
    let command = Command::SetTableAllergies {
        sitting: S1,
        added: vec![Eggs],
        removed: vec![milk],
        note: Some(note("menu 2", "")),
    };
    let events = house.ok(command);
    let after = house.state.clone();
    for event in events {
        house.apply(event);
    }
    assert_eq!(house.sitting(), after.sitting(S1).unwrap());
    // The same command again, as after an answer that got lost.
    let again = domain::CommandEnvelope {
        id: house.last_command(),
        device: PHONE,
        staff: Some(WAITER),
        taken_at: domain::Timestamp(house.now),
        command: Command::SetTableAllergies {
            sitting: S1,
            added: vec![Eggs],
            removed: vec![milk],
            note: Some(note("menu 2", "")),
        },
    };
    let now = domain::Timestamp(house.now);
    assert_eq!(domain::decide(&after, &again, now), Ok(Vec::new()));
}

#[test]
fn a_note_told_after_sending_warns_like_an_allergy() {
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS)), line(2, BEER, None)]);
    house.ok(write("menu 2, very serious", ""));
    assert_eq!(house.sitting().allergy_note, "menu 2, very serious");
    for station in [Station::Kitchen, Station::Bar] {
        assert_eq!(
            house.notices(Audience::Station(station)),
            [NoticeKind::AllergyNoteChanged {
                note: "menu 2, very serious".to_owned()
            }]
        );
    }
    assert!(house.ok(write("menu 2, very serious", "")).is_empty());
}

#[test]
fn the_last_note_wins_and_an_empty_one_only_erases_what_it_saw() {
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS))]);
    house.ok(write("menu 2", ""));
    house.ok(write("the child", ""));
    assert_eq!(house.sitting().allergy_note, "the child");
    // From phones that saw no note, or the one before.
    for before in ["", "menu 2"] {
        assert!(house.ok(write("", before)).is_empty());
    }
    house.ok(write("", "the child"));
    assert_eq!(house.sitting().allergy_note, "");
}

#[test]
fn a_note_that_only_travels_with_an_order_fills_an_empty_one() {
    let mut house = House::new();
    let with_note = |n, text: &str| {
        let mut command = order(T1, S1, vec![line(n, BEER, None)], Release::First);
        if let Command::SendOrder { allergy_note, .. } = &mut command {
            *allergy_note = Some(note(text, text));
        }
        command
    };
    house.ok(with_note(1, "menu 2"));
    assert_eq!(house.sitting().allergy_note, "menu 2");
    house.ok(write("the child", "menu 2"));
    house.ok(with_note(2, "menu 2"));
    assert_eq!(house.sitting().allergy_note, "the child");
}

#[test]
fn what_was_stored_before_the_marks_and_the_note_still_loads() {
    use Allergen::{Milk, Nuts};
    let mut house = House::with(vec![line(1, STEAK, Some(MAINS))]);
    let old = format!(
        r#"{{"AllergiesSet":{{"sitting":"{}","allergies":["Milk","Nuts"]}}}}"#,
        S1.0
    );
    house.apply(serde_json::from_str::<Event>(&old).expect("an old event loads"));
    assert_eq!(known_allergies(&house), [Milk, Nuts]);
    let milk = seen(&house, Milk);
    assert_eq!(milk.added_by, None::<CommandId>);
    house.ok(change(&[], &[milk]));
    assert_eq!(known_allergies(&house), [Nuts]);

    let mut stored = serde_json::to_value(house.sitting()).unwrap();
    for new in ["allergy_marks", "allergy_note"] {
        stored.as_object_mut().unwrap().remove(new).unwrap();
    }
    // Written only once somebody pays in equal parts.
    assert!(stored.get("people").is_none());
    let sitting: domain::Sitting = serde_json::from_value(stored).expect("an old sitting loads");
    assert_eq!(sitting.allergy_note, "");
    assert_eq!(sitting.people, None);

    // A whole list that waited on a phone adds and takes nothing away.
    let queued = format!(
        r#"{{"SetTableAllergies":{{"sitting":"{}","allergies":["Milk"]}}}}"#,
        S1.0
    );
    let queued: Command = serde_json::from_str(&queued).expect("an old change loads");
    assert_eq!(queued, add(&[Milk]));
}
