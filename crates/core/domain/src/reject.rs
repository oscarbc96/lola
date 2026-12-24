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
    NegativePrice(Option<UnitId>),
    /// The group of a menu dish is taken by another unit or another menu.
    #[error("the dishes of group {0:?} do not make one menu")]
    BadGroup(UnitId),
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
    /// Somebody else charged it in the meantime.
    #[error("already paid")]
    AlreadyPaid,
    /// What the device showed is no longer what there is.
    #[error("the bill has changed")]
    BillChanged,
    #[error("there is nothing left to pay")]
    NothingDue,
    #[error("that share of the bill does not exist")]
    BadShare,
    #[error("the special order {0:?} has no price yet")]
    MissingPrice(UnitId),
    #[error("unit {0:?} is not a special order")]
    NotSpecial(UnitId),
    #[error("there is still something to pay")]
    NotSettled,
    /// Somebody sat at the table after the sitting was closed.
    #[error("the table has been used since")]
    TableReused,
}
