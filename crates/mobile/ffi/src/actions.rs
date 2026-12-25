//! Every tap the core takes, and what came of it.

use domain::{Cents, Command};
use protocol::Secret;

use crate::records::{BadId, text, uuid};
use crate::view_records::ShownAllergies;
use crate::{
    Allergen, Article, Availability, Course, DailyMenu, ErrorCode, Release, Role, Staff, Station,
    Table, UnitState,
};

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct NoticeId {
    pub command: String,
    pub index: u8,
}

/// `shares` of the `of` parts a unit is divided into.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct ItemShare {
    pub unit: String,
    pub shares: u32,
    pub of: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Split {
    /// Each one pays their own.
    Items { items: Vec<ItemShare> },
    /// One of the `parts` equal parts still to be paid.
    Equal { parts: u32 },
}

/// A tap on a screen. No `Debug`: some carry a PIN or a password.
#[derive(Clone, uniffi::Enum)]
pub enum Action {
    DraftAdd {
        table: String,
        article: String,
        choices: Vec<String>,
        removed: Vec<String>,
        note: String,
    },
    DraftAddSpecial {
        table: String,
        text: String,
        station: Station,
        price: Option<i64>,
        course: Option<Course>,
    },
    DraftAddMenuDish {
        table: String,
        menu: String,
        person: Option<String>,
        article: String,
        choices: Vec<String>,
        removed: Vec<String>,
    },
    DraftSetCourse {
        table: String,
        unit: String,
        course: Option<Course>,
    },
    DraftSetNote {
        table: String,
        unit: String,
        note: String,
    },
    DraftRemove {
        table: String,
        unit: String,
    },
    /// One more like this line.
    DraftDuplicate {
        table: String,
        unit: String,
    },
    /// The same menu dishes for one more person, named by their first dish.
    DraftCopyPerson {
        table: String,
        person: String,
    },
    DraftRepeat {
        table: String,
    },
    RepeatRound {
        table: String,
    },
    DraftClear {
        table: String,
    },
    DraftAllergies {
        table: String,
        allergies: Vec<Allergen>,
        note: String,
        /// What the sheet showed when it opened.
        seen: ShownAllergies,
    },
    DraftKeep {
        table: String,
    },
    SendDraft {
        table: String,
        release: Release,
    },
    March {
        sitting: String,
        section: String,
    },
    UndoMarch {
        sitting: String,
        section: String,
    },
    AddSection {
        sitting: String,
        course: Course,
    },
    MoveUnit {
        sitting: String,
        unit: String,
        section: Option<String>,
    },
    CancelUnit {
        sitting: String,
        unit: String,
    },
    Tap {
        sitting: String,
        unit: String,
    },
    MarkServed {
        sitting: String,
        unit: String,
    },
    AcknowledgeNotice {
        notice: NoticeId,
    },
    SetTableAllergies {
        sitting: String,
        allergies: Vec<Allergen>,
        note: String,
        /// What the sheet showed when it opened.
        seen: ShownAllergies,
    },
    MoveSitting {
        sitting: String,
        table: String,
    },
    SetSoldOut {
        article: String,
        availability: Availability,
    },
    SetSpecialPrice {
        sitting: String,
        unit: String,
        price: i64,
    },
    RemoveServed {
        sitting: String,
        unit: String,
    },
    Pay {
        sitting: String,
        split: Split,
        amount: i64,
        due: i64,
    },
    UndoPayment {
        sitting: String,
        payment: String,
    },
    CloseSitting {
        sitting: String,
    },
    ReopenSitting {
        sitting: String,
    },
    Charge {
        sitting: String,
    },
    UndoCharge {
        sitting: String,
    },
    Ready {
        sitting: String,
        units: Vec<String>,
    },
    UpsertArticle {
        article: Article,
    },
    RemoveArticle {
        article: String,
    },
    UpsertDailyMenu {
        menu: DailyMenu,
    },
    UpsertTable {
        table: Table,
    },
    RemoveTable {
        table: String,
    },
    UpsertStaff {
        staff: Staff,
    },
    RemoveStaff {
        staff: String,
    },
    SetCategoryColour {
        category: String,
        colour: u8,
    },
    StartShift {
        staff: String,
        pin: String,
    },
    EndShift,
    ChangeRole {
        role: Role,
        pin: Option<String>,
    },
    SetAdminPin {
        pin: String,
    },
    SetStaffPin {
        staff: String,
        pin: String,
    },
    CreatePairing {
        role: Role,
    },
    ListDevices,
    /// Asks how the backups of the server go.
    BackupStatus,
    UnlinkDevice {
        device: String,
    },
    SetWifi {
        name: String,
        /// `None` keeps the stored one; empty is an open network.
        password: Option<String>,
    },
    Retake {
        command: String,
    },
    Dismiss {
        command: String,
    },
}

macro_rules! id {
    ($kind:ident, $text:expr) => {
        domain::$kind(uuid(&$text)?)
    };
}

fn unit_list(ids: Vec<String>) -> Result<Vec<domain::UnitId>, BadId> {
    ids.into_iter().map(|unit| Ok(id!(UnitId, unit))).collect()
}

fn components(ids: Vec<String>) -> Result<Vec<domain::ComponentId>, BadId> {
    ids.into_iter().map(|id| Ok(id!(ComponentId, id))).collect()
}

fn allergen_list(allergies: Vec<Allergen>) -> Vec<domain::Allergen> {
    allergies.into_iter().map(Into::into).collect()
}

fn shown(value: ShownAllergies) -> Result<client::ShownAllergies, BadId> {
    let allergies = value.allergies.into_iter().map(|seen| {
        Ok(domain::SeenAllergy {
            allergen: seen.allergen.into(),
            added_by: seen
                .added_by
                .map(|command| uuid(&command))
                .transpose()?
                .map(domain::CommandId),
        })
    });
    Ok(client::ShownAllergies {
        allergies: allergies.collect::<Result<_, BadId>>()?,
        note: value.note,
    })
}

impl TryFrom<Split> for domain::Split {
    type Error = BadId;

    fn try_from(value: Split) -> Result<Self, BadId> {
        Ok(match value {
            Split::Items { items } => Self::Items(
                items
                    .into_iter()
                    .map(|item| {
                        Ok(domain::ItemShare {
                            unit: id!(UnitId, item.unit),
                            shares: item.shares,
                            of: item.of,
                        })
                    })
                    .collect::<Result<_, BadId>>()?,
            ),
            Split::Equal { parts } => Self::Equal { parts },
        })
    }
}

impl TryFrom<Action> for client::Action {
    type Error = BadId;

    fn try_from(value: Action) -> Result<Self, BadId> {
        Ok(match value {
            Action::DraftAdd {
                table,
                article,
                choices,
                removed,
                note,
            } => Self::DraftAdd {
                table: id!(TableId, table),
                article: id!(ArticleId, article),
                choices,
                removed: components(removed)?,
                note,
            },
            Action::DraftAddSpecial {
                table,
                text,
                station,
                price,
                course,
            } => Self::DraftAddSpecial {
                table: id!(TableId, table),
                text,
                station: station.into(),
                price: price.map(Cents),
                course: course.map(Into::into),
            },
            Action::DraftAddMenuDish {
                table,
                menu,
                person,
                article,
                choices,
                removed,
            } => Self::DraftAddMenuDish {
                table: id!(TableId, table),
                menu: id!(MenuId, menu),
                person: person
                    .map(|unit| uuid(&unit))
                    .transpose()?
                    .map(domain::UnitId),
                article: id!(ArticleId, article),
                choices,
                removed: components(removed)?,
            },
            Action::DraftSetCourse {
                table,
                unit,
                course,
            } => Self::DraftSetCourse {
                table: id!(TableId, table),
                unit: id!(UnitId, unit),
                course: course.map(Into::into),
            },
            Action::DraftSetNote { table, unit, note } => Self::DraftSetNote {
                table: id!(TableId, table),
                unit: id!(UnitId, unit),
                note,
            },
            Action::DraftRemove { table, unit } => Self::DraftRemove {
                table: id!(TableId, table),
                unit: id!(UnitId, unit),
            },
            Action::DraftDuplicate { table, unit } => Self::DraftDuplicate {
                table: id!(TableId, table),
                unit: id!(UnitId, unit),
            },
            Action::DraftCopyPerson { table, person } => Self::DraftCopyPerson {
                table: id!(TableId, table),
                person: id!(UnitId, person),
            },
            Action::DraftRepeat { table } => Self::DraftRepeat {
                table: id!(TableId, table),
            },
            Action::RepeatRound { table } => Self::RepeatRound {
                table: id!(TableId, table),
            },
            Action::DraftClear { table } => Self::DraftClear {
                table: id!(TableId, table),
            },
            Action::DraftAllergies {
                table,
                allergies,
                note,
                seen,
            } => Self::DraftAllergies {
                table: id!(TableId, table),
                allergies: allergen_list(allergies),
                note,
                seen: shown(seen)?,
            },
            Action::DraftKeep { table } => Self::DraftKeep {
                table: id!(TableId, table),
            },
            Action::SendDraft { table, release } => Self::SendDraft {
                table: id!(TableId, table),
                release: release.into(),
            },
            Action::March { sitting, section } => Self::March {
                sitting: id!(SittingId, sitting),
                section: id!(SectionId, section),
            },
            Action::UndoMarch { sitting, section } => Self::UndoMarch {
                sitting: id!(SittingId, sitting),
                section: id!(SectionId, section),
            },
            Action::AddSection { sitting, course } => Self::AddSection {
                sitting: id!(SittingId, sitting),
                course: course.into(),
            },
            Action::MoveUnit {
                sitting,
                unit,
                section,
            } => Self::MoveUnit {
                sitting: id!(SittingId, sitting),
                unit: id!(UnitId, unit),
                section: section
                    .map(|section| uuid(&section))
                    .transpose()?
                    .map(domain::SectionId),
            },
            Action::CancelUnit { sitting, unit } => Self::CancelUnit {
                sitting: id!(SittingId, sitting),
                unit: id!(UnitId, unit),
            },
            Action::Tap { sitting, unit } => Self::Tap {
                sitting: id!(SittingId, sitting),
                unit: id!(UnitId, unit),
            },
            Action::MarkServed { sitting, unit } => Self::MarkServed {
                sitting: id!(SittingId, sitting),
                unit: id!(UnitId, unit),
            },
            Action::AcknowledgeNotice { notice } => Self::AcknowledgeNotice {
                notice: domain::NoticeId {
                    command: id!(CommandId, notice.command),
                    index: notice.index,
                },
            },
            Action::SetTableAllergies {
                sitting,
                allergies,
                note,
                seen,
            } => Self::SetTableAllergies {
                sitting: id!(SittingId, sitting),
                allergies: allergen_list(allergies),
                note,
                seen: shown(seen)?,
            },
            Action::MoveSitting { sitting, table } => Self::MoveSitting {
                sitting: id!(SittingId, sitting),
                table: id!(TableId, table),
            },
            Action::SetSoldOut {
                article,
                availability,
            } => Self::SetSoldOut {
                article: id!(ArticleId, article),
                availability: availability.into(),
            },
            Action::SetSpecialPrice {
                sitting,
                unit,
                price,
            } => Self::SetSpecialPrice {
                sitting: id!(SittingId, sitting),
                unit: id!(UnitId, unit),
                price: Cents(price),
            },
            Action::RemoveServed { sitting, unit } => Self::RemoveServed {
                sitting: id!(SittingId, sitting),
                unit: id!(UnitId, unit),
            },
            Action::Pay {
                sitting,
                split,
                amount,
                due,
            } => Self::Pay {
                sitting: id!(SittingId, sitting),
                split: split.try_into()?,
                amount: Cents(amount),
                due: Cents(due),
            },
            Action::UndoPayment { sitting, payment } => Self::UndoPayment {
                sitting: id!(SittingId, sitting),
                payment: id!(PaymentId, payment),
            },
            Action::CloseSitting { sitting } => Self::CloseSitting {
                sitting: id!(SittingId, sitting),
            },
            Action::ReopenSitting { sitting } => Self::ReopenSitting {
                sitting: id!(SittingId, sitting),
            },
            Action::Charge { sitting } => Self::Charge {
                sitting: id!(SittingId, sitting),
            },
            Action::UndoCharge { sitting } => Self::UndoCharge {
                sitting: id!(SittingId, sitting),
            },
            Action::Ready { sitting, units } => Self::Ready {
                sitting: id!(SittingId, sitting),
                units: unit_list(units)?,
            },
            Action::UpsertArticle { article } => {
                Self::Admin(Command::UpsertArticle(article.try_into()?))
            }
            Action::RemoveArticle { article } => {
                Self::Admin(Command::RemoveArticle(id!(ArticleId, article)))
            }
            Action::UpsertDailyMenu { menu } => {
                Self::Admin(Command::UpsertDailyMenu(menu.try_into()?))
            }
            Action::UpsertTable { table } => Self::Admin(Command::UpsertTable(table.try_into()?)),
            Action::RemoveTable { table } => Self::Admin(Command::RemoveTable(id!(TableId, table))),
            Action::UpsertStaff { staff } => Self::Admin(Command::UpsertStaff(staff.try_into()?)),
            Action::RemoveStaff { staff } => Self::Admin(Command::RemoveStaff(id!(StaffId, staff))),
            Action::SetCategoryColour { category, colour } => {
                Self::Admin(Command::SetCategoryColour { category, colour })
            }
            Action::StartShift { staff, pin } => Self::StartShift {
                staff: id!(StaffId, staff),
                pin: Secret::new(pin),
            },
            Action::EndShift => Self::EndShift,
            Action::ChangeRole { role, pin } => Self::ChangeRole {
                role: role.into(),
                pin: pin.map(Secret::new),
            },
            Action::SetAdminPin { pin } => Self::SetAdminPin {
                pin: Secret::new(pin),
            },
            Action::SetStaffPin { staff, pin } => Self::SetStaffPin {
                staff: id!(StaffId, staff),
                pin: Secret::new(pin),
            },
            Action::CreatePairing { role } => Self::CreatePairing { role: role.into() },
            Action::ListDevices => Self::ListDevices,
            Action::BackupStatus => Self::BackupStatus,
            Action::UnlinkDevice { device } => Self::UnlinkDevice {
                device: id!(DeviceId, device),
            },
            Action::SetWifi { name, password } => Self::SetWifi {
                name,
                password: password.map(Secret::new),
            },
            Action::Retake { command } => Self::Retake {
                command: id!(CommandId, command),
            },
            Action::Dismiss { command } => Self::Dismiss {
                command: id!(CommandId, command),
            },
        })
    }
}

/// Why the rules say no.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Rejection {
    UnknownTable,
    UnknownSitting,
    UnknownSection,
    UnknownUnit,
    UnknownArticle,
    SittingClosed,
    TableOccupied,
    EmptyOrder,
    DuplicateUnit { unit: String },
    NegativePrice { unit: Option<String> },
    BadGroup { unit: String },
    EmptySpecial { unit: String },
    NeedsSection { unit: String },
    UnitServed,
    UnitPaid,
    UnitCancelled,
    InvalidTransition { from: UnitState, to: UnitState },
    UndoExpired,
    AlreadyPaid,
    BillChanged,
    NothingDue,
    BadShare,
    MissingPrice { unit: String },
    NotSpecial { unit: String },
    NotSettled,
    TableReused,
}

impl From<domain::Rejection> for Rejection {
    fn from(value: domain::Rejection) -> Self {
        use domain::Rejection as Core;
        match value {
            Core::UnknownTable => Self::UnknownTable,
            Core::UnknownSitting => Self::UnknownSitting,
            Core::UnknownSection => Self::UnknownSection,
            Core::UnknownUnit => Self::UnknownUnit,
            Core::UnknownArticle => Self::UnknownArticle,
            Core::SittingClosed => Self::SittingClosed,
            Core::TableOccupied => Self::TableOccupied,
            Core::EmptyOrder => Self::EmptyOrder,
            Core::DuplicateUnit(unit) => Self::DuplicateUnit { unit: text(unit.0) },
            Core::NegativePrice(unit) => Self::NegativePrice {
                unit: unit.map(|unit| text(unit.0)),
            },
            Core::BadGroup(unit) => Self::BadGroup { unit: text(unit.0) },
            Core::EmptySpecial(unit) => Self::EmptySpecial { unit: text(unit.0) },
            Core::NeedsSection(unit) => Self::NeedsSection { unit: text(unit.0) },
            Core::UnitServed => Self::UnitServed,
            Core::UnitPaid => Self::UnitPaid,
            Core::UnitCancelled => Self::UnitCancelled,
            Core::InvalidTransition { from, to } => Self::InvalidTransition {
                from: from.into(),
                to: to.into(),
            },
            Core::UndoExpired => Self::UndoExpired,
            Core::AlreadyPaid => Self::AlreadyPaid,
            Core::BillChanged => Self::BillChanged,
            Core::NothingDue => Self::NothingDue,
            Core::BadShare => Self::BadShare,
            Core::MissingPrice(unit) => Self::MissingPrice { unit: text(unit.0) },
            Core::NotSpecial(unit) => Self::NotSpecial { unit: text(unit.0) },
            Core::NotSettled => Self::NotSettled,
            Core::TableReused => Self::TableReused,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Refusal {
    Rules { rejection: Rejection },
    Offline,
    NotPaired,
    QueueNotEmpty,
    NoShift,
    NotAllowed,
    Unknown,
    EmptyDraft,
    TableChanged,
    Storage,
}

impl From<client::Refusal> for Refusal {
    fn from(value: client::Refusal) -> Self {
        use client::Refusal as Core;
        match value {
            Core::Rules(rejection) => Self::Rules {
                rejection: rejection.into(),
            },
            Core::Offline => Self::Offline,
            Core::NotPaired => Self::NotPaired,
            Core::QueueNotEmpty => Self::QueueNotEmpty,
            Core::NoShift => Self::NoShift,
            Core::NotAllowed => Self::NotAllowed,
            Core::Unknown => Self::Unknown,
            Core::EmptyDraft => Self::EmptyDraft,
            Core::TableChanged => Self::TableChanged,
            Core::Storage => Self::Storage,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum ActResult {
    Done,
    Queued { command: String },
    Requested,
    Refused { refusal: Refusal },
}

impl From<client::ActResult> for ActResult {
    fn from(value: client::ActResult) -> Self {
        match value {
            client::ActResult::Done => Self::Done,
            client::ActResult::Queued(command) => Self::Queued {
                command: text(command.0),
            },
            client::ActResult::Requested => Self::Requested,
            client::ActResult::Refused(refusal) => Self::Refused {
                refusal: refusal.into(),
            },
        }
    }
}

/// Why the server did not take a command.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Why {
    Rejected { rejection: Rejection },
    Failed { code: ErrorCode },
}

impl From<client::Why> for Why {
    fn from(value: client::Why) -> Self {
        match value {
            client::Why::Rejected(rejection) => Self::Rejected {
                rejection: rejection.into(),
            },
            client::Why::Failed(code) => Self::Failed { code: code.into() },
        }
    }
}
