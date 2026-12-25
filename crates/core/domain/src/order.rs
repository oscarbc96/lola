//! The rules of the order.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Allergen, AllergyNote, Article, ArticleId, Audience, Availability, Cents, Command,
    CommandEnvelope, CommandId, Course, DailyMenu, DeviceId, Event, InMenu, LineItem, March,
    NewSection, Notice, NoticeId, NoticeKind, OrderLine, Payment, PaymentId, Rejection, Release,
    SectionId, SeenAllergy, Sitting, SittingId, SkipReason, SkippedLine, Split, State, Station,
    TableId, TakenOff, Timestamp, Unit, UnitId, UnitState, bill, house::CATEGORY_COLOURS,
    house::colour_categories,
};

/// The article, and a colour to keep for every category that has none yet.
fn upsert_article(state: &State, article: &Article) -> Vec<Event> {
    let others = state
        .articles
        .values()
        .filter(|other| other.id != article.id);
    let colours = colour_categories(others.chain([article]), &state.category_colours);
    let mut events = vec![Event::ArticleUpserted(article.clone())];
    events.extend(
        colours
            .into_iter()
            .map(|(category, colour)| Event::CategoryColourSet {
                category: category.to_owned(),
                colour,
            }),
    );
    events
}

/// The others that keep no colour yet keep the one they show now, so that
/// setting this one does not move them.
fn set_category_colour(state: &State, category: &str, colour: u8) -> Vec<Event> {
    let shown = colour_categories(state.articles.values(), &state.category_colours);
    shown
        .into_iter()
        .filter(|&(other, _)| other != category)
        .chain([(category, colour % CATEGORY_COLOURS)])
        .map(|(category, colour)| Event::CategoryColourSet {
            category: category.to_owned(),
            colour,
        })
        .collect()
}

/// How long a march can be undone.
pub const UNDO_MARCH_MILLIS: i64 = 5_000;

/// Checks the rules. Never changes the state.
///
/// An empty list means there was nothing left to do, as in a second march of
/// the same section.
pub fn decide(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
) -> Result<Vec<Event>, Rejection> {
    match &cmd.command {
        Command::SendOrder {
            table,
            sitting,
            allergies,
            told,
            allergy_note,
            sections,
            lines,
            release,
        } => Order {
            table: *table,
            sitting: *sitting,
            allergies,
            told,
            allergy_note: allergy_note.as_ref(),
            sections,
            lines,
            release: *release,
        }
        .send(state, cmd, now),
        Command::March { sitting, section } => march(state, cmd, now, *sitting, *section),
        Command::UndoMarch {
            sitting,
            section,
            march,
        } => undo_march(state, cmd, now, *sitting, *section, *march),
        Command::AddSection {
            sitting,
            section,
            course,
        } => {
            let sitting = open_sitting(state, *sitting)?;
            Ok(add_section(sitting, *section, *course)
                .into_iter()
                .collect())
        }
        Command::MoveUnit {
            sitting,
            unit,
            section,
        } => move_unit(state, cmd, now, *sitting, *unit, *section),
        Command::CancelUnit { sitting, unit } => cancel_unit(state, cmd, now, *sitting, *unit),
        Command::SetUnitState {
            sitting,
            unit,
            state: to,
        } => {
            let (sitting, unit) = find_unit(state, *sitting, *unit)?;
            set_state(sitting, unit, *to, unit.station.tap(unit.state))
        }
        Command::MarkServed { sitting, unit } => {
            let (sitting, unit) = find_unit(state, *sitting, *unit)?;
            let next = (unit.state == UnitState::Ready).then_some(UnitState::Served);
            set_state(sitting, unit, UnitState::Served, next)
        }
        Command::AcknowledgeNotice { notice } => {
            let pending = state.notices.iter().any(|other| other.id == *notice);
            Ok(pending
                .then_some(Event::NoticeAcknowledged(*notice))
                .into_iter()
                .collect())
        }
        Command::MoveSitting { sitting, table } => move_sitting(state, cmd, now, *sitting, *table),
        Command::SetSoldOut {
            article,
            availability,
        } => {
            if !state.articles.contains_key(article) {
                return Err(Rejection::UnknownArticle);
            }
            let left = match availability {
                Availability::Available => None,
                Availability::Left(left) => Some(*left),
                Availability::SoldOut => Some(0),
            };
            Ok(vec![Event::StockSet {
                article: *article,
                left,
            }])
        }
        Command::UpsertArticle(article) => Ok(upsert_article(state, article)),
        Command::SetCategoryColour { category, colour } => {
            Ok(set_category_colour(state, category, *colour))
        }
        Command::RemoveArticle(article) => Ok(vec![Event::ArticleRemoved(*article)]),
        Command::UpsertDailyMenu(menu) => upsert_menu(menu),
        Command::UpsertTable(table) => Ok(vec![Event::TableUpserted(table.clone())]),
        Command::RemoveTable(table) => {
            if state.occupied.contains_key(table) {
                return Err(Rejection::TableOccupied);
            }
            Ok(vec![Event::TableRemoved(*table)])
        }
        Command::UpsertStaff(staff) => Ok(vec![Event::StaffUpserted(staff.clone())]),
        Command::RemoveStaff(staff) => Ok(vec![Event::StaffRemoved(*staff)]),
        Command::SetSpecialPrice {
            sitting,
            unit,
            price,
        } => set_price(state, *sitting, *unit, *price),
        Command::RemoveServed { sitting, unit } => remove_served(state, cmd, now, *sitting, *unit),
        Command::Pay {
            sitting,
            payment,
            split,
            amount,
            due,
        } => {
            let shown = Shown {
                amount: *amount,
                due: *due,
            };
            pay(state, cmd, now, *sitting, *payment, split, shown)
        }
        Command::UndoPayment { sitting, payment } => {
            let sitting = open_sitting(state, *sitting)?;
            let found = sitting.payments.contains_key(payment);
            Ok(found
                .then_some(Event::PaymentUndone {
                    sitting: sitting.id,
                    payment: *payment,
                })
                .into_iter()
                .collect())
        }
        Command::CloseSitting { sitting } => close(state, cmd, now, *sitting),
        Command::ReopenSitting { sitting } => reopen(state, *sitting),
        Command::SetTableAllergies {
            sitting,
            added,
            removed,
            note,
        } => {
            let sitting = open_sitting(state, *sitting)?;
            let change = AllergyChange {
                joined: &[],
                told: added,
                removed,
                note: note.as_ref(),
            };
            let mut notices = Notices::new(cmd, sitting.id, now);
            let (mut events, warnings) = change.apply(sitting, &mut notices);
            events.extend(warnings);
            Ok(events)
        }
    }
}

fn open_sitting(state: &State, id: SittingId) -> Result<&Sitting, Rejection> {
    let sitting = state.sitting(id).ok_or(Rejection::UnknownSitting)?;
    if sitting.closed_at.is_some() {
        return Err(Rejection::SittingClosed);
    }
    Ok(sitting)
}

fn find_unit(
    state: &State,
    sitting: SittingId,
    unit: UnitId,
) -> Result<(&Sitting, &Unit), Rejection> {
    let sitting = open_sitting(state, sitting)?;
    let unit = sitting.units.get(&unit).ok_or(Rejection::UnknownUnit)?;
    Ok((sitting, unit))
}

/// Numbers the notices of one command.
struct Notices {
    command: CommandId,
    sitting: SittingId,
    at: Timestamp,
    next: u8,
}

impl Notices {
    fn new(cmd: &CommandEnvelope, sitting: SittingId, at: Timestamp) -> Self {
        Self {
            command: cmd.id,
            sitting,
            at,
            next: 0,
        }
    }

    fn raise(&mut self, audience: Audience, kind: NoticeKind) -> Event {
        let id = NoticeId {
            command: self.command,
            index: self.next,
        };
        self.next += 1;
        Event::NoticeRaised(Notice {
            id,
            audience,
            sitting: self.sitting,
            at: self.at,
            kind,
        })
    }
}

fn march(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: SittingId,
    section: SectionId,
) -> Result<Vec<Event>, Rejection> {
    let sitting = open_sitting(state, sitting)?;
    let section = sitting.section(section).ok_or(Rejection::UnknownSection)?;
    let units: Vec<_> = sitting
        .section_units(section.id)
        .filter(|unit| unit.state == UnitState::Waiting)
        .map(|unit| unit.id)
        .collect();
    if units.is_empty() {
        return Ok(Vec::new());
    }
    Ok(vec![Event::SectionMarched {
        sitting: sitting.id,
        section: section.id,
        march: March {
            command: cmd.id,
            taken_at: cmd.taken_at,
            at: now,
            units,
        },
    }])
}

fn undo_march(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: SittingId,
    section: SectionId,
    command: CommandId,
) -> Result<Vec<Event>, Rejection> {
    let sitting = open_sitting(state, sitting)?;
    let section = sitting.section(section).ok_or(Rejection::UnknownSection)?;
    let Some(march) = section
        .march
        .as_ref()
        .filter(|march| march.command == command)
    else {
        return Ok(Vec::new());
    };
    if cmd.taken_at.millis_since(march.taken_at) > UNDO_MARCH_MILLIS {
        return Err(Rejection::UndoExpired);
    }

    let mut units = Vec::new();
    let mut started: BTreeMap<Station, Vec<UnitId>> = BTreeMap::new();
    for unit in march.units.iter().filter_map(|id| sitting.units.get(id)) {
        if unit.section != Some(section.id) {
            continue;
        }
        match unit.state {
            UnitState::ToPrepare => {}
            UnitState::Preparing | UnitState::Ready => {
                started.entry(unit.station).or_default().push(unit.id);
            }
            UnitState::Waiting | UnitState::Served | UnitState::Cancelled => continue,
        }
        units.push(unit.id);
    }
    if units.is_empty() {
        return Ok(Vec::new());
    }

    let mut events = vec![Event::MarchUndone {
        sitting: sitting.id,
        section: section.id,
        units,
    }];
    let mut notices = Notices::new(cmd, sitting.id, now);
    for (station, units) in started {
        events.push(notices.raise(
            Audience::Station(station),
            NoticeKind::MarchUndone { units },
        ));
    }
    Ok(events)
}

fn upsert_menu(menu: &DailyMenu) -> Result<Vec<Event>, Rejection> {
    let prices = [menu.full, menu.half, menu.extra_dish];
    let supplements = menu.dishes.iter().map(|dish| dish.supplement);
    if prices
        .into_iter()
        .chain(supplements)
        .any(|price| price.0 < 0)
    {
        return Err(Rejection::NegativePrice(None));
    }
    Ok(vec![Event::DailyMenuUpserted(menu.clone())])
}

/// What changes in the allergies of a sitting and in their note.
struct AllergyChange<'a> {
    /// Those that only travel with an order.
    joined: &'a [Allergen],
    /// Those told by this command. They get its mark, so whoever removes one
    /// without having seen it leaves it.
    told: &'a [Allergen],
    removed: &'a [SeenAllergy],
    note: Option<&'a AllergyNote>,
}

impl AllergyChange<'_> {
    /// The changes, and the notices to the stations that already have units.
    fn apply(&self, sitting: &Sitting, notices: &mut Notices) -> (Vec<Event>, Vec<Event>) {
        let mut allergies = sitting.allergies.clone();
        let mut marks = sitting.allergy_marks.clone();
        for seen in self.removed {
            if marks.get(&seen.allergen).copied() == seen.added_by {
                allergies.remove(&seen.allergen);
                marks.remove(&seen.allergen);
            }
        }
        for allergen in self.joined {
            if allergies.insert(*allergen) {
                marks.insert(*allergen, notices.command);
            }
        }
        for allergen in self.told {
            allergies.insert(*allergen);
            marks.insert(*allergen, notices.command);
        }

        let mut events = Vec::new();
        let mut warnings = Vec::new();
        let added: Vec<_> = allergies.difference(&sitting.allergies).copied().collect();
        if allergies != sitting.allergies || marks != sitting.allergy_marks {
            events.push(Event::AllergiesSet {
                sitting: sitting.id,
                allergies: allergies.into_iter().collect(),
                marks,
            });
        }
        if !added.is_empty() {
            let kind = NoticeKind::AllergiesAdded { allergies: added };
            warnings.extend(warn_stations(sitting, &kind, notices));
        }
        let current = sitting.allergy_note.as_str();
        let note = self.note.map_or(current, |note| note.over(current));
        if note != current {
            events.push(Event::AllergyNoteSet {
                sitting: sitting.id,
                note: note.to_owned(),
            });
            let kind = NoticeKind::AllergyNoteChanged {
                note: note.to_owned(),
            };
            warnings.extend(warn_stations(sitting, &kind, notices));
        }
        (events, warnings)
    }
}

/// Tells every station that still has units of the sitting.
fn warn_stations(sitting: &Sitting, kind: &NoticeKind, notices: &mut Notices) -> Vec<Event> {
    let stations: BTreeSet<Station> = sitting
        .units
        .values()
        .filter(|unit| !matches!(unit.state, UnitState::Served | UnitState::Cancelled))
        .map(|unit| unit.station)
        .collect();
    stations
        .into_iter()
        .map(|station| notices.raise(Audience::Station(station), kind.clone()))
        .collect()
}

/// `None` when the sitting already has it. Only the extra course can be there
/// several times: any other becomes another name of the one there is.
fn add_section(sitting: &Sitting, id: SectionId, course: Course) -> Option<Event> {
    if sitting.section(id).is_some() {
        return None;
    }
    let same = sitting
        .sections
        .iter()
        .find(|other| other.course == course && course != Course::Extra);
    Some(match same {
        Some(same) => Event::SectionMerged {
            sitting: sitting.id,
            from: id,
            into: same.id,
        },
        None => Event::SectionAdded {
            sitting: sitting.id,
            section: id,
            course,
        },
    })
}

/// A unit that is served or paid stays as it is.
fn check_changeable(sitting: &Sitting, unit: &Unit) -> Result<(), Rejection> {
    if unit.state == UnitState::Served {
        return Err(Rejection::UnitServed);
    }
    if sitting.is_paid(unit.id) {
        return Err(Rejection::UnitPaid);
    }
    Ok(())
}

fn move_unit(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: SittingId,
    unit: UnitId,
    section: Option<SectionId>,
) -> Result<Vec<Event>, Rejection> {
    let (sitting, unit) = find_unit(state, sitting, unit)?;
    if unit.state == UnitState::Cancelled {
        return Err(Rejection::UnitCancelled);
    }
    check_changeable(sitting, unit)?;
    let to = match section {
        Some(id) => Some(sitting.section(id).ok_or(Rejection::UnknownSection)?.id),
        None if unit.station == Station::Bar => None,
        None => return Err(Rejection::NeedsSection(unit.id)),
    };
    if to == unit.section {
        return Ok(Vec::new());
    }

    // The unit joins the others of the section: out if they are, waiting if
    // they wait or there is nobody yet.
    let waits =
        to.is_some_and(|to| sitting.is_waiting(to) || sitting.section_units(to).next().is_none());
    let (unit_state, out_at) = if waits {
        (UnitState::Waiting, None)
    } else if unit.state == UnitState::Waiting {
        (UnitState::ToPrepare, Some(now))
    } else {
        (unit.state, unit.out_at)
    };
    Ok(vec![
        Event::UnitMoved {
            sitting: sitting.id,
            unit: unit.id,
            section: to,
            state: unit_state,
            out_at,
        },
        Notices::new(cmd, sitting.id, now).raise(
            Audience::Station(unit.station),
            NoticeKind::UnitMoved {
                unit: unit.id,
                from: unit.section,
                to,
            },
        ),
    ])
}

fn cancel_unit(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: SittingId,
    unit: UnitId,
) -> Result<Vec<Event>, Rejection> {
    let (sitting, unit) = find_unit(state, sitting, unit)?;
    if unit.state == UnitState::Cancelled {
        return Ok(Vec::new());
    }
    check_changeable(sitting, unit)?;
    check_covered(sitting, unit.id, |unit| unit.state = UnitState::Cancelled)?;
    Ok(vec![
        Event::UnitCancelled {
            sitting: sitting.id,
            unit: unit.id,
        },
        Notices::new(cmd, sitting.id, now).raise(
            Audience::Station(unit.station),
            NoticeKind::UnitCancelled { unit: unit.id },
        ),
    ])
}

/// What has been charged has to stay covered when a unit changes: no negative
/// balances. The bill is worked out again, as a dish changes the price of its
/// whole menu.
fn check_covered(
    sitting: &Sitting,
    unit: UnitId,
    change: impl FnOnce(&mut Unit),
) -> Result<(), Rejection> {
    let mut after = sitting.clone();
    if let Some(unit) = after.units.get_mut(&unit) {
        change(unit);
    }
    let after = bill::of(&after);
    if after.total < after.paid {
        return Err(Rejection::UnitPaid);
    }
    Ok(())
}

fn set_price(
    state: &State,
    sitting: SittingId,
    unit: UnitId,
    price: Cents,
) -> Result<Vec<Event>, Rejection> {
    let (sitting, unit) = find_unit(state, sitting, unit)?;
    if unit.article.is_some() {
        return Err(Rejection::NotSpecial(unit.id));
    }
    if unit.state == UnitState::Cancelled {
        return Err(Rejection::UnitCancelled);
    }
    if price.0 < 0 {
        return Err(Rejection::NegativePrice(Some(unit.id)));
    }
    if unit.price == Some(price) {
        return Ok(Vec::new());
    }
    if sitting.is_paid(unit.id) {
        return Err(Rejection::UnitPaid);
    }
    check_covered(sitting, unit.id, |unit| unit.price = Some(price))?;
    Ok(vec![Event::PriceSet {
        sitting: sitting.id,
        unit: unit.id,
        price,
    }])
}

/// Only for what is already on the table: the rest is cancelled.
fn remove_served(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: SittingId,
    unit: UnitId,
) -> Result<Vec<Event>, Rejection> {
    let (sitting, unit) = find_unit(state, sitting, unit)?;
    match unit.state {
        UnitState::Served => {}
        UnitState::Cancelled => return Ok(Vec::new()),
        from => {
            return Err(Rejection::InvalidTransition {
                from,
                to: UnitState::Cancelled,
            });
        }
    }
    if sitting.is_paid(unit.id) {
        return Err(Rejection::UnitPaid);
    }
    check_covered(sitting, unit.id, |unit| unit.state = UnitState::Cancelled)?;
    Ok(vec![Event::ServedRemoved {
        sitting: sitting.id,
        unit: unit.id,
        by: TakenOff {
            staff: cmd.staff,
            at: now,
        },
    }])
}

/// The figures on the screen of whoever charges.
struct Shown {
    amount: Cents,
    due: Cents,
}

fn pay(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: SittingId,
    payment: PaymentId,
    split: &Split,
    shown: Shown,
) -> Result<Vec<Event>, Rejection> {
    let sitting = open_sitting(state, sitting)?;
    let bill = bill(state, sitting.id);
    // Less to pay than shown is somebody else charging first, unless nobody has
    // paid: then a unit was cancelled, removed or repriced.
    let charged_since = bill.due < shown.due && bill.paid.0 > 0;
    if sitting.payments.contains_key(&payment) || charged_since {
        return Err(Rejection::AlreadyPaid);
    }
    if bill.due != shown.due {
        return Err(Rejection::BillChanged);
    }
    let charge = bill.charge(split)?;
    if charge.amount != shown.amount {
        return Err(Rejection::BillChanged);
    }
    Ok(vec![Event::PaymentRecorded {
        sitting: sitting.id,
        payment: Payment {
            id: payment,
            split: split.clone(),
            amount: charge.amount,
            units: charge.units,
            staff: cmd.staff,
            at: taken(cmd, now),
        },
    }])
}

/// When it was done, which without network is long before it arrives: never
/// later than now.
fn taken(cmd: &CommandEnvelope, now: Timestamp) -> Timestamp {
    cmd.taken_at.min(now)
}

/// When the people of `sitting` left their table: when it was taken, but never
/// before the last thing they did, nor before the mark the table already has.
/// An order for the next people, taken after, is then never older than it.
fn freed_time(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: &Sitting,
) -> Timestamp {
    let units = sitting.units.values().map(|unit| unit.taken_at);
    let payments = sitting.payments.values().map(|payment| payment.at);
    let marches = sitting.sections.iter().filter_map(|section| {
        let march = section.march.as_ref()?;
        Some(march.taken_at)
    });
    units
        .chain(payments)
        .chain(marches)
        .chain(state.freed_at.get(&sitting.table).copied())
        .chain([sitting.opened_at, cmd.taken_at])
        .max()
        .map_or(now, |last| last.min(now))
}

fn close(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: SittingId,
) -> Result<Vec<Event>, Rejection> {
    let sitting = state.sitting(sitting).ok_or(Rejection::UnknownSitting)?;
    if sitting.closed_at.is_some() {
        return Ok(Vec::new());
    }
    let bill = bill(state, sitting.id);
    if let Some(unit) = bill.unpriced() {
        return Err(Rejection::MissingPrice(unit));
    }
    if bill.due.0 != 0 {
        return Err(Rejection::NotSettled);
    }
    Ok(vec![Event::SittingClosed {
        sitting: sitting.id,
        at: freed_time(state, cmd, now, sitting),
    }])
}

/// Only while nobody else has used the table.
fn reopen(state: &State, sitting: SittingId) -> Result<Vec<Event>, Rejection> {
    let sitting = state.sitting(sitting).ok_or(Rejection::UnknownSitting)?;
    let Some(closed_at) = sitting.closed_at else {
        return Ok(Vec::new());
    };
    if !state.tables.contains_key(&sitting.table) {
        return Err(Rejection::UnknownTable);
    }
    if state.occupied.contains_key(&sitting.table) {
        return Err(Rejection::TableOccupied);
    }
    // Somebody who sat there after, and left, moved this mark.
    if state.freed_at.get(&sitting.table) != Some(&closed_at) {
        return Err(Rejection::TableReused);
    }
    Ok(vec![Event::SittingReopened {
        sitting: sitting.id,
    }])
}

/// Sets the state when it is the `next` one; nothing to do when it is already
/// there, as when two tablets tap at once.
fn set_state(
    sitting: &Sitting,
    unit: &Unit,
    to: UnitState,
    next: Option<UnitState>,
) -> Result<Vec<Event>, Rejection> {
    // Waiting and cancelled are not reached by tapping, not even as a repeat.
    let tappable = !matches!(to, UnitState::Waiting | UnitState::Cancelled);
    if unit.state == to && tappable {
        return Ok(Vec::new());
    }
    if next != Some(to) {
        return Err(Rejection::InvalidTransition {
            from: unit.state,
            to,
        });
    }
    Ok(vec![Event::UnitStateSet {
        sitting: sitting.id,
        unit: unit.id,
        state: to,
    }])
}

fn move_sitting(
    state: &State,
    cmd: &CommandEnvelope,
    now: Timestamp,
    sitting: SittingId,
    table: TableId,
) -> Result<Vec<Event>, Rejection> {
    let sitting = open_sitting(state, sitting)?;
    if sitting.table == table {
        return Ok(Vec::new());
    }
    if !state.tables.contains_key(&table) {
        return Err(Rejection::UnknownTable);
    }
    if state.occupied.contains_key(&table) {
        return Err(Rejection::TableOccupied);
    }
    Ok(vec![Event::SittingMoved {
        sitting: sitting.id,
        table,
        at: freed_time(state, cmd, now, sitting),
    }])
}

/// The fields of `Command::SendOrder`.
struct Order<'a> {
    table: TableId,
    sitting: SittingId,
    allergies: &'a [Allergen],
    told: &'a [Allergen],
    allergy_note: Option<&'a AllergyNote>,
    sections: &'a [NewSection],
    lines: &'a [OrderLine],
    release: Release,
}

/// Where an order goes.
enum Target<'a> {
    Known(&'a Sitting),
    /// The table was free for the waiter, but another device opened it first.
    Merge(&'a Sitting),
    New(Box<Sitting>),
}

impl Order<'_> {
    fn send(
        &self,
        state: &State,
        cmd: &CommandEnvelope,
        now: Timestamp,
    ) -> Result<Vec<Event>, Rejection> {
        self.check(state)?;

        let mut events = Vec::new();
        let mut merged_with: Option<DeviceId> = None;
        // A copy to see what each event leaves behind.
        let mut sitting = match self.target(state, cmd, now)? {
            Target::Known(sitting) => sitting.clone(),
            Target::Merge(sitting) => {
                events.push(Event::SittingMerged {
                    from: self.sitting,
                    into: sitting.id,
                });
                merged_with = Some(sitting.device);
                sitting.clone()
            }
            Target::New(sitting) => {
                events.push(Event::SittingOpened {
                    sitting: sitting.id,
                    table: sitting.table,
                    device: sitting.device,
                    at: sitting.opened_at,
                });
                *sitting
            }
        };

        // The sitting does not hold the units of this order yet: those leave
        // with the allergies.
        let mut notices = Notices::new(cmd, sitting.id, now);
        let change = AllergyChange {
            joined: self.allergies,
            told: self.told,
            removed: &[],
            note: self.allergy_note,
        };
        let (changes, warnings) = change.apply(&sitting, &mut notices);
        events.extend(changes);
        for section in self.sections {
            if let Some(event) = add_section(&sitting, section.id, section.course) {
                sitting.evolve(&event);
                events.push(event);
            }
        }

        self.check_groups(&sitting)?;
        let released = self.released(state, &sitting)?;
        let mut stock: BTreeMap<ArticleId, u32> = BTreeMap::new();
        let mut skipped = Vec::new();
        for line in self.lines {
            let section = resolve(&sitting, line.section)?;
            let mut unit = match self.unit(state, &mut stock, line)? {
                Ok(unit) => unit,
                Err(reason) => {
                    skipped.push(SkippedLine {
                        line: line.clone(),
                        reason,
                    });
                    continue;
                }
            };
            // A later dish joins its menu at the prices the first one had.
            if let Some(menu) = &mut unit.menu
                && let Some(kept) = sitting
                    .units
                    .values()
                    .filter_map(|other| other.menu.as_deref())
                    .find(|other| other.group == menu.group)
            {
                menu.name.clone_from(&kept.name);
                menu.prices = kept.prices;
            }
            unit.section = section;
            if section.is_none_or(|section| released.contains(&section)) {
                unit.state = UnitState::ToPrepare;
                unit.out_at = Some(now);
            }
            unit.staff = cmd.staff;
            unit.taken_at = cmd.taken_at;
            unit.sent_at = now;
            events.push(Event::UnitSent {
                sitting: sitting.id,
                unit,
            });
        }
        for (article, left) in stock {
            events.push(Event::StockSet {
                article,
                left: Some(left),
            });
        }

        events.extend(warnings);
        if let Some(first) = merged_with {
            for device in BTreeSet::from([first, cmd.device]) {
                events.push(notices.raise(Audience::Device(device), NoticeKind::OrdersMerged));
            }
        }
        if !skipped.is_empty() {
            events.push(notices.raise(
                Audience::Device(cmd.device),
                NoticeKind::LinesSkipped { lines: skipped },
            ));
        }
        Ok(events)
    }

    /// What is wrong whatever the table.
    fn check(&self, state: &State) -> Result<(), Rejection> {
        if self.lines.is_empty() {
            return Err(Rejection::EmptyOrder);
        }
        let mut seen = BTreeSet::new();
        for line in self.lines {
            let sent = state
                .sittings
                .values()
                .any(|sitting| sitting.units.contains_key(&line.unit));
            if sent || !seen.insert(line.unit) {
                return Err(Rejection::DuplicateUnit(line.unit));
            }
            let price = match &line.item {
                LineItem::Article { price, .. } => Some(price),
                LineItem::Special { text, price, .. } => {
                    if text.trim().is_empty() {
                        return Err(Rejection::EmptySpecial(line.unit));
                    }
                    price.as_ref()
                }
                LineItem::MenuDish { .. } => None,
            };
            if price.is_some_and(|price| price.0 < 0) {
                return Err(Rejection::NegativePrice(Some(line.unit)));
            }
            if line.section.is_none() && station(state, line) == Some(Station::Kitchen) {
                return Err(Rejection::NeedsSection(line.unit));
            }
        }
        Ok(())
    }

    /// The dishes of a group make one menu, and its identifier belongs to no
    /// ordinary unit: the bill names a menu by it.
    fn check_groups(&self, sitting: &Sitting) -> Result<(), Rejection> {
        let mut groups = BTreeMap::new();
        let mut ordinary = BTreeSet::new();
        for unit in sitting.units.values() {
            match &unit.menu {
                Some(kept) => {
                    groups.insert(kept.group, kept.menu);
                }
                None => {
                    ordinary.insert(unit.id);
                }
            }
        }
        for line in self.lines {
            match &line.item {
                LineItem::MenuDish { menu, group, .. } => {
                    if *groups.entry(*group).or_insert(*menu) != *menu {
                        return Err(Rejection::BadGroup(*group));
                    }
                }
                LineItem::Article { .. } | LineItem::Special { .. } => {
                    ordinary.insert(line.unit);
                }
            }
        }
        match groups.keys().find(|group| ordinary.contains(group)) {
            Some(group) => Err(Rejection::BadGroup(*group)),
            None => Ok(()),
        }
    }

    fn target<'s>(
        &self,
        state: &'s State,
        cmd: &CommandEnvelope,
        now: Timestamp,
    ) -> Result<Target<'s>, Rejection> {
        // The people the waiter saw, wherever they are now.
        if state.sitting(self.sitting).is_some() {
            return open_sitting(state, self.sitting).map(Target::Known);
        }
        if !state.tables.contains_key(&self.table) {
            return Err(Rejection::UnknownTable);
        }
        // The table looked free then, and since then somebody sat there and
        // left: the order was for them, not for whoever is there now.
        if state
            .freed_at
            .get(&self.table)
            .is_some_and(|freed_at| cmd.taken_at < *freed_at)
        {
            return Err(Rejection::SittingClosed);
        }
        let there = state
            .occupied
            .get(&self.table)
            .and_then(|sitting| state.sittings.get(sitting));
        Ok(match there {
            Some(sitting) => Target::Merge(sitting),
            None => Target::New(Box::new(Sitting::new(
                self.sitting,
                self.table,
                cmd.device,
                taken(cmd, now),
            ))),
        })
    }

    /// The sections that go out with this order. Lines that end up skipped
    /// count: while the waiter changes them, the next section must not jump
    /// ahead.
    fn released(&self, state: &State, sitting: &Sitting) -> Result<BTreeSet<SectionId>, Rejection> {
        let mut used = BTreeSet::new();
        for line in self.lines {
            used.extend(resolve(sitting, line.section)?);
        }
        let in_order = sitting
            .sections
            .iter()
            .map(|section| section.id)
            .filter(|section| used.contains(section));

        Ok(match self.release {
            Release::All => used,
            Release::Hold => BTreeSet::new(),
            Release::First => {
                let only_drinks = self
                    .lines
                    .iter()
                    .all(|line| station(state, line) == Some(Station::Bar));
                let some_now = self.lines.iter().any(|line| line.section.is_none());
                if only_drinks && some_now {
                    BTreeSet::new()
                } else if let Some(next) = sitting.next_section() {
                    let earlier = sitting
                        .sections
                        .iter()
                        .map(|section| section.id)
                        .take_while(|section| *section != next.id)
                        .collect::<BTreeSet<_>>();
                    in_order
                        .filter(|section| earlier.contains(section))
                        .collect()
                } else {
                    in_order.take(1).collect()
                }
            }
        })
    }

    /// The unit of a line, still waiting and without the data of the order, or
    /// why it is left out.
    fn unit(
        &self,
        state: &State,
        stock: &mut BTreeMap<ArticleId, u32>,
        line: &OrderLine,
    ) -> Result<Result<Unit, SkipReason>, Rejection> {
        let unit = Unit {
            id: line.unit,
            article: None,
            name: String::new(),
            price: None,
            station: Station::Kitchen,
            choices: Vec::new(),
            removed: Vec::new(),
            note: line.note.clone(),
            section: None,
            state: UnitState::Waiting,
            staff: None,
            taken_at: Timestamp::default(),
            sent_at: Timestamp::default(),
            out_at: None,
            taken_off: None,
            menu: None,
        };
        Ok(match &line.item {
            LineItem::Article {
                article,
                price,
                choices,
                removed,
            } => match take(state, stock, *article) {
                Ok(article) => Ok(Unit {
                    article: Some(article.id),
                    name: article.name.clone(),
                    price: Some(*price),
                    station: article.station,
                    choices: choices.clone(),
                    removed: removed.clone(),
                    ..unit
                }),
                Err(reason) => Err(reason),
            },
            LineItem::Special {
                text,
                station,
                price,
            } => Ok(Unit {
                name: text.trim().to_owned(),
                price: *price,
                station: *station,
                ..unit
            }),
            LineItem::MenuDish {
                menu,
                group,
                article,
                choices,
                removed,
            } => {
                // A dish that is no longer on the menu is as gone as its article.
                let found = state.menus.get(menu).and_then(|menu| {
                    let dish = menu.dishes.iter().find(|dish| dish.article == *article)?;
                    Some((menu, dish))
                });
                match found {
                    Some((menu, dish)) => take(state, stock, *article).map(|article| {
                        // Never below zero: one more dish cannot make a bill
                        // that is already paid cheaper.
                        let chosen = article.supplement(choices);
                        let supplement = Cents(dish.supplement.0.saturating_add(chosen.0).max(0));
                        Unit {
                            article: Some(article.id),
                            name: article.name.clone(),
                            price: Some(supplement),
                            station: article.station,
                            choices: choices.clone(),
                            removed: removed.clone(),
                            menu: Some(Box::new(InMenu {
                                menu: menu.id,
                                name: menu.name.clone(),
                                group: *group,
                                course: dish.course,
                                supplement,
                                prices: menu.prices(),
                            })),
                            ..unit
                        }
                    }),
                    None => Err(SkipReason::Removed),
                }
            }
        })
    }
}

/// Takes one of what is left of an article. `stock` holds the counts this order
/// has changed.
fn take<'s>(
    state: &'s State,
    stock: &mut BTreeMap<ArticleId, u32>,
    id: ArticleId,
) -> Result<&'s Article, SkipReason> {
    let article = state.articles.get(&id).ok_or(SkipReason::Removed)?;
    let left = stock.get(&id).or_else(|| state.stock.get(&id)).copied();
    if let Some(left) = left {
        let left = left.checked_sub(1).ok_or(SkipReason::SoldOut)?;
        stock.insert(id, left);
    }
    Ok(article)
}

/// `None` when the article is no longer on the menu.
fn station(state: &State, line: &OrderLine) -> Option<Station> {
    match &line.item {
        LineItem::Special { station, .. } => Some(*station),
        LineItem::Article { article, .. } | LineItem::MenuDish { article, .. } => {
            state.articles.get(article).map(|article| article.station)
        }
    }
}

/// The real name of a section, or `None` for "now".
fn resolve(sitting: &Sitting, id: Option<SectionId>) -> Result<Option<SectionId>, Rejection> {
    id.map(|id| {
        sitting
            .section(id)
            .map(|section| section.id)
            .ok_or(Rejection::UnknownSection)
    })
    .transpose()
}
