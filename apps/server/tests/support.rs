//! A server with an invented restaurant and a clock that only tests move.

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicI64, AtomicU64, Ordering::SeqCst},
    },
};

use domain::{
    Article, ArticleId, Cents, Command, CommandEnvelope, CommandId, Course, DeviceId, Event,
    LineItem, NewSection, OrderLine, PaymentId, Rejection, Release, Role, SectionId, SittingId,
    Split, State, Station, Table, TableId, TableKind, Timestamp, UnitId, bill,
};
use protocol::{CommandOutcome, NumberedEvent};
use server::{Actor, Catchup, Engine};
use tempfile::TempDir;
use uuid::Uuid;

pub const PHONE: DeviceId = DeviceId(Uuid::from_u128(1));
pub const OTHER_PHONE: DeviceId = DeviceId(Uuid::from_u128(2));

pub const T1: TableId = TableId(Uuid::from_u128(1));
pub const S1: SittingId = SittingId(Uuid::from_u128(1));
pub const S2: SittingId = SittingId(Uuid::from_u128(2));
pub const MAINS: SectionId = SectionId(Uuid::from_u128(1));

pub const STEAK: ArticleId = ArticleId(Uuid::from_u128(1));
pub const BEER: ArticleId = ArticleId(Uuid::from_u128(2));

/// What the clock says when a test starts.
pub const START: Timestamp = Timestamp(1_800_000_000_000);

pub const MINUTE: i64 = 60_000;
pub const DAY: i64 = 24 * 60 * MINUTE;

pub fn unit(n: u128) -> UnitId {
    UnitId(Uuid::from_u128(n))
}

pub fn article(id: ArticleId, price: i64) -> Command {
    let (name, station, course) = if id == BEER {
        ("Beer", Station::Bar, None)
    } else {
        ("Steak", Station::Kitchen, Some(Course::Mains))
    };
    Command::UpsertArticle(Article {
        id,
        name: name.to_owned(),
        category: "Demo".to_owned(),
        position: 0,
        price: Cents(price),
        station,
        course,
        variations: Vec::new(),
        components: Vec::new(),
        reviewed: false,
        added_allergens: BTreeMap::new(),
        usual: false,
    })
}

/// One unit of each article at five euros, for the mains of table 1.
pub fn order(sitting: SittingId, lines: &[(u128, ArticleId)], release: Release) -> Command {
    let line = |&(n, article)| OrderLine {
        unit: unit(n),
        item: LineItem::Article {
            article,
            price: Cents(500),
            choices: Vec::new(),
            removed: Vec::new(),
        },
        section: Some(MAINS),
        note: String::new(),
    };
    Command::SendOrder {
        table: T1,
        sitting,
        allergies: Vec::new(),
        told: Vec::new(),
        allergy_note: None,
        sections: vec![NewSection {
            id: MAINS,
            course: Course::Mains,
        }],
        lines: lines.iter().map(line).collect(),
        release,
    }
}

pub fn steak(sitting: SittingId, n: u128) -> Command {
    order(sitting, &[(n, STEAK)], Release::First)
}

/// Somebody who may do it, for the tests that are not about roles.
pub fn role_for(command: &Command) -> Role {
    match command {
        Command::SetUnitState { .. } => Role::Kitchen,
        Command::UpsertArticle(_)
        | Command::RemoveArticle(_)
        | Command::UpsertDailyMenu(_)
        | Command::UpsertTable(_)
        | Command::RemoveTable(_)
        | Command::UpsertStaff(_)
        | Command::RemoveStaff(_)
        | Command::SetCategoryColour { .. } => Role::Admin,
        _ => Role::Waiter,
    }
}

pub fn rejected(rejection: Rejection) -> CommandOutcome {
    CommandOutcome::Rejected { rejection }
}

pub struct Server {
    /// `None` only while restarting.
    engine: Option<Engine>,
    now: Arc<AtomicI64>,
    commands: AtomicU64,
    dir: TempDir,
}

impl Server {
    /// Table 1 and two articles: events 1 to 3.
    pub fn new() -> Self {
        let mut server = Self {
            engine: None,
            now: Arc::new(AtomicI64::new(START.0)),
            commands: AtomicU64::new(0),
            dir: tempfile::tempdir().unwrap(),
        };
        server.restart();
        server.ok(Command::UpsertTable(Table {
            id: T1,
            name: "1".to_owned(),
            kind: TableKind::Inside,
            position: 0,
        }));
        server.ok(article(STEAK, 500));
        server.ok(article(BEER, 500));
        server
    }

    pub fn path(&self) -> PathBuf {
        self.dir.path().join("data").join("lola.db")
    }

    pub fn stop(&mut self) {
        self.engine = None;
    }

    pub fn restart(&mut self) {
        self.stop();
        let now = Arc::clone(&self.now);
        let clock = Box::new(move || Timestamp(now.load(SeqCst)));
        self.engine = Some(Engine::open_with_clock(&self.path(), clock).unwrap());
    }

    pub fn engine(&self) -> &Engine {
        self.engine.as_ref().unwrap()
    }

    pub fn now(&self) -> i64 {
        self.now.load(SeqCst)
    }

    pub fn wait(&self, millis: i64) {
        self.now.fetch_add(millis, SeqCst);
    }

    /// A new command, tapped now.
    pub fn envelope(&self, device: DeviceId, command: Command) -> CommandEnvelope {
        let n = self.commands.fetch_add(1, SeqCst) + 1;
        CommandEnvelope {
            id: CommandId(Uuid::from_u128(n.into())),
            device,
            staff: None,
            taken_at: Timestamp(self.now()),
            command,
        }
    }

    /// From a device with its clock right.
    pub fn submit(&self, cmd: CommandEnvelope) -> CommandOutcome {
        let actor = Actor {
            device: cmd.device,
            clock_offset: 0,
            access: Ok(role_for(&cmd.command)),
        };
        self.engine().submit(actor, cmd)
    }

    pub fn run_from(&self, device: DeviceId, command: Command) -> CommandOutcome {
        self.submit(self.envelope(device, command))
    }

    pub fn run(&self, command: Command) -> CommandOutcome {
        self.run_from(PHONE, command)
    }

    pub fn ok(&self, command: Command) {
        let outcome = self.run(command);
        assert!(
            matches!(outcome, CommandOutcome::Accepted { .. }),
            "{outcome:?}"
        );
    }

    pub fn state(&self) -> Arc<State> {
        match self.engine().snapshot() {
            Catchup::Snapshot { state, .. } => state,
            Catchup::Events(_) => panic!("not a snapshot"),
        }
    }

    pub fn seq(&self) -> u64 {
        match self.engine().snapshot() {
            Catchup::Snapshot { seq, .. } => seq,
            Catchup::Events(_) => panic!("not a snapshot"),
        }
    }

    /// Pays everything, as the screen shows it now.
    pub fn payment(&self, sitting: SittingId, n: u128) -> Command {
        let due = bill(&self.state(), sitting).due;
        Command::Pay {
            sitting,
            payment: PaymentId(Uuid::from_u128(n)),
            split: Split::Equal { parts: 1 },
            amount: due,
            due,
        }
    }

    pub fn close(&self, sitting: SittingId) {
        self.ok(self.payment(sitting, 1_000 + u128::from(self.seq())));
        self.ok(Command::CloseSitting { sitting });
    }
}

pub fn events(catchup: Catchup) -> Vec<NumberedEvent> {
    match catchup {
        Catchup::Events(events) => events,
        Catchup::Snapshot { seq, .. } => panic!("a snapshot after event {seq}"),
    }
}

pub fn replay<'a>(events: impl IntoIterator<Item = &'a Event>) -> State {
    let mut state = State::default();
    for event in events {
        state.evolve(event);
    }
    state
}
