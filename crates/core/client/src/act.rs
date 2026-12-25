//! What a tap does: checked with the rules, kept on disk and painted before
//! anything goes out.

use std::collections::BTreeMap;

use domain::{
    Allergen, AllergyNote, Article, Cents, Command, CommandEnvelope, CommandId, ComponentId,
    Course, LineItem, MenuCourse, NewSection, OrderLine, PaymentId, RemovedComponent, Role,
    SectionId, Sitting, SittingId, Split, State, Station, TableId, TableKind, Timestamp, UnitId,
    UnitState, bill, decide,
};
use protocol::ClientMessage;

use crate::{
    ActResult, Action, Draft, DraftItem, DraftLine, Entry, Inner, Look, Problem, Refusal,
    ShownAllergies, Started, Topic,
    ids::new_uuid,
    views::{both_allergies, last_round, order_allergies, sitting_of, table_at, table_note},
};

pub(crate) fn act(inner: &mut Inner, action: Action, now: Timestamp) -> ActResult {
    match action {
        Action::DraftAdd {
            table,
            article,
            choices,
            removed,
            note,
        } => {
            let Some(found) = inner.state.articles.get(&article) else {
                return refused(Refusal::Unknown);
            };
            let line = DraftLine {
                unit: UnitId(new_uuid(now)),
                item: DraftItem::Article {
                    article,
                    choices,
                    removed,
                },
                course: found.course,
                note,
            };
            edit_draft(inner, table, now, |draft| {
                draft.lines.push(line);
                true
            })
        }
        Action::DraftAddSpecial {
            table,
            text,
            station,
            price,
            course,
        } => {
            let line = DraftLine {
                unit: UnitId(new_uuid(now)),
                item: DraftItem::Special {
                    text,
                    station,
                    price,
                },
                // A kitchen dish needs a turn: the main one, unless told.
                course: course.or((station == Station::Kitchen).then_some(Course::Mains)),
                note: String::new(),
            };
            edit_draft(inner, table, now, |draft| {
                draft.lines.push(line);
                true
            })
        }
        Action::DraftAddMenuDish {
            table,
            menu,
            person,
            article,
            choices,
            removed,
        } => {
            let Some(dish) = inner
                .state
                .menus
                .get(&menu)
                .and_then(|found| found.dishes.iter().find(|dish| dish.article == article))
            else {
                return refused(Refusal::Unknown);
            };
            let course = match dish.course {
                MenuCourse::Starter => Some(Course::Starters),
                MenuCourse::Main => Some(Course::Mains),
                MenuCourse::Dessert => Some(Course::Desserts),
                MenuCourse::Drink => None,
            };
            let unit = UnitId(new_uuid(now));
            let line = DraftLine {
                unit,
                item: DraftItem::MenuDish {
                    menu,
                    group: person.unwrap_or(unit),
                    article,
                    choices,
                    removed,
                },
                course,
                note: String::new(),
            };
            edit_draft(inner, table, now, |draft| {
                draft.lines.push(line);
                true
            })
        }
        Action::DraftSetCourse {
            table,
            unit,
            course,
        } => edit_line(inner, table, unit, now, |line| line.course = course),
        Action::DraftSetNote { table, unit, note } => {
            edit_line(inner, table, unit, now, |line| line.note = note)
        }
        Action::DraftRemove { table, unit } => edit_draft(inner, table, now, |draft| {
            let before = draft.lines.len();
            draft.lines.retain(|line| line.unit != unit);
            pass_on_group(draft, unit);
            draft.lines.len() != before
        }),
        Action::DraftDuplicate { table, unit } => {
            let copy = UnitId(new_uuid(now));
            edit_draft(inner, table, now, |draft| {
                let found = draft.lines.iter().find(|line| {
                    line.unit == unit && !matches!(line.item, DraftItem::MenuDish { .. })
                });
                let Some(mut line) = found.cloned() else {
                    return false;
                };
                line.unit = copy;
                draft.lines.push(line);
                true
            })
        }
        Action::DraftCopyPerson { table, person } => edit_draft(inner, table, now, |draft| {
            let mut copies: Vec<DraftLine> = draft
                .lines
                .iter()
                .filter(
                    |line| matches!(line.item, DraftItem::MenuDish { group, .. } if group == person),
                )
                .cloned()
                .collect();
            let mut head = None;
            for line in &mut copies {
                line.unit = UnitId(new_uuid(now));
                line.note = String::new();
                let first = *head.get_or_insert(line.unit);
                if let DraftItem::MenuDish { group, .. } = &mut line.item {
                    *group = first;
                }
            }
            let any = !copies.is_empty();
            draft.lines.append(&mut copies);
            any
        }),
        Action::DraftRepeat { table } => {
            let lines = round(inner, table, now);
            edit_draft(inner, table, now, |draft| {
                let any = !lines.is_empty();
                draft.lines.extend(lines);
                any
            })
        }
        Action::RepeatRound { table } => {
            let draft = Draft {
                lines: round(inner, table, now),
                ..Draft::default()
            };
            if draft.lines.is_empty() {
                return refused(Refusal::EmptyDraft);
            }
            match order(&inner.state, table, &draft, domain::Release::First, now) {
                Some(command) => queue(inner, command, now),
                None => refused(Refusal::Unknown),
            }
        }
        Action::DraftClear { table } => {
            if drop_draft(inner, table) {
                ActResult::Done
            } else {
                refused(Refusal::Storage)
            }
        }
        Action::DraftAllergies {
            table,
            allergies,
            note,
            seen,
        } => {
            let result = edit_draft(inner, table, now, |draft| {
                let (allergies, note) = told(draft, &allergies, &note, &seen);
                draft.allergies = Some(allergies);
                draft.allergy_note = note;
                true
            });
            if result == ActResult::Done {
                answer_allergies(inner, table);
            }
            result
        }
        Action::DraftKeep { table } => {
            let started = Started::now(&inner.state, table, inner.corrected(now));
            edit_draft(inner, table, now, |draft| {
                draft.started = Some(started);
                true
            })
        }
        Action::SendDraft { table, release } => send_draft(inner, table, release, now),
        Action::March { sitting, section } => {
            queue(inner, Command::March { sitting, section }, now)
        }
        Action::AddSection { sitting, course } => queue(
            inner,
            Command::AddSection {
                sitting,
                section: SectionId(new_uuid(now)),
                course,
            },
            now,
        ),
        Action::UndoMarch { sitting, section } => {
            let march = inner
                .state
                .sitting(sitting)
                .and_then(|found| found.section(section))
                .and_then(|found| found.march.as_ref())
                .map(|march| march.command);
            match march {
                Some(march) => queue(
                    inner,
                    Command::UndoMarch {
                        sitting,
                        section,
                        march,
                    },
                    now,
                ),
                None => refused(Refusal::Unknown),
            }
        }
        Action::MoveUnit {
            sitting,
            unit,
            section,
        } => queue(
            inner,
            Command::MoveUnit {
                sitting,
                unit,
                section,
            },
            now,
        ),
        Action::CancelUnit { sitting, unit } => {
            queue(inner, Command::CancelUnit { sitting, unit }, now)
        }
        Action::Tap { sitting, unit } => {
            let next = inner
                .state
                .sitting(sitting)
                .and_then(|found| found.units.get(&unit))
                .map(|found| found.station.tap(found.state));
            match next {
                Some(Some(state)) => queue(
                    inner,
                    Command::SetUnitState {
                        sitting,
                        unit,
                        state,
                    },
                    now,
                ),
                Some(None) => refused(Refusal::NotAllowed),
                None => refused(Refusal::Unknown),
            }
        }
        Action::MarkServed { sitting, unit } => {
            queue(inner, Command::MarkServed { sitting, unit }, now)
        }
        Action::AcknowledgeNotice { notice } => {
            queue(inner, Command::AcknowledgeNotice { notice }, now)
        }
        Action::SetTableAllergies {
            sitting,
            allergies,
            note,
            seen,
        } => {
            let table = inner.state.sitting(sitting).map(|found| found.table);
            let nothing = Draft::default();
            let draft = table.and_then(|table| inner.drafts.get(&table));
            let (added, note) = told(draft.unwrap_or(&nothing), &allergies, &note, &seen);
            let removed = seen
                .allergies
                .into_iter()
                .filter(|shown| !allergies.contains(&shown.allergen))
                .collect();
            let command = Command::SetTableAllergies {
                sitting,
                added,
                removed,
                note,
            };
            let result = queue(inner, command, now);
            if let (ActResult::Queued(_), Some(table)) = (&result, table) {
                drop_allergies(inner, table);
                answer_allergies(inner, table);
            }
            result
        }
        Action::MoveSitting { sitting, table } => {
            queue(inner, Command::MoveSitting { sitting, table }, now)
        }
        Action::SetSoldOut {
            article,
            availability,
        } => queue(
            inner,
            Command::SetSoldOut {
                article,
                availability,
            },
            now,
        ),
        Action::SetSpecialPrice {
            sitting,
            unit,
            price,
        } => queue(
            inner,
            Command::SetSpecialPrice {
                sitting,
                unit,
                price,
            },
            now,
        ),
        Action::RemoveServed { sitting, unit } => {
            queue(inner, Command::RemoveServed { sitting, unit }, now)
        }
        Action::Pay {
            sitting,
            split,
            amount,
            due,
        } => {
            let command = Command::Pay {
                sitting,
                payment: PaymentId(new_uuid(now)),
                split,
                amount,
                due,
            };
            online_queue(inner, command, now)
        }
        Action::UndoPayment { sitting, payment } => {
            online_queue(inner, Command::UndoPayment { sitting, payment }, now)
        }
        Action::CloseSitting { sitting } => {
            let table = inner.state.sitting(sitting).map(|found| found.table);
            let result = online_queue(inner, Command::CloseSitting { sitting }, now);
            // What was half written leaves with the people who asked for it.
            if let (ActResult::Queued(_), Some(table)) = (&result, table) {
                drop_draft(inner, table);
            }
            result
        }
        Action::ReopenSitting { sitting } => {
            online_queue(inner, Command::ReopenSitting { sitting }, now)
        }
        Action::Charge { sitting } => charge(inner, sitting, now),
        Action::UndoCharge { sitting } => undo_charge(inner, sitting, now),
        Action::Ready { sitting, units } => ready(inner, sitting, &units, now),
        Action::Admin(command) => match command {
            Command::UpsertArticle(_)
            | Command::RemoveArticle(_)
            | Command::UpsertDailyMenu(_)
            | Command::UpsertTable(_)
            | Command::RemoveTable(_)
            | Command::UpsertStaff(_)
            | Command::RemoveStaff(_)
            | Command::SetCategoryColour { .. } => online_queue(inner, command, now),
            _ => refused(Refusal::NotAllowed),
        },
        Action::StartShift { staff, pin } => {
            request(inner, ClientMessage::StartShift { staff, pin })
        }
        Action::EndShift => {
            inner.session.staff = None;
            inner.save_session();
            ActResult::Done
        }
        Action::ChangeRole { role, pin } => {
            if inner.queue.waiting() > 0 {
                return refused(Refusal::QueueNotEmpty);
            }
            request(inner, ClientMessage::ChangeRole { role, pin })
        }
        Action::SetAdminPin { pin } => request(inner, ClientMessage::SetAdminPin { pin }),
        Action::SetStaffPin { staff, pin } => {
            request(inner, ClientMessage::SetStaffPin { staff, pin })
        }
        Action::CreatePairing { role } => request(inner, ClientMessage::CreatePairing { role }),
        Action::ListDevices => request(inner, ClientMessage::ListDevices),
        Action::BackupStatus => request(inner, ClientMessage::BackupStatus),
        Action::UnlinkDevice { device } => request(inner, ClientMessage::UnlinkDevice { device }),
        Action::SetWifi { name, password } => {
            request(inner, ClientMessage::SetWifi { name, password })
        }
        Action::Retake { command } => retake(inner, command, now),
        Action::Dismiss { command } => {
            let before = inner.problems.len();
            inner
                .problems
                .retain(|problem| problem.envelope.id != command);
            if inner.problems.len() == before {
                return refused(Refusal::Unknown);
            }
            let _ = inner.store.remove_problem(command);
            inner.touch(&[Topic::Connection, Topic::Tables]);
            ActResult::Done
        }
    }
}

fn charge(inner: &mut Inner, sitting: SittingId, now: Timestamp) -> ActResult {
    if !inner.online() {
        return refused(Refusal::Offline);
    }
    let mut payment = None;
    if bill(&inner.state, sitting).due.0 > 0 {
        let paid = |inner: &Inner| -> Vec<PaymentId> {
            inner
                .state
                .sitting(sitting)
                .map_or_else(Vec::new, |found| found.payments.keys().copied().collect())
        };
        let before = paid(inner);
        let due = bill(&inner.state, sitting).due;
        let all = Action::Pay {
            sitting,
            split: Split::Equal { parts: 1 },
            amount: due,
            due,
        };
        let taken = act(inner, all, now);
        if matches!(taken, ActResult::Refused(_)) {
            return taken;
        }
        payment = paid(inner).into_iter().find(|id| !before.contains(id));
    }
    let table = inner.state.sitting(sitting).map(|found| found.table);
    let closed = online_queue(inner, Command::CloseSitting { sitting }, now);
    if matches!(closed, ActResult::Refused(_)) {
        if let Some(payment) = payment {
            online_queue(inner, Command::UndoPayment { sitting, payment }, now);
        }
        return closed;
    }
    if let Some(table) = table {
        drop_draft(inner, table);
    }
    inner.charged.insert(sitting, payment);
    closed
}

fn undo_charge(inner: &mut Inner, sitting: SittingId, now: Timestamp) -> ActResult {
    let Some(payment) = inner.charged.get(&sitting).copied() else {
        return refused(Refusal::Unknown);
    };
    let reopened = online_queue(inner, Command::ReopenSitting { sitting }, now);
    if matches!(reopened, ActResult::Refused(_)) {
        return reopened;
    }
    inner.charged.remove(&sitting);
    match payment {
        Some(payment) => online_queue(inner, Command::UndoPayment { sitting, payment }, now),
        None => reopened,
    }
}

/// Taps each unit on until it is ready, so a second press changes nothing.
fn ready(inner: &mut Inner, sitting: SittingId, units: &[UnitId], now: Timestamp) -> ActResult {
    let mut result = ActResult::Done;
    for &unit in units {
        while inner
            .state
            .sitting(sitting)
            .and_then(|found| found.units.get(&unit))
            .is_some_and(|found| matches!(found.state, UnitState::ToPrepare | UnitState::Preparing))
        {
            result = act(inner, Action::Tap { sitting, unit }, now);
            if matches!(result, ActResult::Refused(_)) {
                return result;
            }
        }
    }
    result
}

fn refused(refusal: Refusal) -> ActResult {
    ActResult::Refused(refusal)
}

/// `false` if the disk failed, which only brings it back on restart.
fn drop_draft(inner: &mut Inner, table: TableId) -> bool {
    inner.drafts.remove(&table);
    let dropped = inner.store.delete_draft(table).is_ok();
    inner.touch(&[Topic::Drafts]);
    dropped
}

/// After any change of the tables: each draft finds its people, and goes where
/// they are now, whoever moved them.
pub(crate) fn place_drafts(inner: &mut Inner) {
    seat_drafts(inner);
    // All at once: two tables may have changed places.
    let moves: Vec<(TableId, TableId)> = inner
        .drafts
        .iter()
        .filter_map(|(&from, draft)| {
            let Some(Started::Seated(sitting)) = draft.started else {
                return None;
            };
            let found = inner.state.sitting(sitting)?;
            let moved = found.closed_at.is_none() && found.table != from && !draft.is_blank();
            // The bar could not see it at a table of the room: it stays, and asks.
            (moved && takes_orders(inner, found.table)).then_some((from, found.table))
        })
        .collect();
    if moves.is_empty() {
        return;
    }
    let moving: Vec<(TableId, Draft)> = moves
        .iter()
        .filter_map(|(from, to)| Some((*to, inner.drafts.remove(from)?)))
        .collect();
    for (to, moved) in moving {
        join_draft(inner, to, moved);
    }
    for (from, _) in moves {
        if !inner.drafts.contains_key(&from) {
            let _ = inner.store.delete_draft(from);
        }
    }
    inner.touch(&[Topic::Drafts]);
}

/// A draft started at a free table is for the first people seen there, unless
/// somebody left it in between. So is one saved before drafts said who for.
fn seat_drafts(inner: &mut Inner) {
    for (&table, draft) in &mut inner.drafts {
        let seated = matches!(draft.started, Some(Started::Seated(_)));
        let there = inner.state.occupied.get(&table);
        if let Some(there) = there.filter(|_| !seated)
            && !draft.is_stale(&inner.state, table, inner.offset)
        {
            draft.started = Some(Started::Seated(*there));
            // In memory either way; a failing disk asks the same again.
            let _ = inner.store.save_draft(table, draft);
        }
    }
}

/// Adds `moved` to what is already written at `to`.
fn join_draft(inner: &mut Inner, to: TableId, mut moved: Draft) {
    let draft = inner.drafts.entry(to).or_default();
    // Of two drafts, the one to ask about is what counts.
    if draft.is_blank() || !draft.is_stale(&inner.state, to, inner.offset) {
        draft.started = moved.started;
    }
    draft.lines.append(&mut moved.lines);
    if let Some(more) = moved.allergies {
        draft.allergies = Some(both_allergies(draft.allergies.as_deref(), more));
    }
    draft.allergy_note = both_notes(draft.allergy_note.take(), moved.allergy_note);
    // The order is in memory either way; a disk that fails only loses it on restart.
    let _ = inner.store.save_draft(to, draft);
}

/// Of two notes written for the same people, one after the other.
fn both_notes(some: Option<AllergyNote>, more: Option<AllergyNote>) -> Option<AllergyNote> {
    match (some, more) {
        (Some(mut some), Some(more)) => {
            if some.text.is_empty() {
                return Some(more);
            }
            if !more.text.is_empty() && more.text != some.text {
                some.text = format!("{} · {}", some.text, more.text);
            }
            Some(some)
        }
        (some, more) => some.or(more),
    }
}

/// What this device tells, once a sheet is saved: what was chosen and the sheet
/// did not show, with what was told before and is still chosen or was not shown.
fn told(
    draft: &Draft,
    chosen: &[Allergen],
    note: &str,
    seen: &ShownAllergies,
) -> (Vec<Allergen>, Option<AllergyNote>) {
    let shown = |allergen: &Allergen| seen.allergies.iter().any(|one| one.allergen == *allergen);
    let before: Vec<Allergen> = draft
        .allergies
        .iter()
        .flatten()
        .filter(|allergen| !shown(allergen) || chosen.contains(allergen))
        .copied()
        .collect();
    let new = chosen.iter().filter(|allergen| !shown(allergen)).copied();
    let allergies = both_allergies(Some(&before), new);

    let written = draft.allergy_note.as_ref();
    let text = note.trim();
    if text == seen.note {
        return (allergies, written.cloned());
    }
    // What the table had when the note was first changed here.
    let there = written.filter(|before| before.text == seen.note);
    let note = AllergyNote {
        text: text.to_owned(),
        seen: there.map_or(&seen.note, |before| &before.seen).clone(),
    };
    (allergies, Some(note))
}

/// Saving the allergies of a table again, or sending its order, which carries
/// them, answers a refused change of theirs.
fn answer_allergies(inner: &mut Inner, table: TableId) {
    let answered: Vec<CommandId> = inner
        .problems
        .iter()
        .filter(|problem| {
            matches!(problem.envelope.command,
                Command::SetTableAllergies { sitting, .. }
                    if table_at(&inner.state, &inner.problems, sitting) == Some(table))
        })
        .map(|problem| problem.envelope.id)
        .collect();
    if !answered.is_empty() {
        forget(inner, |problem| answered.contains(&problem.envelope.id));
        inner.touch(&[Topic::Connection]);
    }
}

/// The allergies were just saved on the table: the copy kept with the draft
/// would bring back what was taken away.
fn drop_allergies(inner: &mut Inner, table: TableId) {
    let Some(draft) = inner.drafts.get_mut(&table) else {
        return;
    };
    let told = draft.allergies.take().is_some();
    if draft.allergy_note.take().is_some() || told {
        let _ = inner.store.save_draft(table, draft);
        inner.touch(&[Topic::Drafts]);
    }
}

fn edit_draft(
    inner: &mut Inner,
    table: TableId,
    now: Timestamp,
    edit: impl FnOnce(&mut Draft) -> bool,
) -> ActResult {
    if !inner.state.tables.contains_key(&table) {
        return refused(Refusal::Unknown);
    }
    let started = Started::now(&inner.state, table, inner.corrected(now));
    let draft = inner.drafts.entry(table).or_default();
    if draft.is_blank() {
        draft.started = Some(started);
    }
    if !edit(draft) {
        return refused(Refusal::Unknown);
    }
    let saved = inner.store.save_draft(table, draft);
    inner.touch(&[Topic::Drafts]);
    match saved {
        Ok(()) => ActResult::Done,
        Err(_) => refused(Refusal::Storage),
    }
}

fn edit_line(
    inner: &mut Inner,
    table: TableId,
    unit: UnitId,
    now: Timestamp,
    edit: impl FnOnce(&mut DraftLine),
) -> ActResult {
    edit_draft(inner, table, now, |draft| {
        match draft.lines.iter_mut().find(|line| line.unit == unit) {
            Some(line) => {
                edit(line);
                true
            }
            None => false,
        }
    })
}

/// Commands that only make sense with the server there: money and the menu.
fn online_queue(inner: &mut Inner, command: Command, now: Timestamp) -> ActResult {
    if !inner.online() {
        return refused(Refusal::Offline);
    }
    queue(inner, command, now)
}

fn now_corrected(inner: &Inner, envelope: &CommandEnvelope) -> CommandEnvelope {
    CommandEnvelope {
        taken_at: inner.corrected(envelope.taken_at),
        ..envelope.clone()
    }
}

/// Checks a command, keeps it and applies it to the local copy.
fn queue(inner: &mut Inner, command: Command, now: Timestamp) -> ActResult {
    let Some(device) = inner.session.device.filter(|_| inner.pairing.is_some()) else {
        return refused(Refusal::NotPaired);
    };
    let waiter = inner.session.role == Some(Role::Waiter);
    if waiter && inner.session.staff.is_none() {
        return refused(Refusal::NoShift);
    }
    // Who takes no order there queues none: it stays in the draft.
    if let Command::SendOrder { table, .. } = &command
        && !takes_orders(inner, *table)
    {
        return refused(Refusal::NotAllowed);
    }
    let envelope = CommandEnvelope {
        id: CommandId(new_uuid(now)),
        device,
        staff: if waiter { inner.session.staff } else { None },
        taken_at: now,
        command,
    };
    // The rules compare with times of the server: the checks use the clock of
    // the device corrected by the difference measured at hello. The command
    // that travels keeps the time of the device, the server corrects it.
    let local = now_corrected(inner, &envelope);
    let events = match decide(&inner.state, &local, local.taken_at) {
        Ok(events) => events,
        Err(rejection) => return refused(Refusal::Rules(rejection)),
    };
    let entry = Entry {
        envelope,
        accepted: None,
    };
    if inner.store.push(&entry).is_err() {
        return refused(Refusal::Storage);
    }
    let id = entry.envelope.id;
    // Carrying on with those people answers a refused move of theirs.
    let carried_on = sitting_of(&entry.envelope.command);
    forget(inner, |problem| {
        matches!(problem.envelope.command,
            Command::MoveSitting { sitting, .. } if Some(sitting) == carried_on)
    });
    if let Command::SendOrder { table, .. } = entry.envelope.command {
        answer_allergies(inner, table);
    }
    inner.queue.push(entry.envelope);
    for event in &events {
        inner.state.evolve(event);
    }
    place_drafts(inner);
    inner.touch(&[
        Topic::Tables,
        Topic::Orders,
        Topic::Station,
        Topic::Menu,
        Topic::Admin,
        Topic::Connection,
    ]);
    ActResult::Queued(id)
}

/// Something only the server answers. Needs the connection.
fn request(inner: &mut Inner, message: ClientMessage) -> ActResult {
    if inner.pairing.is_none() {
        return refused(Refusal::NotPaired);
    }
    if !inner.online() {
        return refused(Refusal::Offline);
    }
    inner.requests.push_back(message);
    ActResult::Requested
}

/// The other dishes of a person whose first one is gone stay together.
fn pass_on_group(draft: &mut Draft, gone: UnitId) {
    let mut head = None;
    for line in &mut draft.lines {
        if let DraftItem::MenuDish { group, .. } = &mut line.item
            && *group == gone
        {
            *group = *head.get_or_insert(line.unit);
        }
    }
}

/// The last drinks of a table as lines of a new order.
fn round(inner: &Inner, table: TableId, now: Timestamp) -> Vec<DraftLine> {
    let pending = inner.queue.pending(&inner.state);
    let look = Look {
        state: &inner.state,
        session: &inner.session,
        queue: &inner.queue,
        drafts: &inner.drafts,
        problems: &inner.problems,
        pending: &pending,
        ready_since: &inner.ready_since,
        now,
    };
    let open = inner
        .state
        .occupied
        .get(&table)
        .and_then(|sitting| inner.state.sitting(*sitting));
    let Some(sitting) = open else {
        return Vec::new();
    };
    last_round(&look, sitting)
        .into_iter()
        .filter_map(|unit| {
            Some(DraftLine {
                unit: UnitId(new_uuid(now)),
                item: DraftItem::Article {
                    article: unit.article?,
                    choices: unit.choices.clone(),
                    removed: unit.removed.iter().map(|part| part.id).collect(),
                },
                course: None,
                note: unit.note.clone(),
            })
        })
        .collect()
}

fn send_draft(
    inner: &mut Inner,
    table: TableId,
    release: domain::Release,
    now: Timestamp,
) -> ActResult {
    let Some(draft) = inner
        .drafts
        .get(&table)
        .filter(|draft| !draft.lines.is_empty())
    else {
        return refused(Refusal::EmptyDraft);
    };
    if draft.is_stale(&inner.state, table, inner.offset) {
        return refused(Refusal::TableChanged);
    }
    let Some(command) = order(&inner.state, table, draft, release, now) else {
        return refused(Refusal::Unknown);
    };
    let units = units_of(&command);
    let result = queue(inner, command, now);
    if matches!(result, ActResult::Queued(_)) {
        inner.drafts.remove(&table);
        let _ = inner.store.delete_draft(table);
        // What was refused and goes out again is no longer a problem.
        forget(inner, |problem| {
            units_of(&problem.envelope.command)
                .iter()
                .any(|unit| units.contains(unit))
        });
        inner.touch(&[Topic::Drafts, Topic::Connection]);
    }
    result
}

/// The note a table has, when nobody changed it here.
fn carried(sitting: Option<&Sitting>) -> Option<AllergyNote> {
    let note = table_note(sitting);
    (!note.is_empty()).then(|| AllergyNote {
        text: note.to_owned(),
        seen: note.to_owned(),
    })
}

/// The `SendOrder` of a draft. `None` if it names an article that is gone.
pub(crate) fn order(
    state: &State,
    table: TableId,
    draft: &Draft,
    release: domain::Release,
    now: Timestamp,
) -> Option<Command> {
    let open = state
        .occupied
        .get(&table)
        .and_then(|sitting| state.sitting(*sitting));
    let sitting = open.map_or_else(|| SittingId(new_uuid(now)), |found| found.id);
    let mut sections: BTreeMap<Course, SectionId> = BTreeMap::new();
    let mut lines = Vec::with_capacity(draft.lines.len());
    for line in &draft.lines {
        let section = line.course.map(|course| {
            *sections.entry(course).or_insert_with(|| {
                open.and_then(|found| {
                    found
                        .sections
                        .iter()
                        .find(|section| {
                            section.course == course
                                && (course != Course::Extra || found.is_waiting(section.id))
                        })
                        .map(|section| section.id)
                })
                .unwrap_or_else(|| SectionId(new_uuid(now)))
            })
        });
        let item = match &line.item {
            DraftItem::Article {
                article,
                choices,
                removed,
            } => {
                let found = state.articles.get(article)?;
                let price = found.price.0.saturating_add(found.supplement(choices).0);
                LineItem::Article {
                    article: *article,
                    price: Cents(price),
                    choices: choices.clone(),
                    removed: named(found, removed),
                }
            }
            DraftItem::Special {
                text,
                station,
                price,
            } => LineItem::Special {
                text: text.clone(),
                station: *station,
                price: *price,
            },
            DraftItem::MenuDish {
                menu,
                group,
                article,
                choices,
                removed,
            } => {
                let found = state.articles.get(article)?;
                LineItem::MenuDish {
                    menu: *menu,
                    group: *group,
                    article: *article,
                    choices: choices.clone(),
                    removed: named(found, removed),
                }
            }
        };
        lines.push(OrderLine {
            unit: line.unit,
            item,
            section,
            note: line.note.clone(),
        });
    }
    let allergies = order_allergies(draft, open);
    Some(Command::SendOrder {
        table,
        sitting,
        allergies,
        told: draft.allergies.clone().unwrap_or_default(),
        allergy_note: draft.allergy_note.clone().or_else(|| carried(open)),
        sections: sections
            .into_iter()
            .map(|(course, id)| NewSection { id, course })
            .collect(),
        lines,
        release,
    })
}

fn named(article: &Article, removed: &[ComponentId]) -> Vec<RemovedComponent> {
    removed
        .iter()
        .map(|id| RemovedComponent {
            id: *id,
            name: article
                .components
                .iter()
                .find(|component| component.id == *id)
                .map(|component| component.name.clone())
                .unwrap_or_default(),
        })
        .collect()
}

/// Takes a refused command again with a new name. An order for a table that
/// was closed in the meantime opens it again.
/// It goes under the shift started now on this device, not the original
/// author: whoever takes it again answers for it.
fn retake(inner: &mut Inner, command: CommandId, now: Timestamp) -> ActResult {
    let Some(problem) = inner
        .problems
        .iter()
        .find(|problem| problem.envelope.id == command)
    else {
        return refused(Refusal::Unknown);
    };
    let mut again = problem.envelope.command.clone();
    if let Command::SendOrder { table, sitting, .. } = &mut again {
        // Its people, wherever they are now; or whoever is at the table.
        let open = inner.state.sitting(*sitting);
        *sitting = open
            .filter(|found| found.closed_at.is_none())
            .map(|found| found.id)
            .or_else(|| inner.state.occupied.get(&*table).copied())
            .unwrap_or_else(|| SittingId(new_uuid(now)));
    }
    let units = units_of(&again);
    let result = queue(inner, again, now);
    if matches!(result, ActResult::Queued(_)) {
        forget(inner, |problem| problem.envelope.id == command);
        // The copy given back to the draft would order it twice.
        if let Some(table) = holding(&inner.drafts, &units) {
            edit_draft(inner, table, now, |draft| {
                draft.lines.retain(|line| !units.contains(&line.unit));
                true
            });
        }
    }
    result
}

/// The table whose draft has any of these units.
pub(crate) fn holding(drafts: &BTreeMap<TableId, Draft>, units: &[UnitId]) -> Option<TableId> {
    let has = |draft: &Draft| draft.lines.iter().any(|line| units.contains(&line.unit));
    drafts
        .iter()
        .find(|(_, draft)| has(draft))
        .map(|(table, _)| *table)
}

fn takes_orders(inner: &Inner, table: TableId) -> bool {
    match inner.session.role {
        Some(Role::Waiter) => true,
        // The bar only at its own table.
        Some(Role::Bar) => inner
            .state
            .tables
            .get(&table)
            .is_none_or(|table| table.kind == TableKind::Bar),
        _ => false,
    }
}

pub(crate) fn units_of(command: &Command) -> Vec<UnitId> {
    match command {
        Command::SendOrder { lines, .. } => lines.iter().map(|line| line.unit).collect(),
        _ => Vec::new(),
    }
}

fn forget(inner: &mut Inner, gone: impl Fn(&Problem) -> bool) {
    let store = &mut inner.store;
    inner.problems.retain(|problem| {
        let gone = gone(problem);
        if gone {
            let _ = store.remove_problem(problem.envelope.id);
        }
        !gone
    });
}

/// The lines and allergies of what was refused go back to the draft of their
/// table: nothing written is lost. Before the local copy is rebuilt, which
/// drops its sections.
pub(crate) fn give_back(inner: &mut Inner, envelope: &CommandEnvelope) {
    let command = &envelope.command;
    if let Command::SetTableAllergies {
        sitting,
        added,
        note,
        ..
    } = command
    {
        if let Some(table) = table_at(&inner.state, &inner.problems, *sitting) {
            // The people of a table somebody closed keep what it had.
            let closed = inner.state.sitting(*sitting);
            let closed = closed.filter(|found| found.closed_at.is_some());
            let had = closed.into_iter().flat_map(|found| &found.allergies);
            let allergies = both_allergies(Some(added), had.copied());
            let note = note.clone().or_else(|| carried(closed));
            let started = Started::Seated(*sitting);
            keep_allergies(inner, table, started, &allergies, note.as_ref());
        }
        return;
    }
    let Command::SendOrder {
        table,
        sitting,
        allergies,
        allergy_note,
        sections,
        lines,
        ..
    } = command
    else {
        return;
    };
    let open = inner.state.sitting(*sitting);
    let course = |section: SectionId| {
        sections
            .iter()
            .find(|new| new.id == section)
            .map(|new| new.course)
            .or_else(|| {
                open.and_then(|found| found.section(section))
                    .map(|s| s.course)
            })
    };
    let mut back: Vec<DraftLine> = lines
        .iter()
        .map(|line| DraftLine {
            unit: line.unit,
            item: written(&line.item),
            course: line.section.and_then(course),
            note: line.note.clone(),
        })
        .collect();
    // For the people it was sent to, where they are now. If the server never
    // had them, for the table as it was when the order was taken.
    let known = inner.confirmed.sitting(*sitting).is_some();
    let there = inner.state.sitting(*sitting).map(|found| found.table);
    let table = there
        .filter(|there| known && takes_orders(inner, *there))
        .unwrap_or(*table);
    let (started, state) = if known {
        (Started::Seated(*sitting), &inner.state)
    } else {
        let since = inner.corrected(envelope.taken_at);
        (Started::Free { since }, &inner.confirmed)
    };
    let draft = inner.drafts.entry(table).or_default();
    let stale = Draft {
        started: Some(started),
        ..Draft::default()
    }
    .is_stale(state, table, inner.offset);
    if draft.is_blank() || stale {
        draft.started = Some(started);
    }
    // Ahead of what was written since.
    back.append(&mut draft.lines);
    draft.lines = back;
    // It is in memory either way; a disk that fails only loses it on restart.
    let _ = inner.store.save_draft(table, draft);
    inner.touch(&[Topic::Drafts]);
    keep_allergies(inner, table, started, allergies, allergy_note.as_ref());
}

fn keep_allergies(
    inner: &mut Inner,
    table: TableId,
    started: Started,
    allergies: &[Allergen],
    note: Option<&AllergyNote>,
) {
    if allergies.is_empty() && note.is_none() {
        return;
    }
    let draft = inner.drafts.entry(table).or_default();
    if draft.is_blank() {
        draft.started = Some(started);
    }
    if !allergies.is_empty() {
        let written = draft.allergies.as_deref();
        draft.allergies = Some(both_allergies(written, allergies.iter().copied()));
    }
    // One written since then is the last one.
    if draft.allergy_note.is_none() {
        draft.allergy_note = note.cloned();
    }
    let _ = inner.store.save_draft(table, draft);
    inner.touch(&[Topic::Drafts]);
}

/// A sent line as it was written: without the prices and names added to send it.
fn written(item: &LineItem) -> DraftItem {
    let ids = |removed: &[RemovedComponent]| removed.iter().map(|part| part.id).collect();
    match item {
        LineItem::Article {
            article,
            choices,
            removed,
            ..
        } => DraftItem::Article {
            article: *article,
            choices: choices.clone(),
            removed: ids(removed),
        },
        LineItem::Special {
            text,
            station,
            price,
        } => DraftItem::Special {
            text: text.clone(),
            station: *station,
            price: *price,
        },
        LineItem::MenuDish {
            menu,
            group,
            article,
            choices,
            removed,
        } => DraftItem::MenuDish {
            menu: *menu,
            group: *group,
            article: *article,
            choices: choices.clone(),
            removed: ids(removed),
        },
    }
}
