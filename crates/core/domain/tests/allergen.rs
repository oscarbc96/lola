//! Allergens of an article and of a table, spec section 7 "Al·lèrgens".

use std::collections::BTreeMap;

use domain::{
    Allergen, AllergenInfo, Article, Audience, Clash, Command, Component, ComponentId, NoticeKind,
    Presence, Release, Station, allergens, clash,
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
        allergens(&salad(), &[]),
        known(&[
            (Allergen::Milk, Presence::Contains),
            (Allergen::Nuts, Presence::Contains),
        ])
    );
}

#[test]
fn removing_a_component_removes_its_allergens() {
    assert_eq!(
        allergens(&salad(), &[NUTS]),
        known(&[
            (Allergen::Milk, Presence::Contains),
            (Allergen::Nuts, Presence::Traces),
        ])
    );
    assert_eq!(allergens(&salad(), &[NUTS, SAUCE]), known(&[]));
}

#[test]
fn manual_allergen_survives_component_removal() {
    let article = Article {
        added_allergens: BTreeMap::from([(Allergen::Nuts, Presence::Contains)]),
        ..salad()
    };
    assert_eq!(
        allergens(&article, &[NUTS, SAUCE]),
        known(&[(Allergen::Nuts, Presence::Contains)])
    );
}

#[test]
fn unknown_is_never_safe() {
    let article = Article {
        reviewed: false,
        ..salad()
    };
    let info = allergens(&article, &[NUTS, SAUCE]);
    assert_eq!(info, AllergenInfo::Unknown);
    assert_eq!(clash(&info, &[Allergen::Nuts]), Clash::Unknown);
    assert_eq!(clash(&info, &[]), Clash::Unknown);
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

fn set_allergies(allergies: &[Allergen]) -> Command {
    Command::SetTableAllergies {
        sitting: S1,
        allergies: allergies.to_vec(),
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
    house.ok(set_allergies(&[Allergen::Nuts]));
    assert!(house.sitting().allergies.contains(&Allergen::Nuts));
    for station in [Station::Kitchen, Station::Bar] {
        assert_eq!(
            house.notices(Audience::Station(station)),
            [added(&[Allergen::Nuts])]
        );
    }
    // The same again changes nothing, and taking one away warns nobody.
    assert!(house.ok(set_allergies(&[Allergen::Nuts])).is_empty());
    house.ok(set_allergies(&[]));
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
    house.ok(set_allergies(&[Allergen::Nuts]));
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
