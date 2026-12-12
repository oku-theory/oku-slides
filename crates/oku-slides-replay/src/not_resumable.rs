//! Why `--resume` refuses a training: a reason id the localized message selects on.

use std::path::Path;

use crate::error::path_text;

/// A setup field that differs between a training's log and the resume's options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SetupField {
    /// The scenario's name.
    Scenario,
    /// The train range.
    TrainRange,
    /// The holdout range.
    HoldoutRange,
    /// The start variant's hash.
    StartVariant,
    /// The judge's model or command.
    Judge,
    /// Judge calls per judged step.
    JudgeSamples,
    /// Judge calls on a range's final deck.
    FinalJudgeSamples,
    /// The rubric's hash.
    Rubric,
    /// The training froze its pins (`--keep-pins`) and this run adopts the library's.
    PinsFrozen,
    /// The training adopted the library's pins and this run freezes them (`--keep-pins`).
    PinsAdopted,
    /// The checkpoint the train range starts from.
    TrainBase,
    /// The checkpoint the holdout range starts from.
    HoldoutBase,
}

/// Why a training cannot be resumed.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NotResumable {
    /// Its `train.json` predates `--resume` and records no setup.
    NoSetup,
    /// Its `train.json` predates the judged noise margin: its scores cannot be read.
    OlderFormat,
    /// A setup field differs from the training's.
    SetupDiffers(SetupField),
    /// The agents differ from the training's.
    AgentsDiffer,
    /// Its baseline succeeded but its scores are missing.
    BaselineScoresMissing,
    /// Its scores do not match its agents.
    ScoresMismatch,
    /// The note of a logged iteration is missing.
    NoteMissing {
        /// The missing note.
        path: String,
    },
    /// The best variant changed since it was kept.
    BestVariantChanged {
        /// The best variant's folder.
        path: String,
    },
}

impl NotResumable {
    /// The note at `path` is missing.
    #[must_use]
    pub fn note_missing(path: &Path) -> Self {
        Self::NoteMissing { path: path_text(path) }
    }

    /// The best variant at `path` changed.
    #[must_use]
    pub fn best_variant_changed(path: &Path) -> Self {
        Self::BestVariantChanged { path: path_text(path) }
    }

    /// The id the Fluent message selects on.
    #[must_use]
    pub fn id(&self) -> &'static str {
        match self {
            Self::NoSetup => "no-setup",
            Self::OlderFormat => "older-format",
            Self::SetupDiffers(field) => match field {
                SetupField::Scenario => "scenario-differs",
                SetupField::TrainRange => "train-range-differs",
                SetupField::HoldoutRange => "holdout-range-differs",
                SetupField::StartVariant => "start-variant-differs",
                SetupField::Judge => "judge-differs",
                SetupField::JudgeSamples => "judge-samples-differ",
                SetupField::FinalJudgeSamples => "final-judge-samples-differ",
                SetupField::Rubric => "rubric-differs",
                SetupField::PinsFrozen => "pins-frozen-in-training",
                SetupField::PinsAdopted => "pins-adopted-in-training",
                SetupField::TrainBase => "train-base-differs",
                SetupField::HoldoutBase => "holdout-base-differs",
            },
            Self::AgentsDiffer => "agents-differ",
            Self::BaselineScoresMissing => "baseline-scores-missing",
            Self::ScoresMismatch => "scores-mismatch",
            Self::NoteMissing { .. } => "note-missing",
            Self::BestVariantChanged { .. } => "best-variant-changed",
        }
    }

    /// The path the reason names, if any.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        match self {
            Self::NoteMissing { path } | Self::BestVariantChanged { path } => Some(path),
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "not_resumable_tests.rs"]
mod not_resumable_tests;
