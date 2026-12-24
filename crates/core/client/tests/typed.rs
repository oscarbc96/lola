//! Linking without a camera: the address and the code are typed.

use client::{LinkState, PairError};
use protocol::Secret;

use crate::support::{House, PATIENCE, Phone, eventually};

#[test]
fn pairs_with_a_typed_address_and_code() {
    let house = House::new();
    let pairing = house.admin_pairing();
    let phone = Phone::new();
    phone
        .client
        .pair_typed(&pairing.server, &pairing.code, "Typed")
        .unwrap();
    eventually("online", || {
        phone.client.look(|look| look.session.link) == LinkState::Online
    });
    assert!(PATIENCE.as_secs() > 0);
}

#[test]
fn a_typed_wrong_code_is_refused() {
    let house = House::new();
    let pairing = house.admin_pairing();
    let phone = Phone::new();
    let wrong = Secret::new("x");
    let refused = phone.client.pair_typed(&pairing.server, &wrong, "Typed");
    assert!(matches!(refused, Err(PairError::Refused(_))), "{refused:?}");
}

#[test]
fn a_typed_address_without_a_server_is_unreachable() {
    let phone = Phone::new();
    let code = Secret::new("00000000");
    assert_eq!(
        phone.client.pair_typed("127.0.0.1:1", &code, "Typed"),
        Err(PairError::Unreachable)
    );
}
