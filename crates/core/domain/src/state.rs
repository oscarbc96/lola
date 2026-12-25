//! Everything known about the restaurant, and how events change it.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    Allergen, Article, ArticleId, Cents, CommandId, Course, DailyMenu, DeviceId, Event, MenuCourse,
    MenuId, MenuPrices, OrderLine, PaymentId, RemovedComponent, SectionId, SittingId, Split, Staff,
    StaffId, Station, Table, TableId, Timestamp, UnitId,
};

/// `Waiting -> ToPrepare -> Preparing -> Ready -> Served`, or `Cancelled`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum UnitState {
    /// Its section has not gone out. The station sees it in grey.
    Waiting,
    ToPrepare,
    Preparing,
    Ready,
    Served,
    Cancelled,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub articles: BTreeMap<ArticleId, Article>,
    pub menus: BTreeMap<MenuId, DailyMenu>,
    pub tables: BTreeMap<TableId, Table>,
    pub staff: BTreeMap<StaffId, Staff>,
    /// Units left of the articles with a limit. Zero is sold out.
    pub stock: BTreeMap<ArticleId, u32>,
    /// Open and closed ones.
    pub sittings: BTreeMap<SittingId, Sitting>,
    /// The open sitting of every occupied table.
    pub occupied: BTreeMap<TableId, SittingId>,
    /// When each table was last left free, to recognise orders for the people
    /// who were there before.
    pub freed_at: BTreeMap<TableId, Timestamp>,
    /// Other names of a sitting that two devices opened at once.
    pub merged: BTreeMap<SittingId, SittingId>,
    /// The ones nobody has acknowledged, oldest first.
    pub notices: Vec<Notice>,
    /// What each daily menu had before its dishes last changed.
    #[serde(default)]
    pub replaced_menus: BTreeMap<MenuId, DailyMenu>,
    /// By the name of the category, one of the
    /// [`CATEGORY_COLOURS`](crate::CATEGORY_COLOURS).
    #[serde(default)]
    pub category_colours: BTreeMap<String, u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sitting {
    pub id: SittingId,
    pub table: TableId,
    /// The device that opened it.
    pub device: DeviceId,
    pub opened_at: Timestamp,
    pub closed_at: Option<Timestamp>,
    /// The mark of the table in [`State::freed_at`] before this sitting was
    /// closed: reopening it puts the mark back.
    pub freed_before: Option<Timestamp>,
    pub allergies: BTreeSet<Allergen>,
    /// The last command that told each allergy.
    #[serde(default)]
    pub allergy_marks: BTreeMap<Allergen, CommandId>,
    /// Who or what else, in the words of the waiter.
    #[serde(default)]
    pub allergy_note: String,
    /// In the order they go out.
    pub sections: Vec<Section>,
    /// Other names of a section that two devices added at once.
    pub merged_sections: BTreeMap<SectionId, SectionId>,
    /// Every unit ever sent, cancelled ones included.
    pub units: BTreeMap<UnitId, Unit>,
    pub payments: BTreeMap<PaymentId, Payment>,
    /// Among how many the bill is split in equal parts, as last paid; undoing
    /// a part keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub people: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section {
    pub id: SectionId,
    pub course: Course,
    /// The last march, while it can be undone.
    pub march: Option<March>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct March {
    pub command: CommandId,
    /// By the clock of the device, as the undo.
    pub taken_at: Timestamp,
    pub at: Timestamp,
    /// The units it sent out.
    pub units: Vec<UnitId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    pub id: UnitId,
    /// `None` for a special order.
    pub article: Option<ArticleId>,
    /// Copied when sent, as the price: changing the menu never changes a bill.
    pub name: String,
    /// `None` until a special order gets its price.
    pub price: Option<Cents>,
    pub station: Station,
    pub choices: Vec<String>,
    pub removed: Vec<RemovedComponent>,
    pub note: String,
    /// `None` is "now".
    pub section: Option<SectionId>,
    pub state: UnitState,
    pub staff: Option<StaffId>,
    /// When the waiter took it, by the clock of the device.
    pub taken_at: Timestamp,
    /// When the order was accepted.
    pub sent_at: Timestamp,
    /// When it went out to its station: stations sort by it.
    pub out_at: Option<Timestamp>,
    /// Set when it was taken off the bill after being served.
    pub taken_off: Option<TakenOff>,
    /// Set for a dish of a daily menu, which is billed with its group.
    pub menu: Option<Box<InMenu>>,
}

/// Copied when sent, as the price: changing the menu never changes a bill.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InMenu {
    pub menu: MenuId,
    pub name: String,
    /// The unit of the first dish of the same person.
    pub group: UnitId,
    pub course: MenuCourse,
    /// The one of the dish and those of the options chosen.
    pub supplement: Cents,
    pub prices: MenuPrices,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TakenOff {
    pub staff: Option<StaffId>,
    pub at: Timestamp,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Payment {
    pub id: PaymentId,
    pub split: Split,
    pub amount: Cents,
    /// What it charged for each unit, when paying by items.
    pub units: Vec<(UnitId, Cents)>,
    pub staff: Option<StaffId>,
    pub at: Timestamp,
}

/// The command that raised it and its place among the notices of that command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NoticeId {
    pub command: CommandId,
    pub index: u8,
}

/// Stays on screen until somebody acknowledges it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub id: NoticeId,
    pub audience: Audience,
    pub sitting: SittingId,
    pub at: Timestamp,
    pub kind: NoticeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Audience {
    Station(Station),
    Device(DeviceId),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoticeKind {
    UnitMoved {
        unit: UnitId,
        from: Option<SectionId>,
        to: Option<SectionId>,
    },
    UnitCancelled {
        unit: UnitId,
    },
    /// The units the station had started and now have to wait.
    MarchUndone {
        units: Vec<UnitId>,
    },
    /// The table has allergies the station did not know about when it got its
    /// units.
    AllergiesAdded {
        allergies: Vec<Allergen>,
    },
    /// The note of the allergies changed since the station got its units. Empty
    /// when it was taken away.
    AllergyNoteChanged {
        note: String,
    },
    /// Two devices opened the same table and their orders were joined.
    OrdersMerged,
    /// These lines did not get in: change them or drop them.
    LinesSkipped {
        lines: Vec<SkippedLine>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedLine {
    pub line: OrderLine,
    pub reason: SkipReason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkipReason {
    SoldOut,
    /// The article is no longer on the menu.
    Removed,
}

impl State {
    /// Applies one event. Never fails: what it does not know, it ignores.
    pub fn evolve(&mut self, event: &Event) {
        match event {
            Event::SittingOpened {
                sitting,
                table,
                device,
                at,
            } => {
                self.occupied.insert(*table, *sitting);
                self.sittings
                    .insert(*sitting, Sitting::new(*sitting, *table, *device, *at));
            }
            Event::SittingMerged { from, into } => {
                self.merged.insert(*from, *into);
            }
            Event::SittingMoved { sitting, table, at } => {
                if let Some(found) = self.sittings.get_mut(sitting) {
                    self.occupied.remove(&found.table);
                    self.freed_at.insert(found.table, *at);
                    self.occupied.insert(*table, *sitting);
                    found.table = *table;
                }
            }
            Event::SittingClosed { sitting, at } => {
                if let Some(found) = self.sittings.get_mut(sitting) {
                    self.occupied.remove(&found.table);
                    found.freed_before = self.freed_at.insert(found.table, *at);
                    found.closed_at = Some(*at);
                }
            }
            Event::SittingReopened { sitting } => {
                if let Some(found) = self.sittings.get_mut(sitting) {
                    self.occupied.insert(found.table, *sitting);
                    found.closed_at = None;
                    // They never left: an order taken before the close is
                    // still for them.
                    match found.freed_before.take() {
                        Some(before) => self.freed_at.insert(found.table, before),
                        None => self.freed_at.remove(&found.table),
                    };
                }
            }
            Event::StockSet { article, left } => {
                match left {
                    Some(left) => self.stock.insert(*article, *left),
                    None => self.stock.remove(article),
                };
            }
            Event::NoticeRaised(notice) => self.notices.push(notice.clone()),
            Event::NoticeAcknowledged(id) => self.notices.retain(|notice| notice.id != *id),
            Event::ArticleUpserted(article) => {
                self.articles.insert(article.id, article.clone());
            }
            Event::ArticleRemoved(article) => {
                self.articles.remove(article);
                self.stock.remove(article);
            }
            Event::CategoryColourSet { category, colour } => {
                self.category_colours.insert(category.clone(), *colour);
            }
            Event::DailyMenuUpserted(menu) => {
                if let Some(old) = self.menus.get(&menu.id)
                    && old.dishes != menu.dishes
                {
                    self.replaced_menus.insert(menu.id, old.clone());
                }
                self.menus.insert(menu.id, menu.clone());
            }
            Event::TableUpserted(table) => {
                self.tables.insert(table.id, table.clone());
            }
            Event::TableRemoved(table) => {
                self.tables.remove(table);
            }
            Event::StaffUpserted(staff) => {
                self.staff.insert(staff.id, staff.clone());
            }
            Event::StaffRemoved(staff) => {
                self.staff.remove(staff);
            }
            Event::AllergiesSet { sitting, .. }
            | Event::AllergyNoteSet { sitting, .. }
            | Event::SectionAdded { sitting, .. }
            | Event::SectionMerged { sitting, .. }
            | Event::SectionMarched { sitting, .. }
            | Event::MarchUndone { sitting, .. }
            | Event::UnitSent { sitting, .. }
            | Event::UnitMoved { sitting, .. }
            | Event::UnitCancelled { sitting, .. }
            | Event::UnitStateSet { sitting, .. }
            | Event::PaymentRecorded { sitting, .. }
            | Event::PaymentUndone { sitting, .. }
            | Event::PriceSet { sitting, .. }
            | Event::ServedRemoved { sitting, .. } => {
                if let Some(sitting) = self.sittings.get_mut(sitting) {
                    sitting.evolve(event);
                }
            }
        }
    }

    /// The sitting with that name, or the one it was merged into.
    pub fn sitting(&self, id: SittingId) -> Option<&Sitting> {
        self.sittings.get(self.merged.get(&id).unwrap_or(&id))
    }

    pub fn is_sold_out(&self, article: ArticleId) -> bool {
        self.stock.get(&article) == Some(&0)
    }

    /// What a station has on its hands, oldest first. The age of a marched unit
    /// counts from the march.
    pub fn station_queue(&self, station: Station) -> Vec<&Unit> {
        let mut units = self.station_units(station, |state| {
            matches!(
                state,
                UnitState::ToPrepare | UnitState::Preparing | UnitState::Ready
            )
        });
        units.sort_by_key(|unit| (unit.out_at, unit.id));
        units
    }

    /// What a station sees in grey: not to be prepared yet. Oldest first.
    pub fn station_waiting(&self, station: Station) -> Vec<&Unit> {
        let mut units = self.station_units(station, |state| state == UnitState::Waiting);
        units.sort_by_key(|unit| (unit.sent_at, unit.id));
        units
    }

    fn station_units(&self, station: Station, wanted: impl Fn(UnitState) -> bool) -> Vec<&Unit> {
        self.occupied
            .values()
            .filter_map(|sitting| self.sittings.get(sitting))
            .flat_map(|sitting| sitting.units.values())
            .filter(|unit| unit.station == station && wanted(unit.state))
            .collect()
    }
}

impl Sitting {
    pub(crate) fn new(id: SittingId, table: TableId, device: DeviceId, at: Timestamp) -> Self {
        Self {
            id,
            table,
            device,
            opened_at: at,
            closed_at: None,
            freed_before: None,
            allergies: BTreeSet::new(),
            allergy_marks: BTreeMap::new(),
            allergy_note: String::new(),
            sections: Vec::new(),
            merged_sections: BTreeMap::new(),
            units: BTreeMap::new(),
            payments: BTreeMap::new(),
            people: None,
        }
    }

    pub(crate) fn evolve(&mut self, event: &Event) {
        match event {
            Event::AllergiesSet {
                allergies, marks, ..
            } => {
                self.allergies = allergies.iter().copied().collect();
                self.allergy_marks.clone_from(marks);
            }
            Event::AllergyNoteSet { note, .. } => {
                self.allergy_note.clone_from(note);
            }
            Event::SectionAdded {
                section, course, ..
            } => {
                let place = self
                    .sections
                    .partition_point(|other| other.course <= *course);
                self.sections.insert(
                    place,
                    Section {
                        id: *section,
                        course: *course,
                        march: None,
                    },
                );
            }
            Event::SectionMerged { from, into, .. } => {
                self.merged_sections.insert(*from, *into);
            }
            Event::SectionMarched { section, march, .. } => {
                for id in &march.units {
                    if let Some(unit) = self.units.get_mut(id) {
                        unit.state = UnitState::ToPrepare;
                        unit.out_at = Some(march.at);
                    }
                }
                if let Some(section) = self.section_mut(*section) {
                    section.march = Some(march.clone());
                }
            }
            Event::MarchUndone { section, units, .. } => {
                for id in units {
                    if let Some(unit) = self.units.get_mut(id) {
                        unit.state = UnitState::Waiting;
                        unit.out_at = None;
                    }
                }
                if let Some(section) = self.section_mut(*section) {
                    section.march = None;
                }
            }
            Event::UnitSent { unit, .. } => {
                self.units.insert(unit.id, unit.clone());
            }
            Event::UnitMoved {
                unit,
                section,
                state,
                out_at,
                ..
            } => {
                if let Some(unit) = self.units.get_mut(unit) {
                    unit.section = *section;
                    unit.state = *state;
                    unit.out_at = *out_at;
                }
            }
            Event::UnitCancelled { unit, .. } => {
                if let Some(unit) = self.units.get_mut(unit) {
                    unit.state = UnitState::Cancelled;
                }
            }
            Event::UnitStateSet { unit, state, .. } => {
                if let Some(unit) = self.units.get_mut(unit) {
                    unit.state = *state;
                }
            }
            Event::PaymentRecorded { payment, .. } => {
                // One part is whoever pays all that is left, not a new split.
                if let Split::Equal { parts: parts @ 2.. } = payment.split {
                    let paid = self.payments.values().filter(|other| {
                        other.id != payment.id && matches!(other.split, Split::Equal { .. })
                    });
                    let paid = u32::try_from(paid.count()).unwrap_or(u32::MAX);
                    self.people = Some(parts.saturating_add(paid));
                }
                self.payments.insert(payment.id, payment.clone());
            }
            Event::PaymentUndone { payment, .. } => {
                self.payments.remove(payment);
            }
            Event::PriceSet { unit, price, .. } => {
                if let Some(unit) = self.units.get_mut(unit) {
                    unit.price = Some(*price);
                }
            }
            Event::ServedRemoved { unit, by, .. } => {
                if let Some(unit) = self.units.get_mut(unit) {
                    unit.state = UnitState::Cancelled;
                    unit.taken_off = Some(*by);
                }
            }
            _ => {}
        }
    }

    /// The section with that name, or the one it was merged into.
    pub fn section(&self, id: SectionId) -> Option<&Section> {
        let id = *self.merged_sections.get(&id).unwrap_or(&id);
        self.sections.iter().find(|section| section.id == id)
    }

    fn section_mut(&mut self, id: SectionId) -> Option<&mut Section> {
        self.sections.iter_mut().find(|section| section.id == id)
    }

    /// The units of a section, cancelled ones left out.
    pub fn section_units(&self, id: SectionId) -> impl Iterator<Item = &Unit> {
        self.units
            .values()
            .filter(move |unit| unit.section == Some(id) && unit.state != UnitState::Cancelled)
    }

    /// Whether something in the section has not gone out.
    pub fn is_waiting(&self, id: SectionId) -> bool {
        self.section_units(id)
            .any(|unit| unit.state == UnitState::Waiting)
    }

    /// The section the next march sends out.
    pub fn next_section(&self) -> Option<&Section> {
        self.sections
            .iter()
            .find(|section| self.is_waiting(section.id))
    }

    /// Ready and still not taken to the table, oldest first.
    pub fn to_serve(&self) -> Vec<&Unit> {
        let mut units: Vec<_> = self
            .units
            .values()
            .filter(|unit| unit.state == UnitState::Ready)
            .collect();
        units.sort_by_key(|unit| (unit.out_at, unit.id));
        units
    }

    /// Whether somebody paid the unit, even a share of it. Equal parts pay no
    /// unit in particular.
    pub fn is_paid(&self, unit: UnitId) -> bool {
        // The dishes of a menu are paid as one, under their group.
        let line = self
            .units
            .get(&unit)
            .and_then(|found| found.menu.as_ref())
            .map_or(unit, |menu| menu.group);
        self.payments.values().any(|payment| match &payment.split {
            Split::Items(items) => items.iter().any(|item| item.unit == line),
            Split::Equal { .. } => false,
        })
    }
}
