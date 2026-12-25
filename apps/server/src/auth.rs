//! Who may do what: the roles, the keys of the devices and the PINs.

use std::{
    collections::BTreeMap,
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use domain::{
    Audience, Command, DeviceId, Role, SittingId, StaffId, State, Station, TableId, TableKind,
    Timestamp, UnitId,
};
use protocol::{Credential, ErrorCode, PairingCode, Secret};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::{
    Clocks, Error, pairing,
    secrets::{WifiKey, digest, hash_pin, is_pin, new_id, new_key},
    store::{
        DATABASE, Store,
        state::{from_key, key},
    },
};

/// Wrong PINs in a row before the device has to wait.
const PIN_ATTEMPTS: u32 = 5;
const PIN_LOCK: Duration = Duration::from_secs(5 * 60);

/// How long an administration session lasts without use.
const ADMIN_SESSION: Duration = Duration::from_secs(15 * 60);

/// The longest name of a device, in characters.
const MAX_NAME: usize = 64;

/// Whether a device with this role may send the command. What the command
/// names and the state does not have is let through: the rules say it better.
pub fn allows(role: Role, device: DeviceId, command: &Command, state: &State) -> bool {
    let is_bar = |table: TableId| {
        let table = state.tables.get(&table);
        table.is_none_or(|table| table.kind == TableKind::Bar)
    };
    // The bar only takes orders at its own table.
    let takes_orders = |sitting: SittingId| match role {
        Role::Waiter => true,
        Role::Bar => state.sitting(sitting).is_none_or(|s| is_bar(s.table)),
        Role::Kitchen | Role::Admin => false,
    };
    let is_from = |sitting: SittingId, unit: UnitId, station: Station| {
        let unit = state.sitting(sitting).and_then(|s| s.units.get(&unit));
        unit.is_none_or(|unit| unit.station == station)
    };
    match command {
        Command::SendOrder { table, sitting, .. } | Command::MoveSitting { sitting, table } => {
            takes_orders(*sitting) && (role == Role::Waiter || is_bar(*table))
        }
        Command::March { sitting, .. }
        | Command::UndoMarch { sitting, .. }
        | Command::AddSection { sitting, .. }
        | Command::MoveUnit { sitting, .. }
        | Command::MarkServed { sitting, .. }
        | Command::SetTableAllergies { sitting, .. } => takes_orders(*sitting),
        // The bar takes drinks off any table, and dishes off none.
        Command::CancelUnit { sitting, unit } | Command::RemoveServed { sitting, unit } => {
            match role {
                Role::Waiter => true,
                Role::Bar => is_from(*sitting, *unit, Station::Bar),
                Role::Kitchen | Role::Admin => false,
            }
        }
        Command::SetUnitState { sitting, unit, .. } => {
            station(role).is_some_and(|station| is_from(*sitting, *unit, station))
        }
        Command::SetSoldOut { .. } => true,
        // A special order needs its price before it can be charged.
        Command::SetSpecialPrice { .. }
        | Command::Pay { .. }
        | Command::UndoPayment { .. }
        | Command::CloseSitting { .. }
        | Command::ReopenSitting { .. } => matches!(role, Role::Waiter | Role::Bar),
        Command::AcknowledgeNotice { notice } => {
            let notice = state.notices.iter().find(|other| other.id == *notice);
            notice.is_none_or(|notice| match notice.audience {
                Audience::Station(audience) => station(role) == Some(audience),
                Audience::Device(audience) => audience == device,
            })
        }
        Command::UpsertArticle(_)
        | Command::RemoveArticle(_)
        | Command::UpsertDailyMenu(_)
        | Command::UpsertTable(_)
        | Command::RemoveTable(_)
        | Command::UpsertStaff(_)
        | Command::RemoveStaff(_)
        | Command::SetCategoryColour { .. } => role == Role::Admin,
    }
}

/// The station that a device with this role is.
pub(crate) fn station(role: Role) -> Option<Station> {
    match role {
        Role::Kitchen => Some(Station::Kitchen),
        Role::Bar => Some(Station::Bar),
        Role::Waiter | Role::Admin => None,
    }
}

/// Why something was not done.
#[derive(Debug)]
pub(crate) enum Refused {
    /// The device has no right to it.
    Code(ErrorCode),
    /// It should have worked.
    Broken(Error),
}

impl Refused {
    /// What the device is told. What broke goes to the log.
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::Code(code) => *code,
            Self::Broken(error) => {
                tracing::error!("cannot check or save an access: {error}");
                error.code()
            }
        }
    }
}

impl From<ErrorCode> for Refused {
    fn from(code: ErrorCode) -> Self {
        Self::Code(code)
    }
}

impl From<Error> for Refused {
    fn from(error: Error) -> Self {
        Self::Broken(error)
    }
}

impl From<rusqlite::Error> for Refused {
    fn from(error: rusqlite::Error) -> Self {
        Self::Broken(error.into())
    }
}

/// Whose PIN it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Who {
    Admin,
    Staff(StaffId),
}

impl Who {
    fn key(self) -> Result<String, Error> {
        match self {
            Self::Admin => Ok("admin".to_owned()),
            Self::Staff(staff) => key(&staff),
        }
    }
}

/// A device that proved who it is.
#[derive(Debug)]
pub(crate) struct Entry {
    pub device: DeviceId,
    pub role: Role,
    /// Only when it was linked just now.
    pub key: Option<Secret>,
}

pub(crate) struct Linked {
    pub device: DeviceId,
    pub name: String,
    pub role: Role,
    pub last_seen: Option<Timestamp>,
}

struct Attempts {
    wrong: u32,
    last: Duration,
}

/// The devices, the PINs and the wifi.
pub(crate) struct Access {
    /// Not the one of the commands: they do not wait for a login.
    conn: Mutex<Connection>,
    wifi_key: WifiKey,
    clocks: Clocks,
    attempts: Mutex<BTreeMap<(DeviceId, Who), Attempts>>,
    /// The last use of each administration session. Starting the server again
    /// ends them all.
    sessions: Mutex<BTreeMap<DeviceId, Duration>>,
}

impl Access {
    pub fn open(data: &Path, clocks: Clocks) -> Result<Self, Error> {
        Ok(Self {
            conn: Mutex::new(Store::open(&data.join(DATABASE))?.conn),
            wifi_key: WifiKey::open(data)?,
            clocks,
            attempts: Mutex::default(),
            sessions: Mutex::default(),
        })
    }

    pub fn enter(&self, credential: &Credential) -> Result<Entry, Refused> {
        let entry = match credential {
            Credential::Pairing { code, name } => self.link(code, name.trim()),
            Credential::Key { device, key } => self.log_in(*device, key),
        }?;
        self.seen(entry.device, self.now())?;
        Ok(entry)
    }

    /// The device was here at that time. An older news does not go back.
    pub fn seen(&self, device: DeviceId, at: Timestamp) -> Result<(), Refused> {
        lock(&self.conn).execute(
            "UPDATE devices SET last_seen_at = max(coalesce(last_seen_at, ?2), ?2) WHERE id = ?1",
            params![key(&device)?, at.0],
        )?;
        Ok(())
    }

    fn link(&self, code: &Secret, name: &str) -> Result<Entry, Refused> {
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(ErrorCode::BadFrame.into());
        }
        let device = DeviceId(new_id()?);
        let secret = new_key()?;
        let now = self.now();
        let mut conn = lock(&self.conn);
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let Some(role) = pairing::redeem(&tx, code, now)? else {
            // The wrong attempt counts.
            tx.commit()?;
            return Err(ErrorCode::BadPairingCode.into());
        };
        tx.execute(
            "INSERT INTO devices (id, name, role, key_digest, linked_at) \
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                key(&device)?,
                name,
                key(&role)?,
                digest(secret.expose().as_bytes()),
                now.0
            ],
        )?;
        tx.commit()?;
        if role == Role::Admin {
            self.start_session(device);
        }
        Ok(Entry {
            device,
            role,
            key: Some(secret),
        })
    }

    fn log_in(&self, device: DeviceId, secret: &Secret) -> Result<Entry, Refused> {
        let row = lock(&self.conn)
            .query_row(
                "SELECT role, key_digest, unlinked_at IS NOT NULL FROM devices WHERE id = ?1",
                [key(&device)?],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, bool>(2)?,
                    ))
                },
            )
            .optional()?;
        match row {
            Some((role, known, unlinked)) if known == digest(secret.expose().as_bytes()) => {
                if unlinked {
                    return Err(ErrorCode::Unlinked.into());
                }
                Ok(Entry {
                    device,
                    role: from_key(role)?,
                    key: None,
                })
            }
            _ => Err(ErrorCode::BadCredentials.into()),
        }
    }

    /// The role to check a command with, sent in the name of `staff`.
    pub fn check(
        &self,
        device: DeviceId,
        staff: Option<StaffId>,
        state: &State,
    ) -> Result<Role, Refused> {
        let role = self.role(device)?;
        match (role, staff) {
            (Role::Waiter, Some(staff)) => {
                let started = lock(&self.conn)
                    .prepare_cached("SELECT 1 FROM shifts WHERE device = ?1 AND staff = ?2")?
                    .exists([key(&device)?, key(&staff)?])?;
                if !started || !state.staff.contains_key(&staff) {
                    return Err(ErrorCode::NoShift.into());
                }
            }
            (Role::Waiter, None) => return Err(ErrorCode::NoShift.into()),
            // The device answers for it: a name would be a false one.
            (_, Some(_)) => return Err(ErrorCode::Forbidden.into()),
            (Role::Admin, None) => self.use_session(device)?,
            (Role::Kitchen | Role::Bar, None) => {}
        }
        Ok(role)
    }

    /// Whether the device can administer now.
    pub fn check_admin(&self, device: DeviceId) -> Result<(), Refused> {
        if self.role(device)? != Role::Admin {
            return Err(ErrorCode::Forbidden.into());
        }
        self.use_session(device)
    }

    fn role(&self, device: DeviceId) -> Result<Role, Refused> {
        let role = lock(&self.conn)
            .prepare_cached("SELECT role FROM devices WHERE id = ?1 AND unlinked_at IS NULL")?
            .query_row([key(&device)?], |row| row.get(0))
            .optional()?
            .ok_or(ErrorCode::Unlinked)?;
        Ok(from_key(role)?)
    }

    pub fn start_shift(
        &self,
        device: DeviceId,
        staff: StaffId,
        pin: &Secret,
        state: &State,
    ) -> Result<(), Refused> {
        if self.role(device)? != Role::Waiter {
            return Err(ErrorCode::Forbidden.into());
        }
        if !state.staff.contains_key(&staff) {
            return Err(ErrorCode::NoPin.into());
        }
        self.check_pin(device, Who::Staff(staff), Some(pin))?;
        // It may have changed while the PIN was checked.
        let device = key(&device)?;
        let conn = lock(&self.conn);
        conn.execute(
            "INSERT OR IGNORE INTO shifts (device, staff) \
             SELECT id, ?2 FROM devices WHERE id = ?1 AND role = ?3 AND unlinked_at IS NULL",
            [&device, &key(&staff)?, &key(&Role::Waiter)?],
        )?;
        Ok(())
    }

    /// Slow on purpose. `None` is no PIN at all: refused, but not an attempt.
    pub fn check_pin(
        &self,
        device: DeviceId,
        who: Who,
        pin: Option<&Secret>,
    ) -> Result<(), Refused> {
        let hash: String = lock(&self.conn)
            .query_row(
                "SELECT hash FROM pins WHERE who = ?1",
                [who.key()?],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(ErrorCode::NoPin)?;
        let pin = pin.ok_or(ErrorCode::WrongPin)?;

        let now = (self.clocks.steady)();
        {
            let mut attempts = lock(&self.attempts);
            let attempts = attempts.entry((device, who)).or_insert(Attempts {
                wrong: 0,
                last: now,
            });
            if attempts.wrong >= PIN_ATTEMPTS {
                if now.saturating_sub(attempts.last) < PIN_LOCK {
                    return Err(ErrorCode::TooManyAttempts.into());
                }
                attempts.wrong = 0;
            }
            // Before checking it, so that several at once count as well.
            attempts.wrong += 1;
            attempts.last = now;
        }
        if !is_pin(pin, &hash)? {
            return Err(ErrorCode::WrongPin.into());
        }
        lock(&self.attempts).remove(&(device, who));
        Ok(())
    }

    /// Slow on purpose.
    pub fn set_pin(&self, who: Who, pin: &Secret) -> Result<(), Refused> {
        let digits = pin.expose();
        if !(4..=8).contains(&digits.len()) || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(ErrorCode::InvalidPin.into());
        }
        let hash = hash_pin(pin)?;
        lock(&self.conn).execute(
            "INSERT OR REPLACE INTO pins (who, hash) VALUES (?1, ?2)",
            [who.key()?, hash],
        )?;
        lock(&self.attempts).retain(|(_, other), _| *other != who);
        Ok(())
    }

    /// The PIN of administration has to be checked before.
    pub fn set_role(&self, device: DeviceId, role: Role) -> Result<(), Refused> {
        let before = self.role(device)?;
        if before != role {
            let id = key(&device)?;
            let mut conn = lock(&self.conn);
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            tx.execute(
                "UPDATE devices SET role = ?2 WHERE id = ?1",
                [&id, &key(&role)?],
            )?;
            tx.execute("DELETE FROM shifts WHERE device = ?1", [&id])?;
            tx.commit()?;
        }
        if role == Role::Admin {
            self.start_session(device);
        } else {
            lock(&self.sessions).remove(&device);
        }
        Ok(())
    }

    pub fn devices(&self) -> Result<Vec<Linked>, Refused> {
        let conn = lock(&self.conn);
        let mut select = conn.prepare(
            "SELECT id, name, role, last_seen_at FROM devices \
             WHERE unlinked_at IS NULL ORDER BY linked_at, id",
        )?;
        let mut rows = select.query([])?;
        let mut devices = Vec::new();
        while let Some(row) = rows.next()? {
            devices.push(Linked {
                device: from_key(row.get(0)?)?,
                name: row.get(1)?,
                role: from_key(row.get(2)?)?,
                last_seen: row.get::<_, Option<i64>>(3)?.map(Timestamp),
            });
        }
        Ok(devices)
    }

    /// Unlinking twice, or a device that never was, is no error.
    pub fn unlink(&self, device: DeviceId) -> Result<(), Refused> {
        let id = key(&device)?;
        let now = self.now();
        let mut conn = lock(&self.conn);
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE devices SET unlinked_at = ?2 WHERE id = ?1 AND unlinked_at IS NULL",
            params![id, now.0],
        )?;
        tx.execute("DELETE FROM shifts WHERE device = ?1", [&id])?;
        tx.commit()?;
        lock(&self.sessions).remove(&device);
        Ok(())
    }

    /// Without a password the stored one stays; with none stored, the network
    /// is open.
    pub fn set_wifi(&self, name: &str, password: Option<&Secret>) -> Result<(), Error> {
        let open = Secret::new(String::new());
        let password = match password {
            Some(password) => password,
            None if lock(&self.conn).execute("UPDATE wifi SET name = ?1", [name])? > 0 => {
                return Ok(());
            }
            None => &open,
        };
        let sealed = self.wifi_key.seal(password)?;
        lock(&self.conn).execute(
            "INSERT OR REPLACE INTO wifi (one, name, password) VALUES (1, ?1, ?2)",
            params![name, sealed],
        )?;
        Ok(())
    }

    pub fn wifi_name(&self) -> Result<Option<String>, Error> {
        Ok(lock(&self.conn)
            .query_row("SELECT name FROM wifi", [], |row| row.get(0))
            .optional()?)
    }

    /// A code for a new device, and until when it is good. Without the wifi if
    /// nobody has said which one it is.
    pub fn create_pairing(
        &self,
        role: Role,
        server: String,
        fingerprint: String,
    ) -> Result<(PairingCode, Timestamp), Error> {
        let mut conn = lock(&self.conn);
        let wifi: Option<(String, Vec<u8>)> = conn
            .query_row("SELECT name, password FROM wifi", [], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?;
        let (wifi_name, wifi_password) = match wifi {
            Some((name, sealed)) => (name, self.wifi_key.unseal(&sealed)?),
            None => (String::new(), Secret::new("")),
        };
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (code, expires_at) = pairing::create(&tx, role, self.now())?;
        tx.commit()?;
        let pairing = PairingCode {
            wifi_name,
            wifi_password,
            server,
            fingerprint,
            code,
            role,
        };
        Ok((pairing, expires_at))
    }

    fn now(&self) -> Timestamp {
        (self.clocks.wall)()
    }

    fn start_session(&self, device: DeviceId) {
        lock(&self.sessions).insert(device, (self.clocks.steady)());
    }

    fn use_session(&self, device: DeviceId) -> Result<(), Refused> {
        let now = (self.clocks.steady)();
        let mut sessions = lock(&self.sessions);
        match sessions.get_mut(&device) {
            Some(used) if now.saturating_sub(*used) < ADMIN_SESSION => {
                *used = now;
                Ok(())
            }
            _ => {
                sessions.remove(&device);
                Err(ErrorCode::NoAdminSession.into())
            }
        }
    }
}

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
