//! The kitchen and the bar: what to prepare, what to take out and what is left.

use domain::{
    Allergen, ArticleId, Availability, Cents, Clash, Course, NoticeId, NoticeKind, Sitting,
    SittingId, Station, TableId, TableKind, Timestamp, Unit, UnitId, UnitState,
};

use super::{Look, Marks, NoticeView, SendState, order::availability};
use crate::LinkState;

/// Spec section 6: an order this late shows when it was taken.
const LATE_MILLIS: i64 = 2 * 60 * 1_000;
/// Ready for this long, a ticket stands out.
const STALE_MINUTES: u32 = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationView {
    pub station: Station,
    /// To prepare, oldest first. The age of a marched unit counts from the march.
    pub queue: Vec<StationItem>,
    /// In grey: not to be prepared yet.
    pub waiting: Vec<StationItem>,
    pub notices: Vec<NoticeView>,
    /// Tables with something to prepare, the longest waiting first.
    pub tickets: Vec<StationTicket>,
    /// What is prepared and not yet taken to the table.
    pub ready: Vec<StationTicket>,
    /// Tables with nothing out yet, only waiting.
    pub upcoming: Vec<StationTicket>,
    /// The notices, with what they are about.
    pub alerts: Vec<StationAlert>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationTicket {
    pub sitting: SittingId,
    pub table: TableId,
    pub table_name: String,
    pub table_kind: TableKind,
    pub staff: Option<String>,
    /// Since the oldest of it went out.
    pub minutes: u32,
    pub allergies: Vec<Allergen>,
    /// Who or what else, in the words of the waiter.
    pub allergy_note: String,
    /// When it was taken, if it arrived late.
    pub late_taken_at: Option<Timestamp>,
    pub lines: Vec<StationLine>,
    /// In grey: not to be prepared yet.
    pub later: Vec<StationLine>,
    /// What "all prepared" marks as ready.
    pub finish: Vec<UnitId>,
    /// The course that was marched and nobody has started yet.
    pub marched: Option<Course>,
    /// The notices of cancelled lines nobody has seen yet.
    pub cancelled: Vec<NoticeId>,
    /// Ready for so long that it has to go out.
    pub stale: bool,
}

/// Equal units of one table, in the same state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationLine {
    pub units: Vec<UnitId>,
    pub name: String,
    pub choices: Vec<String>,
    pub removed: Vec<String>,
    pub note: String,
    pub state: UnitState,
    pub course: Option<Course>,
    pub send: SendState,
    /// How it goes with the allergies of the table; `None` if it has none.
    pub clash: Clash,
    pub marks: Marks,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationAlert {
    pub id: NoticeId,
    pub table_name: String,
    pub table_kind: TableKind,
    /// The units it is about.
    pub names: Vec<String>,
    pub kind: AlertKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AlertKind {
    Moved {
        from: Option<Course>,
        to: Option<Course>,
    },
    Cancelled,
    /// A march was undone: these have to wait again.
    Undone,
    Allergies {
        allergies: Vec<Allergen>,
    },
    /// Empty when it was taken away.
    AllergyNote {
        note: String,
    },
    Merged,
    Skipped,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationItem {
    pub sitting: SittingId,
    pub table: TableId,
    pub table_name: String,
    pub unit: UnitId,
    pub name: String,
    pub choices: Vec<String>,
    pub removed: Vec<String>,
    pub note: String,
    pub state: UnitState,
    /// What a tap does to it.
    pub next: Option<UnitState>,
    /// Since when it is to be prepared.
    pub out_at: Option<Timestamp>,
    pub allergies: Vec<Allergen>,
    pub send: SendState,
}

pub fn station(look: &Look, station: Station) -> StationView {
    let mut queue = Vec::new();
    let mut waiting = Vec::new();
    for sitting in look
        .state
        .occupied
        .values()
        .filter_map(|id| look.state.sittings.get(id))
    {
        let table_name = look
            .state
            .tables
            .get(&sitting.table)
            .map(|table| table.name.clone())
            .unwrap_or_default();
        for unit in sitting
            .units
            .values()
            .filter(|unit| unit.station == station)
        {
            let item = StationItem {
                sitting: sitting.id,
                table: sitting.table,
                table_name: table_name.clone(),
                unit: unit.id,
                name: unit.name.clone(),
                choices: unit.choices.clone(),
                removed: unit
                    .removed
                    .iter()
                    .map(|component| component.name.clone())
                    .collect(),
                note: unit.note.clone(),
                state: unit.state,
                next: station.tap(unit.state),
                out_at: unit.out_at,
                allergies: sitting.allergies.iter().copied().collect(),
                send: look.send(unit.id),
            };
            match unit.state {
                UnitState::ToPrepare | UnitState::Preparing | UnitState::Ready => {
                    queue.push((unit.out_at, unit.id, item));
                }
                UnitState::Waiting => waiting.push((Some(unit.sent_at), unit.id, item)),
                UnitState::Served | UnitState::Cancelled => {}
            }
        }
    }
    let notices: Vec<_> = look
        .state
        .notices
        .iter()
        .filter(|notice| notice.audience == domain::Audience::Station(station))
        .collect();
    let alerts = notices.iter().map(|notice| alert(look, notice)).collect();
    let Tickets {
        tickets,
        ready,
        upcoming,
    } = tickets(look, station);
    queue.sort_by_key(|(at, id, _)| (*at, *id));
    waiting.sort_by_key(|(at, id, _)| (*at, *id));
    StationView {
        station,
        queue: queue.into_iter().map(|(_, _, item)| item).collect(),
        waiting: waiting.into_iter().map(|(_, _, item)| item).collect(),
        notices: notices.iter().map(|notice| look.notice(notice)).collect(),
        tickets,
        ready,
        upcoming,
        alerts,
    }
}

struct Tickets {
    tickets: Vec<StationTicket>,
    ready: Vec<StationTicket>,
    upcoming: Vec<StationTicket>,
}

fn occupied<'a>(look: &'a Look) -> impl Iterator<Item = &'a Sitting> {
    look.state
        .occupied
        .values()
        .filter_map(|id| look.state.sittings.get(id))
}

fn to_do(unit: &Unit) -> bool {
    matches!(unit.state, UnitState::ToPrepare | UnitState::Preparing)
}

fn course_of(sitting: &Sitting, unit: &Unit) -> Option<Course> {
    let section = unit.section?;
    sitting
        .sections
        .iter()
        .find(|found| found.id == section)
        .map(|found| found.course)
}

fn marched(sitting: &Sitting, unit: &Unit) -> bool {
    sitting
        .sections
        .iter()
        .any(|section| unit.section == Some(section.id) && section.march.is_some())
}

fn tickets(look: &Look, station: Station) -> Tickets {
    let (mut tickets, mut ready, mut upcoming) = (Vec::new(), Vec::new(), Vec::new());
    for sitting in occupied(look) {
        let mut units: Vec<&Unit> = sitting
            .units
            .values()
            .filter(|unit| unit.station == station)
            .collect();
        units.sort_by_key(|unit| (course_of(sitting, unit), unit.sent_at, unit.id));
        let in_state = |wanted: fn(&Unit) -> bool| -> Vec<&Unit> {
            units.iter().copied().filter(|unit| wanted(unit)).collect()
        };
        let doing = in_state(to_do);
        let done = in_state(|unit| unit.state == UnitState::Ready);
        let waiting = in_state(|unit| unit.state == UnitState::Waiting);
        // Cancelled units stay on the ticket until somebody has seen it.
        let unseen: Vec<(NoticeId, UnitId)> = look
            .state
            .notices
            .iter()
            .filter(|notice| {
                notice.audience == domain::Audience::Station(station)
                    && notice.sitting == sitting.id
            })
            .filter_map(|notice| match notice.kind {
                NoticeKind::UnitCancelled { unit } => Some((notice.id, unit)),
                _ => None,
            })
            .collect();
        let cancelled: Vec<&Unit> = units
            .iter()
            .copied()
            .filter(|unit| {
                unit.state == UnitState::Cancelled && unseen.iter().any(|(_, id)| *id == unit.id)
            })
            .collect();
        let since = doing.iter().filter_map(|unit| unit.out_at).min();
        let since = since.or_else(|| {
            cancelled
                .iter()
                .map(|unit| unit.out_at.unwrap_or(unit.sent_at))
                .min()
        });
        if let Some(since) = since {
            let lines: Vec<&Unit> = units
                .iter()
                .copied()
                .filter(|unit| {
                    to_do(unit)
                        || unit.state == UnitState::Ready
                        || cancelled.iter().any(|gone| gone.id == unit.id)
                })
                .collect();
            let finish = doing.iter().map(|unit| unit.id).collect();
            let about = if doing.is_empty() { &cancelled } else { &doing };
            let mut ticket = ticket(look, sitting, about, Some(since), &lines, &waiting, finish);
            ticket.marched = doing
                .iter()
                .find(|unit| unit.state == UnitState::ToPrepare && marched(sitting, unit))
                .and_then(|unit| course_of(sitting, unit));
            ticket.cancelled = unseen.iter().map(|(id, _)| *id).collect();
            tickets.push((since, sitting.id, ticket));
        } else if let Some(since) = waiting.iter().map(|unit| unit.sent_at).min() {
            let ticket = ticket(look, sitting, &waiting, None, &[], &waiting, Vec::new());
            upcoming.push((since, sitting.id, ticket));
        }
        if let Some(since) = done.iter().filter_map(|unit| unit.out_at).min() {
            let seen = done
                .iter()
                .filter_map(|unit| look.ready_since.get(&unit.id).copied())
                .min()
                .unwrap_or(look.now);
            let mut ticket = ticket(look, sitting, &done, Some(seen), &done, &[], Vec::new());
            ticket.stale = ticket.minutes >= STALE_MINUTES;
            ready.push((since, sitting.id, ticket));
        }
    }
    let oldest_first = |mut list: Vec<(Timestamp, SittingId, StationTicket)>| {
        list.sort_by_key(|(at, id, _)| (*at, *id));
        list.into_iter().map(|(_, _, ticket)| ticket).collect()
    };
    Tickets {
        tickets: oldest_first(tickets),
        ready: oldest_first(ready),
        upcoming: oldest_first(upcoming),
    }
}

/// `about` are the units the head of the ticket speaks of.
fn ticket(
    look: &Look,
    sitting: &Sitting,
    about: &[&Unit],
    since: Option<Timestamp>,
    lines: &[&Unit],
    later: &[&Unit],
    finish: Vec<UnitId>,
) -> StationTicket {
    let table = look.state.tables.get(&sitting.table);
    StationTicket {
        sitting: sitting.id,
        table: sitting.table,
        table_name: table.map(|table| table.name.clone()).unwrap_or_default(),
        table_kind: table.map_or(TableKind::Inside, |table| table.kind),
        staff: about
            .iter()
            .find_map(|unit| look.state.staff.get(&unit.staff?))
            .map(|staff| staff.name.clone()),
        minutes: since.map_or(0, |since| {
            u32::try_from(look.now.millis_since(since) / 60_000).unwrap_or(0)
        }),
        allergies: sitting.allergies.iter().copied().collect(),
        allergy_note: sitting.allergy_note.clone(),
        late_taken_at: about
            .iter()
            .filter(|unit| unit.sent_at.millis_since(unit.taken_at) > LATE_MILLIS)
            .map(|unit| unit.taken_at)
            .min(),
        lines: merged(look, sitting, lines),
        later: merged(look, sitting, later),
        finish,
        marched: None,
        cancelled: Vec::new(),
        stale: false,
    }
}

fn merged(look: &Look, sitting: &Sitting, units: &[&Unit]) -> Vec<StationLine> {
    let mut lines: Vec<StationLine> = Vec::new();
    for unit in units {
        let line = line(look, sitting, unit);
        let same = |other: &StationLine| {
            let mut with = other.clone();
            with.units.clone_from(&line.units);
            with == line
        };
        match lines.iter_mut().find(|other| same(other)) {
            Some(other) => other.units.push(unit.id),
            None => lines.push(line),
        }
    }
    lines
}

fn line(look: &Look, sitting: &Sitting, unit: &Unit) -> StationLine {
    let removed: Vec<_> = unit.removed.iter().map(|component| component.id).collect();
    let table: Vec<_> = sitting.allergies.iter().copied().collect();
    let (clash, marks) = if table.is_empty() {
        (Clash::None, Marks::default())
    } else {
        look.clash(unit.article, Some(&unit.choices), &removed, &table)
    };
    StationLine {
        units: vec![unit.id],
        name: unit.name.clone(),
        choices: unit.choices.clone(),
        removed: unit
            .removed
            .iter()
            .map(|component| component.name.clone())
            .collect(),
        note: unit.note.clone(),
        state: unit.state,
        course: course_of(sitting, unit),
        send: look.send(unit.id),
        clash,
        marks,
    }
}

fn alert(look: &Look, notice: &domain::Notice) -> StationAlert {
    let sitting = look.state.sitting(notice.sitting);
    let name = |unit: &UnitId| {
        sitting
            .and_then(|sitting| sitting.units.get(unit))
            .map(|unit| unit.name.clone())
    };
    let course = |section: &Option<domain::SectionId>| {
        let section = (*section)?;
        sitting?
            .sections
            .iter()
            .find(|found| found.id == section)
            .map(|found| found.course)
    };
    let (kind, units): (_, Vec<UnitId>) = match &notice.kind {
        NoticeKind::UnitMoved { unit, from, to } => (
            AlertKind::Moved {
                from: course(from),
                to: course(to),
            },
            vec![*unit],
        ),
        NoticeKind::UnitCancelled { unit } => (AlertKind::Cancelled, vec![*unit]),
        NoticeKind::MarchUndone { units } => (AlertKind::Undone, units.clone()),
        NoticeKind::AllergiesAdded { allergies } => (
            AlertKind::Allergies {
                allergies: allergies.clone(),
            },
            Vec::new(),
        ),
        NoticeKind::AllergyNoteChanged { note } => {
            (AlertKind::AllergyNote { note: note.clone() }, Vec::new())
        }
        NoticeKind::OrdersMerged => (AlertKind::Merged, Vec::new()),
        NoticeKind::LinesSkipped { .. } => (AlertKind::Skipped, Vec::new()),
    };
    let table = sitting.and_then(|sitting| look.state.tables.get(&sitting.table));
    StationAlert {
        id: notice.id,
        table_name: table.map(|table| table.name.clone()).unwrap_or_default(),
        table_kind: table.map_or(TableKind::Inside, |table| table.kind),
        names: units.iter().filter_map(name).collect(),
        kind,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServeView {
    /// Ready, oldest first.
    pub items: Vec<ServeItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServeItem {
    pub sitting: SittingId,
    pub table: TableId,
    pub table_name: String,
    pub unit: UnitId,
    pub name: String,
    pub station: Station,
    pub out_at: Option<Timestamp>,
}

/// What is ready to take to the tables.
pub fn serve(look: &Look) -> ServeView {
    let mut items: Vec<_> = look
        .state
        .occupied
        .values()
        .filter_map(|id| look.state.sittings.get(id))
        .flat_map(|sitting| {
            sitting.to_serve().into_iter().map(move |unit| ServeItem {
                sitting: sitting.id,
                table: sitting.table,
                table_name: look
                    .state
                    .tables
                    .get(&sitting.table)
                    .map(|table| table.name.clone())
                    .unwrap_or_default(),
                unit: unit.id,
                name: unit.name.clone(),
                station: unit.station,
                out_at: unit.out_at,
            })
        })
        .collect();
    items.sort_by_key(|item| (item.out_at, item.unit));
    ServeView { items }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoldOutView {
    /// By category, then in their place.
    pub items: Vec<SoldOutItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoldOutItem {
    pub article: ArticleId,
    pub name: String,
    pub category: String,
    pub station: Station,
    pub availability: Availability,
    /// The tables whose order of it is not prepared yet.
    pub tables: Vec<String>,
}

/// Every article and how much of it is left.
pub fn sold_out(look: &Look) -> SoldOutView {
    let mut articles: Vec<_> = look.state.articles.values().collect();
    articles.sort_by(|a, b| (&a.category, a.position, a.id).cmp(&(&b.category, b.position, b.id)));
    SoldOutView {
        items: articles
            .into_iter()
            .map(|article| SoldOutItem {
                article: article.id,
                name: article.name.clone(),
                category: article.category.clone(),
                station: article.station,
                availability: availability(look, article.id),
                tables: still_wanted(look, article.id),
            })
            .collect(),
    }
}

fn still_wanted(look: &Look, article: ArticleId) -> Vec<String> {
    let mut tables: Vec<_> = occupied(look)
        .filter(|sitting| {
            sitting.units.values().any(|unit| {
                unit.article == Some(article) && (to_do(unit) || unit.state == UnitState::Waiting)
            })
        })
        .filter_map(|sitting| look.state.tables.get(&sitting.table))
        .collect();
    tables.sort_by_key(|table| (table.position, table.id));
    tables.into_iter().map(|table| table.name.clone()).collect()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingView {
    /// Every table with people, in its place.
    pub tables: Vec<PendingTable>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingTable {
    pub sitting: SittingId,
    pub table: TableId,
    pub table_name: String,
    pub table_kind: TableKind,
    pub total: Cents,
    pub paid: Cents,
    pub due: Cents,
    pub state: PendingState,
    /// Something of it is not on the table yet: closing asks first.
    pub unserved: bool,
    /// This device has an order for it that was not sent.
    pub unsent: bool,
    /// The server is there and every price is set.
    pub can_charge: bool,
}

/// How the drinks of a table that is to be charged stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PendingState {
    Preparing,
    ToServe,
    PartPaid,
    AllServed,
}

/// What is left to charge, for the bar.
pub fn pending(look: &Look) -> PendingView {
    let mut tables: Vec<_> = occupied(look)
        .filter_map(|sitting| Some((look.state.tables.get(&sitting.table)?, sitting)))
        .collect();
    tables.sort_by_key(|(table, _)| (table.position, table.id));
    PendingView {
        tables: tables
            .into_iter()
            .map(|(table, sitting)| {
                let bill = domain::bill(look.state, sitting.id);
                let drinks = |wanted: fn(&Unit) -> bool| {
                    sitting
                        .units
                        .values()
                        .any(|unit| unit.station == Station::Bar && wanted(unit))
                };
                let state = if drinks(|unit| to_do(unit) || unit.state == UnitState::Waiting) {
                    PendingState::Preparing
                } else if drinks(|unit| unit.state == UnitState::Ready) {
                    PendingState::ToServe
                } else if bill.paid.0 > 0 {
                    PendingState::PartPaid
                } else {
                    PendingState::AllServed
                };
                PendingTable {
                    sitting: sitting.id,
                    table: table.id,
                    table_name: table.name.clone(),
                    table_kind: table.kind,
                    total: bill.total,
                    paid: bill.paid,
                    due: bill.due,
                    state,
                    unserved: sitting.units.values().any(|unit| {
                        !matches!(unit.state, UnitState::Served | UnitState::Cancelled)
                    }),
                    unsent: look
                        .drafts
                        .get(&table.id)
                        .is_some_and(|draft| !draft.lines.is_empty()),
                    can_charge: look.session.link == LinkState::Online && bill.unpriced().is_none(),
                }
            })
            .collect(),
    }
}
