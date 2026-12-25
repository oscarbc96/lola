//! What has to hold for any sequence of commands.

use std::collections::BTreeMap;

use domain::{
    ArticleId, Availability, Cents, Command, CommandId, Course, DailyMenu, Event, ItemShare,
    LineItem, MenuCourse, MenuDish, MenuId, NewSection, NoticeId, NoticeKind, OrderLine, PaymentId,
    Release, SectionId, SittingId, Split, State, Station, TableId, UnitId, UnitState, bill,
};
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::*;

#[derive(Clone, Debug)]
enum Step {
    Run {
        command: Command,
        /// Milliseconds the command spent in the queue.
        delay: i64,
        other_phone: bool,
    },
    /// Pays with what the screen shows at that moment, so it gets through.
    Pay(SittingId, Split),
    /// Closes after charging what is left.
    Close(SittingId),
}

// Few names, so commands meet each other. The last ones do not exist.
fn table() -> impl Strategy<Value = TableId> {
    (1..=4u128).prop_map(|n| TableId(Uuid::from_u128(n)))
}
fn sitting() -> impl Strategy<Value = SittingId> {
    (1..=5u128).prop_map(|n| SittingId(Uuid::from_u128(n)))
}
fn section() -> impl Strategy<Value = SectionId> {
    (1..=7u128).prop_map(|n| SectionId(Uuid::from_u128(n)))
}
fn article_id() -> impl Strategy<Value = ArticleId> {
    (1..=6u128).prop_map(|n| ArticleId(Uuid::from_u128(n)))
}
fn unit_id() -> impl Strategy<Value = UnitId> {
    (1..=30u128).prop_map(unit)
}
// Mostly identifiers no ordinary unit has, so menus get several dishes.
fn group() -> impl Strategy<Value = UnitId> {
    prop_oneof![9 => (31..=34u128).prop_map(unit), 1 => unit_id()]
}
fn menu_id() -> impl Strategy<Value = MenuId> {
    (1..=2u128).prop_map(|n| MenuId(Uuid::from_u128(n)))
}
fn daily_menu() -> impl Strategy<Value = DailyMenu> {
    let course = prop_oneof![
        3 => Just(MenuCourse::Starter),
        3 => Just(MenuCourse::Main),
        1 => Just(MenuCourse::Dessert),
        1 => Just(MenuCourse::Drink),
    ];
    let dish =
        (article_id(), course, -20..300i64).prop_map(|(article, course, supplement)| MenuDish {
            article,
            course,
            supplement: Cents(supplement),
        });
    let price = || -20..900i64;
    (menu_id(), price(), price(), price(), vec(dish, 2..6)).prop_map(
        |(id, full, half, extra_dish, dishes)| DailyMenu {
            id,
            name: "Demo menu".to_owned(),
            full: Cents(full),
            half: Cents(half),
            extra_dish: Cents(extra_dish),
            dishes,
        },
    )
}
fn menu_line() -> impl Strategy<Value = OrderLine> {
    let place = prop::option::weighted(0.9, section());
    (1..=30u128, menu_id(), group(), article_id(), place).prop_map(
        |(n, menu, group, article, section)| OrderLine {
            unit: unit(n),
            item: LineItem::MenuDish {
                menu,
                group,
                article,
                choices: Vec::new(),
                removed: Vec::new(),
            },
            section,
            note: String::new(),
        },
    )
}
fn station() -> impl Strategy<Value = Station> {
    prop_oneof![Just(Station::Kitchen), Just(Station::Bar)]
}
fn course() -> impl Strategy<Value = Course> {
    prop_oneof![
        Just(Course::First),
        Just(Course::Starters),
        Just(Course::Mains),
        Just(Course::Extra),
        Just(Course::Desserts),
    ]
}
fn unit_state() -> impl Strategy<Value = UnitState> {
    prop_oneof![
        Just(UnitState::ToPrepare),
        Just(UnitState::Preparing),
        Just(UnitState::Ready),
        Just(UnitState::Served),
    ]
}

fn order_line() -> impl Strategy<Value = OrderLine> {
    let place = prop::option::weighted(0.9, section());
    prop_oneof![
        5 => (1..=30u128, article_id(), place).prop_map(|(n, article, section)| line(n, article, section)),
        4 => menu_line(),
        1 => (1..=30u128, station(), prop::option::of(0..900i64))
            .prop_map(|(n, station, price)| special(n, station, price.map(Cents))),
    ]
}

fn send_order() -> impl Strategy<Value = Command> {
    let release = prop_oneof![
        Just(Release::First),
        Just(Release::Hold),
        Just(Release::All)
    ];
    let extra = vec(
        (section(), course()).prop_map(|(id, course)| NewSection { id, course }),
        0..3,
    );
    (table(), sitting(), vec(order_line(), 1..4), release, extra).prop_map(
        |(table, sitting, lines, release, extra)| Command::SendOrder {
            table,
            sitting,
            allergies: Vec::new(),
            told: Vec::new(),
            allergy_note: None,
            sections: extra.into_iter().chain(SECTIONS).collect(),
            lines,
            release,
        },
    )
}

fn command() -> impl Strategy<Value = Command> {
    prop_oneof![
        6 => send_order(),
        2 => daily_menu().prop_map(Command::UpsertDailyMenu),
        3 => (sitting(), section()).prop_map(|(sitting, section)| Command::March { sitting, section }),
        3 => (sitting(), section(), 1..60u128).prop_map(|(sitting, section, n)| Command::UndoMarch {
            sitting,
            section,
            march: CommandId(Uuid::from_u128(n)),
        }),
        1 => (sitting(), section(), course()).prop_map(|(sitting, section, course)| {
            Command::AddSection { sitting, section, course }
        }),
        3 => (sitting(), unit_id(), prop::option::of(section())).prop_map(
            |(sitting, unit, section)| Command::MoveUnit { sitting, unit, section }
        ),
        2 => (sitting(), unit_id()).prop_map(|(sitting, unit)| Command::CancelUnit { sitting, unit }),
        5 => (sitting(), unit_id(), unit_state()).prop_map(|(sitting, unit, state)| {
            Command::SetUnitState { sitting, unit, state }
        }),
        3 => (sitting(), unit_id()).prop_map(|(sitting, unit)| Command::MarkServed { sitting, unit }),
        1 => (1..60u128, 0..2u8).prop_map(|(n, index)| Command::AcknowledgeNotice {
            notice: NoticeId { command: CommandId(Uuid::from_u128(n)), index },
        }),
        1 => (sitting(), table()).prop_map(|(sitting, table)| Command::MoveSitting { sitting, table }),
        1 => (article_id(), 0..4u32).prop_map(|(article, left)| Command::SetSoldOut {
            article,
            availability: Availability::Left(left),
        }),
        1 => article_id().prop_map(Command::RemoveArticle),
        1 => table().prop_map(Command::RemoveTable),
        2 => (sitting(), unit_id(), 0..900i64).prop_map(|(sitting, unit, price)| {
            Command::SetSpecialPrice { sitting, unit, price: Cents(price) }
        }),
        2 => (sitting(), unit_id()).prop_map(|(sitting, unit)| Command::RemoveServed { sitting, unit }),
        2 => (sitting(), 1..20u128).prop_map(|(sitting, n)| Command::UndoPayment {
            sitting,
            payment: PaymentId(Uuid::from_u128(n)),
        }),
        1 => sitting().prop_map(|sitting| Command::CloseSitting { sitting }),
        1 => sitting().prop_map(|sitting| Command::ReopenSitting { sitting }),
    ]
}

fn split() -> impl Strategy<Value = Split> {
    let item = (prop_oneof![unit_id(), group()], 1..3u32, 1..4u32)
        .prop_map(|(unit, shares, of)| ItemShare { unit, shares, of });
    prop_oneof![
        vec(item, 1..3).prop_map(Split::Items),
        (1..4u32).prop_map(|parts| Split::Equal { parts }),
    ]
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    vec(
        prop_oneof![
            20 => (command(), 0..9_000i64, any::<bool>()).prop_map(|(command, delay, other_phone)| {
                Step::Run { command, delay, other_phone }
            }),
            4 => (sitting(), split()).prop_map(|(sitting, split)| Step::Pay(sitting, split)),
            1 => sitting().prop_map(Step::Close),
        ],
        0..60,
    )
}

/// Runs a step and returns the units it sent, with their lines.
fn play(house: &mut House, step: Step) -> Vec<OrderLine> {
    house.now += 700;
    match step {
        Step::Pay(sitting, split) => {
            let before = house.state.clone();
            if house.charge(sitting, split).is_err() {
                assert_eq!(house.state, before, "a refused command changes nothing");
            }
            Vec::new()
        }
        Step::Close(sitting) => {
            let priced = bill(&house.state, sitting)
                .lines
                .iter()
                .all(|line| line.price.is_some());
            if priced && house.state.occupied.values().any(|open| *open == sitting) {
                house.close(sitting);
            }
            Vec::new()
        }
        Step::Run {
            command,
            delay,
            other_phone,
        } => {
            house.taken_at = Some(house.now - delay);
            house.device = if other_phone { OTHER_PHONE } else { PHONE };
            let mut lines = match &command {
                Command::SendOrder { lines, .. } => lines.clone(),
                _ => Vec::new(),
            };
            let before = house.state.clone();
            let Ok(events) = house.run(command) else {
                assert_eq!(house.state, before, "a refused command changes nothing");
                return Vec::new();
            };
            for event in &events {
                if let Event::NoticeRaised(notice) = event
                    && let NoticeKind::LinesSkipped { lines: skipped } = &notice.kind
                {
                    lines.retain(|line| skipped.iter().all(|other| other.line != *line));
                }
            }
            lines
        }
    }
}

/// Every article on both menus.
fn with_menus() -> House {
    let mut house = House::new();
    for id in 1..=2u128 {
        let dishes = (1..=5u128)
            .map(|n| MenuDish {
                article: ArticleId(Uuid::from_u128(n)),
                course: match n {
                    1..=3 => MenuCourse::Starter,
                    4 => MenuCourse::Dessert,
                    _ => MenuCourse::Drink,
                },
                supplement: Cents(50),
            })
            .collect();
        house.ok(Command::UpsertDailyMenu(DailyMenu {
            id: MenuId(Uuid::from_u128(id)),
            name: "Demo menu".to_owned(),
            full: Cents(900),
            half: Cents(600),
            extra_dish: Cents(300),
            dishes,
        }));
    }
    house
}

proptest! {
    #[test]
    fn no_unit_lost_or_duplicated(steps in steps()) {
        let mut house = with_menus();
        let mut sent = BTreeMap::new();
        for step in steps {
            for line in play(&mut house, step) {
                prop_assert!(sent.insert(line.unit, line.note).is_none(), "sent twice");
            }
            let mut found: Vec<_> = house
                .state
                .sittings
                .values()
                .flat_map(|sitting| sitting.units.keys().copied())
                .collect();
            found.sort();
            prop_assert_eq!(found, sent.keys().copied().collect::<Vec<_>>());

            // No unit hides in a section that does not exist, and only what
            // has gone out has an age.
            for sitting in house.state.sittings.values() {
                for unit in sitting.units.values() {
                    if let Some(section) = unit.section {
                        prop_assert!(sitting.sections.iter().any(|other| other.id == section));
                    }
                    match unit.state {
                        UnitState::Waiting => prop_assert_eq!(unit.out_at, None),
                        UnitState::Cancelled => {}
                        _ => prop_assert!(unit.out_at.is_some()),
                    }
                }
            }
            // A table has the sitting that says it is there, and no other.
            for (id, sitting) in &house.state.sittings {
                let open = house.state.occupied.get(&sitting.table) == Some(id);
                prop_assert_eq!(open, sitting.closed_at.is_none());
                // Never a negative balance, and closed only at zero.
                let bill = bill(&house.state, *id);
                prop_assert!(bill.due.0 >= 0, "negative balance: {bill:?}");
                if sitting.closed_at.is_some() {
                    prop_assert_eq!(bill.due.0, 0);
                }
            }
        }
    }

    #[test]
    fn replay_equals_state(steps in steps(), cut in any::<prop::sample::Index>()) {
        let mut house = with_menus();
        for step in steps {
            play(&mut house, step);
        }

        let json = serde_json::to_string(&house.log).unwrap();
        let log: Vec<Event> = serde_json::from_str(&json).unwrap();
        let cut = cut.index(log.len());

        let mut replayed = State::default();
        for event in &log[..cut] {
            replayed.evolve(event);
        }
        // A device that was away starts from a snapshot and catches up.
        let snapshot = serde_json::to_string(&replayed).unwrap();
        let mut resumed: State = serde_json::from_str(&snapshot).unwrap();
        for event in &log[cut..] {
            replayed.evolve(event);
            resumed.evolve(event);
        }
        prop_assert_eq!(&replayed, &house.state);
        prop_assert_eq!(&resumed, &house.state);
    }
}
