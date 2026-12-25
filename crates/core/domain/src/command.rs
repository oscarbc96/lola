//! What a device can ask for.

use serde::{Deserialize, Serialize};

use crate::{
    Allergen, Article, ArticleId, Availability, Cents, CommandId, ComponentId, Course, DailyMenu,
    DeviceId, MenuId, NoticeId, PaymentId, SectionId, SittingId, Staff, StaffId, Station, Table,
    TableId, Timestamp, UnitId, UnitState,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandEnvelope {
    pub id: CommandId,
    pub device: DeviceId,
    /// Who did it. Kitchen and bar have no PIN: there the device answers for it.
    pub staff: Option<StaffId>,
    /// When it was tapped, by the clock of the device.
    pub taken_at: Timestamp,
    pub command: Command,
}

/// An allergy as somebody saw it. Told again since then it has another mark, and
/// what removes this one leaves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeenAllergy {
    pub allergen: Allergen,
    /// The last command that told it, if the sitting has it.
    pub added_by: Option<CommandId>,
}

/// Who or what else: "menu 2, very serious".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllergyNote {
    pub text: String,
    /// The note of the table when this one was written. The same as the text
    /// when it only travels with an order.
    pub seen: String,
}

impl AllergyNote {
    /// The note left where there was `current`. The last one wins, but an empty
    /// one only erases the note it saw.
    pub fn over<'a>(&'a self, current: &'a str) -> &'a str {
        let text = self.text.trim();
        let erases_unseen = text.is_empty() && self.seen != current;
        let only_travels = text == self.seen && !current.is_empty();
        if erases_unseen || only_travels {
            current
        } else {
            text
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Command {
    SendOrder {
        table: TableId,
        /// The sitting the waiter saw, or a new one if the table looked free.
        sitting: SittingId,
        /// The allergies of the table travel with every order.
        allergies: Vec<Allergen>,
        /// Those of them told on this device since its last order: a removal
        /// that did not know does not take them away.
        #[serde(default)]
        told: Vec<Allergen>,
        #[serde(default)]
        allergy_note: Option<AllergyNote>,
        /// Sections the lines use and the device does not know as confirmed.
        sections: Vec<NewSection>,
        lines: Vec<OrderLine>,
        release: Release,
    },
    /// Sends out everything that waits in a section.
    March {
        sitting: SittingId,
        section: SectionId,
    },
    UndoMarch {
        sitting: SittingId,
        section: SectionId,
        /// The `March` to undo, so it never undoes somebody else's.
        march: CommandId,
    },
    AddSection {
        sitting: SittingId,
        section: SectionId,
        course: Course,
    },
    MoveUnit {
        sitting: SittingId,
        unit: UnitId,
        /// `None` is "now", for drinks only.
        section: Option<SectionId>,
    },
    CancelUnit {
        sitting: SittingId,
        unit: UnitId,
    },
    /// A tap in the kitchen or the bar, see [`Station::tap`].
    SetUnitState {
        sitting: SittingId,
        unit: UnitId,
        state: UnitState,
    },
    MarkServed {
        sitting: SittingId,
        unit: UnitId,
    },
    AcknowledgeNotice {
        notice: NoticeId,
    },
    /// What changes, never the whole list: other devices change it too.
    SetTableAllergies {
        sitting: SittingId,
        /// Commands from before the marks carried the whole list: it only adds.
        #[serde(default, alias = "allergies")]
        added: Vec<Allergen>,
        #[serde(default)]
        removed: Vec<SeenAllergy>,
        #[serde(default)]
        note: Option<AllergyNote>,
    },
    /// Moves everybody to a free table.
    MoveSitting {
        sitting: SittingId,
        table: TableId,
    },
    SetSoldOut {
        article: ArticleId,
        availability: Availability,
    },
    SetSpecialPrice {
        sitting: SittingId,
        unit: UnitId,
        price: Cents,
    },
    RemoveServed {
        sitting: SittingId,
        unit: UnitId,
    },
    Pay {
        sitting: SittingId,
        payment: PaymentId,
        split: Split,
        /// What this payment charges, as shown.
        amount: Cents,
        /// What was left to pay before it, as shown: tells when somebody else
        /// charged in the meantime.
        due: Cents,
    },
    UndoPayment {
        sitting: SittingId,
        payment: PaymentId,
    },
    CloseSitting {
        sitting: SittingId,
    },
    ReopenSitting {
        sitting: SittingId,
    },
    UpsertArticle(Article),
    RemoveArticle(ArticleId),
    UpsertDailyMenu(DailyMenu),
    UpsertTable(Table),
    RemoveTable(TableId),
    UpsertStaff(Staff),
    RemoveStaff(StaffId),
    /// One of the [`CATEGORY_COLOURS`](crate::CATEGORY_COLOURS).
    SetCategoryColour {
        category: String,
        colour: u8,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewSection {
    pub id: SectionId,
    pub course: Course,
}

/// What goes out when an order is sent. Drinks for "now" always do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Release {
    /// The first section, or the ones before those already waiting.
    First,
    /// No section: the waiter put the first one on hold.
    Hold,
    /// Every line of the order.
    All,
}

/// One unit to order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderLine {
    pub unit: UnitId,
    pub item: LineItem,
    /// `None` is "now", for drinks only.
    pub section: Option<SectionId>,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineItem {
    Article {
        article: ArticleId,
        /// The price the waiter saw, supplements included. It is the one that counts.
        price: Cents,
        /// The names of the options chosen, as shown.
        choices: Vec<String>,
        removed: Vec<RemovedComponent>,
    },
    /// Free text.
    Special {
        text: String,
        station: Station,
        /// Can wait, but not beyond the payment. Zero is on the house.
        price: Option<Cents>,
    },
    /// One dish of a daily menu.
    MenuDish {
        menu: MenuId,
        /// The unit of the first dish of the same person: joins the dishes of
        /// one menu.
        group: UnitId,
        article: ArticleId,
        /// The names of the options chosen. The server adds their supplements
        /// to the price of the menu.
        choices: Vec<String>,
        removed: Vec<RemovedComponent>,
    },
}

/// Named as well, so the station can read it whatever happens to the menu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovedComponent {
    pub id: ComponentId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Split {
    /// Each one pays their own.
    Items(Vec<ItemShare>),
    /// One of the `parts` equal parts still to be paid.
    Equal { parts: u32 },
}

/// `shares` of the `of` parts a unit is divided into. A whole unit is 1 of 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemShare {
    pub unit: UnitId,
    pub shares: u32,
    pub of: u32,
}
