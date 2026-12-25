//! The screens take every word from the catalogs.

use std::{
    collections::BTreeSet,
    fs,
    iter::Peekable,
    path::{Path, PathBuf},
    str::Chars,
};

/// Files whose strings nobody reads: drawings, keys and names of the system.
const NOT_SHOWN: [&str; 6] = [
    "AllergenIcon.kt",
    "KeystoreKeychain.kt",
    "KeystoreVault.kt",
    "LocalNetworkGate.kt",
    "QrCodes.kt",
    "ServerFinder.kt",
];

/// What else is not for reading, by how the line uses it.
const NOT_READ: [&str; 7] = [
    "@Suppress(",
    "Exception(",
    "Log.",
    "Normalizer",
    "Regex(",
    "newWakeLock",
    "setDataAndType",
];

/// Not to translate, or its spaces are not words.
const NAMES: [&str; 1] = ["Lola"];

/// How the ids that the screens put together start or end.
const PUT_TOGETHER: [&str; 3] = ["allergen-", "admin-menu-", "march-name-"];
const DETAIL: &str = "-detail";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn files(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, extension, out);
        } else if path.extension().is_some_and(|found| found == extension) {
            out.push(path);
        }
    }
}

/// A string of the source without what is put into it.
#[derive(Debug, PartialEq)]
struct Literal {
    text: String,
    /// Something was put into it.
    template: bool,
    line: usize,
}

struct Reader<'a> {
    chars: Peekable<Chars<'a>>,
    line: usize,
    found: Vec<Literal>,
}

impl Reader<'_> {
    fn next(&mut self) -> Option<char> {
        let next = self.chars.next();
        if next == Some('\n') {
            self.line += 1;
        }
        next
    }

    fn eat(&mut self, wanted: char) -> bool {
        let there = self.chars.peek() == Some(&wanted);
        if there {
            self.next();
        }
        there
    }

    /// Code until its closing brace, or until the end.
    fn code(&mut self) {
        let mut depth = 0;
        while let Some(char) = self.next() {
            match char {
                '{' => depth += 1,
                '}' if depth == 0 => return,
                '}' => depth -= 1,
                '\'' => {
                    self.eat('\\');
                    self.next();
                    self.eat('\'');
                }
                '/' if self.eat('/') => while self.next().is_some_and(|char| char != '\n') {},
                '/' if self.eat('*') => while !(self.next() == Some('*') && self.eat('/')) {},
                '"' => self.string(),
                _ => {}
            }
        }
    }

    fn string(&mut self) {
        let line = self.line;
        let mut raw = false;
        if self.eat('"') {
            if !self.eat('"') {
                return;
            }
            raw = true;
        }
        let mut text = String::new();
        let mut template = false;
        while let Some(char) = self.next() {
            match char {
                '"' if !raw => break,
                '"' if self.eat('"') && self.eat('"') => break,
                '\\' if !raw => {
                    if self.eat('u') {
                        for _ in 0..4 {
                            self.next();
                        }
                    } else {
                        self.next();
                    }
                }
                '$' if self.eat('{') => {
                    template = true;
                    self.code();
                }
                '$' => {
                    template = true;
                    while self.chars.peek().is_some_and(|c| c.is_alphanumeric()) {
                        self.next();
                    }
                }
                char => text.push(char),
            }
        }
        self.found.push(Literal {
            text,
            template,
            line,
        });
    }
}

fn literals(source: &str) -> Vec<Literal> {
    let mut reader = Reader {
        chars: source.chars().peekable(),
        line: 1,
        found: Vec::new(),
    };
    reader.code();
    reader.found
}

/// Ids, tags and keys are lower case words joined by hyphens.
fn reads_as_text(text: &str) -> bool {
    let word = text.split(|c: char| !c.is_alphabetic()).any(|w| {
        // A letter alone is a unit or a mark.
        w.chars().count() > 1
    });
    word && text
        .chars()
        .any(|c| c.is_uppercase() || c.is_whitespace() || (c.is_alphabetic() && !c.is_ascii()))
}

#[test]
fn the_reader_finds_strings_inside_strings() {
    let source = r#"
        // "a comment"
        /* "another" */
        val a = "Hi ${name("one-id") { "two" }} $you"
        val quote = '"'
        val b = """raw "quoted" text"""
    "#;
    let found = literals(source);
    let texts: Vec<_> = found
        .iter()
        .map(|one| (one.text.as_str(), one.template, one.line))
        .collect();
    assert_eq!(
        texts,
        [
            ("one-id", false, 4),
            ("two", false, 4),
            ("Hi  ", true, 4),
            ("raw \"quoted\" text", false, 6),
        ]
    );
}

#[test]
fn no_screen_has_words_of_its_own() {
    let app = root().join("apps/android/app/src/main");
    let mut sources = Vec::new();
    files(&app, "kt", &mut sources);
    sources.sort();
    assert!(sources.len() > 20, "{sources:?}");
    let mut wrong = Vec::new();
    for path in sources {
        let name = path.file_name().unwrap().to_str().unwrap();
        if NOT_SHOWN.contains(&name) {
            continue;
        }
        let source = fs::read_to_string(&path).unwrap();
        let lines: Vec<_> = source.lines().collect();
        for one in literals(&source) {
            let line = lines[one.line - 1];
            if reads_as_text(&one.text)
                && !NAMES.contains(&one.text.as_str())
                && !NOT_READ.iter().any(|used| line.contains(used))
            {
                wrong.push(format!("{name}:{}: {:?}", one.line, one.text));
            }
        }
    }
    // What the system shows: permissions, the name of the app.
    let mut resources = Vec::new();
    files(&app.join("res"), "xml", &mut resources);
    for path in resources {
        let source = fs::read_to_string(&path).unwrap();
        for line in source.lines().filter(|line| line.contains("<string ")) {
            if !line.contains(">Lola<") {
                wrong.push(format!("{}: {}", path.display(), line.trim()));
            }
        }
    }
    assert_eq!(wrong, Vec::<String>::new());
}

/// The catalog check only knows the ids Rust uses. The others are marked by
/// hand in `en.ftl`: this finds the marks nothing uses, and the ids with no text.
#[test]
fn the_screens_and_the_catalog_have_the_same_ids() {
    let mut sources = Vec::new();
    for dir in ["apps/android/app/src/main", "crates", "apps/server/src"] {
        for extension in ["kt", "rs"] {
            files(&root().join(dir), extension, &mut sources);
        }
    }
    let mut used = BTreeSet::new();
    let mut asked = BTreeSet::new();
    for path in sources {
        let source = fs::read_to_string(&path).unwrap();
        if path.extension().is_some_and(|found| found == "rs") {
            used.extend(source.split('"').map(str::to_owned));
            continue;
        }
        let lines: Vec<_> = source.lines().collect();
        for one in literals(&source) {
            let line = lines[one.line - 1];
            if one.template {
                continue;
            }
            if line.contains(&format!("text(\"{}\"", one.text)) && !one.text.ends_with('-') {
                asked.insert(one.text.clone());
            }
            used.insert(one.text);
        }
    }
    let catalog = fs::read_to_string(root().join("crates/core/i18n/i18n/en.ftl")).unwrap();
    let ids: BTreeSet<_> = catalog
        .lines()
        .filter(|line| line.starts_with(|c: char| c.is_ascii_lowercase()))
        .filter_map(|line| line.split_once(" ="))
        .map(|(id, _)| id.to_owned())
        .collect();
    assert!(ids.len() > 300, "{}", ids.len());
    let unused: Vec<_> = ids
        .iter()
        .filter(|id| !used.contains(*id) && !id.ends_with(DETAIL))
        .filter(|id| !PUT_TOGETHER.iter().any(|start| id.starts_with(start)))
        .collect();
    assert_eq!(unused, Vec::<&String>::new(), "ids nothing uses");
    let missing: Vec<_> = asked.difference(&ids).collect();
    assert_eq!(missing, Vec::<&String>::new(), "ids with no text");
}
