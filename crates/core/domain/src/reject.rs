use serde::{Deserialize, Serialize};

use crate::{UnitId, UnitState};

/// Why a command was refused. Nothing of it was applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
pub enum Rejection {
    #[error("not supported yet")]
    Unsupported,
    #[error("unknown table")]
    UnknownTable,
    #[error("unknown sitting")]
    UnknownSitting,
    #[error("unknown section")]
    UnknownSection,
    #[error("unknown unit")]
    UnknownUnit,
    #[error("unknown article")]
    UnknownArticle,
    /// The people it was for already left the table.
    #[error("the sitting is closed")]
    SittingClosed,
    #[error("the table is occupied")]
    TableOccupied,
    #[error("the order has no lines")]
    EmptyOrder,
    #[error("unit {0:?} is already ordered")]
    DuplicateUnit(UnitId),
    #[error("the price of unit {0:?} is negative")]
    NegativePrice(UnitId),
    #[error("the special order {0:?} has no text")]
    EmptySpecial(UnitId),
    /// Only drinks can go without a section.
    #[error("unit {0:?} needs a section")]
    NeedsSection(UnitId),
    #[error("the unit is already served")]
    UnitServed,
    #[error("the unit is already paid")]
    UnitPaid,
    #[error("the unit is cancelled")]
    UnitCancelled,
    #[error("a unit cannot go from {from:?} to {to:?}")]
    InvalidTransition { from: UnitState, to: UnitState },
    #[error("too late to undo")]
    UndoExpired,
}
