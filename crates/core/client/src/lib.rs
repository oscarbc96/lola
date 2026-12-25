//! The device side: a local copy to paint at once, a queue with what the server
//! has not confirmed yet, and the link that sends it.
//!
//! [`Client::act`] checks an action with the rules of `domain`, keeps it in the
//! queue on disk and changes the local copy before anything goes out. A thread
//! connects to the server, sends the queue in order and follows its events.
//! Screens ask the functions of [`views`] for values ready to paint and are told
//! what changed through [`Listener::on_changed`].

mod act;
mod draft;
mod ids;
mod queue;
mod store;
mod sync;
mod update;
pub mod views;

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io,
    path::{Path, PathBuf},
    sync::{
        Arc, Condvar, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread::JoinHandle,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use domain::{
    Allergen, ArticleId, Availability, Cents, Command, CommandEnvelope, CommandId, ComponentId,
    Course, DeviceId, MenuId, NoticeId, PaymentId, Rejection, Release, Role, SectionId, SittingId,
    Split, StaffId, State, Station, TableId, Timestamp, UnitId, UnitState,
};
use protocol::{ClientMessage, DeviceStatus, ErrorCode, PairingCode, Secret};
use serde::{Deserialize, Serialize};

pub use draft::{Draft, DraftItem, DraftLine, Started};
pub use queue::{Entry, Pending, Queue};
pub use sync::{ConnectError, Connection, Download, TimedTls, Tls, Transport};
pub use update::DownloadError;
pub use views::{
    AlertKind, ArticleTile, BillLineView, BillRowView, BillView, ConnectionView, DailyMenuTile,
    DraftLineView, DraftView, Look, MenuCategory, MenuDishTile, MenuView, MoveTarget, NoticeView,
    PaymentView, PendingState, PendingTable, PendingView, ProblemView, ReviewSection, ReviewView,
    RoundLine, SectionView, SendState, ServeItem, ServeView, ShownAllergies, SoldOutItem,
    SoldOutView, StationAlert, StationItem, StationLine, StationTicket, StationView, TableTile,
    TableView, TablesView, UnitView,
};

/// The clock of the device.
pub type Clock = Arc<dyn Fn() -> Timestamp + Send + Sync>;

/// How long to wait before connecting again: from `first`, doubling up to `max`.
/// It starts at `first` again only after a connection caught up and stayed up
/// for `max`; a server that cannot save keeps doubling it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Backoff {
    pub first: Duration,
    pub max: Duration,
}

impl Default for Backoff {
    fn default() -> Self {
        Self {
            first: Duration::from_millis(250),
            max: Duration::from_secs(15),
        }
    }
}

/// Where the key of the device is kept when the system has a safer place than
/// the files of the app.
pub trait KeyVault: Send + Sync {
    fn save(&self, key: &Secret) -> io::Result<()>;
    /// `None` if there is no key.
    fn load(&self) -> io::Result<Option<Secret>>;
}

pub struct Options {
    pub clock: Clock,
    pub transport: Arc<dyn Transport>,
    pub backoff: Backoff,
    /// What the hello says.
    pub app_version: String,
    /// `None` keeps the key with the rest of the data.
    pub vault: Option<Arc<dyn KeyVault>>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            clock: Arc::new(system_time),
            transport: Arc::new(Tls),
            backoff: Backoff::default(),
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            vault: None,
        }
    }
}

/// A new identifier made on this device, for what administration creates.
pub fn new_id() -> uuid::Uuid {
    ids::new_uuid(system_time())
}

fn system_time() -> Timestamp {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    Timestamp(i64::try_from(since.as_millis()).unwrap_or(i64::MAX))
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Database(#[from] sqlite::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PairError {
    #[error("not a pairing code")]
    BadCode,
    /// The certificate is not the one in the code.
    #[error("another server")]
    WrongServer,
    #[error("no server at that address")]
    Unreachable,
    #[error("refused: {0:?}")]
    Refused(ErrorCode),
    #[error("the server said something unexpected")]
    Protocol,
    #[error("could not save it")]
    Storage,
}

/// What changed, so the screens that show it ask for their view again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Topic {
    Tables,
    /// What is on a table: units, sections, notices, the bill.
    Orders,
    Menu,
    Station,
    Drafts,
    Connection,
    Session,
    Admin,
}

pub trait Listener: Send + Sync {
    fn on_changed(&self, topic: Topic);
}

/// The link to the server.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum LinkState {
    /// Not linked to any server yet.
    #[default]
    Unpaired,
    Connecting,
    Online,
    /// Trying again later.
    Offline,
    /// The server has another certificate than the one of the pairing.
    WrongServer,
    /// Administration unlinked this device: it needs a new pairing.
    Unlinked,
}

/// Why something only the server can answer did not go well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestError {
    Server(ErrorCode),
    /// The connection ended before the answer.
    Offline,
}

/// How the backups of the server go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackupState {
    /// The last time a backup worked.
    pub last_ok: Option<Timestamp>,
    /// Set while the latest backup failed.
    pub failed_at: Option<Timestamp>,
}

/// Who this device is now and how its link is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Session {
    pub device: Option<DeviceId>,
    pub role: Option<Role>,
    /// The waiter whose shift is started on this device.
    pub staff: Option<StaffId>,
    pub link: LinkState,
    pub kitchen_connected: bool,
    pub bar_connected: bool,
    /// The last event of the local copy.
    pub seq: Option<u64>,
    /// How many requests have been answered, well or not.
    pub answers: u64,
    pub last_error: Option<RequestError>,
    /// The last pairing code administration asked for.
    pub pairing: Option<PairingCode>,
    /// Until when that code is good.
    pub pairing_expires: Option<Timestamp>,
    pub devices: Vec<DeviceStatus>,
    /// The saved wifi name, as of that list.
    pub wifi: Option<String>,
    /// The state of the backups, once administration has asked.
    pub backup: Option<BackupState>,
    /// A newer app the server offers: version and address.
    pub update: Option<(String, String)>,
}

/// A command the server did not take. It stays visible until it is taken
/// again or dismissed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
    pub envelope: CommandEnvelope,
    pub why: Why,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    Rejected(Rejection),
    Failed(ErrorCode),
}

/// A tap on a screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    DraftAdd {
        table: TableId,
        article: ArticleId,
        choices: Vec<String>,
        removed: Vec<ComponentId>,
        note: String,
    },
    DraftAddSpecial {
        table: TableId,
        text: String,
        station: Station,
        price: Option<Cents>,
        /// `None` is "now".
        course: Option<Course>,
    },
    /// One dish of a daily menu. `person` is the first dish of the same
    /// person, or `None` for a new menu.
    DraftAddMenuDish {
        table: TableId,
        menu: MenuId,
        person: Option<UnitId>,
        article: ArticleId,
        choices: Vec<String>,
        removed: Vec<ComponentId>,
    },
    DraftSetCourse {
        table: TableId,
        unit: UnitId,
        course: Option<Course>,
    },
    DraftSetNote {
        table: TableId,
        unit: UnitId,
        note: String,
    },
    DraftRemove {
        table: TableId,
        unit: UnitId,
    },
    /// One more like this line.
    DraftDuplicate {
        table: TableId,
        unit: UnitId,
    },
    /// The same menu dishes for one more person. `person` is the first of them.
    DraftCopyPerson {
        table: TableId,
        person: UnitId,
    },
    /// Writes the last drinks of the table again, to change them before sending.
    DraftRepeat {
        table: TableId,
    },
    /// Sends the last drinks of the table again; the draft stays.
    RepeatRound {
        table: TableId,
    },
    DraftClear {
        table: TableId,
    },
    DraftAllergies {
        table: TableId,
        allergies: Vec<Allergen>,
        note: String,
        /// What the sheet showed when it opened: only that can be taken away.
        seen: ShownAllergies,
    },
    /// The draft is for whoever is at the table now.
    DraftKeep {
        table: TableId,
    },
    SendDraft {
        table: TableId,
        release: Release,
    },
    March {
        sitting: SittingId,
        section: SectionId,
    },
    UndoMarch {
        sitting: SittingId,
        section: SectionId,
    },
    /// An empty section to move units into.
    AddSection {
        sitting: SittingId,
        course: Course,
    },
    MoveUnit {
        sitting: SittingId,
        unit: UnitId,
        section: Option<SectionId>,
    },
    CancelUnit {
        sitting: SittingId,
        unit: UnitId,
    },
    /// The next state of a unit in the kitchen or the bar.
    Tap {
        sitting: SittingId,
        unit: UnitId,
    },
    MarkServed {
        sitting: SittingId,
        unit: UnitId,
    },
    AcknowledgeNotice {
        notice: NoticeId,
    },
    SetTableAllergies {
        sitting: SittingId,
        allergies: Vec<Allergen>,
        note: String,
        /// What the sheet showed when it opened: only that can be taken away.
        seen: ShownAllergies,
    },
    MoveSitting {
        sitting: SittingId,
        table: TableId,
    },
    SetSoldOut {
        article: ArticleId,
        availability: Availability,
    },
    SetSpecialPrice {
        sitting: SittingId,
        unit: UnitId,
        price: Cents,
    },
    RemoveServed {
        sitting: SittingId,
        unit: UnitId,
    },
    /// Charges what `split` says, if the bill still is what the screen showed.
    Pay {
        sitting: SittingId,
        split: Split,
        amount: Cents,
        due: Cents,
    },
    UndoPayment {
        sitting: SittingId,
        payment: PaymentId,
    },
    CloseSitting {
        sitting: SittingId,
    },
    ReopenSitting {
        sitting: SittingId,
    },
    /// Takes all that is due, if anything, and closes the table.
    Charge {
        sitting: SittingId,
    },
    /// Opens the table again and undoes the payment its `Charge` made.
    UndoCharge {
        sitting: SittingId,
    },
    /// Marks these units as ready. One that is ready already stays ready.
    Ready {
        sitting: SittingId,
        units: Vec<UnitId>,
    },
    /// `UpsertArticle`, `RemoveArticle`, `UpsertDailyMenu`, `UpsertTable`,
    /// `RemoveTable`, `UpsertStaff` or `RemoveStaff`.
    Admin(Command),
    StartShift {
        staff: StaffId,
        pin: Secret,
    },
    EndShift,
    ChangeRole {
        role: Role,
        pin: Option<Secret>,
    },
    SetAdminPin {
        pin: Secret,
    },
    SetStaffPin {
        staff: StaffId,
        pin: Secret,
    },
    CreatePairing {
        role: Role,
    },
    ListDevices,
    UnlinkDevice {
        device: DeviceId,
    },
    SetWifi {
        name: String,
        /// `None` keeps the stored one.
        password: Option<Secret>,
    },
    /// Asks how the backups of the server go.
    BackupStatus,
    /// Takes a refused command again: an order for a closed table opens it.
    Retake {
        command: CommandId,
    },
    Dismiss {
        command: CommandId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActResult {
    /// Done on the device only.
    Done,
    /// In the queue, and already in the local copy.
    Queued(CommandId),
    /// Sent to the server; the answer comes in the session.
    Requested,
    Refused(Refusal),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The rules say no.
    Rules(Rejection),
    /// Needs the server.
    Offline,
    NotPaired,
    /// Changing the role waits until everything is sent.
    QueueNotEmpty,
    /// A waiter starts a shift first.
    NoShift,
    /// Not something this action can do.
    NotAllowed,
    /// What it refers to is not there.
    Unknown,
    EmptyDraft,
    /// The people the draft was written for are no longer at the table.
    TableChanged,
    /// The device could not save it.
    Storage,
}

/// What the device keeps to log in again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Pairing {
    pub server: String,
    pub fingerprint: String,
    pub device: DeviceId,
    /// Empty on disk when a [`KeyVault`] has it.
    pub key: Secret,
}

/// Everything behind the lock.
pub(crate) struct Inner {
    pub store: store::Store,
    pub pairing: Option<Pairing>,
    /// Changes with every new pairing: the link starts again.
    pub generation: u64,
    pub confirmed: State,
    /// `confirmed` with the queue applied on top.
    pub state: State,
    pub queue: Queue,
    pub session: Session,
    /// The history of the server `confirmed` belongs to.
    pub epoch: Option<String>,
    pub drafts: BTreeMap<TableId, Draft>,
    pub problems: Vec<Problem>,
    /// Requests waiting to go out.
    pub requests: VecDeque<ClientMessage>,
    pub changed: BTreeSet<Topic>,
    /// The tables charged here, with the payment that charge made.
    pub charged: BTreeMap<SittingId, Option<PaymentId>>,
    /// Since when this device has seen a unit ready.
    pub ready_since: BTreeMap<UnitId, Timestamp>,
    /// Milliseconds the server is ahead of the clock of the device, measured
    /// at the last hello and kept between openings.
    pub offset: i64,
    /// Since when `confirmed` is newer than the copy on disk.
    pub unsaved: Option<Instant>,
    /// Commands that copy still needs in the queue on disk.
    pub settled: Vec<CommandId>,
}

impl Inner {
    /// Takes a command the confirmed copy has off the queue on disk, once that
    /// copy is there too: closed in between, the app still has it.
    pub fn settle(&mut self, id: CommandId) {
        if self.unsaved.is_some() {
            self.settled.push(id);
        } else {
            let _ = self.store.remove(id);
        }
    }

    pub fn save_is_late(&self) -> bool {
        self.unsaved
            .is_some_and(|since| since.elapsed() >= sync::SAVE_AFTER)
    }

    /// Writes the confirmed copy, if it changed.
    pub fn save_copy(&mut self) {
        if self.unsaved.take().is_none() {
            return;
        }
        // Losing it only means asking for these events again.
        let seq = self.session.seq.unwrap_or(0);
        let _ = self.store.save_confirmed(seq, &self.confirmed);
        for id in std::mem::take(&mut self.settled) {
            let _ = self.store.remove(id);
        }
    }

    pub fn touch(&mut self, topics: &[Topic]) {
        self.changed.extend(topics.iter().copied());
    }

    /// The events of a unit's state carry no time, so this device keeps when
    /// it first saw each unit ready.
    fn note_ready(&mut self, now: Timestamp) {
        let ready: BTreeSet<UnitId> = self
            .state
            .occupied
            .values()
            .filter_map(|id| self.state.sittings.get(id))
            .flat_map(|sitting| sitting.units.values())
            .filter(|unit| unit.state == UnitState::Ready)
            .map(|unit| unit.id)
            .collect();
        self.ready_since.retain(|unit, _| ready.contains(unit));
        for unit in ready {
            self.ready_since.entry(unit).or_insert(now);
        }
    }

    /// A time of the device as the server tells it.
    pub fn corrected(&self, device: Timestamp) -> Timestamp {
        Timestamp(device.0.saturating_add(self.offset))
    }

    pub fn online(&self) -> bool {
        self.session.link == LinkState::Online
    }

    /// Applies the queue on top of the confirmed copy again.
    pub fn rebuild(&mut self) {
        self.state = self.queue.replay(&self.confirmed, self.offset);
        act::place_drafts(self);
        self.touch(&[
            Topic::Tables,
            Topic::Orders,
            Topic::Station,
            Topic::Connection,
        ]);
    }

    pub fn save_session(&mut self) {
        let saved = store::Saved {
            role: self.session.role,
            staff: self.session.staff,
        };
        // A lost role or shift is asked for again; nothing else depends on it.
        let _ = self.store.save_session(&saved);
        self.touch(&[Topic::Session, Topic::Connection]);
    }
}

pub(crate) struct Shared {
    pub inner: Mutex<Inner>,
    /// Wakes the link: something to send, a new pairing or the end.
    pub wake: Condvar,
    pub listeners: Mutex<Vec<Arc<dyn Listener>>>,
    pub stop: AtomicBool,
    pub clock: Clock,
    pub transport: Arc<dyn Transport>,
    pub backoff: Backoff,
    pub app_version: String,
    pub vault: Option<Arc<dyn KeyVault>>,
}

impl Shared {
    /// Keeps what the device logs in with: the key in the vault, if there is one.
    fn save_pairing(&self, inner: &Inner, pairing: &Pairing) -> Result<(), PairError> {
        let without_key;
        let on_disk = if let Some(vault) = &self.vault {
            vault.save(&pairing.key).map_err(|_| PairError::Storage)?;
            without_key = Pairing {
                key: Secret::new(""),
                ..pairing.clone()
            };
            &without_key
        } else {
            pairing
        };
        inner
            .store
            .save_pairing(on_disk)
            .map_err(|_| PairError::Storage)
    }

    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn stopped(&self) -> bool {
        self.stop.load(Ordering::SeqCst)
    }

    pub fn now(&self) -> Timestamp {
        (self.clock)()
    }

    /// Tells the listeners what changed, outside the lock.
    pub fn notify(&self, mut inner: MutexGuard<'_, Inner>) {
        let topics = std::mem::take(&mut inner.changed);
        drop(inner);
        if topics.is_empty() {
            return;
        }
        let listeners = self
            .listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        for topic in topics {
            for listener in &listeners {
                listener.on_changed(topic);
            }
        }
    }
}

pub struct Client {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
    dir: PathBuf,
    /// Held while the new app downloads.
    downloading: Mutex<()>,
}

impl Client {
    /// Opens the data of the device in `dir`, or creates it, and starts the link
    /// if the device is paired.
    pub fn open(dir: &Path, options: Options) -> Result<Self, Error> {
        let store = store::Store::open(dir)?;
        let mut loaded = store.load()?;
        if let Some(vault) = &options.vault {
            // Without its key the device has to be linked again; the queue stays.
            loaded.pairing = loaded
                .pairing
                .zip(vault.load().ok().flatten())
                .map(|(pairing, key)| Pairing { key, ..pairing });
        }
        let mut session = Session {
            device: loaded.pairing.as_ref().map(|pairing| pairing.device),
            role: loaded.saved.role,
            staff: loaded.saved.staff,
            seq: loaded.seq,
            ..Session::default()
        };
        if loaded.pairing.is_some() {
            session.link = LinkState::Offline;
        }
        let mut inner = Inner {
            store,
            pairing: loaded.pairing,
            generation: 0,
            confirmed: loaded.confirmed,
            state: State::default(),
            queue: Queue::new(loaded.queue),
            session,
            epoch: loaded.epoch,
            drafts: loaded.drafts,
            problems: loaded.problems,
            requests: VecDeque::new(),
            changed: BTreeSet::new(),
            charged: BTreeMap::new(),
            ready_since: BTreeMap::new(),
            offset: loaded.offset.unwrap_or(0),
            unsaved: None,
            settled: Vec::new(),
        };
        inner.rebuild();
        inner.changed.clear();
        let shared = Arc::new(Shared {
            inner: Mutex::new(inner),
            wake: Condvar::new(),
            listeners: Mutex::default(),
            stop: AtomicBool::new(false),
            clock: options.clock,
            transport: options.transport,
            backoff: options.backoff,
            app_version: options.app_version,
            vault: options.vault,
        });
        let link = Arc::clone(&shared);
        let thread = std::thread::Builder::new()
            .name("lola-link".to_owned())
            .spawn(move || sync::run(&link))?;
        Ok(Self {
            shared,
            thread: Some(thread),
            dir: dir.to_owned(),
            downloading: Mutex::new(()),
        })
    }

    /// Links the device with the text of a pairing QR. Needs the server.
    pub fn pair(&self, qr: &str, name: &str) -> Result<(), PairError> {
        let code = PairingCode::from_qr(qr).map_err(|_| PairError::BadCode)?;
        self.pair_with(&code, name)
    }

    /// Links the device with an address and a code typed by hand. There is no
    /// fingerprint to compare, so the certificate of this first contact is the
    /// one kept.
    pub fn pair_typed(&self, address: &str, code: &Secret, name: &str) -> Result<(), PairError> {
        let fingerprint = sync::first_fingerprint(address).map_err(|_| PairError::Unreachable)?;
        let code = PairingCode {
            wifi_name: String::new(),
            wifi_password: Secret::new(""),
            server: address.to_owned(),
            fingerprint,
            code: code.clone(),
            // The server says the role of the code.
            role: Role::Waiter,
        };
        self.pair_with(&code, name)
    }

    /// Links the device with a pairing code, read or typed.
    pub fn pair_with(&self, code: &PairingCode, name: &str) -> Result<(), PairError> {
        let (device, role, key) = sync::pair(&self.shared, code, name)?;
        let mut inner = self.shared.lock();
        let pairing = Pairing {
            server: code.server.clone(),
            fingerprint: code.fingerprint.clone(),
            device,
            key,
        };
        self.shared.save_pairing(&inner, &pairing)?;
        // What is left from before is taken again by this device.
        if inner.session.device != Some(device) {
            inner.session.staff = None;
            let entries = inner.queue.adopt(device);
            for entry in entries {
                let _ = inner.store.replace(&entry);
            }
        }
        inner.pairing = Some(pairing);
        inner.generation += 1;
        inner.session.device = Some(device);
        inner.session.role = Some(role);
        inner.session.link = LinkState::Connecting;
        inner.save_session();
        self.shared.wake.notify_all();
        self.shared.notify(inner);
        Ok(())
    }

    /// The address and the fingerprint of the server this device is linked to.
    pub fn server(&self) -> Option<(String, String)> {
        let inner = self.shared.lock();
        let pairing = inner.pairing.as_ref()?;
        Some((pairing.server.clone(), pairing.fingerprint.clone()))
    }

    /// Goes on at `address` if the server there is the linked one. Needs the
    /// server.
    pub fn move_to(&self, address: &str) -> Result<(), PairError> {
        let (_, wanted) = self.server().ok_or(PairError::Protocol)?;
        let shown = sync::first_fingerprint(address).map_err(|_| PairError::Unreachable)?;
        if !shown.eq_ignore_ascii_case(&wanted) {
            return Err(PairError::WrongServer);
        }
        let mut inner = self.shared.lock();
        let Some(pairing) = inner
            .pairing
            .clone()
            .filter(|pairing| pairing.fingerprint == wanted)
        else {
            return Err(PairError::WrongServer);
        };
        let pairing = Pairing {
            server: address.to_owned(),
            ..pairing
        };
        self.shared.save_pairing(&inner, &pairing)?;
        inner.pairing = Some(pairing);
        self.start_again(inner);
        Ok(())
    }

    /// Tries now instead of waiting: the device has just got a network.
    pub fn reconnect(&self) {
        let inner = self.shared.lock();
        let waits = matches!(
            inner.session.link,
            LinkState::Connecting | LinkState::Offline | LinkState::WrongServer
        );
        if inner.pairing.is_some() && waits {
            self.start_again(inner);
        }
    }

    fn start_again(&self, mut inner: MutexGuard<'_, Inner>) {
        inner.generation += 1;
        inner.session.link = LinkState::Connecting;
        inner.touch(&[Topic::Session, Topic::Connection]);
        self.shared.wake.notify_all();
        self.shared.notify(inner);
    }

    /// Does what a tap asks. Never waits for the network.
    pub fn act(&self, action: Action) -> ActResult {
        let now = self.shared.now();
        let mut inner = self.shared.lock();
        let result = act::act(&mut inner, action, now);
        if matches!(result, ActResult::Queued(_) | ActResult::Requested) {
            self.shared.wake.notify_all();
        }
        self.shared.notify(inner);
        result
    }

    /// The time of the server now, by the clock of the device and the
    /// difference measured at the last hello.
    pub fn server_now(&self) -> Timestamp {
        self.shared.lock().corrected(self.shared.now())
    }

    /// Hands the current values to `f`, for the functions of [`views`].
    pub fn look<R>(&self, f: impl FnOnce(&Look) -> R) -> R {
        let mut inner = self.shared.lock();
        let now = inner.corrected(self.shared.now());
        inner.note_ready(now);
        let pending = inner.queue.pending(&inner.state);
        let look = Look {
            state: &inner.state,
            session: &inner.session,
            queue: &inner.queue,
            drafts: &inner.drafts,
            problems: &inner.problems,
            pending: &pending,
            ready_since: &inner.ready_since,
            now,
        };
        f(&look)
    }

    /// Calls `listener` with every change from now on.
    pub fn subscribe(&self, listener: Arc<dyn Listener>) {
        self.shared
            .listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(listener);
    }

    /// The local copy, as the screens show it.
    pub fn state(&self) -> State {
        self.shared.lock().state.clone()
    }

    /// Commands the server has not answered yet.
    pub fn queued(&self) -> usize {
        self.shared.lock().queue.waiting()
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::SeqCst);
        self.shared.wake.notify_all();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
