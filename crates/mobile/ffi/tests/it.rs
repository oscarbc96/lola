//! One integration test binary: add new tests here or as modules.

use std::collections::HashMap;
use std::sync::Arc;

use lola_ffi::{LolaCore, LolaError};

fn core() -> (tempfile::TempDir, Arc<LolaCore>) {
    let dir = tempfile::tempdir().expect("tempdir");
    let core = LolaCore::new(dir.path().display().to_string()).expect("open core");
    (dir, core)
}

fn args(count: &str) -> HashMap<String, String> {
    HashMap::from([("count".to_string(), count.to_string())])
}

#[test]
fn creates_the_data_directory_and_reports_the_linked_version() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let dir = tmp.path().join("data");
    let core = LolaCore::new(dir.display().to_string()).expect("open core");
    let info = core.app_info();
    assert_eq!(info.name, "Lola");
    assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(info.platform, std::env::consts::OS);
    assert_eq!(info.data_dir, dir.display().to_string());
    assert!(dir.is_dir());
}

#[test]
fn rejects_an_empty_data_directory() {
    let err = LolaCore::new("  ".into()).err().expect("error");
    assert!(matches!(err, LolaError::InvalidInput { .. }), "{err}");
}

#[test]
fn reports_an_unusable_data_directory() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let file = tmp.path().join("file");
    std::fs::write(&file, "x").unwrap();
    let err = LolaCore::new(file.display().to_string())
        .err()
        .expect("error");
    assert!(matches!(err, LolaError::Io { .. }), "{err}");
}

#[test]
fn localizes_in_the_chosen_language_falling_back_to_english() {
    let (_dir, core) = core();
    let ago = |count: &str| core.localize("time-minutes-ago".into(), args(count));
    assert_eq!(ago("5"), "5 minutes ago");
    core.set_locale("ca-ES".into());
    assert_eq!(ago("1"), "fa 1 minut");
    core.set_locale("es".into());
    assert_eq!(ago("5"), "hace 5 minutos");
    core.set_locale("not a locale".into());
    assert_eq!(ago("5"), "5 minutes ago");
    assert_eq!(core.localize("nope".into(), HashMap::new()), "nope");
}

#[test]
fn one_person_paying_an_uneven_part_is_singular() {
    let (_dir, core) = core();
    let uneven = || {
        core.localize(
            "bill-uneven".into(),
            HashMap::from(
                [
                    ("first", "1"),
                    ("amount", "3,44"),
                    ("second", "2"),
                    ("rest", "3,43"),
                ]
                .map(|(name, value)| (name.to_string(), value.to_string())),
            ),
        )
        // Fluent isolates what it puts in a message.
        .replace(['\u{2068}', '\u{2069}'], "")
    };
    assert_eq!(uneven(), "1 pays 3,44 and 2 pay 3,43");
    core.set_locale("ca".into());
    assert_eq!(uneven(), "1 paga 3,44 i 2 paguen 3,43");
    core.set_locale("es".into());
    assert_eq!(uneven(), "1 paga 3,44 y 2 pagan 3,43");
}

#[test]
fn a_name_that_looks_like_a_number_stays_as_it_is() {
    let (_dir, core) = core();
    let name = HashMap::from([("name".to_string(), "01".to_string())]);
    assert_eq!(core.localize("table-title".into(), name), "Table 01");
}

mod bridge;
