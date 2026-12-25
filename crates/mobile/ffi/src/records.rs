//! The catalog as administration reads and writes it.

use std::collections::BTreeMap;

use domain::Cents;
use uuid::Uuid;

use crate::{Allergen, Course, MenuCourse, Presence, Station, TableKind};

/// An id that is not a UUID: nothing has it.
pub struct BadId;

pub(crate) fn uuid(text: &str) -> Result<Uuid, BadId> {
    Uuid::parse_str(text).map_err(|_| BadId)
}

pub(crate) fn text(id: Uuid) -> String {
    id.hyphenated().to_string()
}

pub(crate) fn count(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct AllergenLevel {
    pub allergen: Allergen,
    pub presence: Presence,
}

pub(crate) fn levels(map: &BTreeMap<domain::Allergen, domain::Presence>) -> Vec<AllergenLevel> {
    map.iter()
        .map(|(&allergen, &presence)| AllergenLevel {
            allergen: allergen.into(),
            presence: presence.into(),
        })
        .collect()
}

fn level_map(levels: Vec<AllergenLevel>) -> BTreeMap<domain::Allergen, domain::Presence> {
    levels
        .into_iter()
        .map(|level| (level.allergen.into(), level.presence.into()))
        .collect()
}

/// What an article being typed would hold: what is added by hand and what each
/// of its components and options has.
#[uniffi::export]
pub fn merged_allergens(
    added: Vec<AllergenLevel>,
    held: Vec<Vec<AllergenLevel>>,
) -> Vec<AllergenLevel> {
    let held: Vec<_> = held.into_iter().map(level_map).collect();
    levels(&domain::merged(&level_map(added), &held))
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct VariationOption {
    pub name: String,
    /// Cents.
    pub supplement: i64,
    /// What it brings when it is chosen.
    pub allergens: Vec<AllergenLevel>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Variation {
    pub name: String,
    pub required: bool,
    pub options: Vec<VariationOption>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Component {
    pub id: String,
    pub name: String,
    pub allergens: Vec<AllergenLevel>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Article {
    pub id: String,
    pub name: String,
    pub category: String,
    pub position: u32,
    /// Cents.
    pub price: i64,
    pub station: Station,
    pub course: Option<Course>,
    pub variations: Vec<Variation>,
    pub components: Vec<Component>,
    pub reviewed: bool,
    pub added_allergens: Vec<AllergenLevel>,
    /// Shown among the usual ones when taking an order.
    pub usual: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MenuDish {
    pub article: String,
    pub course: MenuCourse,
    pub supplement: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DailyMenu {
    pub id: String,
    pub name: String,
    pub full: i64,
    pub half: i64,
    pub extra_dish: i64,
    pub dishes: Vec<MenuDish>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Table {
    pub id: String,
    pub name: String,
    pub kind: TableKind,
    pub position: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Staff {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Device {
    pub device: String,
    pub name: String,
    pub role: crate::Role,
    pub connected: bool,
    /// Milliseconds its clock is ahead of the server, when that is too much.
    pub clock_drift: Option<i64>,
    pub last_seen: Option<i64>,
}

impl From<protocol::DeviceStatus> for Device {
    fn from(value: protocol::DeviceStatus) -> Self {
        Self {
            device: text(value.device.0),
            name: value.name,
            role: value.role.into(),
            connected: value.connected,
            clock_drift: value.clock_drift,
            last_seen: value.last_seen.map(|at| at.0),
        }
    }
}

impl From<domain::Variation> for Variation {
    fn from(value: domain::Variation) -> Self {
        Self {
            name: value.name,
            required: value.required,
            options: value
                .options
                .into_iter()
                .map(|option| VariationOption {
                    name: option.name,
                    supplement: option.supplement.0,
                    allergens: levels(&option.allergens),
                })
                .collect(),
        }
    }
}

impl From<domain::Component> for Component {
    fn from(value: domain::Component) -> Self {
        Self {
            id: text(value.id.0),
            name: value.name,
            allergens: levels(&value.allergens),
        }
    }
}

impl From<domain::Article> for Article {
    fn from(value: domain::Article) -> Self {
        Self {
            id: text(value.id.0),
            name: value.name,
            category: value.category,
            position: value.position,
            price: value.price.0,
            station: value.station.into(),
            course: value.course.map(Into::into),
            variations: value.variations.into_iter().map(Into::into).collect(),
            components: value.components.into_iter().map(Into::into).collect(),
            reviewed: value.reviewed,
            added_allergens: levels(&value.added_allergens),
            usual: value.usual,
        }
    }
}

impl TryFrom<Article> for domain::Article {
    type Error = BadId;

    fn try_from(value: Article) -> Result<Self, BadId> {
        Ok(Self {
            id: domain::ArticleId(uuid(&value.id)?),
            name: value.name,
            category: value.category,
            position: value.position,
            price: Cents(value.price),
            station: value.station.into(),
            course: value.course.map(Into::into),
            variations: value
                .variations
                .into_iter()
                .map(|variation| domain::Variation {
                    name: variation.name,
                    required: variation.required,
                    options: variation
                        .options
                        .into_iter()
                        .map(|option| domain::VariationOption {
                            name: option.name,
                            supplement: Cents(option.supplement),
                            allergens: level_map(option.allergens),
                        })
                        .collect(),
                })
                .collect(),
            components: value
                .components
                .into_iter()
                .map(|component| {
                    Ok(domain::Component {
                        id: domain::ComponentId(uuid(&component.id)?),
                        name: component.name,
                        allergens: level_map(component.allergens),
                    })
                })
                .collect::<Result<_, BadId>>()?,
            reviewed: value.reviewed,
            added_allergens: level_map(value.added_allergens),
            usual: value.usual,
        })
    }
}

impl From<domain::DailyMenu> for DailyMenu {
    fn from(value: domain::DailyMenu) -> Self {
        Self {
            id: text(value.id.0),
            name: value.name,
            full: value.full.0,
            half: value.half.0,
            extra_dish: value.extra_dish.0,
            dishes: value
                .dishes
                .into_iter()
                .map(|dish| MenuDish {
                    article: text(dish.article.0),
                    course: dish.course.into(),
                    supplement: dish.supplement.0,
                })
                .collect(),
        }
    }
}

impl TryFrom<DailyMenu> for domain::DailyMenu {
    type Error = BadId;

    fn try_from(value: DailyMenu) -> Result<Self, BadId> {
        Ok(Self {
            id: domain::MenuId(uuid(&value.id)?),
            name: value.name,
            full: Cents(value.full),
            half: Cents(value.half),
            extra_dish: Cents(value.extra_dish),
            dishes: value
                .dishes
                .into_iter()
                .map(|dish| {
                    Ok(domain::MenuDish {
                        article: domain::ArticleId(uuid(&dish.article)?),
                        course: dish.course.into(),
                        supplement: Cents(dish.supplement),
                    })
                })
                .collect::<Result<_, BadId>>()?,
        })
    }
}

impl From<domain::Table> for Table {
    fn from(value: domain::Table) -> Self {
        Self {
            id: text(value.id.0),
            name: value.name,
            kind: value.kind.into(),
            position: value.position,
        }
    }
}

impl TryFrom<Table> for domain::Table {
    type Error = BadId;

    fn try_from(value: Table) -> Result<Self, BadId> {
        Ok(Self {
            id: domain::TableId(uuid(&value.id)?),
            name: value.name,
            kind: value.kind.into(),
            position: value.position,
        })
    }
}

impl From<domain::Staff> for Staff {
    fn from(value: domain::Staff) -> Self {
        Self {
            id: text(value.id.0),
            name: value.name,
        }
    }
}

impl TryFrom<Staff> for domain::Staff {
    type Error = BadId;

    fn try_from(value: Staff) -> Result<Self, BadId> {
        Ok(Self {
            id: domain::StaffId(uuid(&value.id)?),
            name: value.name,
        })
    }
}
