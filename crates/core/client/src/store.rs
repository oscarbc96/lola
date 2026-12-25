//! What survives closing the app: the pairing, the confirmed copy, the queue,
//! the refused commands and the drafts. One SQLite file, private to the app.

use std::{collections::BTreeMap, path::Path};

use domain::{CommandId, Role, StaffId, State, TableId};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::{Draft, Entry, Error, Pairing, Problem};

pub(crate) const DATABASE: &str = "client.db";

const MIGRATIONS: &[&str] = &["
    CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
    CREATE TABLE confirmed (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        seq INTEGER NOT NULL,
        state TEXT NOT NULL
    );
    CREATE TABLE queue (
        pos INTEGER PRIMARY KEY AUTOINCREMENT,
        id TEXT NOT NULL UNIQUE,
        envelope TEXT NOT NULL,
        accepted INTEGER
    );
    CREATE TABLE problems (
        pos INTEGER PRIMARY KEY AUTOINCREMENT,
        id TEXT NOT NULL UNIQUE,
        problem TEXT NOT NULL
    );
    CREATE TABLE drafts (tbl TEXT PRIMARY KEY, draft TEXT NOT NULL);
"];

/// Who uses the device, kept between openings.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub(crate) struct Saved {
    pub role: Option<Role>,
    pub staff: Option<StaffId>,
}

pub(crate) struct Loaded {
    pub pairing: Option<Pairing>,
    pub saved: Saved,
    pub seq: Option<u64>,
    /// The history of the server the confirmed copy belongs to.
    pub epoch: Option<String>,
    /// How far the server was ahead of the clock at the last hello.
    pub offset: Option<i64>,
    pub confirmed: State,
    pub queue: Vec<Entry>,
    pub problems: Vec<Problem>,
    pub drafts: BTreeMap<TableId, Draft>,
}

pub(crate) struct Store {
    conn: Connection,
}

fn json<T: Serialize>(value: &T) -> Result<String, Error> {
    Ok(serde_json::to_string(value)?)
}

fn parse<T: DeserializeOwned>(text: &str) -> Result<T, Error> {
    Ok(serde_json::from_str(text)?)
}

fn key(id: CommandId) -> String {
    id.0.to_string()
}

impl Store {
    pub fn open(dir: &Path) -> Result<Self, Error> {
        if !dir.exists() {
            sqlite::create_private_dir(dir)?;
        }
        let path = dir.join(DATABASE);
        if !path.exists() {
            sqlite::create_private_file(&path)?;
        }
        let mut conn = Connection::open(&path)?;
        sqlite::apply_writer_pragmas(&conn)?;
        sqlite::migrate(&mut conn, MIGRATIONS)?;
        Ok(Self { conn })
    }

    fn get<T: DeserializeOwned>(&self, name: &str) -> Result<Option<T>, Error> {
        let text: Option<String> = self
            .conn
            .query_row("SELECT value FROM meta WHERE key = ?1", [name], |row| {
                row.get(0)
            })
            .optional()?;
        text.map(|text| parse(&text)).transpose()
    }

    fn put<T: Serialize>(&self, name: &str, value: &T) -> Result<(), Error> {
        self.conn.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![name, json(value)?],
        )?;
        Ok(())
    }

    pub fn load(&self) -> Result<Loaded, Error> {
        let confirmed: Option<(i64, String)> = self
            .conn
            .query_row("SELECT seq, state FROM confirmed WHERE id = 1", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?;
        let (seq, confirmed) = match confirmed {
            Some((seq, state)) => (u64::try_from(seq).ok(), parse(&state)?),
            None => (None, State::default()),
        };

        let mut queue = Vec::new();
        let mut rows = self
            .conn
            .prepare("SELECT envelope, accepted FROM queue ORDER BY pos")?;
        let found = rows.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?))
        })?;
        for row in found {
            let (envelope, accepted) = row?;
            queue.push(Entry {
                envelope: parse(&envelope)?,
                accepted: accepted.and_then(|seq| u64::try_from(seq).ok()),
            });
        }

        let mut problems = Vec::new();
        let mut rows = self
            .conn
            .prepare("SELECT problem FROM problems ORDER BY pos")?;
        for row in rows.query_map([], |row| row.get::<_, String>(0))? {
            problems.push(parse(&row?)?);
        }

        let mut drafts = BTreeMap::new();
        let mut rows = self.conn.prepare("SELECT draft FROM drafts")?;
        for row in rows.query_map([], |row| row.get::<_, String>(0))? {
            let (table, draft): (TableId, Draft) = parse(&row?)?;
            drafts.insert(table, draft);
        }

        Ok(Loaded {
            pairing: self.get("pairing")?,
            saved: self.get("session")?.unwrap_or_default(),
            seq,
            epoch: self.get("epoch")?,
            offset: self.get("clock_offset")?,
            confirmed,
            queue,
            problems,
            drafts,
        })
    }

    pub fn save_pairing(&self, pairing: &Pairing) -> Result<(), Error> {
        self.put("pairing", pairing)
    }

    pub fn save_session(&self, saved: &Saved) -> Result<(), Error> {
        self.put("session", saved)
    }

    pub fn save_confirmed(&self, seq: u64, state: &State) -> Result<(), Error> {
        self.conn.execute(
            "INSERT INTO confirmed (id, seq, state) VALUES (1, ?1, ?2)
             ON CONFLICT (id) DO UPDATE SET seq = excluded.seq, state = excluded.state",
            params![i64::try_from(seq).unwrap_or(i64::MAX), json(state)?],
        )?;
        Ok(())
    }

    /// Written after the copy it names: stopped in between, the device only
    /// takes one snapshot more.
    pub fn save_epoch(&self, epoch: &str) -> Result<(), Error> {
        self.put("epoch", &epoch)
    }

    pub fn save_offset(&self, offset: i64) -> Result<(), Error> {
        self.put("clock_offset", &offset)
    }

    pub fn push(&self, entry: &Entry) -> Result<(), Error> {
        self.conn.execute(
            "INSERT INTO queue (id, envelope, accepted) VALUES (?1, ?2, NULL)",
            params![key(entry.envelope.id), json(&entry.envelope)?],
        )?;
        Ok(())
    }

    /// Writes the envelope again, keeping its place.
    pub fn replace(&self, entry: &Entry) -> Result<(), Error> {
        self.conn.execute(
            "UPDATE queue SET envelope = ?2 WHERE id = ?1",
            params![key(entry.envelope.id), json(&entry.envelope)?],
        )?;
        Ok(())
    }

    pub fn accept(&self, id: CommandId, seq: u64) -> Result<(), Error> {
        self.conn.execute(
            "UPDATE queue SET accepted = ?2 WHERE id = ?1",
            params![key(id), i64::try_from(seq).unwrap_or(i64::MAX)],
        )?;
        Ok(())
    }

    pub fn remove(&self, id: CommandId) -> Result<(), Error> {
        self.conn
            .execute("DELETE FROM queue WHERE id = ?1", [key(id)])?;
        Ok(())
    }

    pub fn add_problem(&self, problem: &Problem) -> Result<(), Error> {
        self.conn.execute(
            "INSERT OR REPLACE INTO problems (id, problem) VALUES (?1, ?2)",
            params![key(problem.envelope.id), json(problem)?],
        )?;
        Ok(())
    }

    pub fn remove_problem(&self, id: CommandId) -> Result<(), Error> {
        self.conn
            .execute("DELETE FROM problems WHERE id = ?1", [key(id)])?;
        Ok(())
    }

    pub fn save_draft(&self, table: TableId, draft: &Draft) -> Result<(), Error> {
        self.conn.execute(
            "INSERT INTO drafts (tbl, draft) VALUES (?1, ?2)
             ON CONFLICT (tbl) DO UPDATE SET draft = excluded.draft",
            params![table.0.to_string(), json(&(table, draft))?],
        )?;
        Ok(())
    }

    pub fn delete_draft(&self, table: TableId) -> Result<(), Error> {
        self.conn
            .execute("DELETE FROM drafts WHERE tbl = ?1", [table.0.to_string()])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use domain::{Command, CommandEnvelope, DeviceId, SittingId, Timestamp};
    use uuid::Uuid;

    use super::*;

    #[test]
    fn the_queue_survives_reopening_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let entry = |n: u128| Entry {
            envelope: CommandEnvelope {
                id: CommandId(Uuid::from_u128(n)),
                device: DeviceId(Uuid::from_u128(1)),
                staff: None,
                taken_at: Timestamp(0),
                command: Command::CloseSitting {
                    sitting: SittingId(Uuid::from_u128(n)),
                },
            },
            accepted: None,
        };
        {
            let store = Store::open(dir.path()).unwrap();
            for n in [3, 1, 2] {
                store.push(&entry(n)).unwrap();
            }
            store.accept(CommandId(Uuid::from_u128(1)), 5).unwrap();
            store.remove(CommandId(Uuid::from_u128(2))).unwrap();
        }
        let loaded = Store::open(dir.path()).unwrap().load().unwrap();
        let mut accepted = entry(1);
        accepted.accepted = Some(5);
        assert_eq!(loaded.queue, vec![entry(3), accepted]);
    }
}
