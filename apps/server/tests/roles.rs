//! Who may do what: every cell of the table in spec section 9.

use std::collections::BTreeSet;

use domain::{
    Allergen, Audience, Availability, Cents, Command, CommandId, Course, DailyMenu, DeviceId,
    MenuId, Notice, NoticeId, NoticeKind, PaymentId, Release, Role, SectionId, SittingId, Split,
    Staff, StaffId, State, Station, Table, TableId, TableKind, UnitId, UnitState,
};
use protocol::{CommandOutcome, ErrorCode};
use server::{Actor, allows};
use uuid::Uuid;

use crate::support::*;

const BAR: TableId = TableId(Uuid::from_u128(9));
/// The people at the table of kind bar.
const AT_BAR: SittingId = SittingId(Uuid::from_u128(9));

const FOOD: UnitId = UnitId(Uuid::from_u128(1));
const DRINK: UnitId = UnitId(Uuid::from_u128(2));
const FOOD_AT_BAR: UnitId = UnitId(Uuid::from_u128(3));
const DRINK_AT_BAR: UnitId = UnitId(Uuid::from_u128(4));

const ROLES: [Role; 4] = [Role::Waiter, Role::Kitchen, Role::Bar, Role::Admin];

/// A dish and a drink at table 1, and the same at the bar.
fn house() -> Server {
    let server = Server::new();
    server.ok(Command::UpsertTable(table(BAR, TableKind::Bar)));
    server.ok(order(S1, &[(1, STEAK), (2, BEER)], Release::First));
    server.ok(order_at(BAR, AT_BAR, &[(3, STEAK), (4, BEER)]));
    server
}

fn table(id: TableId, kind: TableKind) -> Table {
    Table {
        id,
        name: "Demo".to_owned(),
        kind,
        position: 1,
    }
}

fn order_at(at: TableId, sitting: SittingId, lines: &[(u128, domain::ArticleId)]) -> Command {
    let mut command = order(sitting, lines, Release::First);
    if let Command::SendOrder { table, .. } = &mut command {
        *table = at;
    }
    command
}

/// Taking orders, marching and serving.
fn orders(table: TableId, sitting: SittingId, unit: UnitId) -> Vec<Command> {
    let section = MAINS;
    vec![
        order_at(table, sitting, &[(100, STEAK), (101, BEER)]),
        Command::March { sitting, section },
        Command::UndoMarch {
            sitting,
            section,
            march: CommandId(Uuid::from_u128(1)),
        },
        Command::AddSection {
            sitting,
            section: SectionId(Uuid::from_u128(2)),
            course: Course::Desserts,
        },
        Command::MoveUnit {
            sitting,
            unit,
            section: None,
        },
        Command::MarkServed { sitting, unit },
        Command::SetTableAllergies {
            sitting,
            added: vec![Allergen::Gluten],
            removed: Vec::new(),
            note: None,
        },
        Command::MoveSitting { sitting, table },
    ]
}

/// Taking something off the table or off the bill.
fn removals(sitting: SittingId, unit: UnitId) -> Vec<Command> {
    vec![
        Command::CancelUnit { sitting, unit },
        Command::RemoveServed { sitting, unit },
    ]
}

fn prepared(sitting: SittingId, unit: UnitId) -> Vec<Command> {
    vec![Command::SetUnitState {
        sitting,
        unit,
        state: UnitState::Ready,
    }]
}

fn charges(sitting: SittingId, unit: UnitId) -> Vec<Command> {
    let payment = PaymentId(Uuid::from_u128(1));
    vec![
        Command::Pay {
            sitting,
            payment,
            split: Split::Equal { parts: 1 },
            amount: Cents(1),
            due: Cents(1),
        },
        Command::UndoPayment { sitting, payment },
        // It has to have a price before charging.
        Command::SetSpecialPrice {
            sitting,
            unit,
            price: Cents(1),
        },
        Command::CloseSitting { sitting },
        Command::ReopenSitting { sitting },
    ]
}

fn administration() -> Vec<Command> {
    let staff = StaffId(Uuid::from_u128(1));
    vec![
        article(STEAK, 600),
        Command::RemoveArticle(STEAK),
        Command::UpsertDailyMenu(DailyMenu {
            id: MenuId(Uuid::from_u128(1)),
            name: "Demo".to_owned(),
            full: Cents(1_500),
            half: Cents(1_000),
            extra_dish: Cents(300),
            dishes: Vec::new(),
        }),
        Command::UpsertTable(table(T1, TableKind::Inside)),
        Command::RemoveTable(T1),
        Command::UpsertStaff(Staff {
            id: staff,
            name: "Demo".to_owned(),
        }),
        Command::RemoveStaff(staff),
        Command::SetCategoryColour {
            category: "Demo".to_owned(),
            colour: 1,
        },
    ]
}

/// A new command does not compile until it has a number here, and does not
/// pass until the table below has it.
fn number(command: &Command) -> usize {
    match command {
        Command::SendOrder { .. } => 0,
        Command::March { .. } => 1,
        Command::UndoMarch { .. } => 2,
        Command::AddSection { .. } => 3,
        Command::MoveUnit { .. } => 4,
        Command::CancelUnit { .. } => 5,
        Command::SetUnitState { .. } => 6,
        Command::MarkServed { .. } => 7,
        Command::AcknowledgeNotice { .. } => 8,
        Command::SetTableAllergies { .. } => 9,
        Command::MoveSitting { .. } => 10,
        Command::SetSoldOut { .. } => 11,
        Command::SetSpecialPrice { .. } => 12,
        Command::RemoveServed { .. } => 13,
        Command::Pay { .. } => 14,
        Command::UndoPayment { .. } => 15,
        Command::CloseSitting { .. } => 16,
        Command::ReopenSitting { .. } => 17,
        Command::UpsertArticle(_) => 18,
        Command::RemoveArticle(_) => 19,
        Command::UpsertDailyMenu(_) => 20,
        Command::UpsertTable(_) => 21,
        Command::RemoveTable(_) => 22,
        Command::UpsertStaff(_) => 23,
        Command::RemoveStaff(_) => 24,
        Command::SetCategoryColour { .. } => 25,
    }
}
const COMMANDS: usize = 26;

/// One notice for each audience, and the commands to acknowledge them.
fn notices(state: &mut State) -> [Command; 4] {
    let audiences = [
        Audience::Station(Station::Kitchen),
        Audience::Station(Station::Bar),
        Audience::Device(PHONE),
        Audience::Device(OTHER_PHONE),
    ];
    let mut index = 0;
    audiences.map(|audience| {
        index += 1;
        let id = NoticeId {
            command: CommandId(Uuid::from_u128(77)),
            index,
        };
        state.notices.push(Notice {
            id,
            audience,
            sitting: S1,
            at: START,
            kind: NoticeKind::UnitCancelled { unit: FOOD },
        });
        Command::AcknowledgeNotice { notice: id }
    })
}

#[test]
fn every_cell_of_the_roles_table() {
    let server = house();
    let mut state = State::clone(&server.state());
    let [for_kitchen, for_bar, for_phone, for_other] = notices(&mut state);
    let sold_out = Command::SetSoldOut {
        article: STEAK,
        availability: Availability::SoldOut,
    };
    let (yes, no) = (true, false);
    // The columns are those of the spec: waiter, kitchen, bar, administration.
    let rows: Vec<(&str, Vec<Command>, [bool; 4])> = vec![
        ("orders", orders(T1, S1, FOOD), [yes, no, no, no]),
        ("drinks", orders(T1, S1, DRINK), [yes, no, no, no]),
        (
            "orders at the bar",
            orders(BAR, AT_BAR, FOOD_AT_BAR),
            [yes, no, yes, no],
        ),
        (
            "a first order at the bar",
            vec![order_at(BAR, S2, &[(100, BEER)])],
            [yes, no, yes, no],
        ),
        (
            "an order for table 1 as if it were for the bar",
            vec![order_at(BAR, S1, &[(100, BEER)])],
            [yes, no, no, no],
        ),
        (
            "moving people from the bar to table 1",
            vec![Command::MoveSitting {
                sitting: AT_BAR,
                table: T1,
            }],
            [yes, no, no, no],
        ),
        ("taking a dish off", removals(S1, FOOD), [yes, no, no, no]),
        (
            "taking a dish off at the bar",
            removals(AT_BAR, FOOD_AT_BAR),
            [yes, no, no, no],
        ),
        (
            "taking a drink off",
            removals(S1, DRINK),
            [yes, no, yes, no],
        ),
        (
            "taking a drink off at the bar",
            removals(AT_BAR, DRINK_AT_BAR),
            [yes, no, yes, no],
        ),
        ("dish prepared", prepared(S1, FOOD), [no, yes, no, no]),
        ("drink prepared", prepared(S1, DRINK), [no, no, yes, no]),
        ("sold out", vec![sold_out], [yes, yes, yes, yes]),
        ("charge and close", charges(S1, FOOD), [yes, no, yes, no]),
        (
            "charge and close at the bar",
            charges(AT_BAR, DRINK_AT_BAR),
            [yes, no, yes, no],
        ),
        ("administration", administration(), [no, no, no, yes]),
        ("kitchen notice", vec![for_kitchen], [no, yes, no, no]),
        ("bar notice", vec![for_bar], [no, no, yes, no]),
        // Whatever it is used for now, the notice is for this device.
        ("own notice", vec![for_phone], [yes, yes, yes, yes]),
        ("notice of another", vec![for_other], [no, no, no, no]),
    ];

    let mut seen = BTreeSet::new();
    for (row, commands, expected) in rows {
        for command in commands {
            seen.insert(number(&command));
            for (role, expected) in ROLES.into_iter().zip(expected) {
                assert_eq!(
                    allows(role, PHONE, &command, &state),
                    expected,
                    "{row}: {role:?} {command:?}"
                );
            }
        }
    }
    assert_eq!(
        seen,
        (0..COMMANDS).collect(),
        "a command is not in the table"
    );
}

fn submit_as(server: &Server, device: DeviceId, role: Role, command: Command) -> CommandOutcome {
    let actor = Actor {
        device,
        clock_offset: 0,
        access: Ok(role),
    };
    server
        .engine()
        .submit(actor, server.envelope(device, command))
}

const FORBIDDEN: CommandOutcome = CommandOutcome::Failed {
    error: ErrorCode::Forbidden,
};

#[test]
fn bar_removes_drinks_not_dishes() {
    let server = house();
    let cancel = |unit| Command::CancelUnit { sitting: S1, unit };
    let before = server.state();
    assert_eq!(
        submit_as(&server, OTHER_PHONE, Role::Bar, cancel(FOOD)),
        FORBIDDEN
    );
    assert_eq!(server.state(), before);

    let outcome = submit_as(&server, OTHER_PHONE, Role::Bar, cancel(DRINK));
    assert!(matches!(outcome, CommandOutcome::Accepted { .. }));
    let state = server.state();
    let units = &state.sittings[&S1].units;
    assert_eq!(units[&DRINK].state, UnitState::Cancelled);
    assert_ne!(units[&FOOD].state, UnitState::Cancelled);
}

/// The answer to a command already done is the same whatever the device is
/// now: it may have changed while the answer was on its way.
#[test]
fn a_repeated_command_gets_its_answer_after_changing_role() {
    let server = house();
    let cmd = server.envelope(PHONE, steak(S1, 50));
    let first = server.submit(cmd.clone());
    for access in [Ok(Role::Kitchen), Err(ErrorCode::NoShift)] {
        let actor = Actor {
            device: PHONE,
            clock_offset: 0,
            access,
        };
        assert_eq!(server.engine().submit(actor, cmd.clone()), first);
    }
}

#[test]
fn a_device_without_access_is_told_why() {
    let server = house();
    let actor = Actor {
        device: PHONE,
        clock_offset: 0,
        access: Err(ErrorCode::NoShift),
    };
    let cmd = server.envelope(PHONE, steak(S1, 50));
    assert_eq!(
        server.engine().submit(actor, cmd.clone()),
        CommandOutcome::Failed {
            error: ErrorCode::NoShift
        }
    );
    // Nothing happened: with a shift it goes through.
    assert!(matches!(
        server.submit(cmd),
        CommandOutcome::Accepted { .. }
    ));
}
