//! The numbered events of the last days.

use domain::Timestamp;
use protocol::NumberedEvent;
use rusqlite::{Connection, Transaction, params};

use super::Error;

/// With more events than this to catch up with, a snapshot is cheaper.
pub const MAX_CATCHUP: u64 = 2_000;

/// The first and the last event kept, or 1 and 0 when there has been none.
pub(super) fn range(conn: &Connection) -> Result<(i64, i64), Error> {
    Ok(conn.query_row(
        "SELECT coalesce((SELECT min(seq) FROM events), 1),
                coalesce((SELECT max(seq) FROM events), 0)",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)
}

pub(super) fn append(
    tx: &Transaction<'_>,
    at: Timestamp,
    events: &[NumberedEvent],
) -> Result<(), Error> {
    let mut insert = tx.prepare_cached("INSERT INTO events (seq, at, data) VALUES (?1, ?2, ?3)")?;
    for NumberedEvent { seq, event } in events {
        insert.execute(params![
            seq.cast_signed(),
            at.0,
            serde_json::to_string(event)?
        ])?;
    }
    Ok(())
}

/// Every event after `seq`, or `None` when they are not all here or are too
/// many. A `seq` from the future comes from before restoring a backup.
pub(crate) fn events_after(
    conn: &Connection,
    seq: u64,
) -> Result<Option<Vec<NumberedEvent>>, Error> {
    // Both reads have to see the same events.
    let tx = conn.unchecked_transaction()?;
    let (first, last) = range(&tx)?;
    let (first, last) = (first.unsigned_abs(), last.unsigned_abs());
    if seq > last || seq + 1 < first || last - seq > MAX_CATCHUP {
        return Ok(None);
    }
    let mut select =
        tx.prepare_cached("SELECT seq, data FROM events WHERE seq > ?1 ORDER BY seq")?;
    let mut rows = select.query([seq.cast_signed()])?;
    let mut events = Vec::new();
    while let Some(row) = rows.next()? {
        events.push(NumberedEvent {
            seq: row.get::<_, i64>(0)?.unsigned_abs(),
            event: serde_json::from_str(&row.get::<_, String>(1)?)?,
        });
    }
    Ok(Some(events))
}

/// Cuts by number, so a clock that jumps leaves no gaps. The last event always
/// stays: the numbers go on from it.
pub(super) fn prune(conn: &Connection, since: Timestamp) -> Result<(), Error> {
    conn.execute(
        "DELETE FROM events WHERE seq < coalesce(
             (SELECT min(seq) FROM events WHERE at >= ?1),
             (SELECT max(seq) FROM events))",
        [since.0],
    )?;
    Ok(())
}
