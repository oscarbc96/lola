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
    /// Nobody; `since` is when it was started, in the time of the server.
    Free {
        since: Timestamp,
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
        let since = match self.started {
            Some(Started::Seated(sitting)) => {
                let there = state.occupied.get(&table);
                return there.is_none_or(|there| {
                    state.sitting(sitting).map(|found| found.id) != Some(*there)
                });
            }
            Some(Started::Free { since }) => since.0,
            // Old drafts: as old as their first line.
            None => match self.lines.iter().map(|line| millis(line.unit)).min() {
                Some(written) => written.saturating_add(offset),
                None => return false,
            },
        };
        // Somebody closed or moved away since.
        state.freed_at.get(&table).is_some_and(|at| at.0 > since)
    }
}

impl Started {
    /// For whoever is at `table` at `now`, in the time of the server.
    pub(crate) fn now(state: &State, table: TableId, now: Timestamp) -> Self {
        match state.occupied.get(&table) {
            Some(sitting) => Self::Seated(*sitting),
            None => Self::Free { since: now },
        }
    }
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
