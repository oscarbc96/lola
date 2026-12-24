//! The server: the only source of truth. [`Engine`] applies the commands one by
//! one and keeps everything in SQLite; [`Server`] puts it on the network.

mod auth;
mod backup;
mod clocks;
mod engine;
mod mdns;
mod net;
mod pairing;
mod secrets;
mod store;
mod updates;

pub use auth::allows;
pub use backup::{BackupStatus, Backups, local_offset, next_backup, restore};
pub use clocks::Clocks;
pub use engine::{Actor, Batch, Catchup, Clock, CommandResult, Engine};
pub use mdns::Announcement;
pub use net::{Config, Server, link_admin, local_address};
pub use pairing::terminal_qr;
pub use store::{Error, MAX_CATCHUP};
pub use updates::{Apk, is_older, latest_apk};
