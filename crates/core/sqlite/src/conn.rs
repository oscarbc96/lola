//! File creation and connection settings.

use std::path::Path;

use rusqlite::Connection;

use crate::Error;

/// Create `path` if missing, readable and writable by the owner only (unix).
/// An existing file keeps its content and mode.
pub fn create_private_file(path: &Path) -> std::io::Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?;
    Ok(())
}

/// Create `path` and its missing parents, accessible to the owner only (unix).
pub fn create_private_dir(path: &Path) -> std::io::Result<()> {
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)
}

/// Settings of the single writer connection.
pub fn apply_writer_pragmas(conn: &Connection) -> Result<(), Error> {
    // synchronous = FULL: a power cut must not lose an accepted order, and
    // NORMAL may drop the last commits in WAL mode.
    conn.execute_batch(
        "PRAGMA auto_vacuum = INCREMENTAL;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = FULL;
         PRAGMA journal_size_limit = 67108864;
         PRAGMA foreign_keys = ON;
         PRAGMA mmap_size = 0;",
    )?;
    Ok(())
}

/// Settings of a reader connection; it cannot write.
pub fn apply_reader_pragmas(conn: &Connection) -> Result<(), Error> {
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA mmap_size = 0;
         PRAGMA query_only = ON;",
    )?;
    Ok(())
}

/// Limit the page cache of `conn` to `kib` KiB.
pub fn set_cache_kib(conn: &Connection, kib: i64) -> Result<(), Error> {
    conn.execute_batch(&format!("PRAGMA cache_size = -{kib};"))?;
    Ok(())
}
