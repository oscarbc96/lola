//! What each screen paints, worked out here so the app decides nothing. Every
//! function is pure: the same [`Look`] gives the same view.
//!
//! Views carry ids, enums, amounts and flags. Words are put in by the app from
//! its catalogs.

mod admin;
mod kitchen;
mod order;
pub(crate) use order::last_round;

use std::collections::BTreeMap;

use domain::{
    Allergen, AllergenInfo, Clash, Command, CommandEnvelope, CommandId, Notice, NoticeId,
    NoticeKind, Presence, Role, SectionId, SittingId, StaffId, State, Station, TableId, TableKind,
    Timestamp, UnitId, allergens, clash, decide, options_may_hold,
};

use crate::{Draft, LinkState, Pending, Problem, Queue, Session, Why};

pub use admin::{
    admin_allergens, admin_articles, admin_category_colours, admin_devices, admin_menus,
    admin_replaced_menus, admin_staff, admin_tables,
};
pub use kitchen::{
    AlertKind, PendingState, PendingTable, PendingView, ServeItem, ServeView, SoldOutItem,
    SoldOutView, StationAlert, StationItem, StationLine, StationTicket, StationView, pending,
    serve, sold_out, station,
};
pub use order::{
    ArticleTile, BillLineView, BillRowView, BillView, DailyMenuTile, DraftLineView, DraftView,
    EqualSplit, MenuCategory, MenuDishTile, MenuView, MoveTarget, PaymentView, ReviewSection,
    ReviewView, RoundLine, SectionView, ShownAllergies, TableView, UnitView, bill, draft,
    equal_split, menu, quote, review, search, table,
};
pub(crate) use order::{both_allergies, order_allergies, table_note};

/// Everything the views read, borrowed from the client for one call.
pub struct Look<'a> {
    /// The local copy: confirmed events with the queue on top.
    pub state: &'a State,
    pub session: &'a Session,
    pub queue: &'a Queue,
    pub drafts: &'a BTreeMap<TableId, Draft>,
    pub problems: &'a [Problem],
    /// What commands without an answer touch.
    pub pending: &'a Pending,
    /// Since when this device has seen each ready unit ready.
    pub ready_since: &'a BTreeMap<UnitId, Timestamp>,
    pub now: Timestamp,
}

/// Spec section 6: what the server has of a change. Worst last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SendState {
    /// The server has it: "enviada".
    Sent,
    /// On its way, the connection is up: "enviant".
    Sending,
    /// Only on this device: "no enviada".
    Unsent,
}

/// The allergies of a table that an article clashes with. Empty when nobody
/// checked the article.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub contains: Vec<Allergen>,
    pub traces: Vec<Allergen>,
    /// What an option still to choose may bring, over what is there for sure.
    pub options: Vec<Allergen>,
}

impl Marks {
    /// All of them, each once.
    pub fn all(&self) -> Vec<Allergen> {
        let mut all = [&self.contains[..], &self.traces].concat();
        let more = self.options.iter().filter(|a| !self.traces.contains(a));
        all.extend(more);
        all
    }
}

impl Look<'_> {
    /// The send state of one unit. Without a connection nothing pending is
    /// ever shown as sent.
    pub(crate) fn send(&self, unit: UnitId) -> SendState {
        self.state_of(self.pending.units.contains(&unit))
    }

    /// The send state of a sitting as a whole: allergies, a move, a payment.
    pub(crate) fn sitting_send(&self, sitting: SittingId) -> SendState {
        self.state_of(self.pending.sittings.contains(&sitting))
    }

    /// Whether an order of the sitting has not reached the server.
    pub(crate) fn order_pending(&self, sitting: SittingId) -> bool {
        self.pending.orders.contains(&sitting)
    }

    pub(crate) fn section_send(&self, section: SectionId) -> SendState {
        self.state_of(self.pending.sections.contains(&section))
    }

    fn state_of(&self, pending: bool) -> SendState {
        if !pending {
            SendState::Sent
        } else if self.session.link == LinkState::Online {
            SendState::Sending
        } else {
            SendState::Unsent
        }
    }

    /// Whether the rules would take `command` from this device now.
    pub(crate) fn allowed(&self, command: Command) -> bool {
        let Some(device) = self.session.device else {
            return false;
        };
        let envelope = CommandEnvelope {
            id: CommandId(uuid::Uuid::nil()),
            device,
            staff: self.staff(),
            taken_at: self.now,
            command,
        };
        decide(self.state, &envelope, self.now).is_ok()
    }

    fn staff(&self) -> Option<StaffId> {
        if self.session.role == Some(Role::Waiter) {
            self.session.staff
        } else {
            None
        }
    }

    /// How an article goes with the allergies of a table, and which of them it
    /// is about. `choices` is `None` before anybody chooses.
    pub(crate) fn clash(
        &self,
        article: Option<domain::ArticleId>,
        choices: Option<&[String]>,
        removed: &[domain::ComponentId],
        table: &[Allergen],
    ) -> (Clash, Marks) {
        let Some(article) = article.and_then(|id| self.state.articles.get(&id)) else {
            let clash = if table.is_empty() {
                Clash::None
            } else {
                Clash::Unknown
            };
            return (clash, Marks::default());
        };
        let info = allergens(article, choices.unwrap_or_default(), removed);
        let AllergenInfo::Known(certain) = &info else {
            return (Clash::Unknown, Marks::default());
        };
        let possible = options_may_hold(article, choices);
        let mut marks = Marks::default();
        for allergen in table {
            let (sure, maybe) = (certain.get(allergen), possible.get(allergen));
            match sure {
                Some(Presence::Contains) => marks.contains.push(*allergen),
                Some(Presence::Traces) => marks.traces.push(*allergen),
                None => {}
            }
            if maybe > sure {
                marks.options.push(*allergen);
            }
        }
        // The level is the worst that the choice can give.
        let worst = clash(&info, table).max(clash(&AllergenInfo::Known(possible), table));
        (worst, marks)
    }

    /// The notices this device has to show.
    pub(crate) fn mine(&self, notice: &Notice) -> bool {
        match notice.audience {
            domain::Audience::Device(device) => self.session.device == Some(device),
            domain::Audience::Station(station) => matches!(
                (self.session.role, station),
                (Some(Role::Kitchen), Station::Kitchen) | (Some(Role::Bar), Station::Bar)
            ),
        }
    }

    pub(crate) fn notice(&self, notice: &Notice) -> NoticeView {
        NoticeView {
            id: notice.id,
            sitting: notice.sitting,
            table: self.state.sitting(notice.sitting).map(|found| found.table),
            at: notice.at,
            kind: notice.kind.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeView {
    pub id: NoticeId,
    pub sitting: SittingId,
    pub table: Option<TableId>,
    pub at: Timestamp,
    pub kind: NoticeKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TablesView {
    /// In their place on the screen.
    pub tables: Vec<TableTile>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableTile {
    pub id: TableId,
    pub name: String,
    pub kind: TableKind,
    pub sitting: Option<SittingId>,
    /// The worst send state of what is on it.
    pub send: SendState,
    /// Units ready to take to the table.
    pub ready: usize,
    /// Notices for this device about the table.
    pub notices: usize,
    pub allergies: bool,
    /// An order is being written on this device.
    pub draft: bool,
}

pub fn tables(look: &Look) -> TablesView {
    let mut tables: Vec<_> = look.state.tables.values().collect();
    tables.sort_by_key(|table| (table.position, table.id));
    let tables = tables
        .into_iter()
        .map(|table| {
            let sitting = look
                .state
                .occupied
                .get(&table.id)
                .and_then(|id| look.state.sitting(*id));
            let send = sitting.map_or(SendState::Sent, |found| {
                found
                    .units
                    .keys()
                    .map(|unit| look.send(*unit))
                    .chain(
                        found
                            .sections
                            .iter()
                            .map(|section| look.section_send(section.id)),
                    )
                    .fold(look.sitting_send(found.id), SendState::max)
            });
            TableTile {
                id: table.id,
                name: table.name.clone(),
                kind: table.kind,
                sitting: sitting.map(|found| found.id),
                send,
                ready: sitting.map_or(0, |found| found.to_serve().len()),
                notices: sitting.map_or(0, |found| {
                    look.state
                        .notices
                        .iter()
                        .filter(|notice| notice.sitting == found.id && look.mine(notice))
                        .count()
                }),
                allergies: sitting.is_some_and(|found| {
                    !found.allergies.is_empty() || !found.allergy_note.is_empty()
                }),
                draft: look
                    .drafts
                    .get(&table.id)
                    .is_some_and(|draft| !draft.lines.is_empty()),
            }
        })
        .collect();
    TablesView { tables }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConnectionView {
    pub link: LinkState,
    pub role: Option<Role>,
    pub staff: Option<StaffId>,
    pub staff_name: Option<String>,
    /// Commands only on this device, while there is no connection.
    pub unsent: usize,
    /// Commands on their way, while there is.
    pub sending: usize,
    /// Tables with a half-written order.
    pub drafts: usize,
    pub kitchen_connected: bool,
    pub bar_connected: bool,
    pub problems: Vec<ProblemView>,
    /// A newer app: version and address.
    pub update: Option<(String, String)>,
}

/// A command the server did not take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemView {
    pub command: CommandId,
    pub table: Option<TableId>,
    pub why: Why,
    pub taken_at: Timestamp,
    /// It was an order, and lines of it wait in the draft.
    pub held: bool,
    /// It was a move, and the people are still at this table.
    pub stayed_at: Option<TableId>,
    /// It was a change of allergies: they are kept in the draft of the table.
    pub allergies_refused: bool,
}

pub fn connection(look: &Look) -> ConnectionView {
    let waiting = look.queue.waiting();
    let online = look.session.link == LinkState::Online;
    ConnectionView {
        link: look.session.link,
        role: look.session.role,
        staff: look.session.staff,
        staff_name: look
            .session
            .staff
            .and_then(|id| look.state.staff.get(&id))
            .map(|staff| staff.name.clone()),
        unsent: if online { 0 } else { waiting },
        sending: if online { waiting } else { 0 },
        // As many as the tiles that show one.
        drafts: look
            .drafts
            .iter()
            .filter(|(table, draft)| {
                look.state.tables.contains_key(table) && !draft.lines.is_empty()
            })
            .count(),
        kitchen_connected: look.session.kitchen_connected,
        bar_connected: look.session.bar_connected,
        problems: look
            .problems
            .iter()
            .map(|problem| (problem, held(look, &problem.envelope.command)))
            .map(|(problem, held)| ProblemView {
                command: problem.envelope.id,
                table: held
                    .or_else(|| table_of(look.state, &problem.envelope.command))
                    .or_else(|| {
                        let sitting = sitting_of(&problem.envelope.command)?;
                        table_at(look.state, look.problems, sitting)
                    }),
                why: problem.why,
                taken_at: problem.envelope.taken_at,
                held: held.is_some(),
                stayed_at: stayed_at(look, &problem.envelope.command),
                allergies_refused: matches!(
                    problem.envelope.command,
                    Command::SetTableAllergies { .. }
                ),
            })
            .collect(),
        update: look.session.update.clone(),
    }
}

/// The table whose draft has what was refused.
fn held(look: &Look, command: &Command) -> Option<TableId> {
    crate::act::holding(look.drafts, &crate::act::units_of(command))
}

/// Where the people of a refused move are, while they are still there to see.
fn stayed_at(look: &Look, command: &Command) -> Option<TableId> {
    let Command::MoveSitting { sitting, table } = command else {
        return None;
    };
    look.state
        .sitting(*sitting)
        .filter(|found| found.closed_at.is_none() && found.table != *table)
        .map(|found| found.table)
}

/// The table of a sitting, also of one that a refused order was to open.
pub(crate) fn table_at(state: &State, problems: &[Problem], wanted: SittingId) -> Option<TableId> {
    let there = state.sitting(wanted).map(|found| found.table);
    there.or_else(|| {
        problems
            .iter()
            .find_map(|problem| match &problem.envelope.command {
                Command::SendOrder { sitting, table, .. } if *sitting == wanted => Some(*table),
                _ => None,
            })
    })
}

pub(crate) fn sitting_of(command: &Command) -> Option<SittingId> {
    match command {
        Command::SendOrder { sitting, .. }
        | Command::MoveSitting { sitting, .. }
        | Command::March { sitting, .. }
        | Command::UndoMarch { sitting, .. }
        | Command::AddSection { sitting, .. }
        | Command::MoveUnit { sitting, .. }
        | Command::CancelUnit { sitting, .. }
        | Command::SetUnitState { sitting, .. }
        | Command::MarkServed { sitting, .. }
        | Command::SetTableAllergies { sitting, .. }
        | Command::SetSpecialPrice { sitting, .. }
        | Command::RemoveServed { sitting, .. }
        | Command::Pay { sitting, .. }
        | Command::UndoPayment { sitting, .. }
        | Command::CloseSitting { sitting }
        | Command::ReopenSitting { sitting } => Some(*sitting),
        _ => None,
    }
}

fn table_of(state: &State, command: &Command) -> Option<TableId> {
    if let Command::SendOrder { table, .. } | Command::MoveSitting { table, .. } = command {
        return Some(*table);
    }
    state.sitting(sitting_of(command)?).map(|found| found.table)
}
