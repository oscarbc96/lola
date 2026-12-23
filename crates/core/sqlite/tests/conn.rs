use rusqlite::Connection;
use sqlite::{
    apply_reader_pragmas, apply_writer_pragmas, create_private_dir, create_private_file,
    set_cache_kib,
};

fn pragma(conn: &Connection, name: &str) -> i64 {
    conn.query_row(&format!("PRAGMA {name}"), [], |r| r.get(0))
        .unwrap()
}

#[cfg(unix)]
#[test]
fn files_and_directories_are_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("data");
    create_private_dir(&dir).unwrap();
    let db = dir.join("lola.db");
    create_private_file(&db).unwrap();
    let conn = Connection::open(&db).unwrap();
    apply_writer_pragmas(&conn).unwrap();
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&db), 0o600);
}

#[test]
fn creating_an_existing_file_keeps_its_content() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("f");
    std::fs::write(&file, "kept").unwrap();
    create_private_file(&file).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "kept");
}

#[test]
fn the_writer_is_durable_and_the_reader_read_only() {
    let tmp = tempfile::tempdir().unwrap();
    let db = tmp.path().join("lola.db");
    let writer = Connection::open(&db).unwrap();
    apply_writer_pragmas(&writer).unwrap();
    let journal: String = writer
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(journal, "wal");
    // FULL: an accepted write survives a power cut.
    assert_eq!(pragma(&writer, "synchronous"), 2);
    assert_eq!(pragma(&writer, "foreign_keys"), 1);
    writer.execute_batch("CREATE TABLE t (x INTEGER)").unwrap();

    let reader = Connection::open(&db).unwrap();
    apply_reader_pragmas(&reader).unwrap();
    set_cache_kib(&reader, 512).unwrap();
    assert_eq!(pragma(&reader, "cache_size"), -512);
    assert!(reader.execute_batch("INSERT INTO t VALUES (1)").is_err());
}
