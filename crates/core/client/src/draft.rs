//! An order being written, saved on the device until it is sent.

use domain::{
    Allergen, AllergyNote, ArticleId, Cents, ComponentId, Course, MenuId, Station, UnitId,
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
