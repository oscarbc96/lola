//! What the house proposes by itself: the colour of a category and the next
//! table.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Article, Table, TableId, TableKind};

/// How many colours a category can have.
pub const CATEGORY_COLOURS: u8 = 12;

/// The colours for the categories of `articles` that keep none, in the order of
/// the order screen: by the place of their first article, then by name. Each
/// takes the first colour nobody has.
pub fn colour_categories<'a>(
    articles: impl IntoIterator<Item = &'a Article>,
    kept: &BTreeMap<String, u8>,
) -> Vec<(&'a str, u8)> {
    let mut places: BTreeMap<&str, u32> = BTreeMap::new();
    for article in articles {
        let place = places.entry(&article.category).or_insert(article.position);
        *place = (*place).min(article.position);
    }
    let mut new: Vec<_> = places
        .into_iter()
        .filter(|(name, _)| !kept.contains_key(*name))
        .collect();
    new.sort_by_key(|&(name, place)| (place, name));
    let mut used: BTreeSet<u8> = kept.values().copied().collect();
    new.into_iter()
        .enumerate()
        .map(|(nth, (name, _))| {
            // With all of them taken, they go round.
            let again = ((kept.len() + nth) % usize::from(CATEGORY_COLOURS)) as u8;
            let colour = (0..CATEGORY_COLOURS)
                .find(|colour| !used.contains(colour))
                .unwrap_or(again);
            used.insert(colour);
            (name, colour)
        })
        .collect()
}

/// The next table of a zone, after all the others on the screen. It is named
/// as the last one of its zone is, with a number nobody else has. `bar` is the
/// name of the counter.
pub fn new_table(tables: &[Table], kind: TableKind, id: TableId, bar: &str) -> Table {
    // The number in a name, and what goes before it.
    let numbered = |table: &Table| {
        let start = table.name.find(|c: char| c.is_ascii_digit())?;
        let digits = table.name[start..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>();
        Some((digits.parse::<u32>().ok()?, table.name[..start].to_owned()))
    };
    let name = if kind == TableKind::Bar {
        bar.to_owned()
    } else {
        let zone = tables.iter().filter(|table| table.kind == kind);
        let last = zone.filter_map(numbered).max_by_key(|&(number, _)| number);
        // An empty terrace starts at "T1".
        let (mut number, prefix) = last.unwrap_or_else(|| {
            let prefix = if kind == TableKind::Terrace { "T" } else { "" };
            (0, prefix.to_owned())
        });
        loop {
            number = number.saturating_add(1);
            let name = format!("{prefix}{number}");
            let free = tables
                .iter()
                .all(|table| numbered(table).is_none_or(|(other, _)| other != number));
            if number == u32::MAX || free {
                break name;
            }
        }
    };
    let last = tables.iter().map(|table| table.position).max();
    Table {
        id,
        name,
        kind,
        position: last.unwrap_or(0).saturating_add(1),
    }
}
