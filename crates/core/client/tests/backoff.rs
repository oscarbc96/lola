//! How long the link waits before connecting again.

use std::time::{Duration, Instant};

use client::{Backoff, LinkState};

use crate::support::{ANNA, House, Phone, STEAK, T1, eventually};

const SLOW: Backoff = Backoff {
    first: Duration::from_millis(10),
    max: Duration::from_secs(2),
};

#[test]
fn a_full_server_is_not_hammered() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter_with(&admin, ANNA, SLOW);
    waiter.gate.storage_full(true);
    let before = waiter.gate.connects();
    waiter.order(T1, &[STEAK]);
    std::thread::sleep(Duration::from_millis(1500));

    // 10, 20, 40 ... 640 ms: about eight tries, not one every 10 ms.
    let tries = waiter.gate.connects() - before;
    assert!(tries <= 12, "{tries} connections in 1.5 s");
    assert_eq!(waiter.client.queued(), 1);

    // Once the server can save again, the order goes in once.
    waiter.gate.storage_full(false);
    waiter.idle();
    eventually("the same state", || waiter.state() == admin.state());
}

#[test]
fn the_wait_starts_again_after_a_steady_connection() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter_with(&admin, ANNA, SLOW);

    // Refused for a while: the wait grows to its maximum.
    waiter.offline();
    std::thread::sleep(Duration::from_secs(4));
    waiter.gate.open();
    eventually("online", || waiter.link() == LinkState::Online);

    // Up for longer than the longest wait, then cut: back at once.
    std::thread::sleep(Duration::from_millis(2500));
    let before = waiter.gate.connects();
    let cut = Instant::now();
    waiter.gate.cut();
    eventually("a new try", || waiter.gate.connects() > before);
    let waited = cut.elapsed();
    assert!(waited < Duration::from_secs(1), "waited {waited:?}");
    waiter.idle();
}
