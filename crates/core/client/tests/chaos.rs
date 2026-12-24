//! Spec section 14: a real server and several devices on a link that cuts,
//! repeats and delays. In the end all of them see the same, and no unit is lost
//! or made twice.

use std::collections::BTreeSet;

use client::{Action, views};
use domain::{Command, Release, Role, TableId, TableKind, UnitId};
use uuid::Uuid;

use crate::support::{BEER, House, Phone, Rng, STEAK, T2, eventually, table_named};

const SEEDS: u64 = 200;
const DEVICES: usize = 3;
const STEPS: usize = 12;
const THREADS: u64 = 8;

#[test]
fn three_devices_on_a_bad_link_agree() {
    std::thread::scope(|scope| {
        for thread in 0..THREADS {
            scope.spawn(move || {
                for seed in (thread..SEEDS).step_by(usize::try_from(THREADS).unwrap()) {
                    run(seed);
                }
            });
        }
    });
}

fn own_table(device: usize) -> TableId {
    TableId(Uuid::from_u128(10 + u128::try_from(device).unwrap()))
}

fn run(seed: u64) {
    let house = House::new();
    let admin = house.admin();
    for device in 0..DEVICES {
        let table = table_named(own_table(device), TableKind::Bar);
        admin.ok(Action::Admin(Command::UpsertTable(table)));
    }
    admin.idle();
    let phones: Vec<Phone> = (0..DEVICES)
        .map(|_| {
            let phone = Phone::new();
            phone
                .client
                .pair_with(&admin.pairing(Role::Bar), "Bar")
                .unwrap();
            phone.idle();
            phone
        })
        .collect();
    for (n, phone) in phones.iter().enumerate() {
        phone.gate.chaos(Some(seed * 10 + n as u64));
    }

    let mut rng = Rng::new(seed);
    let mut ordered: BTreeSet<UnitId> = BTreeSet::new();
    for _ in 0..STEPS {
        let n = usize::try_from(rng.below(DEVICES as u64)).unwrap();
        let phone = &phones[n];
        let table = if rng.below(3) == 0 { T2 } else { own_table(n) };
        match rng.below(5) {
            0 | 1 => {
                let articles = [[STEAK, BEER], [BEER, BEER], [STEAK, STEAK]][rng.below(3) as usize];
                let release = [Release::First, Release::Hold][rng.below(2) as usize];
                for unit in phone.send(table, &articles, release) {
                    ordered.insert(unit.unit);
                }
            }
            2 => {
                let waiting = phone.look(|look| {
                    let view = views::table(look, table)?;
                    let section = view.sections.iter().find(|section| section.can_march)?;
                    Some((view.sitting?, section.id))
                });
                if let Some((sitting, section)) = waiting {
                    phone.ok(Action::March { sitting, section });
                }
            }
            3 => {
                let beer = phone.look(|look| {
                    let view = views::table(look, table)?;
                    let unit = view.now.iter().find(|unit| unit.can_cancel)?;
                    Some((view.sitting?, unit.unit))
                });
                if let Some((sitting, unit)) = beer {
                    phone.ok(Action::CancelUnit { sitting, unit });
                }
            }
            _ => {
                if rng.below(2) == 0 {
                    phone.gate.close();
                } else {
                    phone.gate.open();
                }
            }
        }
    }

    for phone in &phones {
        phone.gate.chaos(None);
        phone.gate.open();
    }
    for phone in &phones {
        phone.idle();
        assert!(phone.look(|look| look.problems.is_empty()), "seed {seed}");
    }
    eventually(&format!("seed {seed}: all the same"), || {
        let state = admin.state();
        phones.iter().all(|phone| phone.state() == state)
    });

    let state = admin.state();
    let mut found: Vec<UnitId> = state
        .sittings
        .values()
        .flat_map(|sitting| sitting.units.keys().copied())
        .collect();
    found.sort();
    let unique: BTreeSet<UnitId> = found.iter().copied().collect();
    assert_eq!(found.len(), unique.len(), "seed {seed}: a unit twice");
    assert_eq!(unique, ordered, "seed {seed}: units lost or made up");
}
