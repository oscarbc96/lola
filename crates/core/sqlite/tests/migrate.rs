use rusqlite::Connection;
use sqlite::{Error, migrate};

const SET: &[&str] = &[
    "CREATE TABLE a (x INTEGER);",
    "CREATE TABLE b (x INTEGER);",
    "CREATE TABLE c (x INTEGER);",
];

fn version(conn: &Connection) -> i64 {
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap()
}

fn tables(conn: &Connection) -> Vec<String> {
    conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[test]
fn migrates_from_empty() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate(&mut conn, SET).unwrap();
    assert_eq!(version(&conn), 3);
    assert_eq!(tables(&conn), ["a", "b", "c"]);
    // A second run has nothing left to do.
    migrate(&mut conn, SET).unwrap();
    assert_eq!(version(&conn), 3);
}

#[test]
fn resumes_from_a_middle_version() {
    let mut conn = Connection::open_in_memory().unwrap();
    migrate(&mut conn, &SET[..2]).unwrap();
    assert_eq!(version(&conn), 2);
    // The first two would fail if they ran again: their tables exist.
    migrate(&mut conn, SET).unwrap();
    assert_eq!(version(&conn), 3);
    assert_eq!(tables(&conn), ["a", "b", "c"]);
}

#[test]
fn refuses_a_newer_database() {
    let mut conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA user_version = 4").unwrap();
    let err = migrate(&mut conn, SET).unwrap_err();
    assert!(
        matches!(
            err,
            Error::Newer {
                found: 4,
                supported: 3
            }
        ),
        "{err}"
    );
    assert_eq!(version(&conn), 4);
    assert!(tables(&conn).is_empty());
}

#[test]
fn a_failed_migration_leaves_the_version_unchanged() {
    let mut conn = Connection::open_in_memory().unwrap();
    let set = &[SET[0], "CREATE TABLE b (x INTEGER); NOT SQL;", SET[2]];
    let err = migrate(&mut conn, set).unwrap_err();
    assert!(matches!(err, Error::Migration { version: 2, .. }), "{err}");
    assert_eq!(version(&conn), 1);
    // The failed step is rolled back whole.
    assert_eq!(tables(&conn), ["a"]);
}

#[test]
fn two_connections_migrating_together_both_succeed() {
    // `serveix` and `vincula-admin` open the same new database at once.
    for _ in 0..20 {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lola.db");
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(4));
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let (path, barrier) = (path.clone(), barrier.clone());
                std::thread::spawn(move || {
                    let mut conn = Connection::open(path).unwrap();
                    conn.busy_timeout(std::time::Duration::from_secs(30))
                        .unwrap();
                    barrier.wait();
                    migrate(&mut conn, SET)
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap().unwrap();
        }
        assert_eq!(version(&Connection::open(&path).unwrap()), 3);
    }
}
