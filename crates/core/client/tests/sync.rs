//! Devices against a real server in this process.

use std::time::Duration;

use client::{ActResult, Action, LinkState, PairError, Refusal, SendState, views};
use domain::{Release, Role, SittingId, Station, TableId, UnitState};
use protocol::Secret;
use server::{Backups, restore};
use uuid::Uuid;

use crate::support::{ANNA, BEER, BERTA, House, PIN, Phone, STEAK, T1, eventually, units_at};

fn sitting_of(phone: &Phone, table: TableId) -> SittingId {
    phone.look(|look| look.state.occupied[&table])
}

/// Units at the table as the server has them.
fn served_units(admin: &Phone, table: TableId) -> usize {
    let state = admin.state();
    state
        .occupied
        .get(&table)
        .map_or(0, |sitting| state.sittings[sitting].units.len())
}

#[test]
fn offline_order_goes_out_once_back() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.offline();

    let units = waiter.order(T1, &[STEAK, BEER]);
    assert_eq!(units.len(), 2);
    assert!(units.iter().all(|unit| unit.send == SendState::Unsent));
    assert_eq!(waiter.client.queued(), 1);

    waiter.gate.open();
    waiter.idle();
    eventually("the server has both", || served_units(&admin, T1) == 2);
    eventually("the same state", || waiter.state() == admin.state());
    let units = waiter.look(|look| units_at(look, T1));
    assert!(units.iter().all(|unit| unit.send == SendState::Sent));
}

#[test]
fn app_restart_keeps_the_queue() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.offline();
    waiter.order(T1, &[STEAK]);

    let waiter = waiter.reopen();
    assert_eq!(waiter.client.queued(), 1);
    let units = waiter.look(|look| units_at(look, T1));
    assert_eq!(units.len(), 1);
    assert_eq!(units[0].send, SendState::Unsent);
    assert_eq!(waiter.look(|look| look.session.staff), Some(ANNA));

    waiter.gate.open();
    waiter.idle();
    eventually("the server has it once", || served_units(&admin, T1) == 1);
    let waiter = waiter.reopen();
    waiter.idle();
    assert_eq!(served_units(&admin, T1), 1);
}

#[test]
fn two_waiters_on_one_table() {
    let house = House::new();
    let admin = house.admin();
    let anna = Phone::waiter(&admin, ANNA);
    let berta = Phone::waiter(&admin, BERTA);
    anna.offline();
    berta.offline();

    anna.order(T1, &[STEAK]);
    berta.order(T1, &[BEER]);
    assert_ne!(sitting_of(&anna, T1), sitting_of(&berta, T1));

    anna.gate.open();
    berta.gate.open();
    anna.idle();
    berta.idle();
    eventually("one sitting with both", || served_units(&admin, T1) == 2);
    eventually("all the same", || {
        let state = admin.state();
        anna.state() == state && berta.state() == state
    });
    assert_eq!(sitting_of(&anna, T1), sitting_of(&berta, T1));
}

#[test]
fn march_is_sent_again_and_counts_once() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.send(T1, &[STEAK], Release::Hold);
    waiter.idle();
    let sitting = sitting_of(&waiter, T1);
    let section = waiter.look(|look| views::table(look, T1).unwrap().sections[0].id);
    assert_eq!(
        waiter.look(|look| units_at(look, T1)[0].state),
        UnitState::Waiting
    );

    waiter.gate.cut_after_command();
    let march = waiter.ok(Action::March { sitting, section });
    waiter.idle();

    let sent = waiter.gate.sent();
    assert!(
        sent.iter().filter(|id| **id == march).count() >= 2,
        "{sent:?}"
    );
    let state = admin.state();
    let marched = state.sittings[&sitting]
        .sections
        .iter()
        .find(|found| found.id == section)
        .and_then(|found| found.march.clone())
        .unwrap();
    assert_eq!(marched.command, march);
    eventually("the same state", || waiter.state() == admin.state());
}

#[test]
fn queue_survives_a_repeated_answer() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.gate.repeat_answers(true);
    waiter.offline();
    waiter.order(T1, &[STEAK]);
    waiter.order(T1, &[BEER]);
    waiter.order(T1, &[BEER]);
    assert_eq!(waiter.client.queued(), 3);

    waiter.gate.open();
    waiter.idle();
    eventually("all three", || served_units(&admin, T1) == 3);
    eventually("the same state", || waiter.state() == admin.state());
}

#[test]
fn another_server_is_refused() {
    let house = House::new();
    let mut pairing = house.admin_pairing();
    pairing.fingerprint = "00".repeat(32);
    let phone = Phone::new();
    assert_eq!(
        phone.client.pair_with(&pairing, "Admin"),
        Err(PairError::WrongServer)
    );
    assert_eq!(phone.link(), LinkState::Unpaired);
}

#[test]
fn role_change_waits_for_an_empty_queue() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.offline();
    waiter.order(T1, &[STEAK]);
    assert_eq!(
        waiter.act(Action::ChangeRole {
            role: Role::Kitchen,
            pin: None
        }),
        ActResult::Refused(Refusal::QueueNotEmpty)
    );

    waiter.gate.open();
    waiter.idle();
    waiter.request(Action::ChangeRole {
        role: Role::Kitchen,
        pin: None,
    });
    assert_eq!(waiter.look(|look| look.session.role), Some(Role::Kitchen));
}

#[test]
fn a_role_change_ends_the_shift_as_in_the_server() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    for role in [Role::Bar, Role::Waiter] {
        waiter.request(Action::ChangeRole { role, pin: None });
    }
    assert_eq!(waiter.look(|look| look.session.staff), None);

    waiter.request(Action::StartShift {
        staff: ANNA,
        pin: Secret::new(PIN),
    });
    waiter.order(T1, &[BEER]);
    waiter.idle();
    eventually("the server has it", || served_units(&admin, T1) == 1);
}

#[test]
fn who_made_it_stays_with_the_command() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.offline();
    let first = waiter.order(T1, &[STEAK])[0].unit;
    waiter.gate.open();
    waiter.request(Action::StartShift {
        staff: BERTA,
        pin: Secret::new(PIN),
    });
    let second = waiter.order(T1, &[BEER])[0].unit;
    waiter.idle();

    eventually("both", || served_units(&admin, T1) == 2);
    let state = admin.state();
    let sitting = &state.sittings[&state.occupied[&T1]];
    assert_eq!(sitting.units[&first].staff, Some(ANNA));
    assert_eq!(sitting.units[&second].staff, Some(BERTA));
}

#[test]
fn ending_the_shift_keeps_the_name_on_what_waits() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.offline();
    let first = waiter.order(T1, &[STEAK])[0].unit;
    assert_eq!(waiter.act(Action::EndShift), ActResult::Done);
    assert_eq!(waiter.look(|look| views::connection(look).unsent), 1);

    waiter.gate.open();
    waiter.request(Action::StartShift {
        staff: BERTA,
        pin: Secret::new(PIN),
    });
    let second = waiter.order(T1, &[BEER])[0].unit;
    waiter.idle();

    eventually("both", || served_units(&admin, T1) == 2);
    let state = admin.state();
    let sitting = &state.sittings[&state.occupied[&T1]];
    assert_eq!(sitting.units[&first].staff, Some(ANNA));
    assert_eq!(sitting.units[&second].staff, Some(BERTA));
}

#[test]
fn the_tables_with_a_half_written_order_are_counted() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    let half = || waiter.look(|look| views::connection(look).drafts);
    let other = TableId(Uuid::from_u128(3));
    assert_eq!(half(), 0);

    for table in [T1, T1, other] {
        let added = waiter.act(Action::DraftAdd {
            table,
            article: BEER,
            choices: Vec::new(),
            removed: Vec::new(),
            note: String::new(),
        });
        assert_eq!(added, ActResult::Done);
    }
    assert_eq!(half(), 2);

    assert_eq!(
        waiter.act(Action::DraftClear { table: other }),
        ActResult::Done
    );
    assert_eq!(half(), 1);
    // Sent with the rest of its table.
    waiter.order(T1, &[BEER]);
    assert_eq!(half(), 0);
}

#[test]
fn clock_jump_is_measured_again() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    let device = waiter.look(|look| look.session.device).unwrap();
    waiter
        .skew
        .store(10 * 60_000, std::sync::atomic::Ordering::SeqCst);

    eventually("administration sees the drift", || {
        admin.request(Action::ListDevices);
        admin.look(|look| {
            look.session.devices.iter().any(|status| {
                status.device == device
                    && status.clock_drift.is_some_and(|drift| drift > 9 * 60_000)
            })
        })
    });
}

#[test]
fn unlinked_device_keeps_its_queue() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    let device = waiter.look(|look| look.session.device).unwrap();
    waiter.offline();
    waiter.order(T1, &[STEAK]);
    admin.request(Action::UnlinkDevice { device });

    waiter.gate.open();
    eventually("unlinked", || waiter.link() == LinkState::Unlinked);
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(waiter.client.queued(), 1);
    let units = waiter.look(|look| units_at(look, T1));
    assert_eq!(units[0].send, SendState::Unsent);
    assert_eq!(served_units(&admin, T1), 0);
}

/// The server took it and the device never got the events: after a restore
/// that does not have it, it is not there.
#[test]
fn a_restore_drops_what_was_accepted_and_is_not_in_it() {
    let mut house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    let backups = Backups::new(&house.database(), None);
    backups.run(crate::support::now()).unwrap();
    // Put aside: the backup of the next stop could write over it.
    let kept = tempfile::tempdir().unwrap();
    let file = kept.path().join("backup.db");
    std::fs::copy(backups.newest().unwrap(), &file).unwrap();

    waiter.gate.swallow_events(true);
    waiter.order(T1, &[STEAK]);
    waiter.idle();
    eventually("the server has it", || served_units(&admin, T1) == 1);
    assert_eq!(waiter.look(|look| units_at(look, T1)).len(), 1);

    house.stop();
    eventually("cut off", || waiter.link() != LinkState::Online);
    restore(&house.database(), &file).unwrap();
    waiter.gate.swallow_events(false);
    house.restart();

    waiter.idle();
    assert_eq!(waiter.look(|look| units_at(look, T1)).len(), 0);
    // Nor after closing the app.
    let waiter = waiter.reopen();
    assert_eq!(waiter.look(|look| units_at(look, T1)).len(), 0);
}

#[test]
fn station_taps_and_sees_the_queue() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    let kitchen = Phone::new();
    kitchen
        .client
        .pair_with(&admin.pairing(Role::Kitchen), "Kitchen")
        .unwrap();
    kitchen.idle();
    eventually("the kitchen is seen", || {
        waiter.look(|look| views::connection(look).kitchen_connected)
    });

    waiter.order(T1, &[STEAK]);
    waiter.idle();
    eventually("the kitchen has it", || {
        kitchen.look(|look| views::station(look, Station::Kitchen).queue.len()) == 1
    });
    let unit = kitchen.look(|look| views::station(look, Station::Kitchen).queue[0].clone());
    assert_eq!(unit.state, UnitState::ToPrepare);
    kitchen.ok(Action::Tap {
        sitting: unit.sitting,
        unit: unit.unit,
    });
    kitchen.idle();
    eventually("the waiter sees it cooking", || {
        waiter.look(|look| units_at(look, T1)[0].state) == UnitState::Preparing
    });
}

#[test]
fn reopened_after_the_march_went_out_counts_once() {
    let house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    waiter.send(T1, &[STEAK], Release::Hold);
    waiter.idle();
    let (sitting, section) = waiter.look(|look| {
        let view = views::table(look, T1).unwrap();
        (view.sitting.unwrap(), view.sections[0].id)
    });

    // The march goes out, and the app is closed before the answer.
    waiter.gate.swallow_answers(true);
    let march = waiter.ok(Action::March { sitting, section });
    eventually("the march out", || waiter.gate.sent().contains(&march));
    let waiter = waiter.reopen();
    assert_eq!(waiter.client.queued(), 1);
    waiter.gate.swallow_answers(false);
    waiter.idle();

    eventually("the same state", || waiter.state() == admin.state());
    assert!(waiter.gate.sent().iter().filter(|id| **id == march).count() >= 2);
    let state = admin.state();
    let found = &state.sittings[&sitting];
    let marched = found.section(section).and_then(|found| found.march.clone());
    assert_eq!(
        marched.map(|found| (found.command, found.units.len())),
        Some((march, 1))
    );
    let out = found
        .units
        .values()
        .filter(|unit| unit.state == UnitState::ToPrepare)
        .count();
    assert_eq!(out, 1);
}

/// After a restore the events have the same numbers and another history.
#[test]
fn after_a_restore_the_copy_is_taken_again() {
    let mut house = House::new();
    let admin = house.admin();
    let waiter = Phone::waiter(&admin, ANNA);
    let berta = Phone::waiter(&admin, BERTA);
    waiter.idle();
    berta.idle();
    // The server makes a backup as it stops. It is put aside: the next stop
    // could write over it.
    house.stop();
    let kept = tempfile::tempdir().unwrap();
    let file = kept.path().join("backup.db");
    let newest = Backups::new(&house.database(), None).newest().unwrap();
    std::fs::copy(newest, &file).unwrap();
    house.restart();

    // This order is after the backup: the restore loses it.
    waiter.order(T1, &[STEAK]);
    waiter.idle();
    eventually("the copy has it", || waiter.state() == admin.state());
    waiter.offline();
    house.stop();
    restore(&house.database(), &file).unwrap();
    house.restart();

    eventually("back without it", || {
        served_units(&admin, T1) == 0 && served_units(&berta, T1) == 0
    });
    // Enough to pass the number the first device has.
    for _ in 0..5 {
        berta.order(T1, &[BEER]);
        berta.idle();
    }
    eventually("all five", || served_units(&admin, T1) == 5);

    waiter.gate.open();
    waiter.idle();
    eventually("the same state", || waiter.state() == admin.state());
}

#[test]
fn administration_learns_how_the_backups_go() {
    let house = House::new();
    let admin = house.admin();
    assert_eq!(admin.look(|look| look.session.backup), None);

    let made = crate::support::now();
    Backups::new(&house.database(), None).run(made).unwrap();
    admin.request(Action::BackupStatus);

    let backup = admin.look(|look| look.session.backup).expect("the state");
    assert_eq!(backup.last_ok, Some(made));
    assert_eq!(backup.failed_at, None);
}
