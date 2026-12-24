//! Forward-only migrations tracked in `user_version`.

use rusqlite::{Connection, TransactionBehavior};

use crate::Error;

/// Run the entries of `migrations` not applied yet, each in its own
/// transaction. Entry `n` (from 1) brings the database to version `n`. A
/// database newer than the list is refused.
pub fn migrate(conn: &mut Connection, migrations: &[&str]) -> Result<(), Error> {
    for (index, sql) in migrations.iter().enumerate() {
        let version = index + 1;
        let failed = |source| Error::Migration { version, source };
        // Immediate, and the version is read inside it: another process
        // opening the same file at once waits and then finds it migrated.
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(failed)?;
        let found: i64 = tx.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        let current = usize::try_from(found)
            .ok()
            .filter(|current| *current <= migrations.len())
            .ok_or(Error::Newer {
                found,
                supported: migrations.len(),
            })?;
        if current >= version {
            continue;
        }
        tx.execute_batch(sql).map_err(failed)?;
        tx.pragma_update(None, "user_version", version as i64)
            .map_err(failed)?;
        tx.commit().map_err(failed)?;
    }
    Ok(())
}
