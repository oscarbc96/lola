//! The state as rows: saving writes what changed, whatever the event was.

use std::collections::BTreeMap;

use domain::{Notice, State, Timestamp};
use rusqlite::{Connection, Transaction};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::Error;

/// An identifier as text.
pub(crate) fn key<K: Serialize>(id: &K) -> Result<String, Error> {
    Ok(match serde_json::to_value(id)? {
        Value::String(text) => text,
        other => other.to_string(),
    })
}

pub(crate) fn from_key<K: DeserializeOwned>(text: String) -> Result<K, Error> {
    Ok(serde_json::from_value(Value::String(text))?)
}

pub(super) fn load(conn: &Connection, since: Timestamp) -> Result<State, Error> {
    let sittings = format!(
        "sittings WHERE closed_at IS NULL OR closed_at >= {}",
        since.0
    );
    let mut notices = Vec::new();
    let mut select = conn.prepare("SELECT data FROM notices ORDER BY place")?;
    let mut rows = select.query([])?;
    while let Some(row) = rows.next()? {
        notices.push(serde_json::from_str(&row.get::<_, String>(0)?)?);
    }
    Ok(State {
        articles: load_map(conn, "articles")?,
        menus: load_map(conn, "daily_menus")?,
        tables: load_map(conn, "tables")?,
        staff: load_map(conn, "staff")?,
        stock: load_map(conn, "stock")?,
        sittings: load_map(conn, &sittings)?,
        occupied: load_map(conn, "occupied")?,
        freed_at: load_map(conn, "freed_at")?,
        merged: load_map(conn, "merged")?,
        notices,
        replaced_menus: load_map(conn, "replaced_menus")?,
        category_colours: load_map(conn, "category_colours")?,
    })
}

fn load_map<K, V>(conn: &Connection, from: &str) -> Result<BTreeMap<K, V>, Error>
where
    K: DeserializeOwned + Ord,
    V: DeserializeOwned,
{
    let mut select = conn.prepare(&format!("SELECT id, data FROM {from}"))?;
    let mut rows = select.query([])?;
    let mut map = BTreeMap::new();
    while let Some(row) = rows.next()? {
        map.insert(
            from_key(row.get(0)?)?,
            serde_json::from_str(&row.get::<_, String>(1)?)?,
        );
    }
    Ok(map)
}

pub(super) fn save(tx: &Transaction<'_>, before: &State, after: &State) -> Result<(), Error> {
    // Field by field, so a new one cannot be forgotten.
    let State {
        articles,
        menus,
        tables,
        staff,
        stock,
        sittings,
        occupied,
        freed_at,
        merged,
        notices,
        replaced_menus,
        category_colours,
    } = after;
    save_map(tx, "articles", &before.articles, articles)?;
    save_map(tx, "daily_menus", &before.menus, menus)?;
    save_map(tx, "tables", &before.tables, tables)?;
    save_map(tx, "staff", &before.staff, staff)?;
    save_map(tx, "stock", &before.stock, stock)?;
    save_map(tx, "sittings", &before.sittings, sittings)?;
    save_map(tx, "occupied", &before.occupied, occupied)?;
    save_map(tx, "freed_at", &before.freed_at, freed_at)?;
    save_map(tx, "merged", &before.merged, merged)?;
    save_map(tx, "replaced_menus", &before.replaced_menus, replaced_menus)?;
    save_map(
        tx,
        "category_colours",
        &before.category_colours,
        category_colours,
    )?;
    save_notices(tx, &before.notices, notices)
}

fn save_map<K, V>(
    tx: &Transaction<'_>,
    table: &str,
    before: &BTreeMap<K, V>,
    after: &BTreeMap<K, V>,
) -> Result<(), Error>
where
    K: Serialize + Ord,
    V: Serialize + PartialEq,
{
    for (id, value) in after {
        if before.get(id) != Some(value) {
            tx.prepare_cached(&format!(
                "INSERT INTO {table} (id, data) VALUES (?1, ?2)
                 ON CONFLICT (id) DO UPDATE SET data = excluded.data"
            ))?
            .execute([key(id)?, serde_json::to_string(value)?])?;
        }
    }
    for id in before.keys().filter(|id| !after.contains_key(id)) {
        tx.prepare_cached(&format!("DELETE FROM {table} WHERE id = ?1"))?
            .execute([key(id)?])?;
    }
    Ok(())
}

/// Notices are raised and acknowledged, never changed.
fn save_notices(tx: &Transaction<'_>, before: &[Notice], after: &[Notice]) -> Result<(), Error> {
    let missing = |notice: &&Notice, list: &[Notice]| list.iter().all(|o| o.id != notice.id);
    for notice in after.iter().filter(|notice| missing(notice, before)) {
        tx.prepare_cached("INSERT INTO notices (id, data) VALUES (?1, ?2)")?
            .execute([key(&notice.id)?, serde_json::to_string(notice)?])?;
    }
    for notice in before.iter().filter(|notice| missing(notice, after)) {
        tx.prepare_cached("DELETE FROM notices WHERE id = ?1")?
            .execute([key(&notice.id)?])?;
    }
    Ok(())
}
