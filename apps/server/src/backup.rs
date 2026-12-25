//! Backups of the database: online copies that never stop the server, kept 30
//! days, also on a USB folder if there is one. A failure is kept on the disk
//! until a backup works again, and administration sees it.

use std::{
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use domain::Timestamp;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::Error;

const MINUTE: i64 = 60_000;
const DAY: i64 = 24 * 60 * MINUTE;

/// How long a backup is kept.
pub const KEEP_DAYS: i64 = 30;

/// How many copies made before a risky step are kept, of each name: a migration
/// of each schema has its own.
const KEEP_COPIES: usize = 5;

/// The hour of the night backup, local time.
const HOUR: i64 = 5;

/// What administration is told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupStatus {
    /// The last time a backup worked.
    pub last_ok: Option<Timestamp>,
    /// Set while the latest backup failed.
    pub failed_at: Option<Timestamp>,
}

/// The backups of one database: in `backups` next to it, and in `usb`.
pub struct Backups {
    database: PathBuf,
    dir: PathBuf,
    usb: Option<PathBuf>,
    status: PathBuf,
    /// The status of this process: on a full disk the file cannot be written.
    latest: Mutex<Option<BackupStatus>>,
    /// One copy at a time: two at once would write the same file.
    running: Mutex<()>,
}

impl Backups {
    pub fn new(database: &Path, usb: Option<PathBuf>) -> Self {
        let parent = database.parent().unwrap_or(Path::new("."));
        Self {
            database: database.to_owned(),
            dir: parent.join("backups"),
            usb,
            status: parent.join("backup-status.json"),
            latest: Mutex::new(None),
            running: Mutex::new(()),
        }
    }

    /// Makes a backup and notes how it went.
    pub fn run(&self, now: Timestamp) -> Result<(), Error> {
        let _running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        let done = self.copy(now);
        let mut latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        let mut status = latest.unwrap_or_else(|| self.saved());
        match &done {
            Ok(()) => {
                status.last_ok = Some(now);
                status.failed_at = None;
            }
            Err(error) => {
                tracing::error!("the backup failed: {error}");
                status.failed_at = Some(now);
            }
        }
        *latest = Some(status);
        if let Err(error) = self.save(&status) {
            tracing::error!("cannot note the state of the backups: {error}");
        }
        done
    }

    fn copy(&self, now: Timestamp) -> Result<(), Error> {
        sqlite::create_private_dir(&self.dir)?;
        let name = format!("lola-{}.db", stamp(now));
        online_copy(&self.database, &self.dir.join(&name))?;
        // Before the USB: without it the system disk must not fill up.
        forget_old(&self.dir, now);
        if let Some(usb) = &self.usb {
            copy_to(usb, &self.dir.join(&name), &name)?;
            forget_old(usb, now);
        }
        Ok(())
    }

    /// The latest backup in the data directory.
    pub fn newest(&self) -> Option<PathBuf> {
        let mut names: Vec<_> = fs::read_dir(&self.dir)
            .ok()?
            .filter_map(Result::ok)
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter(|name| parse_name(name).is_some())
            .collect();
        names.sort();
        names.pop().map(|name| self.dir.join(name))
    }

    pub fn status(&self) -> BackupStatus {
        let latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        latest.unwrap_or_else(|| self.saved())
    }

    /// The status as the last process left it.
    fn saved(&self) -> BackupStatus {
        fs::read_to_string(&self.status)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn save(&self, status: &BackupStatus) -> Result<(), Error> {
        let tmp = self.status.with_extension("tmp");
        sqlite::create_private_file(&tmp)?;
        fs::write(&tmp, serde_json::to_string(status)?)?;
        fs::rename(tmp, &self.status)?;
        Ok(())
    }
}

/// Copies the database while it is in use. The copy is whole: what was
/// committed when it started, in one file.
fn online_copy(from: &Path, to: &Path) -> Result<(), Error> {
    let tmp = to.with_extension("db.tmp");
    let _ = fs::remove_file(&tmp);
    let done = vacuum_into(from, &tmp).and_then(|()| {
        private(&tmp)?;
        fs::rename(&tmp, to)?;
        Ok(())
    });
    if done.is_err() {
        // A partial copy would keep a full disk full.
        let _ = fs::remove_file(&tmp);
    }
    done
}

fn vacuum_into(from: &Path, to: &Path) -> Result<(), Error> {
    let conn = Connection::open(from)?;
    conn.busy_timeout(std::time::Duration::from_secs(30))?;
    conn.execute("VACUUM INTO ?1", [path_text(to)?])?;
    Ok(())
}

/// Copies the backup `file` to the USB folder.
fn copy_to(usb: &Path, file: &Path, name: &str) -> Result<(), Error> {
    // Not created: an unplugged USB must not fill the system disk.
    if !usb.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "the USB folder is not there",
        )
        .into());
    }
    let tmp = usb.join(format!("{name}.tmp"));
    let done = fs::copy(file, &tmp).and_then(|_| {
        // Some drives have no owners: it is only a precaution there.
        let _ = private(&tmp);
        fs::rename(&tmp, usb.join(name))
    });
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    Ok(done?)
}

/// Readable by the owner only: a backup has everything the database has.
fn private(path: &Path) -> Result<(), Error> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

fn path_text(path: &Path) -> Result<&str, Error> {
    path.to_str().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "the path is not text").into()
    })
}

/// A copy before a risky step, named after it. Not kept by the 30 days rule:
/// the newest [`KEEP_COPIES`] of each `why` are.
pub(crate) fn before(database: &Path, why: &str, now: Timestamp) -> Result<(), Error> {
    let parent = database.parent().unwrap_or(Path::new("."));
    let dir = parent.join("backups");
    sqlite::create_private_dir(&dir)?;
    let name = format!("{why}-{}.db", stamp(now));
    online_copy(database, &dir.join(&name))?;
    forget_copies(&dir, why, &name);
    Ok(())
}

/// Deletes the older copies of `why` in `dir`. `made` stays, even if the clock
/// went back and it looks the oldest.
fn forget_copies(dir: &Path, why: &str, made: &str) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut others: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let (of, stamp) = name.strip_suffix(".db")?.rsplit_once('-')?;
            (of == why && name != made).then(|| (stamp.to_owned(), entry.path()))
        })
        .collect();
    others.sort();
    for (_, path) in others.into_iter().rev().skip(KEEP_COPIES - 1) {
        if let Err(error) = fs::remove_file(path) {
            tracing::warn!("cannot delete an old copy: {error}");
        }
    }
}

/// Puts the database back as the backup `file` has it. The server has to be
/// stopped. What was there is copied to `backups` first, and the server gets a
/// new epoch, so the devices take a snapshot instead of mixing two histories.
pub fn restore(database: &Path, file: &Path) -> Result<(), Error> {
    let parent = database.parent().unwrap_or(Path::new("."));
    sqlite::create_private_dir(parent)?;
    let _lock = lock(parent)?;

    // Checked on a copy: a bad file never touches the database.
    let tmp = parent.join("restoring.tmp");
    let done = replace(database, file, &tmp);
    if done.is_err() {
        // A whole copy of the data must not stay around.
        let _ = fs::remove_file(&tmp);
    }
    done
}

/// Puts `file` in the place of the database, by way of `tmp`.
fn replace(database: &Path, file: &Path, tmp: &Path) -> Result<(), Error> {
    fs::copy(file, tmp)?;
    prepare(tmp)?;
    if database.exists() {
        before(database, "before-restore", crate::engine::system_time())?;
    }
    for extra in ["-wal", "-shm"] {
        let mut name = database.as_os_str().to_owned();
        name.push(extra);
        let _ = fs::remove_file(name);
    }
    fs::rename(tmp, database)?;
    Ok(())
}

fn prepare(copy: &Path) -> Result<(), Error> {
    private(copy)?;
    let conn = Connection::open(copy)?;
    let check: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if check != "ok" {
        return Err(
            std::io::Error::new(std::io::ErrorKind::InvalidData, "the backup is damaged").into(),
        );
    }
    // The next start makes a new one.
    match conn.execute("DELETE FROM meta WHERE key = 'epoch'", []) {
        Ok(_) => {}
        // A backup from before the table: it gets one when it is migrated.
        Err(error) if error.to_string().contains("no such table") => {}
        Err(error) => return Err(error.into()),
    }
    // One file, no journal left beside it.
    conn.query_row("PRAGMA journal_mode = DELETE", [], |row| {
        row.get::<_, String>(0)
    })?;
    Ok(())
}

/// Held while the server runs or a backup is restored: not both.
pub(crate) fn lock(dir: &Path) -> Result<File, Error> {
    sqlite::create_private_file(&dir.join("lola.lock"))?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("lola.lock"))?;
    file.try_lock().map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::WouldBlock,
            "the server is running on this data: stop it first",
        )
    })?;
    Ok(file)
}

/// The next night backup after `now`: 5:00 where the clock is `utc_offset`
/// minutes ahead of UTC.
pub fn next_backup(now: Timestamp, utc_offset: i64) -> Timestamp {
    let shift = utc_offset * MINUTE;
    let local = now.0 + shift;
    let mut at = local.div_euclid(DAY) * DAY + HOUR * 60 * MINUTE;
    if at <= local {
        at += DAY;
    }
    Timestamp(at - shift)
}

/// Minutes the clock of this machine is ahead of UTC now, as `date` says.
pub fn local_offset() -> i64 {
    let output = std::process::Command::new("date").arg("+%z").output();
    let text = output
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .unwrap_or_default();
    let text = text.trim();
    let (sign, digits) = match text.split_at_checked(1) {
        Some(("-", digits)) => (-1, digits),
        Some(("+", digits)) => (1, digits),
        _ => return 0,
    };
    match (digits.get(..2), digits.get(2..4)) {
        (Some(hours), Some(minutes)) => {
            let number = |text: &str| text.parse::<i64>().unwrap_or(0);
            sign * (number(hours) * 60 + number(minutes))
        }
        _ => 0,
    }
}

/// Deletes the backups of more than [`KEEP_DAYS`] days in `dir`.
fn forget_old(dir: &Path, now: Timestamp) {
    let limit = now.0 - KEEP_DAYS * DAY;
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.filter_map(Result::ok) {
        let old = entry
            .file_name()
            .to_str()
            .and_then(parse_name)
            .is_some_and(|at| at.0 < limit);
        if !old {
            continue;
        }
        if let Err(error) = fs::remove_file(entry.path()) {
            tracing::warn!("cannot delete an old backup: {error}");
        }
    }
}

/// `20261224T050000Z`.
fn stamp(at: Timestamp) -> String {
    let seconds = at.0.div_euclid(1000);
    let (year, month, day) = civil(seconds.div_euclid(86_400));
    let rest = seconds.rem_euclid(86_400);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

fn parse_name(name: &str) -> Option<Timestamp> {
    let text = name.strip_prefix("lola-")?.strip_suffix(".db")?;
    if text.len() != 16 || !text.is_ascii() || &text[8..9] != "T" || &text[15..] != "Z" {
        return None;
    }
    let number = |range: std::ops::Range<usize>| text[range].parse::<i64>().ok();
    let days = days_from_civil(number(0..4)?, number(4..6)?, number(6..8)?);
    let seconds = days * 86_400 + number(9..11)? * 3600 + number(11..13)? * 60 + number(13..15)?;
    Some(Timestamp(seconds * 1000))
}

/// Year, month and day of a day count since 1970-01-01.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let doy = (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_read_back() {
        let at = Timestamp(1_800_000_123_000);
        assert_eq!(parse_name(&format!("lola-{}.db", stamp(at))), Some(at));
        assert_eq!(stamp(Timestamp(0)), "19700101T000000Z");
        assert_eq!(parse_name("lola-x.db"), None);
        assert_eq!(parse_name("before-restore-19700101T000000Z.db"), None);
    }

    #[test]
    fn five_copies_of_each_kind_are_kept_and_always_the_new_one() {
        let house = tempfile::tempdir().unwrap();
        let database = house.path().join("demo.db");
        Connection::open(&database)
            .unwrap()
            .execute_batch("CREATE TABLE demo (n)")
            .unwrap();
        let names = || {
            let mut names: Vec<String> = fs::read_dir(house.path().join("backups"))
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        };
        let name = |why: &str, day: i64| format!("{why}-{}.db", stamp(Timestamp(day * DAY)));

        // The copy before the first update, then a later migration that fails
        // and restarts many times: each schema number is its own kind.
        before(&database, "before-migration-1", Timestamp(10 * DAY)).unwrap();
        for day in 11..18 {
            before(&database, "before-migration-2", Timestamp(day * DAY)).unwrap();
        }
        for day in 10..17 {
            before(&database, "before-restore", Timestamp(day * DAY)).unwrap();
        }
        let mut kept: Vec<String> = std::iter::once(name("before-migration-1", 10))
            .chain((13..18).map(|day| name("before-migration-2", day)))
            .chain((12..17).map(|day| name("before-restore", day)))
            .collect();
        kept.sort();
        assert_eq!(names(), kept);

        // A clock gone back: the copy just made looks the oldest.
        before(&database, "before-restore", Timestamp(DAY)).unwrap();
        let left = names();
        assert!(left.contains(&name("before-restore", 1)), "{left:?}");
        let restores = left.iter().filter(|n| n.starts_with("before-restore"));
        assert_eq!(restores.count(), 5);
    }
}
