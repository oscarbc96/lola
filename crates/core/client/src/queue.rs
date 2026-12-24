//! The commands the server has not confirmed, in the order they were made.

use std::collections::BTreeSet;

use domain::{Command, CommandEnvelope, CommandId, DeviceId, State, UnitId, decide};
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
    pub fn replay(&self, confirmed: &State) -> State {
        let mut state = confirmed.clone();
        for entry in &self.entries {
            let envelope = &entry.envelope;
            if let Ok(events) = decide(&state, envelope, envelope.taken_at) {
                for event in &events {
                    state.evolve(event);
                }
            }
        }
        state
    }

    /// The units an unanswered command touches.
    pub fn pending_units(&self, state: &State) -> BTreeSet<UnitId> {
        let mut units = BTreeSet::new();
        for envelope in self.unanswered() {
            touched(state, &envelope.command, &mut units);
        }
        units
    }
}

fn touched(state: &State, command: &Command, units: &mut BTreeSet<UnitId>) {
    match command {
        Command::SendOrder { lines, .. } => units.extend(lines.iter().map(|line| line.unit)),
        Command::March { sitting, section }
        | Command::UndoMarch {
            sitting, section, ..
        } => {
            if let Some(sitting) = state.sitting(*sitting) {
                let section = *sitting.merged_sections.get(section).unwrap_or(section);
                let inside = sitting
                    .units
                    .values()
                    .filter(|unit| unit.section == Some(section));
                units.extend(inside.map(|unit| unit.id));
            }
        }
        Command::MoveUnit { unit, .. }
        | Command::CancelUnit { unit, .. }
        | Command::SetUnitState { unit, .. }
        | Command::MarkServed { unit, .. }
        | Command::SetSpecialPrice { unit, .. }
        | Command::RemoveServed { unit, .. } => {
            units.insert(*unit);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use domain::{SittingId, Timestamp};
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
