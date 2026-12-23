//! SQLite plumbing: owner-only files, connection settings and forward-only
//! migrations. No schema and no encryption live here.

mod conn;
mod migrate;

pub use conn::{
    apply_reader_pragmas, apply_writer_pragmas, create_private_dir, create_private_file,
    set_cache_kib,
};
pub use migrate::migrate;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("database version {found} is newer than this build ({supported})")]
    Newer { found: i64, supported: usize },
    #[error("migration to version {version} failed: {source}")]
    Migration {
        version: usize,
        source: rusqlite::Error,
    },
}
