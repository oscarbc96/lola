//! The rules of the house: what a command does to the tables, and nothing else.
//!
//! [`decide`] checks a command against the [`State`] and returns the events it
//! causes; [`State::evolve`] applies them. The server and every device run the
//! same code. There is no network, disk or clock here: the time is an argument
//! and the identifiers come from the devices.

mod allergen;
mod bill;
mod catalog;
mod command;
mod event;
mod house;
mod ids;
mod menu;
mod money;
mod order;
mod reject;
mod state;

pub use allergen::{AllergenInfo, Clash, allergens, clash, merged, options_may_hold};
pub use bill::{Bill, BillLine, Charge, bill};
pub use catalog::{
    Allergen, Article, Availability, Component, Course, DailyMenu, MenuCourse, MenuDish,
    MenuPrices, Presence, Role, Staff, Station, Table, TableKind, Variation, VariationOption,
};
pub use command::{
    AllergyNote, Command, CommandEnvelope, ItemShare, LineItem, NewSection, OrderLine, Release,
    RemovedComponent, SeenAllergy, Split,
};
pub use event::Event;
pub use house::{CATEGORY_COLOURS, colour_categories, new_table};
pub use ids::{
    ArticleId, CommandId, ComponentId, DeviceId, MenuId, PaymentId, SectionId, SittingId, StaffId,
    TableId, Timestamp, UnitId,
};
pub use menu::{MenuPick, menu_price};
pub use money::Cents;
pub use order::{UNDO_MARCH_MILLIS, decide};
pub use reject::Rejection;
pub use state::{
    Audience, InMenu, March, Notice, NoticeId, NoticeKind, Payment, Section, Sitting, SkipReason,
    SkippedLine, State, TakenOff, Unit, UnitState,
};
