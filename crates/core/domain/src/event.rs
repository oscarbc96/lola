//! What happened. Events carry every value they change, so applying them needs
//! no rules.

use serde::{Deserialize, Serialize};

use crate::{
    Allergen, Article, ArticleId, Course, DeviceId, March, Notice, NoticeId, Payment, SectionId,
    SittingId, Staff, StaffId, Table, TableId, Timestamp, Unit, UnitId, UnitState,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    SittingOpened {
        sitting: SittingId,
        table: TableId,
        device: DeviceId,
        at: Timestamp,
    },
    /// Two devices opened the same table: `from` is another name of `into`.
    SittingMerged {
        from: SittingId,
        into: SittingId,
    },
    SittingMoved {
        sitting: SittingId,
        table: TableId,
        at: Timestamp,
    },
    SittingClosed {
        sitting: SittingId,
        at: Timestamp,
    },
    AllergiesSet {
        sitting: SittingId,
        allergies: Vec<Allergen>,
    },
    SectionAdded {
        sitting: SittingId,
        section: SectionId,
        course: Course,
    },
    /// The sitting already had that course: `from` is another name of `into`.
    SectionMerged {
        sitting: SittingId,
        from: SectionId,
        into: SectionId,
    },
    SectionMarched {
        sitting: SittingId,
        section: SectionId,
        march: March,
    },
    MarchUndone {
        sitting: SittingId,
        section: SectionId,
        units: Vec<UnitId>,
    },
    UnitSent {
        sitting: SittingId,
        unit: Unit,
    },
    UnitMoved {
        sitting: SittingId,
        unit: UnitId,
        section: Option<SectionId>,
        state: UnitState,
        out_at: Option<Timestamp>,
    },
    UnitCancelled {
        sitting: SittingId,
        unit: UnitId,
    },
    UnitStateSet {
        sitting: SittingId,
        unit: UnitId,
        state: UnitState,
    },
    PaymentRecorded {
        sitting: SittingId,
        payment: Payment,
    },
    /// `None` is no limit, zero is sold out.
    StockSet {
        article: ArticleId,
        left: Option<u32>,
    },
    NoticeRaised(Notice),
    NoticeAcknowledged(NoticeId),
    ArticleUpserted(Article),
    ArticleRemoved(ArticleId),
    TableUpserted(Table),
    TableRemoved(TableId),
    StaffUpserted(Staff),
    StaffRemoved(StaffId),
}
