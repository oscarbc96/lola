//! Phones with a wrong clock: the server corrects the times of their commands.

use domain::{CommandEnvelope, Rejection, Role, SittingId, Timestamp};
use protocol::CommandOutcome;
use server::Actor;

use crate::support::*;

/// Tapped now on a phone whose clock is `ahead` milliseconds ahead.
fn tapped(server: &Server, sitting: SittingId, n: u128, ahead: i64) -> CommandEnvelope {
    let mut cmd = server.envelope(OTHER_PHONE, steak(sitting, n));
    cmd.taken_at = Timestamp(server.now() + ahead);
    cmd
}

fn submit(server: &Server, cmd: CommandEnvelope, ahead: i64) -> CommandOutcome {
    let actor = Actor {
        device: OTHER_PHONE,
        clock_offset: -ahead,
        access: Ok(Role::Waiter),
    };
    server.engine().submit(actor, cmd)
}

#[test]
fn a_phone_ten_minutes_slow_can_order_for_the_new_people() {
    let slow = -10 * MINUTE;
    let server = Server::new();
    server.ok(steak(S1, 1));
    server.close(S1);
    server.wait(MINUTE);
    let taken_at = server.now();
    let outcome = submit(&server, tapped(&server, S2, 2, slow), slow);
    assert!(
        matches!(outcome, CommandOutcome::Accepted { .. }),
        "{outcome:?}"
    );
    // The kitchen shows when it was really taken.
    let state = server.state();
    let sent = &state.sittings[&S2].units[&unit(2)];
    assert_eq!(sent.taken_at, Timestamp(taken_at));
}

#[test]
fn a_phone_ten_minutes_fast_cannot_order_on_the_bill_of_the_new_people() {
    let fast = 10 * MINUTE;
    let server = Server::new();
    // The table looks free to the phone, which has no wifi.
    let queued = tapped(&server, SittingId(uuid::Uuid::from_u128(3)), 3, fast);
    server.wait(MINUTE);
    server.ok(steak(S1, 1));
    server.close(S1);
    server.wait(MINUTE);
    server.ok(steak(S2, 2));
    assert_eq!(
        submit(&server, queued, fast),
        rejected(Rejection::SittingClosed)
    );
    assert_eq!(server.state().sittings[&S2].units.len(), 1);
}

#[test]
fn nothing_is_taken_in_the_future() {
    let server = Server::new();
    let cmd = tapped(&server, S1, 1, MINUTE);
    let outcome = submit(&server, cmd, 0);
    assert!(matches!(outcome, CommandOutcome::Accepted { .. }));
    let sent = &server.state().sittings[&S1].units[&unit(1)];
    assert_eq!(sent.taken_at, Timestamp(server.now()));
}
