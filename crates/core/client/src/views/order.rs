//! The waiter's screens: a table, the menu, the order being written and the bill.

use std::collections::BTreeMap;

use domain::{
    Allergen, ArticleId, Availability, Cents, Clash, Command, Course, MenuCourse, MenuId, MenuPick,
    PaymentId, SectionId, Sitting, SittingId, Split, StaffId, Station, TableId, Timestamp,
    UNDO_MARCH_MILLIS, Unit, UnitId, UnitState, menu_price,
};

use super::{Look, NoticeView, SendState};
use crate::{Draft, DraftItem, DraftLine};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableView {
    pub id: TableId,
    pub name: String,
    /// `None` while the table is free.
    pub sitting: Option<SittingId>,
    pub allergies: Vec<Allergen>,
    /// What goes out at once, as drinks.
    pub now: Vec<UnitView>,
    /// In the order they go out.
    pub sections: Vec<SectionView>,
    pub notices: Vec<NoticeView>,
    pub total: Cents,
    pub due: Cents,
    pub send: SendState,
    pub can_close: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionView {
    pub id: SectionId,
    pub course: Course,
    pub marched: bool,
    pub can_march: bool,
    pub can_undo: bool,
    pub send: SendState,
    pub units: Vec<UnitView>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitView {
    pub unit: UnitId,
    pub sitting: SittingId,
    pub name: String,
    /// `None` for a special order without a price yet, and for the dishes of
    /// a menu, whose price is on the bill.
    pub price: Option<Cents>,
    pub station: Station,
    pub choices: Vec<String>,
    pub removed: Vec<String>,
    pub note: String,
    pub state: UnitState,
    pub send: SendState,
    pub staff: Option<StaffId>,
    /// The name of its daily menu.
    pub menu: Option<String>,
    pub clash: Clash,
    pub can_cancel: bool,
    pub can_serve: bool,
    pub can_price: bool,
}

/// `None` if there is no such table.
pub fn table(look: &Look, table: TableId) -> Option<TableView> {
    let found = look.state.tables.get(&table)?;
    let sitting = look
        .state
        .occupied
        .get(&table)
        .and_then(|id| look.state.sitting(*id));
    let mut view = TableView {
        id: table,
        name: found.name.clone(),
        sitting: None,
        allergies: Vec::new(),
        now: Vec::new(),
        sections: Vec::new(),
        notices: Vec::new(),
        total: Cents(0),
        due: Cents(0),
        send: SendState::Sent,
        can_close: false,
    };
    let Some(sitting) = sitting else {
        return Some(view);
    };
    view.sitting = Some(sitting.id);
    view.allergies = sitting.allergies.iter().copied().collect();
    let mut by_section: BTreeMap<Option<SectionId>, Vec<UnitView>> = BTreeMap::new();
    let mut units: Vec<&Unit> = sitting
        .units
        .values()
        .filter(|unit| unit.state != UnitState::Cancelled)
        .collect();
    units.sort_by_key(|unit| (unit.taken_at, unit.id));
    for unit in units {
        let section = unit
            .section
            .map(|id| sitting.section(id).map_or(id, |found| found.id));
        by_section.entry(section).or_default().push(unit_view(
            look,
            sitting,
            unit,
            &view.allergies,
        ));
    }
    view.now = by_section.remove(&None).unwrap_or_default();
    for section in &sitting.sections {
        let units = by_section.remove(&Some(section.id)).unwrap_or_default();
        let can_undo = section.march.as_ref().is_some_and(|march| {
            look.now.millis_since(march.taken_at) <= UNDO_MARCH_MILLIS
                && look.allowed(Command::UndoMarch {
                    sitting: sitting.id,
                    section: section.id,
                    march: march.command,
                })
        });
        view.sections.push(SectionView {
            id: section.id,
            course: section.course,
            marched: section.march.is_some(),
            can_march: sitting.is_waiting(section.id)
                && look.allowed(Command::March {
                    sitting: sitting.id,
                    section: section.id,
                }),
            can_undo,
            send: worst(&units).max(look.section_send(section.id)),
            units,
        });
    }
    view.send = view
        .sections
        .iter()
        .map(|section| section.send)
        .fold(worst(&view.now), SendState::max)
        .max(look.sitting_send(sitting.id));
    view.notices = look
        .state
        .notices
        .iter()
        .filter(|notice| notice.sitting == sitting.id && look.mine(notice))
        .map(|notice| look.notice(notice))
        .collect();
    let bill = domain::bill(look.state, sitting.id);
    view.total = bill.total;
    view.due = bill.due;
    view.can_close = look.allowed(Command::CloseSitting {
        sitting: sitting.id,
    });
    Some(view)
}

fn worst(units: &[UnitView]) -> SendState {
    units
        .iter()
        .map(|unit| unit.send)
        .max()
        .unwrap_or(SendState::Sent)
}

fn unit_view(look: &Look, sitting: &Sitting, unit: &Unit, allergies: &[Allergen]) -> UnitView {
    let removed: Vec<_> = unit.removed.iter().map(|component| component.id).collect();
    let id = (sitting.id, unit.id);
    UnitView {
        unit: unit.id,
        sitting: sitting.id,
        name: unit.name.clone(),
        price: if unit.menu.is_some() {
            None
        } else {
            unit.price
        },
        station: unit.station,
        choices: unit.choices.clone(),
        removed: unit
            .removed
            .iter()
            .map(|component| component.name.clone())
            .collect(),
        note: unit.note.clone(),
        state: unit.state,
        send: look.send(unit.id),
        staff: unit.staff,
        menu: unit.menu.as_ref().map(|menu| menu.name.clone()),
        clash: look.clash(unit.article, &removed, allergies),
        can_cancel: look.allowed(Command::CancelUnit {
            sitting: id.0,
            unit: id.1,
        }),
        can_serve: unit.state == UnitState::Ready,
        can_price: unit.article.is_none() && unit.price.is_none(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftView {
    pub table: TableId,
    pub lines: Vec<DraftLineView>,
    pub total: Cents,
    pub allergies: Vec<Allergen>,
    /// Lines that clash with the allergies.
    pub clashes: usize,
    pub can_send: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftLineView {
    pub unit: UnitId,
    pub name: String,
    /// For a menu, the whole menu on its first dish and `None` on the rest.
    pub price: Option<Cents>,
    /// `None` is "now".
    pub course: Option<Course>,
    pub note: String,
    pub choices: Vec<String>,
    pub removed: Vec<String>,
    /// The first dish of the menu it belongs to.
    pub menu: Option<UnitId>,
    pub clash: Clash,
    pub sold_out: bool,
}

pub fn draft(look: &Look, table: TableId) -> DraftView {
    let empty = Draft::default();
    let draft = look.drafts.get(&table).unwrap_or(&empty);
    let allergies = draft_allergies(look, table, draft);
    let groups = menu_groups(look, draft);
    let lines: Vec<_> = draft
        .lines
        .iter()
        .map(|line| line_view(look, line, &allergies, &groups))
        .collect();
    let total = Cents(
        lines
            .iter()
            .filter_map(|line| line.price)
            .map(|price| price.0)
            .sum(),
    );
    DraftView {
        table,
        clashes: lines
            .iter()
            .filter(|line| line.clash != Clash::None)
            .count(),
        can_send: !lines.is_empty() && lines.iter().all(|line| !line.sold_out),
        lines,
        total,
        allergies,
    }
}

fn draft_allergies(look: &Look, table: TableId, draft: &Draft) -> Vec<Allergen> {
    draft.allergies.clone().unwrap_or_else(|| {
        look.state
            .occupied
            .get(&table)
            .and_then(|id| look.state.sitting(*id))
            .map(|found| found.allergies.iter().copied().collect())
            .unwrap_or_default()
    })
}

/// The price of every menu in a draft, under its first dish. The supplements
/// of the options chosen count as the server counts them.
fn menu_groups(look: &Look, draft: &Draft) -> BTreeMap<UnitId, Cents> {
    let mut picks: BTreeMap<UnitId, (MenuId, Vec<MenuPick>, i64)> = BTreeMap::new();
    for line in &draft.lines {
        if let DraftItem::MenuDish {
            menu,
            group,
            article,
            choices,
            ..
        } = &line.item
        {
            let options = look
                .state
                .articles
                .get(article)
                .map_or(0, |found| found.supplement(choices).0);
            let entry = picks.entry(*group).or_insert((*menu, Vec::new(), 0));
            entry.1.push(MenuPick { article: *article });
            entry.2 = entry.2.saturating_add(options);
        }
    }
    picks
        .into_iter()
        .filter_map(|(group, (menu, picks, options))| {
            let menu = look.state.menus.get(&menu)?;
            Some((
                group,
                Cents(menu_price(menu, &picks).0.saturating_add(options)),
            ))
        })
        .collect()
}

fn line_view(
    look: &Look,
    line: &DraftLine,
    allergies: &[Allergen],
    groups: &BTreeMap<UnitId, Cents>,
) -> DraftLineView {
    let (article, choices, removed) = match &line.item {
        DraftItem::Article {
            article,
            choices,
            removed,
        }
        | DraftItem::MenuDish {
            article,
            choices,
            removed,
            ..
        } => (Some(*article), choices.clone(), removed.clone()),
        DraftItem::Special { .. } => (None, Vec::new(), Vec::new()),
    };
    let found = article.and_then(|id| look.state.articles.get(&id));
    let (name, price, menu) = match &line.item {
        DraftItem::Article { .. } => (
            found.map(|a| a.name.clone()).unwrap_or_default(),
            found.map(|a| Cents(a.price.0.saturating_add(a.supplement(&choices).0))),
            None,
        ),
        DraftItem::Special { text, price, .. } => (text.clone(), *price, None),
        DraftItem::MenuDish { group, .. } => (
            found.map(|a| a.name.clone()).unwrap_or_default(),
            if *group == line.unit {
                groups.get(group).copied()
            } else {
                None
            },
            Some(*group),
        ),
    };
    DraftLineView {
        unit: line.unit,
        name,
        price,
        course: line.course,
        note: line.note.clone(),
        removed: found.map_or_else(Vec::new, |a| {
            a.components
                .iter()
                .filter(|component| removed.contains(&component.id))
                .map(|component| component.name.clone())
                .collect()
        }),
        choices,
        menu,
        clash: look.clash(article, &removed, allergies),
        sold_out: article.is_some_and(|id| look.state.is_sold_out(id) || found.is_none()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewView {
    pub table: TableId,
    /// "Now" first, then the courses in the order they go out.
    pub sections: Vec<ReviewSection>,
    pub total: Cents,
    pub allergies: Vec<Allergen>,
    pub clashes: usize,
    pub can_send: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewSection {
    pub course: Option<Course>,
    pub lines: Vec<DraftLineView>,
}

/// The order before it is sent, grouped as it will go out.
pub fn review(look: &Look, table: TableId) -> ReviewView {
    let view = draft(look, table);
    let mut sections: BTreeMap<Option<Course>, Vec<DraftLineView>> = BTreeMap::new();
    for line in view.lines {
        sections.entry(line.course).or_default().push(line);
    }
    ReviewView {
        table,
        sections: sections
            .into_iter()
            .map(|(course, lines)| ReviewSection { course, lines })
            .collect(),
        total: view.total,
        allergies: view.allergies,
        clashes: view.clashes,
        can_send: view.can_send,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuView {
    /// In alphabetical order, articles in their place.
    pub categories: Vec<MenuCategory>,
    pub menus: Vec<DailyMenuTile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuCategory {
    pub name: String,
    pub articles: Vec<ArticleTile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArticleTile {
    pub id: ArticleId,
    pub name: String,
    pub price: Cents,
    pub station: Station,
    pub course: Option<Course>,
    pub availability: Availability,
    pub clash: Clash,
    /// Some option has to be chosen before ordering it.
    pub needs_choice: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DailyMenuTile {
    pub id: MenuId,
    pub name: String,
    pub full: Cents,
    pub half: Cents,
    pub dishes: Vec<MenuDishTile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuDishTile {
    pub article: ArticleId,
    pub name: String,
    pub course: MenuCourse,
    pub supplement: Cents,
    pub availability: Availability,
    pub clash: Clash,
}

pub(crate) fn availability(look: &Look, article: ArticleId) -> Availability {
    match look.state.stock.get(&article) {
        None => Availability::Available,
        Some(0) => Availability::SoldOut,
        Some(left) => Availability::Left(*left),
    }
}

/// The menu for a table, with what clashes with its allergies.
pub fn menu(look: &Look, table: TableId) -> MenuView {
    let empty = Draft::default();
    let allergies = draft_allergies(look, table, look.drafts.get(&table).unwrap_or(&empty));
    let mut categories: BTreeMap<&str, Vec<&domain::Article>> = BTreeMap::new();
    for article in look.state.articles.values() {
        categories
            .entry(article.category.as_str())
            .or_default()
            .push(article);
    }
    let categories = categories
        .into_iter()
        .map(|(name, mut articles)| {
            articles.sort_by_key(|article| (article.position, article.id));
            MenuCategory {
                name: name.to_owned(),
                articles: articles
                    .into_iter()
                    .map(|article| ArticleTile {
                        id: article.id,
                        name: article.name.clone(),
                        price: article.price,
                        station: article.station,
                        course: article.course,
                        availability: availability(look, article.id),
                        clash: look.clash(Some(article.id), &[], &allergies),
                        needs_choice: article.variations.iter().any(|v| v.required),
                    })
                    .collect(),
            }
        })
        .collect();
    let menus = look
        .state
        .menus
        .values()
        .map(|menu| DailyMenuTile {
            id: menu.id,
            name: menu.name.clone(),
            full: menu.full,
            half: menu.half,
            dishes: menu
                .dishes
                .iter()
                .map(|dish| MenuDishTile {
                    article: dish.article,
                    name: look
                        .state
                        .articles
                        .get(&dish.article)
                        .map(|article| article.name.clone())
                        .unwrap_or_default(),
                    course: dish.course,
                    supplement: dish.supplement,
                    availability: availability(look, dish.article),
                    clash: look.clash(Some(dish.article), &[], &allergies),
                })
                .collect(),
        })
        .collect();
    MenuView { categories, menus }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BillView {
    pub sitting: SittingId,
    pub lines: Vec<BillLineView>,
    pub total: Cents,
    pub paid: Cents,
    pub due: Cents,
    pub payments: Vec<PaymentView>,
    /// A special order that needs a price before anything is charged.
    pub unpriced: Option<UnitId>,
    pub can_close: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BillLineView {
    pub unit: UnitId,
    pub name: String,
    pub price: Option<Cents>,
    pub shares: u32,
    pub shares_paid: u32,
    pub paid: Cents,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaymentView {
    pub id: PaymentId,
    pub amount: Cents,
    pub at: Timestamp,
    /// The equal parts it was one of, or `None` when it paid items.
    pub parts: Option<u32>,
    pub can_undo: bool,
}

pub fn bill(look: &Look, sitting: SittingId) -> BillView {
    let shown = domain::bill(look.state, sitting);
    let found = look.state.sitting(sitting);
    let mut payments: Vec<_> = found
        .into_iter()
        .flat_map(|found| found.payments.values())
        .map(|payment| PaymentView {
            id: payment.id,
            amount: payment.amount,
            at: payment.at,
            parts: match payment.split {
                Split::Equal { parts } => Some(parts),
                Split::Items(_) => None,
            },
            can_undo: look.allowed(Command::UndoPayment {
                sitting,
                payment: payment.id,
            }),
        })
        .collect();
    payments.sort_by_key(|payment| (payment.at, payment.id));
    BillView {
        sitting,
        unpriced: shown.unpriced(),
        lines: shown
            .lines
            .iter()
            .map(|line| BillLineView {
                unit: line.unit,
                name: line.name.clone(),
                price: line.price,
                shares: line.shares,
                shares_paid: line.shares_paid,
                paid: line.paid,
            })
            .collect(),
        total: shown.total,
        paid: shown.paid,
        due: shown.due,
        payments,
        can_close: look.allowed(Command::CloseSitting { sitting }),
    }
}
