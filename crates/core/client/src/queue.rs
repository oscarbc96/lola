//! The commands the server has not confirmed, in the order they were made.

use std::collections::BTreeSet;

use domain::{
    Command, CommandEnvelope, CommandId, DeviceId, SectionId, SittingId, State, Timestamp, UnitId,
    decide,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub envelope: CommandEnvelope,
    /// The server took it; its events end at this number, and the local copy
    /// does not have them yet.
    pub accepted: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Queue {
    entries: Vec<Entry>,
}

impl Queue {
    pub fn new(entries: Vec<Entry>) -> Self {
        Self { entries }
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Commands without an answer.
    pub fn waiting(&self) -> usize {
        self.unanswered().count()
    }

    pub fn unanswered(&self) -> impl Iterator<Item = &CommandEnvelope> {
        self.entries
            .iter()
            .filter(|entry| entry.accepted.is_none())
            .map(|entry| &entry.envelope)
    }

    pub(crate) fn push(&mut self, envelope: CommandEnvelope) {
        self.entries.push(Entry {
            envelope,
            accepted: None,
        });
    }

    pub(crate) fn find(&self, id: CommandId) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.envelope.id == id)
    }

    pub(crate) fn remove(&mut self, id: CommandId) -> Option<Entry> {
        let place = self
            .entries
            .iter()
            .position(|entry| entry.envelope.id == id)?;
        Some(self.entries.remove(place))
    }

    /// Marks it taken by the server, until event `seq` arrives.
    pub(crate) fn accept(&mut self, id: CommandId, seq: u64) -> bool {
        match self
            .entries
            .iter_mut()
            .find(|entry| entry.envelope.id == id)
        {
            Some(entry) => {
                entry.accepted = Some(seq);
                true
            }
            None => false,
        }
    }

    /// Drops what the local copy now has. Returns the ids dropped.
    pub(crate) fn caught_up(&mut self, seq: u64) -> Vec<CommandId> {
        let mut dropped = Vec::new();
        self.entries.retain(|entry| match entry.accepted {
            Some(last) if last <= seq => {
                dropped.push(entry.envelope.id);
                false
            }
            _ => true,
        });
        dropped
    }

    /// Drops what the server had taken, when its history is gone: its numbers
    /// mean nothing in the new one. Returns the ids dropped.
    pub(crate) fn forget_accepted(&mut self) -> Vec<CommandId> {
        self.caught_up(u64::MAX)
    }

    /// Unanswered commands now belong to `device`: the old one was unlinked.
    pub(crate) fn adopt(&mut self, device: DeviceId) -> Vec<Entry> {
        let mut changed = Vec::new();
        for entry in &mut self.entries {
            if entry.accepted.is_none() && entry.envelope.device != device {
                entry.envelope.device = device;
                changed.push(entry.clone());
            }
        }
        changed
    }

    /// `confirmed` with every command applied in order, as the server will.
    /// A command the rules refuse now changes nothing.
    /// `offset` is how far the server is ahead of the device: the times of the
    /// commands are the device's, the times of `confirmed` the server's.
    pub fn replay(&self, confirmed: &State, offset: i64) -> State {
        let mut state = confirmed.clone();
        for entry in &self.entries {
            let mut envelope = entry.envelope.clone();
            envelope.taken_at = Timestamp(envelope.taken_at.0.saturating_add(offset));
            if let Ok(events) = decide(&state, &envelope, envelope.taken_at) {
                for event in &events {
                    state.evolve(event);
                }
            }
        }
        state
    }

    /// What the unanswered commands touch.
    pub fn pending(&self, state: &State) -> Pending {
        let mut pending = Pending::default();
        for envelope in self.unanswered() {
            pending.add(state, &envelope.command);
        }
        pending
    }
}

/// What the server does not have yet: units, sections and whole sittings.
/// A table shows "not sent" if any of them is on it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pending {
    pub units: BTreeSet<UnitId>,
    pub sections: BTreeSet<SectionId>,
    pub sittings: BTreeSet<SittingId>,
    /// Those with an order the server does not have.
    pub orders: BTreeSet<SittingId>,
}

impl Pending {
    fn sitting(&mut self, state: &State, sitting: SittingId) {
        let id = state.sitting(sitting).map_or(sitting, |found| found.id);
        self.sittings.insert(id);
    }

    fn section(&mut self, state: &State, sitting: SittingId, section: SectionId) {
        let found = state.sitting(sitting);
        let id = found
            .and_then(|found| found.merged_sections.get(&section))
            .copied()
            .unwrap_or(section);
        self.sections.insert(id);
        if let Some(found) = found {
            let inside = found.units.values().filter(|unit| unit.section == Some(id));
            self.units.extend(inside.map(|unit| unit.id));
        }
    }

    /// Every command is named, so a new one cannot be left out.
    fn add(&mut self, state: &State, command: &Command) {
        match command {
            Command::SendOrder {
                sitting,
                sections,
                lines,
                ..
            } => {
                self.sitting(state, *sitting);
                let id = state.sitting(*sitting).map_or(*sitting, |found| found.id);
                self.orders.insert(id);
                self.sections
                    .extend(sections.iter().map(|section| section.id));
                self.units.extend(lines.iter().map(|line| line.unit));
            }
            Command::March { sitting, section }
            | Command::UndoMarch {
                sitting, section, ..
            }
            | Command::AddSection {
                sitting, section, ..
            } => {
                self.sitting(state, *sitting);
                self.section(state, *sitting, *section);
            }
            Command::MoveUnit {
                sitting,
                unit,
                section,
            } => {
                self.sitting(state, *sitting);
                self.units.insert(*unit);
                if let Some(section) = section {
                    self.sections.insert(*section);
                }
            }
            Command::CancelUnit { sitting, unit }
            | Command::SetUnitState { sitting, unit, .. }
            | Command::MarkServed { sitting, unit }
            | Command::SetSpecialPrice { sitting, unit, .. }
            | Command::RemoveServed { sitting, unit } => {
                self.sitting(state, *sitting);
                self.units.insert(*unit);
            }
            Command::SetTableAllergies { sitting, .. }
            | Command::MoveSitting { sitting, .. }
            | Command::Pay { sitting, .. }
            | Command::UndoPayment { sitting, .. }
            | Command::CloseSitting { sitting }
            | Command::ReopenSitting { sitting } => self.sitting(state, *sitting),
            Command::AcknowledgeNotice { notice } => {
                if let Some(found) = state.notices.iter().find(|found| found.id == *notice) {
                    self.sitting(state, found.sitting);
                }
            }
            // The menu and the house: no table shows them.
            Command::SetSoldOut { .. }
            | Command::UpsertArticle(_)
            | Command::RemoveArticle(_)
            | Command::UpsertDailyMenu(_)
            | Command::UpsertTable(_)
            | Command::RemoveTable(_)
            | Command::UpsertStaff(_)
            | Command::RemoveStaff(_)
            | Command::SetCategoryColour { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use domain::Timestamp;
    use uuid::Uuid;

    use super::*;

    fn envelope(n: u128) -> CommandEnvelope {
        CommandEnvelope {
            id: CommandId(Uuid::from_u128(n)),
            device: DeviceId(Uuid::from_u128(1)),
            staff: None,
            taken_at: Timestamp(0),
            command: Command::CloseSitting {
                sitting: SittingId(Uuid::from_u128(n)),
            },
        }
    }

    #[test]
    fn a_repeated_answer_leaves_the_rest() {
        let mut queue = Queue::default();
        queue.push(envelope(1));
        queue.push(envelope(2));
        assert!(queue.remove(CommandId(Uuid::from_u128(1))).is_some());
        assert!(queue.remove(CommandId(Uuid::from_u128(1))).is_none());
        assert!(!queue.accept(CommandId(Uuid::from_u128(1)), 9));
        assert_eq!(queue.waiting(), 1);
        assert_eq!(queue.entries()[0].envelope, envelope(2));
    }

    #[test]
    fn accepted_stays_until_its_events_arrive() {
        let mut queue = Queue::default();
        queue.push(envelope(1));
        queue.push(envelope(2));
        assert!(queue.accept(CommandId(Uuid::from_u128(1)), 7));
        assert_eq!(queue.waiting(), 1);
        assert!(queue.caught_up(6).is_empty());
        assert_eq!(queue.caught_up(7), vec![CommandId(Uuid::from_u128(1))]);
        assert_eq!(queue.entries().len(), 1);
    }
}
