//! Catching up: spec sections 6 and 11.

use domain::{Command, Rejection, Role, Staff, StaffId};
use protocol::{CommandOutcome, ErrorCode};
use server::{Actor, Catchup, MAX_CATCHUP};
use uuid::Uuid;

use crate::support::*;

fn staff(n: u128) -> Command {
    Command::UpsertStaff(Staff {
        id: StaffId(Uuid::from_u128(n)),
        name: "Demo".to_owned(),
    })
}

#[test]
fn same_command_twice_returns_stored_result() {
    let mut server = Server::new();
    let accepted = server.envelope(PHONE, steak(S1, 1));
    let refused = server.envelope(PHONE, steak(S1, 1));
    let first = server.submit(accepted.clone());
    let second = server.submit(refused.clone());
    assert!(matches!(first, CommandOutcome::Accepted { .. }));
    assert_eq!(second, rejected(Rejection::DuplicateUnit(unit(1))));

    // Later, when the rules would answer something else.
    server.close(S1);
    for _ in 0..2 {
        let (seq, state) = (server.seq(), server.state());
        assert_eq!(server.submit(accepted.clone()), first);
        assert_eq!(server.submit(refused.clone()), second);
        assert_eq!((server.seq(), server.state()), (seq, state));
        server.restart();
    }
}

#[test]
fn a_device_cannot_speak_for_another() {
    let server = Server::new();
    let forbidden = CommandOutcome::Failed {
        error: ErrorCode::Forbidden,
    };
    let actor = Actor {
        device: OTHER_PHONE,
        clock_offset: 0,
        access: Ok(Role::Waiter),
    };
    let mut cmd = server.envelope(PHONE, steak(S1, 1));
    assert_eq!(server.engine().submit(actor, cmd.clone()), forbidden);
    assert!(server.state().sittings.is_empty());

    // Nor read the answer to its command.
    server.submit(cmd.clone());
    cmd.device = OTHER_PHONE;
    assert_eq!(server.engine().submit(actor, cmd), forbidden);
}

#[test]
fn events_have_no_gaps_and_lead_to_the_state() {
    let mut server = Server::new();
    server.ok(steak(S1, 1));
    server.run(steak(S1, 1));
    server.close(S1);
    server.restart();
    server.ok(steak(S2, 2));

    let all = events(server.engine().events_since(0));
    let numbers: Vec<_> = all.iter().map(|event| event.seq).collect();
    let expected: Vec<_> = (1..=server.seq()).collect();
    assert_eq!(numbers, expected);
    assert_eq!(replay(all.iter().map(|e| &e.event)), *server.state());

    assert_eq!(events(server.engine().events_since(4)), all[4..]);
    assert!(events(server.engine().events_since(server.seq())).is_empty());
}

#[test]
fn a_restart_changes_nothing() {
    let mut server = Server::new();
    server.ok(steak(S1, 1));
    server.ok(steak(S2, 2));
    server.ok(Command::CancelUnit {
        sitting: S1,
        unit: unit(1),
    });
    let before = server.engine().snapshot();
    assert_eq!(server.state().notices.len(), 2);
    server.restart();
    assert_eq!(server.engine().snapshot(), before);
}

#[test]
fn subscribers_get_every_event_once_saved() {
    let server = Server::new();
    let mut feed = server.engine().subscribe();
    let from = server.seq();
    server.ok(steak(S1, 1));
    server.run(steak(S1, 1));
    server.ok(steak(S1, 2));
    let mut heard = Vec::new();
    while let Ok(batch) = feed.try_recv() {
        heard.extend(batch.iter().cloned());
    }
    assert_eq!(heard, events(server.engine().events_since(from)));
}

#[test]
fn events_are_kept_seven_days_and_then_a_snapshot_is_sent() {
    let server = Server::new();
    server.wait(6 * DAY);
    server.ok(staff(1));
    assert_eq!(events(server.engine().events_since(0)).len(), 5);

    server.wait(2 * DAY);
    server.ok(staff(2));
    let kept = events(server.engine().events_since(4));
    assert_eq!(kept.iter().map(|e| e.seq).collect::<Vec<_>>(), [5, 6]);
    for behind in [0, 3] {
        assert_eq!(
            server.engine().events_since(behind),
            server.engine().snapshot()
        );
    }
}

#[test]
fn numbers_go_on_after_a_long_holiday() {
    let mut server = Server::new();
    server.wait(30 * DAY);
    server.restart();
    assert!(events(server.engine().events_since(4)).is_empty());
    server.ok(staff(1));
    assert_eq!(events(server.engine().events_since(4))[0].seq, 5);
}

#[test]
fn a_device_ahead_of_the_server_gets_a_snapshot() {
    let server = Server::new();
    for ahead in [server.seq() + 1, u64::MAX] {
        let catchup = server.engine().events_since(ahead);
        assert!(matches!(catchup, Catchup::Snapshot { seq: 4, .. }));
    }
}

#[test]
fn too_many_events_are_sent_as_a_snapshot() {
    let server = Server::new();
    for n in 0..u128::from(MAX_CATCHUP) {
        server.ok(staff(n));
    }
    let engine = server.engine();
    assert_eq!(
        events(engine.events_since(4)).len() as u64,
        MAX_CATCHUP,
        "still in one go"
    );
    assert_eq!(engine.events_since(3), engine.snapshot());
}

#[test]
fn an_old_closed_sitting_leaves_the_state_and_is_never_opened_again() {
    let mut server = Server::new();
    server.ok(steak(S1, 1));
    server.close(S1);
    server.wait(8 * DAY);
    server.ok(staff(1));
    assert!(server.state().sittings.is_empty());
    server.restart();
    assert!(server.state().sittings.is_empty());

    assert_eq!(server.run(steak(S1, 2)), rejected(Rejection::SittingClosed));
    // The bill is still in the database.
    let conn = rusqlite::Connection::open(server.path()).unwrap();
    let kept: i64 = conn
        .query_row("SELECT count(*) FROM sittings", [], |row| row.get(0))
        .unwrap();
    assert_eq!(kept, 1);
}
