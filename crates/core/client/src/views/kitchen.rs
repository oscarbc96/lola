//! The kitchen and the bar: what to prepare, what to take out and what is left.

use domain::{
    Allergen, ArticleId, Availability, SittingId, Station, TableId, Timestamp, UnitId, UnitState,
};

use super::{Look, NoticeView, SendState, order::availability};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StationView {
    pub station: Station,
    /// To prepare, oldest first. The age of a marched unit counts from the march.
    pub queue: Vec<StationItem>,
    /// In grey: not to be prepared yet.
    pub waiting: Vec<StationItem>,
    pub notices: Vec<NoticeView>,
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
    queue.sort_by_key(|(at, id, _)| (*at, *id));
    waiting.sort_by_key(|(at, id, _)| (*at, *id));
    StationView {
        station,
        queue: queue.into_iter().map(|(_, _, item)| item).collect(),
        waiting: waiting.into_iter().map(|(_, _, item)| item).collect(),
        notices: look
            .state
            .notices
            .iter()
            .filter(|notice| notice.audience == domain::Audience::Station(station))
            .map(|notice| look.notice(notice))
            .collect(),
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
            })
            .collect(),
    }
}
