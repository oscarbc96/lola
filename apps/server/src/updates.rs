//! The app the server offers over the local network. The `.deb` brings the APK
//! as `lola-<version>.apk`; a device with an older version is told about it.

use std::path::{Path, PathBuf};

/// An APK the server can hand out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Apk {
    pub version: String,
    pub path: PathBuf,
}

/// The newest `lola-<version>.apk` in `dir`, by version and not by name.
pub fn latest_apk(dir: &Path) -> Option<Apk> {
    std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let version = name.strip_prefix("lola-")?.strip_suffix(".apk")?;
            let key = parse(version)?;
            Some((
                key,
                Apk {
                    version: version.to_owned(),
                    path: entry.path(),
                },
            ))
        })
        .max_by(|(a, _), (b, _)| a.cmp(b))
        .map(|(_, apk)| apk)
}

/// Whether `have` is older than `offered`. Versions that are not numbers
/// separated by dots are never older: nothing is offered by mistake.
pub fn is_older(have: &str, offered: &str) -> bool {
    match (parse(have), parse(offered)) {
        (Some(have), Some(offered)) => have < offered,
        _ => false,
    }
}

fn parse(version: &str) -> Option<Vec<u64>> {
    let mut parts: Vec<u64> = version
        .split('.')
        .map(|part| part.parse().ok())
        .collect::<Option<_>>()?;
    // 1.2 is 1.2.0.
    while parts.len() < 3 {
        parts.push(0);
    }
    Some(parts)
}
