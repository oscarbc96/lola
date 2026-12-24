//! The server: the only source of truth. [`Engine`] applies the commands one by
//! one and keeps everything in SQLite.

mod engine;
mod store;

pub use engine::{Actor, Batch, Catchup, Clock, CommandResult, Engine};
pub use store::{Error, MAX_CATCHUP};
