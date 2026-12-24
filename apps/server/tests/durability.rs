//! Power cuts and foreign databases: spec sections 11 and 12.

use std::{
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Command as Process, Stdio},
    sync::atomic::{AtomicU64, Ordering::SeqCst},
};

use domain::{CommandEnvelope, CommandId, Timestamp};
use protocol::CommandOutcome;
use server::{Actor, Engine, Error};
use uuid::Uuid;

use crate::support::*;

const NAME: &str = "durability::kill_during_write_keeps_confirmed_commands";
const DATABASE: &str = "LOLA_TEST_KILL_DATABASE";
const FIRST: &str = "LOLA_TEST_KILL_FIRST";

const ACTOR: Actor = Actor {
    device: PHONE,
    clock_offset: 0,
};

/// Command `n` orders unit `n`.
fn numbered(n: u64) -> CommandEnvelope {
    CommandEnvelope {
        id: CommandId(Uuid::from_u128(n.into())),
        device: PHONE,
        staff: None,
        taken_at: Timestamp(0),
        command: steak(S1, n.into()),
    }
}

/// Orders without a pause and says which ones are confirmed, until killed.
fn order_until_killed(path: &Path) {
    let engine = Engine::open_with_clock(path, Box::new(|| START)).unwrap();
    let next = AtomicU64::new(std::env::var(FIRST).unwrap().parse().unwrap());
    // Several at once, so there is always a write going on.
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                loop {
                    let n = next.fetch_add(1, SeqCst);
                    let outcome = engine.submit(ACTOR, numbered(n));
                    assert!(
                        matches!(outcome, CommandOutcome::Accepted { .. }),
                        "{outcome:?}"
                    );
                    let line = format!("\nconfirmed {n}\n");
                    if std::io::stdout().write_all(line.as_bytes()).is_err() {
                        break;
                    }
                }
            });
        }
    });
}

/// Starts this same test in another process, which then only orders.
#[test]
fn kill_during_write_keeps_confirmed_commands() {
    if let Some(path) = std::env::var_os(DATABASE) {
        return order_until_killed(Path::new(&path));
    }

    let mut server = Server::new();
    let path = server.path();
    let mut confirmed = Vec::new();
    for round in 1..=5_u64 {
        server.stop();
        let mut child = Process::new(std::env::current_exe().unwrap())
            .args([NAME, "--exact", "--nocapture"])
            .env(DATABASE, &path)
            .env(FIRST, (round * 100_000).to_string())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut lines = BufReader::new(child.stdout.take().unwrap())
            .lines()
            .map_while(Result::ok)
            .filter_map(|line| line.strip_prefix("confirmed ")?.parse::<u64>().ok());
        let enough = 10 + round as usize * 3;
        let before = confirmed.len();
        confirmed.extend(lines.by_ref().take(enough));
        child.kill().unwrap();
        // What it had time to say before dying counts too.
        confirmed.extend(lines);
        child.wait().unwrap();
        assert!(confirmed.len() >= before + enough, "it ordered nothing");

        server.restart();
        let state = server.state();
        for &n in &confirmed {
            assert!(
                state.sittings[&S1].units.contains_key(&unit(n.into())),
                "order {n} was confirmed and is lost"
            );
            // It is known by its identifier as well: nothing is done twice.
            let seq = server.seq();
            let again = server.engine().submit(ACTOR, numbered(n));
            assert!(matches!(again, CommandOutcome::Accepted { .. }));
            assert_eq!(server.seq(), seq);
        }
        // Nor is there half a command anywhere.
        let all = events(server.engine().events_since(0));
        assert_eq!(all.len() as u64, server.seq());
        assert_eq!(replay(all.iter().map(|e| &e.event)), *state);
    }
}

#[test]
fn a_database_newer_than_the_program_is_refused() {
    let mut server = Server::new();
    server.stop();
    let conn = rusqlite::Connection::open(server.path()).unwrap();
    conn.pragma_update(None, "user_version", 99).unwrap();
    drop(conn);
    let newer = Engine::open(&server.path()).err();
    assert!(
        matches!(
            newer,
            Some(Error::Open(sqlite::Error::Newer { found: 99, .. }))
        ),
        "{newer:?}"
    );
}
