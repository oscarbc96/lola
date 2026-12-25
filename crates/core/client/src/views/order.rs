//! The waiter's screens: a table, the menu, the order being written and the bill.

use std::collections::{BTreeMap, BTreeSet};

use domain::{
    Allergen, AllergenInfo, ArticleId, Availability, Cents, Clash, Command, CommandEnvelope,
    CommandId, Component, Course, MenuCourse, MenuId, MenuPick, PaymentId, Presence, Release,
    SectionId, SeenAllergy, Sitting, SittingId, Split, StaffId, Station, TableId, Timestamp,
    UNDO_MARCH_MILLIS, Unit, UnitId, UnitState, Variation, allergens, decide, menu_price,
    options_may_hold,
};

use super::{Look, Marks, NoticeView, SendState};
use crate::{Draft, DraftItem, DraftLine};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableView {
    pub id: TableId,
    pub name: String,
    /// `None` while the table is free.
    pub sitting: Option<SittingId>,
    pub allergies: Vec<Allergen>,
    /// What a sheet opened now shows.
    pub shown_allergies: ShownAllergies,
    /// What goes out at once, as drinks.
    pub now: Vec<UnitView>,
    /// In the order they go out.
    pub sections: Vec<SectionView>,
    pub notices: Vec<NoticeView>,
    pub total: Cents,
    pub due: Cents,
    pub send: SendState,
    pub can_close: bool,
    /// The drinks last sent, to ask for them again.
    pub last_round: Vec<RoundLine>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundLine {
    pub name: String,
    pub count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionView {
    pub id: SectionId,
    pub course: Course,
    pub marched: bool,
    /// Not while an order of the table has not reached the server.
    pub can_march: bool,
    pub can_undo: bool,
    /// It has gone out: nothing can be moved there to wait.
    pub gone: bool,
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
    /// Which of the table's menus it belongs to, counting from one.
    pub menu_person: Option<u32>,
    pub can_cancel: bool,
    /// Somebody is already making it, or has: cancelling is hard to undo.
    pub confirm_cancel: bool,
    pub can_move: bool,
    /// Where it can go to wait, besides a new section.
    pub targets: Vec<MoveTarget>,
    /// The last section already out: moving a waiting unit there sends it at
    /// once. `None` if it is not waiting or nothing has gone out.
    pub send_now: Option<SectionId>,
    /// Which allergies of the table `clash` is about.
    pub marks: Marks,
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
        shown_allergies: ShownAllergies::default(),
        now: Vec::new(),
        sections: Vec::new(),
        notices: Vec::new(),
        total: Cents(0),
        due: Cents(0),
        send: SendState::Sent,
        can_close: false,
        last_round: Vec::new(),
    };
    let Some(sitting) = sitting else {
        return Some(view);
    };
    view.sitting = Some(sitting.id);
    let empty = Draft::default();
    let draft = look.drafts.get(&table).unwrap_or(&empty);
    view.allergies = order_allergies(draft, Some(sitting));
    view.shown_allergies = shown_allergies(draft, Some(sitting));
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
                && !look.order_pending(sitting.id)
                && look.allowed(Command::March {
                    sitting: sitting.id,
                    section: section.id,
                }),
            can_undo,
            gone: !takes_waiting(sitting, section.id),
            send: worst(&units).max(look.section_send(section.id)),
            units,
        });
    }
    for unit in last_round(look, sitting) {
        match view
            .last_round
            .iter_mut()
            .find(|line| line.name == unit.name)
        {
            Some(line) => line.count += 1,
            None => view.last_round.push(RoundLine {
                name: unit.name.clone(),
                count: 1,
            }),
        }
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

/// The drinks of the last order that had any and can be had again. Menu drinks
/// are part of their menu.
pub(crate) fn last_round<'a>(look: &Look, sitting: &'a Sitting) -> Vec<&'a Unit> {
    let mut drinks: Vec<&Unit> = sitting
        .units
        .values()
        .filter(|unit| {
            unit.station == Station::Bar
                && unit.menu.is_none()
                && unit.state != UnitState::Cancelled
                && unit.article.is_some_and(|id| {
                    look.state.articles.contains_key(&id) && !look.state.is_sold_out(id)
                })
        })
        .collect();
    let latest = drinks.iter().map(|unit| unit.taken_at).max();
    drinks.retain(|unit| Some(unit.taken_at) == latest);
    drinks.sort_by_key(|unit| unit.id);
    drinks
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
    let (clash, marks) = look.clash(unit.article, Some(&unit.choices), &removed, allergies);
    let can_move = unit.state != UnitState::Served
        && !sitting.is_paid(unit.id)
        && look.allowed(Command::MoveUnit {
            sitting: id.0,
            unit: id.1,
            section: unit.section,
        });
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
        clash,
        marks,
        menu_person: menu_person(sitting, unit),
        can_cancel: look.allowed(Command::CancelUnit {
            sitting: id.0,
            unit: id.1,
        }),
        confirm_cancel: matches!(unit.state, UnitState::Preparing | UnitState::Ready),
        can_move,
        targets: if can_move {
            targets(sitting, unit)
        } else {
            Vec::new()
        },
        send_now: (can_move && unit.state == UnitState::Waiting)
            .then(|| last_gone(sitting))
            .flatten(),
        can_serve: unit.state == UnitState::Ready,
        can_price: unit.article.is_none() && unit.price.is_none(),
    }
}

/// A section a unit can be moved to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveTarget {
    /// `None` for one the order does not have yet.
    pub section: Option<SectionId>,
    pub course: Course,
}

/// Whether what is moved there waits: something in it waits, or nothing is in
/// it yet.
fn takes_waiting(sitting: &Sitting, section: SectionId) -> bool {
    sitting.is_waiting(section) || sitting.section_units(section).next().is_none()
}

fn last_gone(sitting: &Sitting) -> Option<SectionId> {
    sitting
        .sections
        .iter()
        .rev()
        .find(|section| !takes_waiting(sitting, section.id))
        .map(|section| section.id)
}

/// Every section but its own that takes what waits, and the desserts even if
/// the order has none.
fn targets(sitting: &Sitting, unit: &Unit) -> Vec<MoveTarget> {
    let here = unit
        .section
        .map(|id| sitting.section(id).map_or(id, |found| found.id));
    let mut targets: Vec<_> = sitting
        .sections
        .iter()
        .filter(|section| Some(section.id) != here && takes_waiting(sitting, section.id))
        .map(|section| MoveTarget {
            section: Some(section.id),
            course: section.course,
        })
        .collect();
    let desserts = |section: &domain::Section| section.course == Course::Desserts;
    if !sitting.sections.iter().any(desserts) {
        targets.push(MoveTarget {
            section: None,
            course: Course::Desserts,
        });
    }
    targets
}

fn menu_person(sitting: &Sitting, unit: &Unit) -> Option<u32> {
    let group = unit.menu.as_ref()?.group;
    let groups: BTreeSet<(Timestamp, UnitId)> = sitting
        .units
        .values()
        .filter(|other| other.state != UnitState::Cancelled)
        .filter_map(|other| Some((other.taken_at, other.menu.as_ref()?.group)))
        .collect();
    let before = groups.iter().take_while(|(_, found)| *found != group);
    u32::try_from(before.count() + 1).ok()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DraftView {
    pub table: TableId,
    pub lines: Vec<DraftLineView>,
    pub total: Cents,
    pub allergies: Vec<Allergen>,
    /// What a sheet opened now shows.
    pub shown_allergies: ShownAllergies,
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
    /// Which allergies of the table `clash` is about.
    pub marks: Marks,
    pub sold_out: bool,
    /// `None` for a special order.
    pub article: Option<ArticleId>,
    /// Only what the bar makes can go out with no section.
    pub station: Station,
    /// On the line that carries the price of a menu: whether it is half a menu.
    pub half: Option<bool>,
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
        shown_allergies: shown_allergies(draft, table_sitting(look, table)),
    }
}

fn draft_allergies(look: &Look, table: TableId, draft: &Draft) -> Vec<Allergen> {
    order_allergies(draft, table_sitting(look, table))
}

fn table_sitting<'a>(look: &Look<'a>, table: TableId) -> Option<&'a Sitting> {
    let sitting = look.state.occupied.get(&table)?;
    look.state.sitting(*sitting)
}

/// The allergies and the note a sheet shows. It gives them back when it is
/// saved: what it did not show is never taken away.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShownAllergies {
    pub allergies: Vec<SeenAllergy>,
    pub note: String,
}

fn shown_allergies(draft: &Draft, sitting: Option<&Sitting>) -> ShownAllergies {
    let there = table_note(sitting);
    let note = draft.allergy_note.as_ref();
    ShownAllergies {
        allergies: order_allergies(draft, sitting)
            .into_iter()
            .map(|allergen| SeenAllergy {
                allergen,
                added_by: sitting
                    .and_then(|found| found.allergy_marks.get(&allergen))
                    .copied(),
            })
            .collect(),
        note: note.map_or(there, |note| note.over(there)).to_owned(),
    }
}

pub(crate) fn table_note(sitting: Option<&Sitting>) -> &str {
    sitting.map_or("", |found| found.allergy_note.as_str())
}

/// What was marked on this device and what the table has: neither list ever
/// hides an allergy of the other.
pub(crate) fn order_allergies(draft: &Draft, sitting: Option<&Sitting>) -> Vec<Allergen> {
    let there = sitting.into_iter().flat_map(|found| &found.allergies);
    both_allergies(draft.allergies.as_deref(), there.copied())
}

pub(crate) fn both_allergies(
    some: Option<&[Allergen]>,
    more: impl IntoIterator<Item = Allergen>,
) -> Vec<Allergen> {
    let some = some.unwrap_or_default().iter().copied();
    let both: BTreeSet<Allergen> = some.chain(more).collect();
    both.into_iter().collect()
}

/// The price of every menu in a draft, under its first dish. The supplements
/// of the options chosen count as the server counts them.
fn menu_groups(look: &Look, draft: &Draft) -> BTreeMap<UnitId, (Cents, bool)> {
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
            let mains = picks
                .iter()
                .filter(|pick| {
                    menu.dishes.iter().any(|dish| {
                        dish.article == pick.article
                            && matches!(dish.course, MenuCourse::Starter | MenuCourse::Main)
                    })
                })
                .count();
            let price = Cents(menu_price(menu, &picks).0.saturating_add(options));
            Some((group, (price, mains < 2)))
        })
        .collect()
}

fn line_view(
    look: &Look,
    line: &DraftLine,
    allergies: &[Allergen],
    groups: &BTreeMap<UnitId, (Cents, bool)>,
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
                groups.get(group).map(|(price, _)| *price)
            } else {
                None
            },
            Some(*group),
        ),
    };
    let (clash, marks) = look.clash(article, Some(&choices), &removed, allergies);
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
        clash,
        marks,
        sold_out: article.is_some_and(|id| look.state.is_sold_out(id) || found.is_none()),
        article,
        station: match &line.item {
            DraftItem::Special { station, .. } => *station,
            _ => found.map_or(Station::Kitchen, |a| a.station),
        },
        half: groups.get(&line.unit).map(|(_, half)| *half),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewView {
    pub table: TableId,
    /// "Now" first, then the courses in the order they go out.
    pub sections: Vec<ReviewSection>,
    pub total: Cents,
    pub allergies: Vec<Allergen>,
    /// What a sheet opened now shows.
    pub shown_allergies: ShownAllergies,
    pub clashes: usize,
    pub can_send: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReviewSection {
    pub course: Option<Course>,
    pub lines: Vec<DraftLineView>,
    /// Sending without holding anything sends it out at once.
    pub goes_out: bool,
}

/// The order before it is sent, grouped as it will go out.
pub fn review(look: &Look, table: TableId) -> ReviewView {
    let view = draft(look, table);
    let mut sections: BTreeMap<Option<Course>, Vec<DraftLineView>> = BTreeMap::new();
    for line in view.lines {
        sections.entry(line.course).or_default().push(line);
    }
    let out = goes_out(look, table);
    ReviewView {
        table,
        sections: sections
            .into_iter()
            .map(|(course, lines)| ReviewSection {
                course,
                goes_out: course.is_none() || out.contains(&course),
                lines,
            })
            .collect(),
        total: view.total,
        allergies: view.allergies,
        shown_allergies: view.shown_allergies,
        clashes: view.clashes,
        can_send: view.can_send,
    }
}

/// The courses of the draft that would not wait if it were sent now.
fn goes_out(look: &Look, table: TableId) -> BTreeSet<Option<Course>> {
    let none = BTreeSet::new();
    let (Some(draft), Some(device)) = (look.drafts.get(&table), look.session.device) else {
        return none;
    };
    let Some(command) = crate::act::order(look.state, table, draft, Release::First, look.now)
    else {
        return none;
    };
    let envelope = CommandEnvelope {
        id: CommandId(uuid::Uuid::nil()),
        device,
        staff: look.staff(),
        taken_at: look.now,
        command,
    };
    let Ok(events) = decide(look.state, &envelope, look.now) else {
        return none;
    };
    let mut state = look.state.clone();
    for event in &events {
        state.evolve(event);
    }
    let out: BTreeSet<UnitId> = state
        .sittings
        .values()
        .flat_map(|sitting| sitting.units.values())
        .filter(|unit| unit.state != UnitState::Waiting)
        .map(|unit| unit.id)
        .collect();
    draft
        .lines
        .iter()
        .filter(|line| out.contains(&line.unit))
        .map(|line| line.course)
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuView {
    /// In alphabetical order, articles in their place.
    pub categories: Vec<MenuCategory>,
    /// The ones marked as usual, in the order of the categories.
    pub usual: Vec<ArticleTile>,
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
    /// The colour of its category.
    pub colour: u8,
    pub name: String,
    pub price: Cents,
    pub station: Station,
    pub course: Option<Course>,
    pub availability: Availability,
    pub clash: Clash,
    /// The allergens of its mark, with what its options may bring.
    pub marks: Marks,
    /// Some option has to be chosen before ordering it.
    pub needs_choice: bool,
    /// What it has, without removing or choosing anything. `None` if nobody
    /// checked.
    pub allergens: Option<Vec<(Allergen, Presence)>>,
    /// What some of its options have.
    pub option_allergens: Vec<Allergen>,
    pub variations: Vec<Variation>,
    pub components: Vec<Component>,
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
    /// The allergens of its mark, with what its options may bring.
    pub marks: Marks,
    pub variations: Vec<Variation>,
    pub components: Vec<Component>,
}

pub(crate) fn availability(look: &Look, article: ArticleId) -> Availability {
    match look.state.stock.get(&article) {
        None => Availability::Available,
        Some(0) => Availability::SoldOut,
        Some(left) => Availability::Left(*left),
    }
}

/// The articles by category, the categories in the order of their first article.
fn categories<'a>(look: &Look<'a>) -> Vec<(&'a str, Vec<&'a domain::Article>)> {
    let mut grouped: BTreeMap<&str, Vec<&domain::Article>> = BTreeMap::new();
    for article in look.state.articles.values() {
        grouped
            .entry(article.category.as_str())
            .or_default()
            .push(article);
    }
    let mut categories: Vec<_> = grouped.into_iter().collect();
    for (_, articles) in &mut categories {
        articles.sort_by_key(|article| (article.position, article.id));
    }
    categories.sort_by_key(|(name, articles)| (articles.first().map(|a| a.position), *name));
    categories
}

fn article_tile(
    look: &Look,
    colours: &BTreeMap<&str, u8>,
    article: &domain::Article,
    allergies: &[Allergen],
) -> ArticleTile {
    let (clash, marks) = look.clash(Some(article.id), None, &[], allergies);
    ArticleTile {
        colour: colours.get(article.category.as_str()).copied().unwrap_or(0),
        id: article.id,
        name: article.name.clone(),
        price: article.price,
        station: article.station,
        course: article.course,
        availability: availability(look, article.id),
        clash,
        marks,
        needs_choice: article.variations.iter().any(|v| v.required),
        option_allergens: options_may_hold(article, None).into_keys().collect(),
        allergens: match allergens(article, &[], &[]) {
            AllergenInfo::Known(found) => Some(found.into_iter().collect()),
            AllergenInfo::Unknown => None,
        },
        variations: article.variations.clone(),
        components: article.components.clone(),
    }
}

/// The articles whose name, or a word of it, starts with what was typed. Case
/// and accents do not count.
pub fn search(look: &Look, table: TableId, query: &str) -> Vec<ArticleTile> {
    let query = fold(query.trim());
    if query.is_empty() {
        return Vec::new();
    }
    let empty = Draft::default();
    let allergies = draft_allergies(look, table, look.drafts.get(&table).unwrap_or(&empty));
    let word = format!(" {query}");
    let colours = category_colours(look);
    categories(look)
        .into_iter()
        .flat_map(|(_, articles)| articles)
        .filter(|article| {
            let name = fold(&article.name);
            name.starts_with(&query) || name.contains(&word)
        })
        .map(|article| article_tile(look, &colours, article, &allergies))
        .collect()
}

/// Lower case without the marks of Catalan and Spanish; "l·l" reads "ll".
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| *c != '·')
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// The colour of every category, also of the ones from before colours were
/// kept.
pub fn category_colours<'a>(look: &Look<'a>) -> BTreeMap<&'a str, u8> {
    let kept = &look.state.category_colours;
    let new = domain::colour_categories(look.state.articles.values(), kept);
    let kept = kept.iter().map(|(name, &colour)| (name.as_str(), colour));
    kept.chain(new).collect()
}

/// The menu for a table, with what clashes with its allergies.
pub fn menu(look: &Look, table: TableId) -> MenuView {
    let empty = Draft::default();
    let allergies = draft_allergies(look, table, look.drafts.get(&table).unwrap_or(&empty));
    let colours = category_colours(look);
    let usual = categories(look)
        .into_iter()
        .flat_map(|(_, articles)| articles)
        .filter(|article| article.usual)
        .map(|article| article_tile(look, &colours, article, &allergies))
        .collect();
    let categories = categories(look)
        .into_iter()
        .map(|(name, articles)| MenuCategory {
            name: name.to_owned(),
            articles: articles
                .into_iter()
                .map(|article| article_tile(look, &colours, article, &allergies))
                .collect(),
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
                .map(|dish| {
                    let found = look.state.articles.get(&dish.article);
                    let (clash, marks) = look.clash(Some(dish.article), None, &[], &allergies);
                    MenuDishTile {
                        article: dish.article,
                        name: found.map(|a| a.name.clone()).unwrap_or_default(),
                        course: dish.course,
                        supplement: dish.supplement,
                        availability: availability(look, dish.article),
                        clash,
                        marks,
                        variations: found.map(|a| a.variations.clone()).unwrap_or_default(),
                        components: found.map(|a| a.components.clone()).unwrap_or_default(),
                    }
                })
                .collect(),
        })
        .collect();
    MenuView {
        categories,
        usual,
        menus,
    }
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
    /// The lines as the screen lists them.
    pub rows: Vec<BillRowView>,
    /// `None` for a sitting this device does not know.
    pub table: Option<TableId>,
    pub table_name: String,
    /// Among how many it is being split, once an equal part has been paid.
    pub people: Option<u32>,
    /// What payments by items have charged.
    pub items_paid: Cents,
    /// How many equal parts have been paid.
    pub equal_paid: u32,
    /// What is not on the table yet, by name.
    pub unserved: Vec<(u32, String)>,
    pub closed: bool,
    pub can_reopen: bool,
    /// This device has an order of the table written and not sent.
    pub unsent: bool,
    /// Money is due and no item left to pay costs anything.
    pub only_equal: bool,
}

/// Units that read the same, or one unit that was shared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BillRowView {
    pub units: Vec<UnitId>,
    pub name: String,
    /// Of each of the units.
    pub price: Option<Cents>,
    pub shares: u32,
    pub shares_paid: u32,
    /// Of all the units.
    pub total: Option<Cents>,
    /// What item payments have charged for them.
    pub paid: Cents,
    /// A special order whose price can still be changed.
    pub special: bool,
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
    /// The items it paid; empty for an equal part.
    pub names: Vec<String>,
}

/// Two digits of people.
const MAX_PARTS: u32 = 99;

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
            names: payment
                .units
                .iter()
                .filter_map(|(unit, _)| shown.lines.iter().find(|line| line.unit == *unit))
                .map(|line| line.name.clone())
                .collect(),
        })
        .collect();
    payments.sort_by_key(|payment| (payment.at, payment.id));
    let equal_paid = count_equal(&payments);
    let items_paid = payments
        .iter()
        .filter(|payment| payment.parts.is_none())
        .fold(0_i64, |sum, payment| sum.saturating_add(payment.amount.0));
    let mut unserved = BTreeMap::<&str, u32>::new();
    for unit in found.into_iter().flat_map(|found| found.units.values()) {
        if !matches!(unit.state, UnitState::Served | UnitState::Cancelled) {
            *unserved.entry(unit.name.as_str()).or_default() += 1;
        }
    }
    let table = found.map(|found| found.table);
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
        rows: rows(&shown.lines, found),
        table,
        table_name: table
            .and_then(|table| look.state.tables.get(&table))
            .map(|table| table.name.clone())
            .unwrap_or_default(),
        people: found.and_then(|found| found.people),
        items_paid: Cents(items_paid),
        equal_paid,
        unserved: unserved
            .into_iter()
            .map(|(name, count)| (count, name.to_owned()))
            .collect(),
        closed: found.is_some_and(|found| found.closed_at.is_some()),
        can_reopen: look.allowed(Command::ReopenSitting { sitting }),
        unsent: table
            .and_then(|table| look.drafts.get(&table))
            .is_some_and(|draft| !draft.lines.is_empty()),
        only_equal: shown.due.0 > 0
            && shown.lines.iter().all(|line| {
                line.shares_paid >= line.shares
                    || line.price.is_some_and(|price| price <= line.paid)
            }),
    }
}

/// Whole units of the same name and price go together, the paid ones apart.
fn rows(lines: &[domain::BillLine], sitting: Option<&Sitting>) -> Vec<BillRowView> {
    let mut rows: Vec<BillRowView> = Vec::new();
    for line in lines {
        let same = rows.iter_mut().find(|row| {
            (row.shares, line.shares) == (1, 1)
                && row.shares_paid == line.shares_paid
                && row.price == line.price
                && row.name == line.name
        });
        let special = sitting
            .and_then(|sitting| sitting.units.get(&line.unit))
            .is_some_and(|unit| unit.article.is_none() && unit.menu.is_none())
            && line.shares_paid == 0;
        match same {
            Some(row) => {
                row.units.push(line.unit);
                row.total = row
                    .total
                    .zip(line.price)
                    .map(|(a, b)| Cents(a.0.saturating_add(b.0)));
                row.paid = Cents(row.paid.0.saturating_add(line.paid.0));
                row.special &= special;
            }
            None => rows.push(BillRowView {
                units: vec![line.unit],
                name: line.name.clone(),
                price: line.price,
                shares: line.shares,
                shares_paid: line.shares_paid,
                total: line.price,
                paid: line.paid,
                special,
            }),
        }
    }
    rows
}

fn count_equal(payments: &[PaymentView]) -> u32 {
    let equal = payments.iter().filter(|payment| payment.parts.is_some());
    u32::try_from(equal.count()).unwrap_or(u32::MAX)
}

/// The equal parts as the screen paints them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EqualSplit {
    /// `None` while the field is empty or zero: nothing is charged.
    pub people: Option<u32>,
    /// What the − and + buttons type.
    pub fewer: u32,
    pub more: u32,
    pub due: Cents,
    /// Each part still to be paid: the first is what the next payment charges.
    pub parts: Vec<Cents>,
}

/// With `typed` `None`, the people it was split among, or two.
pub fn equal_split(look: &Look, sitting: SittingId, typed: Option<&str>) -> EqualSplit {
    let shown = bill(look, sitting);
    let people = match typed {
        None => Some(shown.people.unwrap_or(2)),
        Some(text) => text.parse().ok().filter(|people| *people > 0),
    }
    .map(|people: u32| people.min(MAX_PARTS));
    let parts = people.map_or_else(Vec::new, |people| {
        let left = people.saturating_sub(shown.equal_paid).max(1);
        domain::bill(look.state, sitting).equal_parts(left)
    });
    EqualSplit {
        people,
        fewer: people.map_or(1, |people| (people - 1).max(1)),
        more: people.map_or(1, |people| (people + 1).min(MAX_PARTS)),
        due: shown.due,
        parts,
    }
}

/// What a payment made now would charge, if it can be made.
pub fn quote(look: &Look, sitting: SittingId, split: &Split) -> Option<Cents> {
    let charge = domain::bill(look.state, sitting).charge(split);
    charge.ok().map(|charge| charge.amount)
}
