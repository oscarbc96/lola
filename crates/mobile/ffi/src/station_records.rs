//! What the kitchen, bar and sold out screens paint, in words.

use client::views as source;

use crate::records::{count, text};
use crate::view_records::{allergies, notices, station_items};
use crate::{
    Allergen, Availability, CATALOG, LolaCore, NoticeId, SoldOutItem, SoldOutView, StationView,
    UnitState,
};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct StationTicket {
    pub sitting: String,
    pub table: String,
    pub table_name: String,
    /// The table as the head of its ticket names it.
    pub title: String,
    pub minutes: u32,
    pub minutes_label: String,
    /// How long ago, as the prepared list says it.
    pub ago_label: String,
    pub who: Option<String>,
    /// Milliseconds since 1970, if the order arrived late.
    pub late_taken_at: Option<i64>,
    pub allergies: Vec<Allergen>,
    pub allergy_label: Option<String>,
    /// Who or what else.
    pub allergy_note: String,
    pub lines_title: String,
    pub lines: Vec<StationLine>,
    /// Says that what is under it is not to be prepared.
    pub later_title: Option<String>,
    pub later: Vec<StationLine>,
    pub finish: Vec<String>,
    /// What happened to the ticket, for its head.
    pub banner: Option<String>,
    /// The notices "seen, cancelled" answers.
    pub cancelled: Vec<NoticeId>,
    /// Ready for so long that it has to go out.
    pub stale: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct StationLine {
    pub units: Vec<String>,
    pub quantity: u32,
    pub name: String,
    /// Choices and what it goes without.
    pub detail: String,
    pub note: String,
    pub state: UnitState,
    pub state_label: Option<String>,
    /// How it goes with the allergies of the table.
    pub clash_label: Option<String>,
    /// The allergens that label names.
    pub clash_allergens: Vec<Allergen>,
    pub send_label: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct StationAlert {
    pub notice: NoticeId,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PendingTable {
    pub sitting: String,
    pub table_name: String,
    pub title: String,
    pub total: i64,
    pub paid: i64,
    pub due: i64,
    pub state_label: String,
    pub unserved: bool,
    pub unsent: bool,
    pub can_charge: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct PendingView {
    pub tables: Vec<PendingTable>,
}

fn notice_id(id: domain::NoticeId) -> NoticeId {
    NoticeId {
        command: text(id.command.0),
        index: id.index,
    }
}

impl LolaCore {
    fn say(&self, id: &str, args: &[(&str, &str)]) -> String {
        let localizer = self.localizer();
        let mut fluent = i18n::FluentArgs::new();
        for (name, value) in args {
            match value.parse::<u32>() {
                Ok(number) if *name == "count" => fluent.set(*name, number),
                _ => fluent.set(*name, (*value).to_owned()),
            }
        }
        localizer.format(CATALOG, id, Some(&fluent)).into_owned()
    }

    fn table_title(&self, kind: domain::TableKind, name: &str) -> String {
        // The bar table goes by its name alone.
        if kind == domain::TableKind::Bar {
            return name.to_owned();
        }
        self.say("table-title", &[("name", name)])
    }

    fn course(&self, course: domain::Course) -> String {
        self.message(match course {
            domain::Course::First => "course-first",
            domain::Course::Starters => "course-starters",
            domain::Course::Mains => "course-mains",
            domain::Course::Extra => "course-extra",
            domain::Course::Desserts => "course-desserts",
        })
        .to_lowercase()
    }

    /// What clashes, by its name: "Conté gluten. Traces d'ous". `unknown` is
    /// the message for what nobody checked.
    fn clash_label(
        &self,
        clash: domain::Clash,
        marks: &source::Marks,
        unknown: &str,
    ) -> Option<String> {
        if clash == domain::Clash::Unknown {
            return Some(self.message(unknown));
        }
        let said: Vec<_> = [
            ("station-contains", &marks.contains),
            ("station-traces", &marks.traces),
            ("station-options", &marks.options),
        ]
        .into_iter()
        .filter(|(_, list)| !list.is_empty())
        .map(|(id, list)| self.say(id, &[("names", &self.allergen_names(list))]))
        .collect();
        (!said.is_empty()).then(|| said.join(". "))
    }

    /// How the screens of the waiter say a clash.
    pub(crate) fn waiter_words(
        &self,
    ) -> impl Fn(domain::Clash, &source::Marks) -> Option<String> + '_ {
        move |clash, marks| self.clash_label(clash, marks, "clash-unknown")
    }

    fn allergen_names<T: Copy + Into<Allergen>>(&self, list: &[T]) -> String {
        let names: Vec<_> = list
            .iter()
            .map(|&allergen| {
                let allergen: Allergen = allergen.into();
                let id = format!("allergen-{}", format!("{allergen:?}").to_lowercase());
                self.message(&id).to_lowercase()
            })
            .collect();
        names.join(", ")
    }

    /// The course all of `lines` are of, if it is one.
    fn shared_course(&self, lines: &[source::StationLine]) -> Option<String> {
        let course = lines.first()?.course?;
        lines
            .iter()
            .all(|line| line.course == Some(course))
            .then(|| self.course(course))
    }

    fn station_line(&self, line: source::StationLine) -> StationLine {
        let mut detail = line.choices;
        for name in &line.removed {
            detail.push(self.say("station-removed", &[("name", name)]));
        }
        let state_label = match line.state {
            domain::UnitState::Preparing => Some("station-preparing"),
            domain::UnitState::Ready => Some("station-ready"),
            _ => None,
        };
        let clash_label = self.clash_label(line.clash, &line.marks, "station-unreviewed");
        StationLine {
            quantity: count(line.units.len()),
            units: line.units.into_iter().map(|unit| text(unit.0)).collect(),
            name: line.name,
            detail: detail.join(", "),
            note: line.note,
            state: line.state.into(),
            state_label: state_label.map(|id| self.message(id)),
            clash_label,
            clash_allergens: allergies(line.marks.all()),
            send_label: self.send_label(line.send.into()),
        }
    }

    fn station_lines(&self, lines: Vec<source::StationLine>) -> Vec<StationLine> {
        lines
            .into_iter()
            .map(|line| self.station_line(line))
            .collect()
    }

    fn ticket(&self, ticket: source::StationTicket) -> StationTicket {
        let minutes = ticket.minutes.to_string();
        let minutes_label = self.say("station-minutes", &[("count", &minutes)]);
        let ago_label = if ticket.minutes == 0 {
            self.message("station-just-now")
        } else {
            self.say("time-minutes-ago", &[("count", &minutes)])
        };
        let who = ticket.staff.map(|name| {
            if ticket.table_kind == domain::TableKind::Terrace {
                self.say("station-who-terrace", &[("name", &name)])
            } else {
                name
            }
        });
        let allergy_label = if !ticket.allergies.is_empty() {
            let names = self.allergen_names(&ticket.allergies);
            Some(self.say("allergies-bar", &[("names", &names)]))
        } else if !ticket.allergy_note.is_empty() {
            Some(self.message("allergies"))
        } else {
            None
        };
        let lines_title = match self.shared_course(&ticket.lines) {
            Some(course) => self.say("station-now", &[("course", &course)]),
            None if ticket.lines.iter().all(|line| line.course.is_none()) => {
                self.message("section-now")
            }
            None => self.message("station-now-mixed"),
        };
        let later_title =
            (!ticket.later.is_empty()).then(|| match self.shared_course(&ticket.later) {
                Some(course) => self.say("station-later", &[("course", &course)]),
                None => self.message("station-later-mixed"),
            });
        let banner = if ticket.cancelled.is_empty() {
            ticket.marched.map(|course| {
                let course = format!("{course:?}").to_lowercase();
                self.say("station-marched", &[("course", &course)])
            })
        } else {
            Some(self.message("station-cancelled-banner"))
        };
        StationTicket {
            banner,
            cancelled: ticket.cancelled.into_iter().map(notice_id).collect(),
            stale: ticket.stale,
            sitting: text(ticket.sitting.0),
            table: text(ticket.table.0),
            title: self.table_title(ticket.table_kind, &ticket.table_name),
            table_name: ticket.table_name,
            minutes: ticket.minutes,
            minutes_label,
            ago_label,
            who,
            late_taken_at: ticket.late_taken_at.map(|at| at.0),
            allergies: allergies(ticket.allergies),
            allergy_label,
            allergy_note: ticket.allergy_note,
            lines_title,
            lines: self.station_lines(ticket.lines),
            later_title,
            later: self.station_lines(ticket.later),
            finish: ticket.finish.into_iter().map(|unit| text(unit.0)).collect(),
        }
    }

    fn alert(&self, alert: source::StationAlert) -> StationAlert {
        let table = self.table_title(alert.table_kind, &alert.table_name);
        let name = alert.names.join(", ");
        let base = [("table", table.as_str()), ("name", name.as_str())];
        let label = match alert.kind {
            client::AlertKind::Moved {
                from: Some(from),
                to: Some(to),
            } => {
                let (from, to) = (self.course(from), self.course(to));
                let mut args = base.to_vec();
                args.extend([("from", from.as_str()), ("to", to.as_str())]);
                self.say("station-moved", &args)
            }
            client::AlertKind::Moved { .. } => self.say("station-changed", &base),
            client::AlertKind::Cancelled => self.say("station-cancelled", &base),
            client::AlertKind::Undone => self.say("station-undone", &base),
            client::AlertKind::Allergies { allergies } => {
                let names = self.allergen_names(&allergies);
                self.say("station-allergies", &[("table", &table), ("names", &names)])
            }
            client::AlertKind::AllergyNote { note } if note.is_empty() => {
                self.say("station-allergy-note-gone", &base)
            }
            client::AlertKind::AllergyNote { note } => self.say(
                "station-allergy-note",
                &[("table", &table), ("note", &note)],
            ),
            client::AlertKind::Merged => self.say("station-merged", &base),
            client::AlertKind::Skipped => self.say("station-skipped", &base),
        };
        StationAlert {
            notice: notice_id(alert.id),
            label,
        }
    }

    pub(crate) fn station_view(&self, view: source::StationView) -> StationView {
        let tickets = |list: Vec<source::StationTicket>| {
            list.into_iter().map(|ticket| self.ticket(ticket)).collect()
        };
        StationView {
            station: view.station.into(),
            queue: station_items(view.queue),
            waiting: station_items(view.waiting),
            notices: notices(view.notices),
            tickets: tickets(view.tickets),
            ready: tickets(view.ready),
            upcoming: tickets(view.upcoming),
            alerts: view
                .alerts
                .into_iter()
                .map(|alert| self.alert(alert))
                .collect(),
        }
    }

    pub(crate) fn sold_out_view(&self, view: source::SoldOutView) -> SoldOutView {
        let items = view
            .items
            .into_iter()
            .map(|item| {
                let label = match item.availability {
                    domain::Availability::Available => None,
                    domain::Availability::SoldOut => Some(self.message("sold-out-gone")),
                    domain::Availability::Left(left) => {
                        Some(self.say("sold-out-left", &[("count", &left.to_string())]))
                    }
                };
                let warning = (!item.tables.is_empty()).then(|| {
                    let wanted = item.tables.len().to_string();
                    let tables = item.tables.join(", ");
                    self.say("sold-out-still", &[("count", &wanted), ("tables", &tables)])
                });
                SoldOutItem {
                    article: text(item.article.0),
                    name: item.name,
                    category: item.category,
                    station: item.station.into(),
                    availability: Availability::from(item.availability),
                    label,
                    warning,
                }
            })
            .collect();
        SoldOutView { items }
    }

    pub(crate) fn pending_view(&self, view: client::PendingView) -> PendingView {
        let tables = view
            .tables
            .into_iter()
            .map(|table| PendingTable {
                sitting: text(table.sitting.0),
                title: self.table_title(table.table_kind, &table.table_name),
                table_name: table.table_name,
                total: table.total.0,
                paid: table.paid.0,
                due: table.due.0,
                state_label: self.message(match table.state {
                    client::PendingState::Preparing => "pending-preparing",
                    client::PendingState::ToServe => "pending-serve",
                    client::PendingState::PartPaid => "pending-part",
                    client::PendingState::AllServed => "pending-served",
                }),
                unserved: table.unserved,
                unsent: table.unsent,
                can_charge: table.can_charge,
            })
            .collect();
        PendingView { tables }
    }
}
