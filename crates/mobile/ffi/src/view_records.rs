//! What each screen paints: the views of the client with ids as text.

use client::views as source;

use crate::records::{count, text};
use crate::station_records::{StationAlert, StationTicket};
use crate::{
    Allergen, Availability, Clash, Component, Course, LinkState, MenuCourse, NoticeId, Role,
    SendState, SkipReason, Station, TableKind, UnitState, Variation, Why,
};

/// Says a clash with its allergens, `None` when there is none.
pub(crate) type Words<'a> = &'a dyn Fn(domain::Clash, &source::Marks) -> Option<String>;

pub(crate) fn allergies(list: Vec<domain::Allergen>) -> Vec<Allergen> {
    list.into_iter().map(Into::into).collect()
}

/// An allergy and the command that told it, to give back when saving.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SeenAllergy {
    pub allergen: Allergen,
    pub added_by: Option<String>,
}

/// What a sheet of allergies shows. It gives this back when it is saved.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ShownAllergies {
    pub allergies: Vec<SeenAllergy>,
    /// Who or what else.
    pub note: String,
}

impl From<source::ShownAllergies> for ShownAllergies {
    fn from(value: source::ShownAllergies) -> Self {
        Self {
            allergies: value
                .allergies
                .into_iter()
                .map(|seen| SeenAllergy {
                    allergen: seen.allergen.into(),
                    added_by: seen.added_by.map(|command| text(command.0)),
                })
                .collect(),
            note: value.note,
        }
    }
}

/// What a table tile shows first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum TileStatus {
    Free,
    Busy,
    /// An order is being written on this device.
    Draft,
    /// Something is ready to take to it.
    Ready,
    Sending,
    Unsent,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TableTile {
    pub id: String,
    pub name: String,
    pub kind: TableKind,
    pub sitting: Option<String>,
    pub send: SendState,
    pub ready: u32,
    pub notices: u32,
    pub allergies: bool,
    pub draft: bool,
    pub status: TileStatus,
    /// The status in words.
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TablesView {
    pub tables: Vec<TableTile>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SkippedLine {
    pub unit: String,
    /// `None` for a special order.
    pub article: Option<String>,
    /// The text of a special order.
    pub special: Option<String>,
    pub note: String,
    pub reason: SkipReason,
}

impl From<domain::SkippedLine> for SkippedLine {
    fn from(value: domain::SkippedLine) -> Self {
        let (article, special) = match value.line.item {
            domain::LineItem::Article { article, .. }
            | domain::LineItem::MenuDish { article, .. } => (Some(text(article.0)), None),
            domain::LineItem::Special { text, .. } => (None, Some(text)),
        };
        Self {
            unit: text(value.line.unit.0),
            article,
            special,
            note: value.line.note,
            reason: value.reason.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum NoticeKind {
    UnitMoved {
        unit: String,
        from: Option<String>,
        to: Option<String>,
    },
    UnitCancelled {
        unit: String,
    },
    MarchUndone {
        units: Vec<String>,
    },
    AllergiesAdded {
        allergies: Vec<Allergen>,
    },
    AllergyNoteChanged {
        note: String,
    },
    OrdersMerged,
    LinesSkipped {
        lines: Vec<SkippedLine>,
    },
}

impl From<domain::NoticeKind> for NoticeKind {
    fn from(value: domain::NoticeKind) -> Self {
        use domain::NoticeKind as Core;
        match value {
            Core::UnitMoved { unit, from, to } => Self::UnitMoved {
                unit: text(unit.0),
                from: from.map(|section| text(section.0)),
                to: to.map(|section| text(section.0)),
            },
            Core::UnitCancelled { unit } => Self::UnitCancelled { unit: text(unit.0) },
            Core::MarchUndone { units } => Self::MarchUndone {
                units: units.into_iter().map(|unit| text(unit.0)).collect(),
            },
            Core::AllergiesAdded { allergies: added } => Self::AllergiesAdded {
                allergies: allergies(added),
            },
            Core::AllergyNoteChanged { note } => Self::AllergyNoteChanged { note },
            Core::OrdersMerged => Self::OrdersMerged,
            Core::LinesSkipped { lines } => Self::LinesSkipped {
                lines: lines.into_iter().map(Into::into).collect(),
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NoticeView {
    pub id: NoticeId,
    pub sitting: String,
    pub table: Option<String>,
    /// Milliseconds since 1970.
    pub at: i64,
    pub kind: NoticeKind,
}

impl From<source::NoticeView> for NoticeView {
    fn from(value: source::NoticeView) -> Self {
        Self {
            id: NoticeId {
                command: text(value.id.command.0),
                index: value.id.index,
            },
            sitting: text(value.sitting.0),
            table: value.table.map(|table| text(table.0)),
            at: value.at.0,
            kind: value.kind.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ProblemView {
    pub command: String,
    pub table: Option<String>,
    pub why: Why,
    pub taken_at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct Update {
    pub version: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ConnectionView {
    pub link: LinkState,
    pub role: Option<Role>,
    pub staff: Option<String>,
    pub staff_name: Option<String>,
    pub unsent: u32,
    pub sending: u32,
    pub drafts: u32,
    pub kitchen_connected: bool,
    pub bar_connected: bool,
    pub problems: Vec<ProblemView>,
    pub update: Option<Update>,
    /// What to warn about above every screen.
    pub banner: Option<String>,
}

impl ConnectionView {
    pub(crate) fn new(value: source::ConnectionView, banner: Option<String>) -> Self {
        Self {
            link: value.link.into(),
            role: value.role.map(Into::into),
            staff: value.staff.map(|staff| text(staff.0)),
            staff_name: value.staff_name,
            unsent: count(value.unsent),
            sending: count(value.sending),
            drafts: count(value.drafts),
            kitchen_connected: value.kitchen_connected,
            bar_connected: value.bar_connected,
            problems: value
                .problems
                .into_iter()
                .map(|problem| ProblemView {
                    command: text(problem.command.0),
                    table: problem.table.map(|table| text(table.0)),
                    why: problem.why.into(),
                    taken_at: problem.taken_at.0,
                })
                .collect(),
            update: value.update.map(|(version, url)| Update { version, url }),
            banner,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct UnitView {
    pub unit: String,
    pub sitting: String,
    pub name: String,
    pub price: Option<i64>,
    pub station: Station,
    pub choices: Vec<String>,
    pub removed: Vec<String>,
    pub note: String,
    pub state: UnitState,
    pub send: SendState,
    /// The send state in words, unless the server has it.
    pub send_label: Option<String>,
    pub staff: Option<String>,
    pub menu: Option<String>,
    pub clash: Clash,
    pub menu_person: Option<u32>,
    pub can_cancel: bool,
    pub confirm_cancel: bool,
    pub can_move: bool,
    pub targets: Vec<MoveTarget>,
    /// Where a waiting unit moves to go out at once.
    pub send_now: Option<String>,
    pub clash_allergens: Vec<Allergen>,
    /// What clashes, by its name.
    pub clash_label: Option<String>,
    pub can_serve: bool,
    pub can_price: bool,
}

impl UnitView {
    fn new(value: source::UnitView, words: Words) -> Self {
        Self {
            unit: text(value.unit.0),
            sitting: text(value.sitting.0),
            name: value.name,
            price: value.price.map(|price| price.0),
            station: value.station.into(),
            choices: value.choices,
            removed: value.removed,
            note: value.note,
            state: value.state.into(),
            send: value.send.into(),
            send_label: None,
            staff: value.staff.map(|staff| text(staff.0)),
            menu: value.menu,
            clash: value.clash.into(),
            can_cancel: value.can_cancel,
            menu_person: value.menu_person,
            confirm_cancel: value.confirm_cancel,
            can_move: value.can_move,
            targets: value.targets.into_iter().map(Into::into).collect(),
            send_now: value.send_now.map(|id| text(id.0)),
            clash_label: words(value.clash, &value.marks),
            clash_allergens: allergies(value.marks.all()),
            can_serve: value.can_serve,
            can_price: value.can_price,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MoveTarget {
    pub section: Option<String>,
    pub course: Course,
}

impl From<source::MoveTarget> for MoveTarget {
    fn from(value: source::MoveTarget) -> Self {
        Self {
            section: value.section.map(|section| text(section.0)),
            course: value.course.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SectionView {
    pub id: String,
    pub course: Course,
    pub marched: bool,
    pub can_march: bool,
    pub can_undo: bool,
    pub gone: bool,
    pub send: SendState,
    pub units: Vec<UnitView>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct TableView {
    pub id: String,
    pub name: String,
    pub sitting: Option<String>,
    pub allergies: Vec<Allergen>,
    pub shown_allergies: ShownAllergies,
    pub now: Vec<UnitView>,
    /// The last drinks of the table, to repeat them.
    pub last_round: Vec<RoundLine>,
    pub sections: Vec<SectionView>,
    pub notices: Vec<NoticeView>,
    pub total: i64,
    pub due: i64,
    pub send: SendState,
    /// The send state in words, unless the server has it.
    pub send_label: Option<String>,
    pub can_close: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct RoundLine {
    pub name: String,
    pub count: u32,
}

fn units(list: Vec<source::UnitView>, words: Words) -> Vec<UnitView> {
    list.into_iter()
        .map(|unit| UnitView::new(unit, words))
        .collect()
}

pub(crate) fn notices(list: Vec<source::NoticeView>) -> Vec<NoticeView> {
    list.into_iter().map(Into::into).collect()
}

impl TableView {
    pub(crate) fn new(value: source::TableView, words: Words) -> Self {
        Self {
            id: text(value.id.0),
            name: value.name,
            sitting: value.sitting.map(|sitting| text(sitting.0)),
            allergies: allergies(value.allergies),
            shown_allergies: value.shown_allergies.into(),
            now: units(value.now, words),
            last_round: value
                .last_round
                .into_iter()
                .map(|line| RoundLine {
                    name: line.name,
                    count: count(line.count),
                })
                .collect(),
            sections: value
                .sections
                .into_iter()
                .map(|section| SectionView {
                    id: text(section.id.0),
                    course: section.course.into(),
                    marched: section.marched,
                    can_march: section.can_march,
                    can_undo: section.can_undo,
                    gone: section.gone,
                    send: section.send.into(),
                    units: units(section.units, words),
                })
                .collect(),
            notices: notices(value.notices),
            total: value.total.0,
            due: value.due.0,
            send: value.send.into(),
            send_label: None,
            can_close: value.can_close,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DraftLineView {
    pub unit: String,
    pub name: String,
    pub price: Option<i64>,
    pub course: Option<Course>,
    pub note: String,
    pub choices: Vec<String>,
    pub removed: Vec<String>,
    pub menu: Option<String>,
    /// `None` for a special order.
    pub article: Option<String>,
    /// For a menu line, whether the person has the half menu.
    pub half: Option<bool>,
    pub clash: Clash,
    pub clash_allergens: Vec<Allergen>,
    /// What clashes, by its name.
    pub clash_label: Option<String>,
    pub sold_out: bool,
    pub station: Station,
}

fn draft_lines(list: Vec<source::DraftLineView>, words: Words) -> Vec<DraftLineView> {
    list.into_iter()
        .map(|line| DraftLineView {
            unit: text(line.unit.0),
            name: line.name,
            price: line.price.map(|price| price.0),
            course: line.course.map(Into::into),
            note: line.note,
            choices: line.choices,
            removed: line.removed,
            menu: line.menu.map(|unit| text(unit.0)),
            article: line.article.map(|article| text(article.0)),
            half: line.half,
            clash: line.clash.into(),
            clash_label: words(line.clash, &line.marks),
            clash_allergens: allergies(line.marks.all()),
            sold_out: line.sold_out,
            station: line.station.into(),
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DraftView {
    pub table: String,
    pub lines: Vec<DraftLineView>,
    pub total: i64,
    pub allergies: Vec<Allergen>,
    pub shown_allergies: ShownAllergies,
    pub clashes: u32,
    pub can_send: bool,
}

impl DraftView {
    pub(crate) fn new(value: source::DraftView, words: Words) -> Self {
        Self {
            table: text(value.table.0),
            lines: draft_lines(value.lines, words),
            total: value.total.0,
            allergies: allergies(value.allergies),
            shown_allergies: value.shown_allergies.into(),
            clashes: count(value.clashes),
            can_send: value.can_send,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ReviewSection {
    pub course: Option<Course>,
    pub lines: Vec<DraftLineView>,
    pub goes_out: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ReviewView {
    pub table: String,
    pub sections: Vec<ReviewSection>,
    pub total: i64,
    pub allergies: Vec<Allergen>,
    pub shown_allergies: ShownAllergies,
    pub clashes: u32,
    pub can_send: bool,
}

impl ReviewView {
    pub(crate) fn new(value: source::ReviewView, words: Words) -> Self {
        Self {
            table: text(value.table.0),
            sections: value
                .sections
                .into_iter()
                .map(|section| ReviewSection {
                    course: section.course.map(Into::into),
                    goes_out: section.goes_out,
                    lines: draft_lines(section.lines, words),
                })
                .collect(),
            total: value.total.0,
            allergies: allergies(value.allergies),
            shown_allergies: value.shown_allergies.into(),
            clashes: count(value.clashes),
            can_send: value.can_send,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ArticleTile {
    pub id: String,
    /// The colour of its category.
    pub colour: u8,
    pub name: String,
    pub price: i64,
    pub station: Station,
    pub course: Option<Course>,
    pub availability: Availability,
    pub clash: Clash,
    /// The allergens of its mark. Empty when it is only not checked.
    pub clash_allergens: Vec<Allergen>,
    /// Its mark in words, with the names.
    pub clash_label: Option<String>,
    pub needs_choice: bool,
    /// What it has, without removing or choosing anything. `None` if nobody
    /// checked.
    pub allergens: Option<Vec<AllergenMark>>,
    /// What some of its options have.
    pub option_allergens: Vec<Allergen>,
    pub variations: Vec<Variation>,
    pub components: Vec<Component>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct AllergenMark {
    pub allergen: Allergen,
    /// Only traces of it, not the thing itself.
    pub traces: bool,
}

impl ArticleTile {
    pub(crate) fn new(value: source::ArticleTile, words: Words) -> Self {
        Self {
            id: text(value.id.0),
            colour: value.colour,
            name: value.name,
            price: value.price.0,
            station: value.station.into(),
            course: value.course.map(Into::into),
            availability: value.availability.into(),
            clash: value.clash.into(),
            clash_label: words(value.clash, &value.marks),
            clash_allergens: allergies(value.marks.all()),
            needs_choice: value.needs_choice,
            option_allergens: allergies(value.option_allergens),
            allergens: value.allergens.map(|found| {
                found
                    .into_iter()
                    .map(|(allergen, presence)| AllergenMark {
                        allergen: allergen.into(),
                        traces: presence == domain::Presence::Traces,
                    })
                    .collect()
            }),
            variations: value.variations.into_iter().map(Into::into).collect(),
            components: value.components.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MenuCategory {
    pub name: String,
    pub articles: Vec<ArticleTile>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MenuDishTile {
    pub article: String,
    pub name: String,
    pub course: MenuCourse,
    pub supplement: i64,
    pub availability: Availability,
    pub clash: Clash,
    /// The allergens of its mark. Empty when it is only not checked.
    pub clash_allergens: Vec<Allergen>,
    /// Its mark in words, with the names.
    pub clash_label: Option<String>,
    pub variations: Vec<Variation>,
    pub components: Vec<Component>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct DailyMenuTile {
    pub id: String,
    pub name: String,
    pub full: i64,
    pub half: i64,
    pub dishes: Vec<MenuDishTile>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct MenuView {
    pub categories: Vec<MenuCategory>,
    /// The ones marked as usual.
    pub usual: Vec<ArticleTile>,
    pub menus: Vec<DailyMenuTile>,
}

impl MenuView {
    pub(crate) fn new(value: source::MenuView, words: Words) -> Self {
        Self {
            usual: value
                .usual
                .into_iter()
                .map(|tile| ArticleTile::new(tile, words))
                .collect(),
            categories: value
                .categories
                .into_iter()
                .map(|category| MenuCategory {
                    name: category.name,
                    articles: category
                        .articles
                        .into_iter()
                        .map(|tile| ArticleTile::new(tile, words))
                        .collect(),
                })
                .collect(),
            menus: value
                .menus
                .into_iter()
                .map(|menu| DailyMenuTile {
                    id: text(menu.id.0),
                    name: menu.name,
                    full: menu.full.0,
                    half: menu.half.0,
                    dishes: menu
                        .dishes
                        .into_iter()
                        .map(|dish| MenuDishTile {
                            article: text(dish.article.0),
                            name: dish.name,
                            course: dish.course.into(),
                            supplement: dish.supplement.0,
                            availability: dish.availability.into(),
                            clash: dish.clash.into(),
                            clash_label: words(dish.clash, &dish.marks),
                            clash_allergens: allergies(dish.marks.all()),
                            variations: dish.variations.into_iter().map(Into::into).collect(),
                            components: dish.components.into_iter().map(Into::into).collect(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BillLineView {
    pub unit: String,
    pub name: String,
    pub price: Option<i64>,
    pub shares: u32,
    pub shares_paid: u32,
    pub paid: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PaymentView {
    pub id: String,
    pub amount: i64,
    pub at: i64,
    pub parts: Option<u32>,
    pub can_undo: bool,
    pub names: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BillRowView {
    pub units: Vec<String>,
    pub name: String,
    pub price: Option<i64>,
    pub shares: u32,
    pub shares_paid: u32,
    pub total: Option<i64>,
    pub paid: i64,
    pub special: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct EqualSplit {
    pub people: Option<u32>,
    pub fewer: u32,
    pub more: u32,
    pub due: i64,
    pub parts: Vec<i64>,
}

impl From<source::EqualSplit> for EqualSplit {
    fn from(value: source::EqualSplit) -> Self {
        Self {
            people: value.people,
            fewer: value.fewer,
            more: value.more,
            due: value.due.0,
            parts: value.parts.into_iter().map(|part| part.0).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct UnservedItem {
    pub count: u32,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct BillView {
    pub sitting: String,
    pub lines: Vec<BillLineView>,
    pub total: i64,
    pub paid: i64,
    pub due: i64,
    pub payments: Vec<PaymentView>,
    pub unpriced: Option<String>,
    pub can_close: bool,
    pub rows: Vec<BillRowView>,
    pub table: Option<String>,
    pub table_name: String,
    pub people: Option<u32>,
    pub items_paid: i64,
    pub equal_paid: u32,
    pub unserved: Vec<UnservedItem>,
    pub closed: bool,
    pub can_reopen: bool,
    pub unsent: bool,
    pub only_equal: bool,
}

impl From<source::BillView> for BillView {
    fn from(value: source::BillView) -> Self {
        Self {
            sitting: text(value.sitting.0),
            lines: value
                .lines
                .into_iter()
                .map(|line| BillLineView {
                    unit: text(line.unit.0),
                    name: line.name,
                    price: line.price.map(|price| price.0),
                    shares: line.shares,
                    shares_paid: line.shares_paid,
                    paid: line.paid.0,
                })
                .collect(),
            total: value.total.0,
            paid: value.paid.0,
            due: value.due.0,
            payments: value
                .payments
                .into_iter()
                .map(|payment| PaymentView {
                    id: text(payment.id.0),
                    amount: payment.amount.0,
                    at: payment.at.0,
                    parts: payment.parts,
                    can_undo: payment.can_undo,
                    names: payment.names,
                })
                .collect(),
            unpriced: value.unpriced.map(|unit| text(unit.0)),
            can_close: value.can_close,
            rows: value
                .rows
                .into_iter()
                .map(|row| BillRowView {
                    units: row.units.into_iter().map(|unit| text(unit.0)).collect(),
                    name: row.name,
                    price: row.price.map(|price| price.0),
                    shares: row.shares,
                    shares_paid: row.shares_paid,
                    total: row.total.map(|total| total.0),
                    paid: row.paid.0,
                    special: row.special,
                })
                .collect(),
            table: value.table.map(|table| text(table.0)),
            table_name: value.table_name,
            people: value.people,
            items_paid: value.items_paid.0,
            equal_paid: value.equal_paid,
            unserved: value
                .unserved
                .into_iter()
                .map(|(count, name)| UnservedItem { count, name })
                .collect(),
            closed: value.closed,
            can_reopen: value.can_reopen,
            unsent: value.unsent,
            only_equal: value.only_equal,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct StationItem {
    pub sitting: String,
    pub table: String,
    pub table_name: String,
    pub unit: String,
    pub name: String,
    pub choices: Vec<String>,
    pub removed: Vec<String>,
    pub note: String,
    pub state: UnitState,
    pub next: Option<UnitState>,
    pub out_at: Option<i64>,
    pub allergies: Vec<Allergen>,
    pub send: SendState,
}

pub(crate) fn station_items(list: Vec<source::StationItem>) -> Vec<StationItem> {
    list.into_iter()
        .map(|item| StationItem {
            sitting: text(item.sitting.0),
            table: text(item.table.0),
            table_name: item.table_name,
            unit: text(item.unit.0),
            name: item.name,
            choices: item.choices,
            removed: item.removed,
            note: item.note,
            state: item.state.into(),
            next: item.next.map(Into::into),
            out_at: item.out_at.map(|at| at.0),
            allergies: allergies(item.allergies),
            send: item.send.into(),
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct StationView {
    pub station: Station,
    pub queue: Vec<StationItem>,
    pub waiting: Vec<StationItem>,
    pub notices: Vec<NoticeView>,
    pub tickets: Vec<StationTicket>,
    pub ready: Vec<StationTicket>,
    pub upcoming: Vec<StationTicket>,
    pub alerts: Vec<StationAlert>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ServeItem {
    pub sitting: String,
    pub table: String,
    pub table_name: String,
    pub unit: String,
    pub name: String,
    pub station: Station,
    pub out_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ServeView {
    pub items: Vec<ServeItem>,
}

impl From<source::ServeView> for ServeView {
    fn from(value: source::ServeView) -> Self {
        Self {
            items: value
                .items
                .into_iter()
                .map(|item| ServeItem {
                    sitting: text(item.sitting.0),
                    table: text(item.table.0),
                    table_name: item.table_name,
                    unit: text(item.unit.0),
                    name: item.name,
                    station: item.station.into(),
                    out_at: item.out_at.map(|at| at.0),
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SoldOutItem {
    pub article: String,
    pub name: String,
    pub category: String,
    pub station: Station,
    pub availability: Availability,
    /// How much is left, in words, unless there is plenty.
    pub label: Option<String>,
    /// Says which tables still wait for it.
    pub warning: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct SoldOutView {
    pub items: Vec<SoldOutItem>,
}
