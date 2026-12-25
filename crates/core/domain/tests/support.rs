//! An invented restaurant to run commands against.

use std::collections::BTreeMap;

use domain::{
    Article, ArticleId, Audience, Cents, Command, CommandEnvelope, CommandId, Course, DeviceId,
    Event, ItemShare, LineItem, NewSection, NoticeKind, OrderLine, PaymentId, Rejection, Release,
    SectionId, Sitting, SittingId, Split, StaffId, State, Station, Table, TableId, TableKind,
    Timestamp, Unit, UnitId, UnitState, bill, decide,
};
use uuid::Uuid;

pub const T1: TableId = TableId(Uuid::from_u128(1));
pub const T2: TableId = TableId(Uuid::from_u128(2));
pub const COUNTER: TableId = TableId(Uuid::from_u128(3));

pub const S1: SittingId = SittingId(Uuid::from_u128(1));
pub const S2: SittingId = SittingId(Uuid::from_u128(2));

pub const FIRST: SectionId = SectionId(Uuid::from_u128(1));
pub const STARTERS: SectionId = SectionId(Uuid::from_u128(2));
pub const MAINS: SectionId = SectionId(Uuid::from_u128(3));
pub const EXTRA: SectionId = SectionId(Uuid::from_u128(4));
pub const EXTRA_2: SectionId = SectionId(Uuid::from_u128(5));
pub const DESSERTS: SectionId = SectionId(Uuid::from_u128(6));

pub const OLIVES: ArticleId = ArticleId(Uuid::from_u128(1));
pub const SOUP: ArticleId = ArticleId(Uuid::from_u128(2));
pub const STEAK: ArticleId = ArticleId(Uuid::from_u128(3));
pub const CAKE: ArticleId = ArticleId(Uuid::from_u128(4));
pub const BEER: ArticleId = ArticleId(Uuid::from_u128(5));

pub const PHONE: DeviceId = DeviceId(Uuid::from_u128(1));
pub const OTHER_PHONE: DeviceId = DeviceId(Uuid::from_u128(2));
pub const WAITER: StaffId = StaffId(Uuid::from_u128(1));

pub const SECTIONS: [NewSection; 4] = [
    NewSection {
        id: FIRST,
        course: Course::First,
    },
    NewSection {
        id: STARTERS,
        course: Course::Starters,
    },
    NewSection {
        id: MAINS,
        course: Course::Mains,
    },
    NewSection {
        id: DESSERTS,
        course: Course::Desserts,
    },
];

pub fn unit(n: u128) -> UnitId {
    UnitId(Uuid::from_u128(n))
}

pub fn article(id: ArticleId, name: &str, station: Station, course: Option<Course>) -> Article {
    Article {
        id,
        name: name.to_owned(),
        category: "Demo".to_owned(),
        position: 0,
        price: Cents(500),
        station,
        course,
        variations: Vec::new(),
        components: Vec::new(),
        reviewed: false,
        added_allergens: BTreeMap::new(),
        usual: false,
    }
}

/// One unit at five euros.
pub fn line(n: u128, article: ArticleId, section: Option<SectionId>) -> OrderLine {
    OrderLine {
        unit: unit(n),
        item: LineItem::Article {
            article,
            price: Cents(500),
            choices: Vec::new(),
            removed: Vec::new(),
        },
        section,
        note: String::new(),
    }
}

pub fn special(n: u128, station: Station, price: Option<Cents>) -> OrderLine {
    OrderLine {
        unit: unit(n),
        item: LineItem::Special {
            text: "Off the menu".to_owned(),
            station,
            price,
        },
        section: Some(MAINS),
        note: String::new(),
    }
}

pub fn order(
    table: TableId,
    sitting: SittingId,
    lines: Vec<OrderLine>,
    release: Release,
) -> Command {
    Command::SendOrder {
        table,
        sitting,
        allergies: Vec::new(),
        told: Vec::new(),
        allergy_note: None,
        sections: SECTIONS.to_vec(),
        lines,
        release,
    }
}

pub struct House {
    pub state: State,
    pub log: Vec<Event>,
    /// Both clocks, unless a test sets `taken_at`.
    pub now: i64,
    pub taken_at: Option<i64>,
    pub device: DeviceId,
    commands: u128,
    payments: u128,
}

impl House {
    pub fn new() -> Self {
        let mut house = Self {
            state: State::default(),
            log: Vec::new(),
            now: 1_000_000,
            taken_at: None,
            device: PHONE,
            commands: 0,
            payments: 0,
        };
        for (position, (id, name, kind)) in [
            (T1, "1", TableKind::Inside),
            (T2, "2", TableKind::Terrace),
            (COUNTER, "Bar", TableKind::Bar),
        ]
        .into_iter()
        .enumerate()
        {
            house.ok(Command::UpsertTable(Table {
                id,
                name: name.to_owned(),
                kind,
                position: position as u32,
            }));
        }
        for (id, name, station, course) in [
            (OLIVES, "Olives", Station::Kitchen, Some(Course::First)),
            (SOUP, "Soup", Station::Kitchen, Some(Course::Starters)),
            (STEAK, "Steak", Station::Kitchen, Some(Course::Mains)),
            (CAKE, "Cake", Station::Kitchen, Some(Course::Desserts)),
            (BEER, "Beer", Station::Bar, None),
        ] {
            house.ok(Command::UpsertArticle(article(id, name, station, course)));
        }
        house
    }

    /// Table 1 with that order.
    pub fn with(lines: Vec<OrderLine>) -> Self {
        let mut house = Self::new();
        house.send(lines);
        house
    }

    pub fn last_command(&self) -> CommandId {
        CommandId(Uuid::from_u128(self.commands))
    }

    pub fn run(&mut self, command: Command) -> Result<Vec<Event>, Rejection> {
        self.commands += 1;
        let envelope = CommandEnvelope {
            id: self.last_command(),
            device: self.device,
            staff: Some(WAITER),
            taken_at: Timestamp(self.taken_at.unwrap_or(self.now)),
            command,
        };
        let events = decide(&self.state, &envelope, Timestamp(self.now))?;
        for event in &events {
            self.apply(event.clone());
        }
        Ok(events)
    }

    pub fn ok(&mut self, command: Command) -> Vec<Event> {
        self.run(command).expect("the command is accepted")
    }

    /// Runs a command that has to be refused.
    pub fn refused(&mut self, command: Command) -> Rejection {
        self.run(command).expect_err("the command is refused")
    }

    pub fn apply(&mut self, event: Event) {
        self.state.evolve(&event);
        self.log.push(event);
    }

    pub fn send(&mut self, lines: Vec<OrderLine>) -> Vec<Event> {
        self.ok(order(T1, S1, lines, Release::First))
    }

    pub fn march(&mut self, section: SectionId) -> Vec<Event> {
        self.ok(Command::March {
            sitting: S1,
            section,
        })
    }

    pub fn move_unit(&mut self, n: u128, section: Option<SectionId>) -> Vec<Event> {
        self.ok(Command::MoveUnit {
            sitting: S1,
            unit: unit(n),
            section,
        })
    }

    pub fn cancel(&mut self, n: u128) -> Vec<Event> {
        self.ok(Command::CancelUnit {
            sitting: S1,
            unit: unit(n),
        })
    }

    /// Taps the unit at its station, as many times as asked.
    pub fn tap(&mut self, n: u128, times: usize) {
        for _ in 0..times {
            let found = self.unit(n);
            let state = found.station.tap(found.state).expect("it can be tapped");
            self.set(n, state).expect("the tap is accepted");
        }
    }

    pub fn set(&mut self, n: u128, state: UnitState) -> Result<Vec<Event>, Rejection> {
        self.run(Command::SetUnitState {
            sitting: S1,
            unit: unit(n),
            state,
        })
    }

    pub fn serve(&mut self, n: u128) -> Result<Vec<Event>, Rejection> {
        self.run(Command::MarkServed {
            sitting: S1,
            unit: unit(n),
        })
    }

    /// Charges what is left, if anything, and closes.
    pub fn close(&mut self, sitting: SittingId) {
        if bill(&self.state, sitting).due.0 > 0 {
            self.charge(sitting, Split::Equal { parts: 1 })
                .expect("the rest can be charged");
        }
        self.ok(Command::CloseSitting { sitting });
    }

    /// Pays with what the screen would show right now. Payments are numbered
    /// 1, 2, 3...
    pub fn charge(&mut self, sitting: SittingId, split: Split) -> Result<Vec<Event>, Rejection> {
        let bill = bill(&self.state, sitting);
        let amount = bill.charge(&split).map_or(Cents(0), |charge| charge.amount);
        self.payments += 1;
        self.run(Command::Pay {
            sitting,
            payment: PaymentId(Uuid::from_u128(self.payments)),
            split,
            amount,
            due: bill.due,
        })
    }

    pub fn pay_split(&mut self, split: Split) -> Result<Vec<Event>, Rejection> {
        self.charge(S1, split)
    }

    pub fn pay_equal(&mut self, parts: u32) -> Result<Vec<Event>, Rejection> {
        self.pay_split(Split::Equal { parts })
    }

    /// Unit, shares, of.
    pub fn pay_items(&mut self, items: &[(u128, u32, u32)]) -> Result<Vec<Event>, Rejection> {
        let items = items.iter().map(|&(n, shares, of)| ItemShare {
            unit: unit(n),
            shares,
            of,
        });
        self.pay_split(Split::Items(items.collect()))
    }

    /// Pays the whole unit.
    pub fn pay(&mut self, n: u128) {
        self.pay_items(&[(n, 1, 1)]).expect("the unit can be paid");
    }
    pub fn sitting(&self) -> &Sitting {
        self.state.sitting(S1).expect("sitting 1 exists")
    }

    pub fn unit(&self, n: u128) -> &Unit {
        &self.sitting().units[&unit(n)]
    }

    /// The states of units 1, 2, 3...
    pub fn states(&self) -> Vec<UnitState> {
        self.sitting()
            .units
            .values()
            .map(|unit| unit.state)
            .collect()
    }

    pub fn notices(&self, audience: Audience) -> Vec<NoticeKind> {
        self.state
            .notices
            .iter()
            .filter(|notice| notice.audience == audience)
            .map(|notice| notice.kind.clone())
            .collect()
    }
}
