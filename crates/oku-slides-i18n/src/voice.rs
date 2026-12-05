//! Spoken command words per locale, read from `voice.ftl`.
//!
//! The words are a locale's own forms ([`own_forms`]), folded here so the host can match
//! dictated text without caring for case or accents.

use crate::{fold, own_forms};

/// The folded spoken forms of message `key` in `locale`, or none if either is unknown.
///
/// `locale` may be a regional tag (`fr-CA`). A locale never borrows English forms:
/// a missing key gives no form, so one language's words never leak into another's.
#[must_use]
pub fn voice_forms(locale: &str, key: &str) -> Vec<String> {
    own_forms(locale, key).iter().map(|form| fold(form)).filter(|form| !form.is_empty()).collect()
}

#[cfg(test)]
#[path = "voice_tests.rs"]
mod voice_tests;
