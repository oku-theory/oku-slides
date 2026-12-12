use std::collections::HashSet;
use std::path::Path;

use oku_slides_i18n::{Localizer, available};
use speculoos::prelude::*;

use super::*;
use crate::error::ReplayError;

/// Kinds of reason: twelve setup fields and seven others.
const KINDS: usize = 19;

/// A distinct slot per kind of reason; adding a kind breaks this exhaustive match.
fn slot(reason: &NotResumable) -> usize {
    match reason {
        NotResumable::SetupDiffers(field) => match field {
            SetupField::Scenario => 0,
            SetupField::TrainRange => 1,
            SetupField::HoldoutRange => 2,
            SetupField::StartVariant => 3,
            SetupField::Judge => 4,
            SetupField::JudgeSamples => 5,
            SetupField::Rubric => 6,
            SetupField::PinsFrozen => 7,
            SetupField::PinsAdopted => 18,
            SetupField::TrainBase => 8,
            SetupField::HoldoutBase => 9,
            SetupField::FinalJudgeSamples => 16,
        },
        NotResumable::NoSetup => 10,
        NotResumable::AgentsDiffer => 11,
        NotResumable::BaselineScoresMissing => 12,
        NotResumable::ScoresMismatch => 13,
        NotResumable::NoteMissing { .. } => 14,
        NotResumable::BestVariantChanged { .. } => 15,
        NotResumable::OlderFormat => 17,
    }
}

/// One reason of every kind.
fn every_reason() -> Vec<NotResumable> {
    let fields = [
        SetupField::Scenario,
        SetupField::TrainRange,
        SetupField::HoldoutRange,
        SetupField::StartVariant,
        SetupField::Judge,
        SetupField::JudgeSamples,
        SetupField::FinalJudgeSamples,
        SetupField::Rubric,
        SetupField::PinsFrozen,
        SetupField::PinsAdopted,
        SetupField::TrainBase,
        SetupField::HoldoutBase,
    ];
    fields
        .into_iter()
        .map(NotResumable::SetupDiffers)
        .chain([
            NotResumable::NoSetup,
            NotResumable::OlderFormat,
            NotResumable::AgentsDiffer,
            NotResumable::BaselineScoresMissing,
            NotResumable::ScoresMismatch,
            NotResumable::note_missing(Path::new("/t/iteration-01.md")),
            NotResumable::best_variant_changed(Path::new("/t/variant-03")),
        ])
        .collect()
}

#[test]
fn not_resumable_every_reason_covers_every_kind() {
    let slots: HashSet<usize> = every_reason().iter().map(slot).collect();
    assert_that!(slots).is_equal_to((0..KINDS).collect::<HashSet<_>>());
}

#[test]
fn not_resumable_ids_are_distinct() {
    let ids: HashSet<&str> = every_reason().iter().map(NotResumable::id).collect();
    assert_that!(ids.len()).is_equal_to(KINDS);
}

#[test]
fn not_resumable_path_is_given_only_by_path_reasons() {
    for reason in every_reason() {
        let named = matches!(reason, NotResumable::NoteMissing { .. } | NotResumable::BestVariantChanged { .. });
        assert_that!(reason.path().is_some()).named(reason.id()).is_equal_to(named);
    }
}

#[test]
fn not_resumable_every_reason_has_its_own_text_in_every_locale() {
    for locale in available() {
        let l = Localizer::new(Some(locale));
        let mut seen = HashSet::new();
        for reason in every_reason() {
            let err = ReplayError::train_not_resumable(reason.clone());
            let args: Vec<(&str, _)> = err.args().into_iter().map(|(k, v)| (k, v.into())).collect();
            let text = l.tr_with("cli-replay-error-train-not-resumable", &args);
            // The same arguments under an id no branch names: the default branch's text.
            let fallback: Vec<(&str, _)> = args
                .iter()
                .map(|(k, v)| (*k, if *k == "reason" { "no-such-reason".into() } else { v.clone() }))
                .collect();
            let default = l.tr_with("cli-replay-error-train-not-resumable", &fallback);
            if !matches!(reason, NotResumable::BestVariantChanged { .. }) {
                assert_that!(&text).named(&format!("{locale} {}", reason.id())).is_not_equal_to(&default);
            }
            assert_that!(text.as_str()).named(locale).does_not_contain(reason.id());
            if let Some(path) = reason.path() {
                assert_that!(text.as_str()).named(locale).contains(path);
            }
            assert_that!(seen.insert(text)).named(&format!("{locale} {}", reason.id())).is_true();
        }
    }
}
