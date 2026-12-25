//! A real server in this process, devices with a link the tests control, and an
//! invented restaurant.

use std::{
    collections::{BTreeMap, VecDeque},
    io::{self, Read},
    net::SocketAddr,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering::SeqCst},
    },
    thread::JoinHandle,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use client::{
    ActResult, Action, Backoff, Client, ConnectError, Connection, Download, LinkState, Look,
    Options, TimedTls, Tls, Transport, UnitView, views,
};
use domain::{
    Article, ArticleId, Cents, Command, CommandId, Course, Release, Role, SittingId, Staff,
    StaffId, State, Station, Table, TableId, TableKind, Timestamp,
};
use protocol::{ClientMessage, CommandOutcome, ErrorCode, PairingCode, Secret, ServerMessage};
use server::{Clocks, Config, Server, link_admin};
use tempfile::TempDir;
use tokio::sync::oneshot;
use uuid::Uuid;

/// Long enough for a loaded machine: a test never waits this if it passes.
pub const PATIENCE: Duration = Duration::from_secs(60);

pub const T1: TableId = TableId(Uuid::from_u128(1));
pub const T2: TableId = TableId(Uuid::from_u128(2));
pub const STEAK: ArticleId = ArticleId(Uuid::from_u128(1));
pub const BEER: ArticleId = ArticleId(Uuid::from_u128(2));
pub const ANNA: StaffId = StaffId(Uuid::from_u128(1));
pub const BERTA: StaffId = StaffId(Uuid::from_u128(2));
/// Invented for the tests.
pub const PIN: &str = "564738";

pub fn now() -> Timestamp {
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    Timestamp(i64::try_from(millis.as_millis()).unwrap())
}

fn clocks() -> Clocks {
    let start = Instant::now();
    Clocks {
        wall: Arc::new(now),
        steady: Arc::new(move || start.elapsed()),
    }
}

/// Polls until `check` holds.
pub fn eventually(what: &str, check: impl Fn() -> bool) {
    let start = Instant::now();
    while !check() {
        assert!(start.elapsed() < PATIENCE, "never: {what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

struct Running {
    stop: oneshot::Sender<()>,
    thread: JoinHandle<()>,
}

/// A server in this process. It comes back on the same port.
pub struct House {
    running: Option<Running>,
    addr: SocketAddr,
    clocks: Clocks,
    dir: TempDir,
    /// Where the apps to offer are, from the next start on.
    pub apk: Option<PathBuf>,
}

impl House {
    pub fn new() -> Self {
        let mut house = Self {
            running: None,
            addr: "127.0.0.1:0".parse().unwrap(),
            clocks: clocks(),
            dir: tempfile::tempdir().unwrap(),
            apk: None,
        };
        house.restart();
        house
    }

    pub fn stop(&mut self) {
        if let Some(running) = self.running.take() {
            let _ = running.stop.send(());
            running.thread.join().unwrap();
        }
    }

    pub fn restart(&mut self) {
        self.stop();
        let server = Server::bind(Config {
            data: self.dir.path().to_owned(),
            listen: self.addr,
            address: None,
            clocks: self.clocks.clone(),
            backup_usb: None,
            apk_dir: self.apk.clone(),
        })
        .unwrap();
        self.addr = server.addr();
        let (stop, stopped) = oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().unwrap();
            let stopped = async {
                let _ = stopped.await;
            };
            runtime.block_on(server.run(stopped)).unwrap();
        });
        self.running = Some(Running { stop, thread });
    }

    /// Starts again at the same address with new data: another certificate.
    pub fn replace(&mut self) {
        self.stop();
        self.dir = tempfile::tempdir().unwrap();
        self.restart();
    }

    /// The database of the server.
    pub fn database(&self) -> std::path::PathBuf {
        self.dir.path().join("lola.db")
    }

    /// What `lola-server vincula-admin` prints.
    pub fn admin_pairing(&self) -> PairingCode {
        let address = self.addr.to_string();
        link_admin(self.dir.path(), &address, None, &self.clocks)
            .unwrap()
            .0
    }

    /// A device of administration with table 1, table 2 and two articles.
    pub fn admin(&self) -> Phone {
        let admin = Phone::new();
        admin
            .client
            .pair_with(&self.admin_pairing(), "Admin")
            .unwrap();
        admin.idle();
        for (table, kind) in [(T1, TableKind::Inside), (T2, TableKind::Bar)] {
            admin.ok(Action::Admin(Command::UpsertTable(table_named(
                table, kind,
            ))));
        }
        admin.ok(Action::Admin(article(STEAK)));
        admin.ok(Action::Admin(article(BEER)));
        for (staff, name) in [(ANNA, "Anna"), (BERTA, "Berta")] {
            admin.ok(Action::Admin(Command::UpsertStaff(Staff {
                id: staff,
                name: name.to_owned(),
            })));
        }
        admin.idle();
        for staff in [ANNA, BERTA] {
            admin.request(Action::SetStaffPin {
                staff,
                pin: Secret::new(PIN),
            });
        }
        admin
    }
}

impl Drop for House {
    fn drop(&mut self) {
        if let Some(running) = self.running.take() {
            let _ = running.stop.send(());
            let _ = running.thread.join();
        }
    }
}

pub fn table_named(id: TableId, kind: TableKind) -> Table {
    Table {
        id,
        name: format!("{}", id.0.as_u128()),
        kind,
        position: u32::try_from(id.0.as_u128() % 1000).unwrap(),
    }
}

pub fn article(id: ArticleId) -> Command {
    let n = id.0.as_u128();
    let (name, station, course) = match id {
        BEER => ("Beer".to_owned(), Station::Bar, None),
        STEAK => ("Steak".to_owned(), Station::Kitchen, Some(Course::Mains)),
        _ if n.is_multiple_of(3) => (format!("Drink {n}"), Station::Bar, None),
        _ => (format!("Dish {n}"), Station::Kitchen, Some(Course::Mains)),
    };
    Command::UpsertArticle(Article {
        id,
        name,
        category: format!("Category {}", n % 7),
        position: u32::try_from(n % 1000).unwrap(),
        price: Cents(500),
        station,
        course,
        variations: Vec::new(),
        components: Vec::new(),
        reviewed: false,
        added_allergens: BTreeMap::new(),
        usual: false,
    })
}

/// What a test can do to the link of one device.
#[derive(Default)]
struct GateInner {
    closed: AtomicBool,
    /// Every connection made before this number is cut.
    generation: AtomicU64,
    /// Incoming command results are dropped.
    swallow_answers: AtomicBool,
    /// Incoming events are dropped.
    swallow_events: AtomicBool,
    /// Incoming command results come twice.
    repeat_answers: AtomicBool,
    /// The connection breaks right after the next command goes out.
    cut_after_command: AtomicBool,
    /// Every command result says the server could not save it.
    storage_full: AtomicBool,
    cut_downloads: AtomicBool,
    /// Connections tried, refused ones included.
    connects: AtomicUsize,
    /// Other limits for the connections made from now on.
    limits: Mutex<Option<TimedTls>>,
    /// Outgoing commands never arrive, and the link still looks fine.
    lose_commands: AtomicBool,
    /// The ids of every command written, repeats included.
    sent: Mutex<Vec<CommandId>>,
    chaos: Mutex<Option<Rng>>,
}

#[derive(Clone, Default)]
pub struct Gate(Arc<GateInner>);

impl Gate {
    pub fn close(&self) {
        self.0.closed.store(true, SeqCst);
        self.0.generation.fetch_add(1, SeqCst);
    }

    pub fn open(&self) {
        self.0.closed.store(false, SeqCst);
    }

    pub fn cut(&self) {
        self.0.generation.fetch_add(1, SeqCst);
    }

    pub fn lose_commands(&self, on: bool) {
        self.0.lose_commands.store(on, SeqCst);
    }

    pub fn swallow_answers(&self, on: bool) {
        self.0.swallow_answers.store(on, SeqCst);
    }

    pub fn swallow_events(&self, on: bool) {
        self.0.swallow_events.store(on, SeqCst);
    }

    pub fn repeat_answers(&self, on: bool) {
        self.0.repeat_answers.store(on, SeqCst);
    }

    pub fn cut_after_command(&self) {
        self.0.cut_after_command.store(true, SeqCst);
    }

    pub fn storage_full(&self, on: bool) {
        self.0.storage_full.store(on, SeqCst);
    }

    /// Downloads end halfway.
    pub fn cut_downloads(&self) {
        self.0.cut_downloads.store(true, SeqCst);
    }

    pub fn limits(&self, limits: TimedTls) {
        *self.0.limits.lock().unwrap() = Some(limits);
    }

    pub fn connects(&self) -> usize {
        self.0.connects.load(SeqCst)
    }

    pub fn sent(&self) -> Vec<CommandId> {
        self.0.sent.lock().unwrap().clone()
    }

    /// Cuts, repeats and delays at random from now on; `None` heals it.
    pub fn chaos(&self, seed: Option<u64>) {
        *self.0.chaos.lock().unwrap() = seed.map(Rng::new);
    }

    /// A number below `n` when chaos is on.
    fn roll(&self, n: u64) -> Option<u64> {
        self.0
            .chaos
            .lock()
            .unwrap()
            .as_mut()
            .map(|rng| rng.below(n))
    }
}

impl Transport for Gate {
    fn download(
        &self,
        server: &str,
        fingerprint: &str,
        path: &str,
    ) -> Result<Download, ConnectError> {
        let download = Tls.download(server, fingerprint, path)?;
        if !self.0.cut_downloads.load(SeqCst) {
            return Ok(download);
        }
        Ok(Download {
            length: download.length,
            body: Box::new(download.body.take(download.length / 2)),
        })
    }

    fn connect(
        &self,
        server: &str,
        fingerprint: &str,
    ) -> Result<Box<dyn Connection>, ConnectError> {
        self.0.connects.fetch_add(1, SeqCst);
        if self.0.closed.load(SeqCst) {
            return Err(ConnectError::Io(io::ErrorKind::ConnectionRefused.into()));
        }
        let generation = self.0.generation.load(SeqCst);
        let limits = self.0.limits.lock().unwrap().unwrap_or_default();
        let inner = limits.connect(server, fingerprint)?;
        Ok(Box::new(GateConnection {
            gate: self.clone(),
            generation,
            inner,
            early: VecDeque::new(),
            broken: false,
        }))
    }
}

struct GateConnection {
    gate: Gate,
    generation: u64,
    inner: Box<dyn Connection>,
    /// Frames to give again.
    early: VecDeque<ServerMessage>,
    broken: bool,
}

impl GateConnection {
    fn check(&mut self) -> io::Result<()> {
        if self.broken || self.gate.0.generation.load(SeqCst) != self.generation {
            self.broken = true;
            return Err(io::ErrorKind::ConnectionReset.into());
        }
        if self.gate.roll(40) == Some(0) {
            self.broken = true;
            return Err(io::ErrorKind::ConnectionReset.into());
        }
        if let Some(millis) = self.gate.roll(8) {
            std::thread::sleep(Duration::from_millis(millis));
        }
        Ok(())
    }
}

impl Connection for GateConnection {
    fn send(&mut self, message: &ClientMessage) -> io::Result<()> {
        self.check()?;
        if matches!(message, ClientMessage::SendCommand { .. })
            && self.gate.0.lose_commands.load(SeqCst)
        {
            return Ok(());
        }
        self.inner.send(message)?;
        if let ClientMessage::SendCommand { command } = message {
            self.gate.0.sent.lock().unwrap().push(command.id);
            if self.gate.roll(5) == Some(0) {
                self.gate.0.sent.lock().unwrap().push(command.id);
                self.inner.send(message)?;
            }
            if self.gate.0.cut_after_command.swap(false, SeqCst) {
                self.broken = true;
            }
        }
        Ok(())
    }

    fn recv(&mut self, wait: Duration) -> io::Result<Option<ServerMessage>> {
        self.check()?;
        if let Some(early) = self.early.pop_front() {
            return Ok(Some(early));
        }
        let message = self.inner.recv(wait)?;
        if matches!(message, Some(ServerMessage::Events { .. }))
            && self.gate.0.swallow_events.load(SeqCst)
        {
            return Ok(None);
        }
        if let Some(answer @ ServerMessage::CommandResult { id, .. }) = &message {
            if self.gate.0.swallow_answers.load(SeqCst) {
                return Ok(None);
            }
            if self.gate.0.storage_full.load(SeqCst) {
                return Ok(Some(ServerMessage::CommandResult {
                    id: *id,
                    outcome: CommandOutcome::Failed {
                        error: ErrorCode::StorageFull,
                    },
                }));
            }
            if self.gate.0.repeat_answers.load(SeqCst) || self.gate.roll(5) == Some(0) {
                self.early.push_back(answer.clone());
            }
        }
        Ok(message)
    }
}

/// splitmix64: enough randomness for a test, the same for the same seed.
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// A device: its data, its link and its clock.
pub struct Phone {
    pub client: Client,
    pub gate: Gate,
    /// Milliseconds the clock of the device is ahead.
    pub skew: Arc<AtomicI64>,
    dir: TempDir,
}

impl Phone {
    pub fn new() -> Self {
        Self::with_backoff(FAST)
    }

    pub fn with_backoff(backoff: Backoff) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let gate = Gate::default();
        let skew = Arc::new(AtomicI64::new(0));
        let client = Client::open(dir.path(), options(&gate, &skew, backoff)).unwrap();
        Self {
            client,
            gate,
            skew,
            dir,
        }
    }

    /// Where the device keeps its data.
    pub fn dir(&self) -> &std::path::Path {
        self.dir.path()
    }

    /// The app is closed and opened again.
    pub fn reopen(self) -> Self {
        let Self {
            client,
            gate,
            skew,
            dir,
        } = self;
        drop(client);
        let client = Client::open(dir.path(), options(&gate, &skew, FAST)).unwrap();
        Self {
            client,
            gate,
            skew,
            dir,
        }
    }

    pub fn look<R>(&self, f: impl FnOnce(&Look) -> R) -> R {
        self.client.look(f)
    }

    pub fn link(&self) -> LinkState {
        self.look(|look| look.session.link)
    }

    pub fn act(&self, action: Action) -> ActResult {
        self.client.act(action)
    }

    /// Something that goes in the queue. Another device may have opened the
    /// sitting: like a person, it waits until it is on this screen.
    pub fn ok(&self, action: Action) -> CommandId {
        if let Some(sitting) = sitting_of(&action) {
            eventually("the device has the sitting", || {
                self.look(|look| look.state.sitting(sitting).is_some())
            });
        }
        match self.act(action) {
            ActResult::Queued(id) => id,
            other => panic!("{other:?}"),
        }
    }

    /// Something only the server can answer, and that goes well.
    pub fn request(&self, action: Action) {
        eventually("online", || self.link() == LinkState::Online);
        let before = self.look(|look| look.session.answers);
        let result = self.act(action);
        assert_eq!(result, ActResult::Requested);
        eventually("an answer", || {
            self.look(|look| look.session.answers) > before
        });
        assert_eq!(self.look(|look| look.session.last_error), None);
    }

    /// Online, with nothing in the queue.
    pub fn idle(&self) {
        eventually("online and an empty queue", || {
            self.link() == LinkState::Online && self.client.queued() == 0
        });
    }

    pub fn offline(&self) {
        self.gate.close();
        eventually("offline", || self.link() != LinkState::Online);
    }

    pub fn state(&self) -> State {
        self.client.state()
    }

    /// Orders one of `article` at `table` and returns the units it made.
    pub fn order(&self, table: TableId, articles: &[ArticleId]) -> Vec<UnitView> {
        self.send(table, articles, Release::First)
    }

    pub fn send(&self, table: TableId, articles: &[ArticleId], release: Release) -> Vec<UnitView> {
        for &article in articles {
            assert_eq!(
                self.act(Action::DraftAdd {
                    table,
                    article,
                    choices: Vec::new(),
                    removed: Vec::new(),
                    note: String::new(),
                }),
                ActResult::Done
            );
        }
        let units = self.look(|look| views::draft(look, table).lines);
        assert_eq!(units.len(), articles.len());
        self.ok(Action::SendDraft { table, release });
        self.look(|look| units_at(look, table))
            .into_iter()
            .filter(|unit| units.iter().any(|line| line.unit == unit.unit))
            .collect()
    }

    /// A waiter, linked by administration, with the shift of `staff` started.
    pub fn waiter(admin: &Phone, staff: StaffId) -> Self {
        Self::waiter_with(admin, staff, FAST)
    }

    pub fn waiter_with(admin: &Phone, staff: StaffId, backoff: Backoff) -> Self {
        let pairing = admin.pairing(Role::Waiter);
        let phone = Self::with_backoff(backoff);
        phone.client.pair_with(&pairing, "Phone").unwrap();
        phone.idle();
        phone.request(Action::StartShift {
            staff,
            pin: Secret::new(PIN),
        });
        phone
    }

    pub fn pairing(&self, role: Role) -> PairingCode {
        self.request(Action::CreatePairing { role });
        self.look(|look| look.session.pairing.clone()).unwrap()
    }
}

/// Short waits, so tests reconnect at once.
const FAST: Backoff = Backoff {
    first: Duration::from_millis(10),
    max: Duration::from_millis(100),
};

fn options(gate: &Gate, skew: &Arc<AtomicI64>, backoff: Backoff) -> Options {
    let skew = Arc::clone(skew);
    Options {
        clock: Arc::new(move || Timestamp(now().0 + skew.load(SeqCst))),
        transport: Arc::new(gate.clone()),
        backoff,
        app_version: "0.0.1".to_owned(),
        vault: None,
    }
}

fn sitting_of(action: &Action) -> Option<SittingId> {
    match action {
        Action::March { sitting, .. }
        | Action::UndoMarch { sitting, .. }
        | Action::AddSection { sitting, .. }
        | Action::MoveUnit { sitting, .. }
        | Action::CancelUnit { sitting, .. }
        | Action::Tap { sitting, .. }
        | Action::MarkServed { sitting, .. }
        | Action::SetTableAllergies { sitting, .. }
        | Action::MoveSitting { sitting, .. }
        | Action::SetSpecialPrice { sitting, .. }
        | Action::RemoveServed { sitting, .. }
        | Action::Pay { sitting, .. }
        | Action::UndoPayment { sitting, .. }
        | Action::CloseSitting { sitting }
        | Action::ReopenSitting { sitting }
        | Action::Charge { sitting }
        | Action::UndoCharge { sitting }
        | Action::Ready { sitting, .. } => Some(*sitting),
        _ => None,
    }
}

/// Every unit of the table, in sections and for now.
pub fn units_at(look: &Look, table: TableId) -> Vec<UnitView> {
    let Some(view) = views::table(look, table) else {
        return Vec::new();
    };
    let mut units = view.now;
    for section in view.sections {
        units.extend(section.units);
    }
    units
}
