//! The guides in `docs/` are for someone who cannot tell a wrong instruction
//! from a right one. Every command in them runs in CI
//! (`packaging/check-guides.sh`), and every word of the app they quote is in
//! the Catalan catalog.

use std::{fs, path::Path};

const GUIDES: [&str; 3] = ["docs/instalar.md", "docs/us.md", "docs/prova-al-local.md"];
/// Guides whose commands CI has to run.
const WITH_COMMANDS: [&str; 4] = [
    "docs/instalar.md",
    "docs/us.md",
    "docs/prova-al-local.md",
    "packaging/README.md",
];
const SCRIPT: &str = "packaging/check-guides.sh";

fn read(path: &str) -> String {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(path);
    fs::read_to_string(file).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The lines of the code blocks of `kind`.
fn block_lines(text: &str, kind: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut open = None;
    for line in text.lines().map(str::trim) {
        if let Some(rest) = line.strip_prefix("```") {
            open = match open {
                None => Some(rest.to_owned()),
                Some(_) => None,
            };
        } else if open.as_deref() == Some(kind) && !line.is_empty() {
            lines.push(line.to_owned());
        }
    }
    lines
}

#[test]
fn the_readme_links_every_guide() {
    let readme = read("README.md");
    for guide in GUIDES {
        assert!(!read(guide).is_empty());
        assert!(readme.contains(&format!("({guide})")), "no link to {guide}");
    }
}

#[test]
fn ci_runs_every_command_of_the_guides() {
    let script = read(SCRIPT);
    let script: Vec<&str> = script.lines().map(str::trim).collect();
    for guide in WITH_COMMANDS {
        let text = read(guide);
        for block in ["```\n", "```bash", "```shell"] {
            let bare = block == "```\n";
            assert!(
                bare || !text.contains(block),
                "{guide}: use ```sh or ```text"
            );
        }
        for command in block_lines(&text, "sh") {
            assert!(
                script.contains(&command.as_str()),
                "{guide}: CI does not run `{command}`"
            );
        }
    }
    assert!(read(".github/workflows/server.yml").contains(SCRIPT));
}

/// What the guide says a command prints, up to the first `<value>`.
#[test]
fn ci_expects_the_output_the_guides_show() {
    let script = read(SCRIPT);
    for guide in WITH_COMMANDS {
        for line in block_lines(&read(guide), "text") {
            let fixed = line.split('<').next().unwrap_or_default().trim_end();
            assert!(!fixed.is_empty(), "{guide}: `{line}` starts with a value");
            assert!(
                script.contains(&format!("expect '{fixed}")),
                "{guide}: CI does not expect `{line}`"
            );
        }
    }
}

/// The app is quoted as **«words»**.
#[test]
fn the_words_of_the_app_are_those_of_the_catalog() {
    let catalog = read("crates/core/i18n/i18n/ca.ftl");
    let words: Vec<&str> = catalog
        .lines()
        .filter_map(|line| line.split_once(" = "))
        .map(|(_, words)| words.trim())
        .collect();
    for guide in GUIDES {
        let text = read(guide).replace('\n', " ");
        let quoted: Vec<&str> = text
            .split("**«")
            .skip(1)
            .filter_map(|rest| rest.split_once("»**"))
            .map(|(quoted, _)| quoted)
            .collect();
        assert!(!quoted.is_empty(), "{guide} quotes nothing of the app");
        for quoted in quoted {
            assert!(
                words.contains(&quoted),
                "{guide}: the app never says «{quoted}»"
            );
        }
    }
}

#[test]
fn the_guides_show_no_pin() {
    for guide in GUIDES {
        for number in read(guide).split(|c: char| !c.is_ascii_digit()) {
            assert!(
                !(4..=8).contains(&number.len()) || number == "7420",
                "{guide}: {number} looks like a PIN"
            );
        }
    }
}

#[test]
fn the_first_test_covers_what_no_emulator_can() {
    let list = read("docs/prova-al-local.md").to_lowercase();
    for what in [
        "sense internet",
        "bloquejat",
        "càmera",
        "android 10",
        "android 17",
        "paper",
    ] {
        assert!(list.contains(what), "the checklist says nothing of {what}");
    }
    assert!(list.contains("- [ ] "), "it is not a checklist");
}
