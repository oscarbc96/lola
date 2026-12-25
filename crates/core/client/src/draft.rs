//! An order being written, saved on the device until it is sent.

use domain::{
    Allergen, AllergyNote, ArticleId, Cents, ComponentId, Course, MenuId, SittingId, State,
    Station, TableId, Timestamp, UnitId,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub lines: Vec<DraftLine>,
    /// Allergies told while writing it; `None` keeps those of the table.
    pub allergies: Option<Vec<Allergen>>,
    /// The note of the allergies, if it changed while writing it.
    #[serde(default)]
    pub allergy_note: Option<AllergyNote>,
    /// Who it is for; `None` in drafts saved before this was kept.
    #[serde(default)]
    pub started: Option<Started>,
}

/// Who was at the table when the draft was started.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Started {
    Seated(SittingId),
    /// Nobody: `closed` is the last sitting closed there until then.
    Free {
        closed: Option<SittingId>,
    },
}

impl Draft {
    /// Nothing written yet: what comes next is for whoever is there then.
    pub(crate) fn is_blank(&self) -> bool {
        self.lines.is_empty() && self.allergies.is_none() && self.allergy_note.is_none()
    }

    /// Whether the people it was written for may not be the ones at `table`.
    /// `offset` corrects the clock of the device.
    pub(crate) fn is_stale(&self, state: &State, table: TableId, offset: i64) -> bool {
        match self.started {
            Some(Started::Seated(sitting)) => {
                let there = state.occupied.get(&table);
                there.is_none_or(|there| {
                    state.sitting(sitting).map(|found| found.id) != Some(*there)
                })
            }
            Some(Started::Free { closed }) => {
                last_closed(state, table, Timestamp(i64::MAX)) != closed
            }
            // Old drafts: closed after its last line was written.
            None => {
                let written = self.lines.iter().map(|line| millis(line.unit)).max();
                written.is_some_and(|written| {
                    let since = written.saturating_add(offset);
                    let closed_at = last_closed(state, table, Timestamp(i64::MAX))
                        .and_then(|sitting| state.sitting(sitting))
                        .and_then(|found| found.closed_at);
                    closed_at.is_some_and(|at| at.0 > since)
                })
            }
        }
    }
}

impl Started {
    /// For whoever is at `table` now.
    pub(crate) fn now(state: &State, table: TableId) -> Self {
        match state.occupied.get(&table) {
            Some(sitting) => Self::Seated(*sitting),
            None => Self::Free {
                closed: last_closed(state, table, Timestamp(i64::MAX)),
            },
        }
    }
}

/// The last sitting of `table` closed until `until`.
pub(crate) fn last_closed(state: &State, table: TableId, until: Timestamp) -> Option<SittingId> {
    state
        .sittings
        .values()
        .filter(|found| found.table == table)
        .filter_map(|found| Some((found.closed_at?, found.id)))
        .filter(|(at, _)| *at <= until)
        .max()
        .map(|(_, sitting)| sitting)
}

/// When a unit was named: the time in its UUIDv7.
fn millis(unit: UnitId) -> i64 {
    i64::try_from(unit.0.as_u128() >> 80).unwrap_or(i64::MAX)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DraftLine {
    /// The unit it becomes.
    pub unit: UnitId,
    pub item: DraftItem,
    /// `None` is "now".
    pub course: Option<Course>,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DraftItem {
    Article {
        article: ArticleId,
        choices: Vec<String>,
        removed: Vec<ComponentId>,
    },
    Special {
        text: String,
        station: Station,
        price: Option<Cents>,
    },
    MenuDish {
        menu: MenuId,
        /// The first dish of the same person.
        group: UnitId,
        article: ArticleId,
        choices: Vec<String>,
        removed: Vec<ComponentId>,
    },
}
