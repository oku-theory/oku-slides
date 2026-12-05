//! A locale's own word forms: comma-separated forms in plain Fluent messages.
//!
//! Spoken commands (`voice.ftl`) and the slide lint's number words (`lint-count-*`) are
//! lists of forms, never borrowed from English: a locale lacking a key has no form.

use std::sync::{LazyLock, OnceLock};

use unicode_normalization::UnicodeNormalization;

use crate::{LOCALES, Localizer, shipped};

/// One lazily built localizer per shipped locale, with no English fallback.
static OWN: LazyLock<Vec<(&'static str, OnceLock<Localizer>)>> =
    LazyLock::new(|| LOCALES.iter().map(|(locale, _)| (*locale, OnceLock::new())).collect());

/// The forms of message `key` in `locale`, lowercased and composed (NFC), or none if either
/// is unknown.
///
/// `locale` may be a regional tag (`fr-CA`). Accents stay: callers needing a looser match
/// fold the forms ([`fold`](crate::fold)).
#[must_use]
pub fn own_forms(locale: &str, key: &str) -> Vec<String> {
    let Some(code) = shipped(locale) else { return Vec::new() };
    let Some((_, cell)) = OWN.iter().find(|(l, _)| *l == code) else { return Vec::new() };
    let own = cell.get_or_init(|| Localizer::build(code, None));
    if !own.has(key) {
        return Vec::new();
    }
    own.tr(key)
        .split(',')
        .map(|form| form.trim().to_lowercase().nfc().collect::<String>())
        .filter(|form| !form.is_empty())
        .collect()
}

#[cfg(test)]
#[path = "forms_tests.rs"]
mod forms_tests;
