//! The three send states of spec section 6: "sent" only once the server has it.

use client::{LinkState, SendState, views};

use crate::support::{ANNA, House, Phone, STEAK, T1, eventually, units_at};

fn shown(phone: &Phone) -> SendState {
    let units = phone.look(|look| units_at(look, T1));
    assert_eq!(units.len(), 1);
    let tile = phone.look(|look| {
        views::tables(look)
            .tables
            .into_iter()
            .find(|tile| tile.id == T1)
            .unwrap()
            .send
    });
    assert_eq!(tile, units[0].send, "the tile and the table disagree");
    units[0].send
}

#[test]
fn unsent_is_never_shown_as_sent() {
    let mut house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);

    // Without a link.
    waiter.offline();
    waiter.order(T1, &[STEAK]);
    assert_eq!(shown(&waiter), SendState::Unsent);
    assert_eq!(waiter.look(|look| views::connection(look).unsent), 1);

    // The link comes back, but not the server.
    house.stop();
    waiter.gate.open();
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(waiter.link(), LinkState::Offline);
    assert_eq!(shown(&waiter), SendState::Unsent);

    // The server is back, but its answers get lost.
    waiter.gate.swallow_answers(true);
    house.restart();
    eventually("online", || waiter.link() == LinkState::Online);
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert_eq!(shown(&waiter), SendState::Sending);
    assert_eq!(waiter.client.queued(), 1);

    // The answer arrives after a new connection.
    waiter.gate.swallow_answers(false);
    waiter.gate.cut();
    waiter.idle();
    assert_eq!(shown(&waiter), SendState::Sent);
    assert_eq!(waiter.look(|look| views::connection(look).unsent), 0);
}
