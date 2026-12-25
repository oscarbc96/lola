//! What administration sets up: the menu, the tables and the team.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ArticleId, Cents, ComponentId, MenuId, StaffId, TableId, UnitState};

/// Who prepares a unit. A drink is whatever goes to the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Station {
    Kitchen,
    Bar,
}

impl Station {
    /// The state a tap leaves a unit in, or `None` when the station has nothing
    /// to do with it. Kitchen: preparing, ready, undo. Bar: ready, undo. Undo
    /// goes back to the start, so any wrong tap can be taken back.
    pub fn tap(self, state: UnitState) -> Option<UnitState> {
        match (self, state) {
            (Self::Kitchen, UnitState::ToPrepare) => Some(UnitState::Preparing),
            (_, UnitState::ToPrepare | UnitState::Preparing) => Some(UnitState::Ready),
            (_, UnitState::Ready) => Some(UnitState::ToPrepare),
            (_, UnitState::Waiting | UnitState::Served | UnitState::Cancelled) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Role {
    Waiter,
    Kitchen,
    Bar,
    Admin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TableKind {
    Inside,
    Terrace,
    /// For customers without a table: the only one where the bar takes orders.
    Bar,
}

/// The kinds of section, in the order they go out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Course {
    /// To share, before anything else.
    First,
    Starters,
    Mains,
    /// An extra round. The only course a sitting can have several times.
    Extra,
    Desserts,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
    pub id: TableId,
    pub name: String,
    pub kind: TableKind,
    /// Place on the screen.
    pub position: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Staff {
    pub id: StaffId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Article {
    pub id: ArticleId,
    pub name: String,
    pub category: String,
    /// Place inside the category.
    pub position: u32,
    pub price: Cents,
    pub station: Station,
    /// The usual section. `None` goes out at once, as drinks do.
    pub course: Option<Course>,
    pub variations: Vec<Variation>,
    pub components: Vec<Component>,
    /// Somebody has checked the allergens. Until then they are unknown.
    pub reviewed: bool,
    /// Added by hand, whatever the components say.
    pub added_allergens: BTreeMap<Allergen, Presence>,
    /// Shown among the usual ones when taking an order.
    #[serde(default)]
    pub usual: bool,
}

impl Article {
    /// What the chosen options add to the price. Each variation counts once;
    /// options it does not have add nothing.
    pub fn supplement(&self, choices: &[String]) -> Cents {
        let mut left: Vec<&Variation> = self.variations.iter().collect();
        let mut total = 0_i64;
        for choice in choices {
            let found = left.iter().enumerate().find_map(|(place, variation)| {
                let option = variation.options.iter().find(|o| o.name == *choice)?;
                Some((place, option.supplement.0))
            });
            if let Some((place, supplement)) = found {
                left.remove(place);
                total = total.saturating_add(supplement);
            }
        }
        Cents(total)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variation {
    pub name: String,
    /// Has to be chosen before ordering.
    pub required: bool,
    pub options: Vec<VariationOption>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VariationOption {
    pub name: String,
    pub supplement: Cents,
    /// What it brings when it is chosen. Not in what older versions stored.
    #[serde(default)]
    pub allergens: BTreeMap<Allergen, Presence>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Component {
    pub id: ComponentId,
    pub name: String,
    pub allergens: BTreeMap<Allergen, Presence>,
}

/// How much of an article is left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Availability {
    Available,
    /// Goes down with every order; at zero it is sold out.
    Left(u32),
    SoldOut,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DailyMenu {
    pub id: MenuId,
    pub name: String,
    /// Price with two dishes.
    pub full: Cents,
    /// Price with only a starter or only a main.
    pub half: Cents,
    /// Added for every dish after the second.
    pub extra_dish: Cents,
    pub dishes: Vec<MenuDish>,
}

impl DailyMenu {
    pub fn prices(&self) -> MenuPrices {
        MenuPrices {
            full: self.full,
            half: self.half,
            extra_dish: self.extra_dish,
        }
    }
}

/// The prices of a [`DailyMenu`], copied into every dish sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuPrices {
    pub full: Cents,
    pub half: Cents,
    pub extra_dish: Cents,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MenuDish {
    pub article: ArticleId,
    pub course: MenuCourse,
    pub supplement: Cents,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MenuCourse {
    Starter,
    Main,
    Dessert,
    Drink,
}

/// The 14 allergens of the European Union.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Allergen {
    Gluten,
    Crustaceans,
    Eggs,
    Fish,
    Peanuts,
    Soybeans,
    Milk,
    Nuts,
    Celery,
    Mustard,
    Sesame,
    Sulphites,
    Lupin,
    Molluscs,
}

/// How much of an allergen there is, worst last. No entry means none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Presence {
    Traces,
    Contains,
}
