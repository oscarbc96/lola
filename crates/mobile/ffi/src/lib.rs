//! The bridge between the Lola apps and the Rust core, exported with `UniFFI`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

uniffi::setup_scaffolding!("lola");

const CATALOG: &str = "i18n";

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum LolaError {
    #[error("storage error: {detail}")]
    Io { detail: String },
    #[error("invalid input: {detail}")]
    InvalidInput { detail: String },
}

#[derive(uniffi::Record)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
    pub data_dir: String,
}

#[derive(uniffi::Object)]
pub struct LolaCore {
    data_dir: String,
    localizer: Mutex<i18n::Localizer>,
}

/// The messages for `pref`; English when nothing better matches.
fn localizer(pref: &i18n::LocalePref) -> i18n::Localizer {
    let chain = i18n::chain(pref, &[], i18n::LocaleSet::embedded());
    i18n::Localizer::new(chain, &[]).expect("the catalog has an English source")
}

impl LolaCore {
    fn localizer(&self) -> MutexGuard<'_, i18n::Localizer> {
        // A poisoned lock still holds a whole localizer: it is only replaced.
        self.localizer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl LolaCore {
    /// Open the core on the app's private `data_dir`, creating it if missing.
    #[uniffi::constructor]
    pub fn new(data_dir: String) -> Result<Arc<Self>, LolaError> {
        if data_dir.trim().is_empty() {
            return Err(LolaError::InvalidInput {
                detail: "the data directory is empty".into(),
            });
        }
        std::fs::create_dir_all(&data_dir).map_err(|e| LolaError::Io {
            detail: e.to_string(),
        })?;
        Ok(Arc::new(Self {
            data_dir,
            localizer: Mutex::new(localizer(&i18n::LocalePref::System)),
        }))
    }

    pub fn app_info(&self) -> AppInfo {
        AppInfo {
            name: "Lola".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            platform: std::env::consts::OS.into(),
            data_dir: self.data_dir.clone(),
        }
    }

    /// Use the locale `code` (`ca`, `es_ES`...); an unusable one means English.
    pub fn set_locale(&self, code: String) {
        let pref = code
            .replace('_', "-")
            .parse::<i18n::LanguageIdentifier>()
            .map_or(i18n::LocalePref::System, i18n::LocalePref::Code);
        *self.localizer() = localizer(&pref);
    }

    /// Format the message `id`; numeric `args` select plural forms. An unknown
    /// id comes back as is.
    pub fn localize(&self, id: String, args: HashMap<String, String>) -> String {
        let localizer = self.localizer();
        if !localizer.has(CATALOG, &id) {
            return id;
        }
        let mut fluent = i18n::FluentArgs::new();
        for (name, value) in args {
            match value.parse::<f64>() {
                Ok(number) if number.is_finite() => fluent.set(name, number),
                _ => fluent.set(name, value),
            }
        }
        localizer.format(CATALOG, &id, Some(&fluent)).into_owned()
    }
}
