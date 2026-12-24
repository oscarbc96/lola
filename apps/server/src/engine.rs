//! Command processing: a single thread writes, one transaction per command.

use std::{
    path::Path,
    sync::{Arc, Mutex, PoisonError, RwLock, mpsc},
    thread::JoinHandle,
    time::{SystemTime, UNIX_EPOCH},
};

use domain::{Command, CommandEnvelope, DeviceId, Rejection, Role, State, Timestamp, decide};
use protocol::{CommandOutcome, ErrorCode, NumberedEvent};
use rusqlite::Connection;
use tokio::sync::broadcast;

use crate::auth::allows;
use crate::store::{Decided, Error, Store, events_after};

const HOUR: i64 = 60 * 60 * 1_000;

/// How long events are kept, and how long a closed sitting stays in the state.
/// The database keeps the closed ones for longer.
const KEEP: i64 = 7 * 24 * HOUR;

/// Commands a subscriber can fall behind before it has to catch up again.
const FEED: usize = 1_024;

/// A server that cannot write any more must not look alive: ending it makes the
/// system start it again.
struct ExitOnPanic;

impl Drop for ExitOnPanic {
    fn drop(&mut self) {
        if std::thread::panicking() {
            tracing::error!("the writer broke, ending the program");
            std::process::exit(101);
        }
    }
}

/// What the device is told about its command.
pub type CommandResult = CommandOutcome;

/// The events of one command.
pub type Batch = Arc<[NumberedEvent]>;

pub type Clock = Box<dyn Fn() -> Timestamp + Send>;

/// The device at the other end of a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Actor {
    pub device: DeviceId,
    /// Milliseconds to add to the times of the device to get those of the
    /// server: the clock here less the `device_time` of its hello.
    pub clock_offset: i64,
    /// The role to check the command with, or why it is refused whatever it is.
    pub access: Result<Role, ErrorCode>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Catchup {
    /// All there is after the number asked for, in order and without gaps.
    Events(Vec<NumberedEvent>),
    /// Everything, as it is after event `seq`.
    Snapshot { seq: u64, state: Arc<State> },
}

/// The state after event `seq`.
#[derive(Clone)]
struct Live {
    seq: u64,
    state: Arc<State>,
}

struct Job {
    actor: Actor,
    cmd: CommandEnvelope,
    reply: mpsc::SyncSender<CommandResult>,
}

pub struct Engine {
    /// `None` only while closing.
    jobs: Option<mpsc::Sender<Job>>,
    writer: Option<JoinHandle<()>>,
    live: Arc<RwLock<Live>>,
    reader: Mutex<Connection>,
    feed: broadcast::Sender<Batch>,
    epoch: String,
}

impl Engine {
    /// Opens the database, or creates it. One from a newer program is refused.
    pub fn open(path: &Path) -> Result<Self, Error> {
        Self::open_with_clock(path, Box::new(system_time))
    }

    pub fn open_with_clock(path: &Path, clock: Clock) -> Result<Self, Error> {
        Self::start(Store::open(path)?, path, clock)
    }

    fn start(store: Store, path: &Path, clock: Clock) -> Result<Self, Error> {
        let reader = Connection::open(path)?;
        sqlite::apply_reader_pragmas(&reader)?;

        let now = clock();
        let since = Timestamp(now.0.saturating_sub(KEEP));
        let (seq, state) = store.load(since)?;
        let epoch = store.epoch()?;
        let live = Arc::new(RwLock::new(Live {
            seq,
            state: Arc::new(state),
        }));
        let (feed, _) = broadcast::channel(FEED);
        let mut writer = Writer {
            store,
            live: Arc::clone(&live),
            feed: feed.clone(),
            clock,
            pruned_at: now,
        };
        writer.prune(now);

        let (jobs, queue) = mpsc::channel::<Job>();
        let writer = std::thread::Builder::new()
            .name("writer".to_owned())
            .spawn(move || {
                let _guard = ExitOnPanic;
                for job in queue {
                    // Whoever asked may be gone; the command counts all the same.
                    let _ = job.reply.send(writer.process(job.actor, job.cmd));
                }
            })?;
        Ok(Self {
            jobs: Some(jobs),
            writer: Some(writer),
            live,
            reader: Mutex::new(reader),
            feed,
            epoch,
        })
    }

    /// Applies a command and waits until it is on the disk. The same command
    /// again gets the same answer, unless it was [`CommandOutcome::Failed`]:
    /// then nothing happened and it can be retried.
    ///
    /// The commands of a device have to be submitted one by one, in order.
    pub fn submit(&self, actor: Actor, cmd: CommandEnvelope) -> CommandResult {
        let (reply, answer) = mpsc::sync_channel(1);
        self.jobs
            .as_ref()
            .and_then(|jobs| jobs.send(Job { actor, cmd, reply }).ok())
            .and_then(|()| answer.recv().ok())
            .unwrap_or(CommandOutcome::Failed {
                error: ErrorCode::Internal,
            })
    }

    /// What a device that knows everything up to `seq` is missing: a snapshot
    /// when it is too far behind.
    pub fn events_since(&self, seq: u64) -> Catchup {
        let reader = self.reader.lock().unwrap_or_else(PoisonError::into_inner);
        match events_after(&reader, seq) {
            Ok(Some(events)) => Catchup::Events(events),
            Ok(None) => self.snapshot(),
            Err(error) => {
                tracing::error!("cannot read the events, sending a snapshot: {error}");
                self.snapshot()
            }
        }
    }

    /// The id of the history these events belong to. A restored backup has
    /// another one: a device that knows events of the old one needs a snapshot.
    pub fn epoch(&self) -> &str {
        &self.epoch
    }

    /// Everything, for a device that knows nothing yet.
    pub fn snapshot(&self) -> Catchup {
        let Live { seq, state } = current(&self.live);
        Catchup::Snapshot { seq, state }
    }

    pub(crate) fn state(&self) -> Arc<State> {
        current(&self.live).state
    }

    /// The events of every command from now on, once they are on the disk.
    ///
    /// To miss nothing, subscribe first, then ask for [`Engine::events_since`]
    /// and skip the numbers that come twice. Do the same after a `Lagged` error.
    pub fn subscribe(&self) -> broadcast::Receiver<Batch> {
        self.feed.subscribe()
    }
}

impl Drop for Engine {
    /// Finishes the commands already submitted.
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

pub(crate) fn system_time() -> Timestamp {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    Timestamp(i64::try_from(since_epoch.as_millis()).unwrap_or(i64::MAX))
}

fn current(live: &RwLock<Live>) -> Live {
    live.read().unwrap_or_else(PoisonError::into_inner).clone()
}

struct Writer {
    store: Store,
    live: Arc<RwLock<Live>>,
    feed: broadcast::Sender<Batch>,
    clock: Clock,
    pruned_at: Timestamp,
}

impl Writer {
    fn process(&mut self, actor: Actor, cmd: CommandEnvelope) -> CommandResult {
        self.try_process(actor, cmd).unwrap_or_else(|error| {
            tracing::error!("command refused, it could not be saved: {error}");
            CommandOutcome::Failed {
                error: error.code(),
            }
        })
    }

    fn try_process(
        &mut self,
        actor: Actor,
        mut cmd: CommandEnvelope,
    ) -> Result<CommandResult, Error> {
        const FORBIDDEN: CommandOutcome = CommandOutcome::Failed {
            error: ErrorCode::Forbidden,
        };
        if cmd.device != actor.device {
            return Ok(FORBIDDEN);
        }
        if let Some((device, outcome)) = self.store.outcome(&cmd)? {
            return Ok(if device == actor.device {
                outcome
            } else {
                FORBIDDEN
            });
        }

        // After the answers already given: the device may have changed since.
        let role = match actor.access {
            Ok(role) => role,
            Err(error) => return Ok(CommandOutcome::Failed { error }),
        };
        if !allows(role, actor.device, &cmd.command, &current(&self.live).state) {
            return Ok(FORBIDDEN);
        }

        let now = (self.clock)();
        if now.millis_since(self.pruned_at).abs() >= HOUR {
            self.prune(now);
        }
        // The rules compare it with times of the server. Nothing is taken in
        // the future.
        let taken_at = cmd.taken_at.0.saturating_add(actor.clock_offset);
        cmd.taken_at = Timestamp(taken_at.min(now.0));

        let before = current(&self.live);
        let decided = if self.is_archived(&before.state, &cmd.command)? {
            Err(Rejection::SittingClosed)
        } else {
            decide(&before.state, &cmd, now)
        };
        let (events, rejection) = match decided {
            Ok(events) => (events, None),
            Err(rejection) => (Vec::new(), Some(rejection)),
        };
        let events: Batch = (before.seq + 1..)
            .zip(events)
            .map(|(seq, event)| NumberedEvent { seq, event })
            .collect();
        let after = if events.is_empty() {
            before.clone()
        } else {
            // On a copy: what cannot be saved never happened.
            let mut state = State::clone(&before.state);
            for numbered in events.iter() {
                state.evolve(&numbered.event);
            }
            Live {
                seq: before.seq + events.len() as u64,
                state: Arc::new(state),
            }
        };
        let outcome = match rejection {
            Some(rejection) => CommandOutcome::Rejected { rejection },
            None => CommandOutcome::Accepted { seq: after.seq },
        };
        self.store.save(&Decided {
            cmd: &cmd,
            outcome,
            at: now,
            events: &events,
            before: &before.state,
            after: &after.state,
        })?;

        self.publish(after);
        if !events.is_empty() {
            // Fails only when nobody listens.
            let _ = self.feed.send(events);
        }
        Ok(outcome)
    }

    fn publish(&self, live: Live) {
        *self.live.write().unwrap_or_else(PoisonError::into_inner) = live;
    }

    /// Whether an order is for a sitting closed so long ago that the state no
    /// longer has it: it would open it again as a new one.
    fn is_archived(&self, state: &State, command: &Command) -> Result<bool, Error> {
        let Command::SendOrder { sitting, .. } = command else {
            return Ok(false);
        };
        if state.sitting(*sitting).is_some() {
            return Ok(false);
        }
        self.store
            .has_sitting(*state.merged.get(sitting).unwrap_or(sitting))
    }

    /// Forgets what is older than [`KEEP`]. If it fails, the next one will do.
    fn prune(&mut self, now: Timestamp) {
        self.pruned_at = now;
        let since = Timestamp(now.0.saturating_sub(KEEP));
        if let Err(error) = self.store.prune(since) {
            tracing::warn!("cannot delete the old events: {error}");
        }
        let mut live = current(&self.live);
        let is_old = |closed_at: Option<Timestamp>| closed_at.is_some_and(|at| at < since);
        if live.state.sittings.values().any(|s| is_old(s.closed_at)) {
            Arc::make_mut(&mut live.state)
                .sittings
                .retain(|_, sitting| !is_old(sitting.closed_at));
            self.publish(live);
        }
    }
}

#[cfg(test)]
mod tests {
    use domain::{CommandId, Staff, StaffId};
    use uuid::Uuid;

    use super::*;

    const DEVICE: DeviceId = DeviceId(Uuid::from_u128(1));

    fn add_staff(engine: &Engine, n: u128, name: String) -> CommandResult {
        let actor = Actor {
            device: DEVICE,
            clock_offset: 0,
            access: Ok(Role::Admin),
        };
        let cmd = CommandEnvelope {
            id: CommandId(Uuid::from_u128(n)),
            device: DEVICE,
            staff: None,
            taken_at: Timestamp(0),
            command: Command::UpsertStaff(Staff {
                id: StaffId(Uuid::from_u128(n)),
                name,
            }),
        };
        engine.submit(actor, cmd)
    }

    #[test]
    fn disk_full_is_refused_not_confirmed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lola.db");
        let store = Store::open(&path).unwrap();
        // SQLite gives the same error as when the disk has no room left.
        let pages: i64 = store
            .conn
            .query_row("PRAGMA page_count", [], |row| row.get(0))
            .unwrap();
        store
            .conn
            .query_row(
                &format!("PRAGMA max_page_count = {}", pages + 5),
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap();
        let engine = Engine::start(store, &path, Box::new(system_time)).unwrap();
        let mut feed = engine.subscribe();
        assert_eq!(
            add_staff(&engine, 1, "Demo".to_owned()),
            CommandOutcome::Accepted { seq: 1 }
        );
        feed.try_recv().unwrap();

        let big = "x".repeat(200_000);
        let full = CommandOutcome::Failed {
            error: ErrorCode::StorageFull,
        };
        assert_eq!(add_staff(&engine, 2, big.clone()), full);
        assert!(feed.try_recv().is_err(), "nobody hears about it");
        let kept = engine.snapshot();
        let Catchup::Snapshot { seq: 1, state } = &kept else {
            panic!("{kept:?}");
        };
        assert_eq!(state.staff.len(), 1);

        // With room again nothing is left of it, and the retry goes through.
        drop(engine);
        let engine = Engine::open(&path).unwrap();
        assert_eq!(engine.snapshot(), kept);
        assert_eq!(
            add_staff(&engine, 2, big),
            CommandOutcome::Accepted { seq: 2 }
        );
    }
}
