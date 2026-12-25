//! The database. It knows how to keep the state, not the rules that change it.

mod error;
mod events;
pub(crate) mod state;

use std::path::Path;

use domain::{CommandEnvelope, DeviceId, SittingId, State, Timestamp};
use protocol::{CommandOutcome, NumberedEvent};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

pub use error::Error;
pub use events::MAX_CATCHUP;
pub(crate) use events::events_after;

/// Its name in the data directory.
pub(crate) const DATABASE: &str = "lola.db";

const MIGRATIONS: &[&str] = &[
    include_str!("migrations/0001_init.sql"),
    include_str!("migrations/0002_access.sql"),
    include_str!("migrations/0003_meta.sql"),
    include_str!("migrations/0004_conveniences.sql"),
];

/// A connection that writes: one for the commands and one for the devices, each
/// with its own tables. They wait for each other.
pub(crate) struct Store {
    pub(crate) conn: Connection,
}

/// A command already decided, with everything it changes.
pub(crate) struct Decided<'a> {
    pub cmd: &'a CommandEnvelope,
    pub outcome: CommandOutcome,
    pub at: Timestamp,
    pub events: &'a [NumberedEvent],
    pub before: &'a State,
    pub after: &'a State,
}

impl Store {
    /// Creates the database if missing. One from a newer program is refused.
    pub fn open(path: &Path) -> Result<Self, Error> {
        if let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            sqlite::create_private_dir(dir)?;
        }
        sqlite::create_private_file(path)?;
        let mut conn = Connection::open(path)?;
        sqlite::apply_writer_pragmas(&conn)?;
        // A copy first: if the new version cannot start, this is the way back.
        let found: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if (1..MIGRATIONS.len() as i64).contains(&found) {
            crate::backup::before(
                path,
                &format!("before-migration-{found}"),
                crate::engine::system_time(),
            )?;
        }
        sqlite::migrate(&mut conn, MIGRATIONS)?;
        conn.execute(
            "INSERT OR IGNORE INTO meta (key, value) VALUES ('epoch', ?1)",
            [crate::secrets::hex(&crate::secrets::random::<16>()?)],
        )?;
        Ok(Self { conn })
    }

    /// The id of this history of events: new after a restore.
    pub fn epoch(&self) -> Result<String, Error> {
        Ok(self
            .conn
            .query_row("SELECT value FROM meta WHERE key = 'epoch'", [], |row| {
                row.get(0)
            })?)
    }

    /// The last event and the state after it, without the sittings closed
    /// before `since`.
    pub fn load(&self, since: Timestamp) -> Result<(u64, State), Error> {
        let (_, last) = events::range(&self.conn)?;
        let state = state::load(&self.conn, since)?;
        Ok((last.unsigned_abs(), state))
    }

    /// The device that sent a command and what it was answered.
    pub fn outcome(
        &self,
        cmd: &CommandEnvelope,
    ) -> Result<Option<(DeviceId, CommandOutcome)>, Error> {
        let row = self
            .conn
            .prepare_cached("SELECT device, outcome FROM commands WHERE id = ?1")?
            .query_row([state::key(&cmd.id)?], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })
            .optional()?;
        row.map(|(device, outcome)| Ok((state::from_key(device)?, serde_json::from_str(&outcome)?)))
            .transpose()
    }

    pub fn has_sitting(&self, sitting: SittingId) -> Result<bool, Error> {
        Ok(self
            .conn
            .prepare_cached("SELECT 1 FROM sittings WHERE id = ?1")?
            .exists([state::key(&sitting)?])?)
    }

    /// Saves the command, its events and the new state, or nothing at all. When
    /// it returns, it is on the disk.
    pub fn save(&mut self, decided: &Decided<'_>) -> Result<(), Error> {
        // Immediate: it waits for the other connection instead of failing.
        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        events::append(&tx, decided.at, decided.events)?;
        state::save(&tx, decided.before, decided.after)?;
        tx.prepare_cached(
            "INSERT INTO commands (id, device, at, outcome) VALUES (?1, ?2, ?3, ?4)",
        )?
        .execute(params![
            state::key(&decided.cmd.id)?,
            state::key(&decided.cmd.device)?,
            decided.at.0,
            serde_json::to_string(&decided.outcome)?,
        ])?;
        tx.commit()?;
        Ok(())
    }

    /// Deletes the events from before `since`.
    pub fn prune(&self, since: Timestamp) -> Result<(), Error> {
        events::prune(&self.conn, since)
    }
}
