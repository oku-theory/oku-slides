//! Replay errors: opaque, with a [`ReplayErrorKind`] and the arguments of the localized message.

use std::path::Path;

use snafu::{Backtrace, Snafu};

use crate::not_resumable::NotResumable;

/// What went wrong, to pick the localized message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReplayErrorKind {
    /// A file could not be read, or is too large.
    Read,
    /// The scenario is not valid TOML for its schema.
    Toml,
    /// A file named by the scenario does not exist.
    MissingFile,
    /// A scenario path is absolute or leaves the scenario folder.
    PathOutsideScenario,
    /// Step ids are not strictly increasing.
    UnsortedSteps,
    /// The scenario has no step.
    EmptyScenario,
    /// A step range is not `N`, `N..` or `N..M` with `N <= M`.
    BadRange,
    /// Weights are not finite, negative, or sum to zero.
    BadWeights,
    /// The agent asked a question that no rule and no default answers.
    UnansweredAsk,
    /// A rule picks a choice the ask does not offer.
    ChoiceNotOffered,
    /// A rule gives an answer the kind of ask cannot take.
    RuleKindMismatch,
    /// An agent is not `a` or `a+b`, each side `preset` or `preset:model` with non-empty parts.
    BadAgent,
    /// A `run.json` cannot be read, is too large, or is not a valid run record.
    RunRecordInvalid,
    /// A file of the run cannot be written.
    Write,
    /// The judge's answer is not a valid verdict.
    VerdictParse,
    /// The judge reported an error, or its command failed.
    JudgeError,
    /// The judge did not answer in time.
    JudgeTimeout,
    /// Fewer than two runs were given to compare.
    CompareTooFew,
    /// Runs differ in something that makes their scores incomparable.
    CompareMismatch,
    /// A variant folder holds something other than `instructions/*.md` and `packs/<name>/**`.
    VariantLayout,
    /// A training option is out of range.
    BadTrainConfig,
    /// The baseline replay failed or was not judged: nothing to compare variants with.
    BaselineFailed,
    /// Some cost is unknown and `--allow-unknown-cost` was not given.
    UnknownCost,
    /// The optimizer changed a file outside its variant folder.
    OptimizerWroteOutside,
    /// The optimizer command failed or gave no usable answer.
    OptimizerFailed,
    /// `--resume` found no training it can continue with these options.
    TrainNotResumable,
}

impl ReplayErrorKind {
    /// Every kind, for the test that checks each has a localized message.
    pub const ALL: &'static [ReplayErrorKind] = &[
        Self::Read,
        Self::Toml,
        Self::MissingFile,
        Self::PathOutsideScenario,
        Self::UnsortedSteps,
        Self::EmptyScenario,
        Self::BadRange,
        Self::BadWeights,
        Self::UnansweredAsk,
        Self::ChoiceNotOffered,
        Self::RuleKindMismatch,
        Self::BadAgent,
        Self::RunRecordInvalid,
        Self::Write,
        Self::VerdictParse,
        Self::JudgeError,
        Self::JudgeTimeout,
        Self::CompareTooFew,
        Self::CompareMismatch,
        Self::VariantLayout,
        Self::BadTrainConfig,
        Self::BaselineFailed,
        Self::UnknownCost,
        Self::OptimizerWroteOutside,
        Self::OptimizerFailed,
        Self::TrainNotResumable,
    ];
}

/// A replay error.
#[derive(Debug, Snafu)]
#[snafu(display("{inner}"))]
pub struct ReplayError {
    inner: Box<Inner>,
}

impl ReplayError {
    /// `path` could not be read (or listed): `Read`.
    #[must_use]
    pub fn read(path: &Path, message: impl std::fmt::Display) -> Self {
        ReadSnafu { path: path_text(path), message: message.to_string() }.build().into()
    }

    /// `path` could not be written: `Write`.
    #[must_use]
    pub fn write(path: &Path, message: impl std::fmt::Display) -> Self {
        WriteSnafu { path: path_text(path), message: message.to_string() }.build().into()
    }

    /// A reference file of step `step` (`None`: the scenario) is not a regular file: `PathOutsideScenario`.
    #[must_use]
    pub fn outside_scenario(step: Option<u32>, path: &Path) -> Self {
        PathOutsideScenarioSnafu { step: step_label(step), path: path_text(path) }.build().into()
    }

    /// A file of the run at `path` is not what the replay wrote: `RunRecordInvalid`.
    #[must_use]
    pub fn run_record_invalid(path: &Path, message: impl std::fmt::Display) -> Self {
        RunRecordInvalidSnafu { path: path_text(path), message: message.to_string() }.build().into()
    }

    /// The judge's command failed or reported an error: `JudgeError`.
    #[must_use]
    pub fn judge_failed(message: impl std::fmt::Display) -> Self {
        JudgeFailedSnafu { message: message.to_string() }.build().into()
    }

    /// The judge did not answer within `seconds`: `JudgeTimeout`.
    #[must_use]
    pub fn judge_timeout(seconds: u64) -> Self {
        JudgeTimeoutSnafu { seconds }.build().into()
    }

    /// Fewer than two runs to compare: `CompareTooFew`.
    #[must_use]
    pub fn compare_too_few() -> Self {
        CompareTooFewSnafu.build().into()
    }

    /// The runs differ in `field` (`scenario`, `start_step`, `checkpoint`, `judge_model`, `rubric`): `CompareMismatch`.
    #[must_use]
    pub fn compare_mismatch(field: &'static str) -> Self {
        CompareMismatchSnafu { field }.build().into()
    }

    /// `path` breaks the variant layout for `reason`: `VariantLayout`.
    #[must_use]
    pub fn variant_layout(path: &Path, reason: impl std::fmt::Display) -> Self {
        VariantLayoutSnafu { path: path_text(path), reason: reason.to_string() }.build().into()
    }

    /// The optimizer changed `path`, outside its variant folder: `OptimizerWroteOutside`.
    #[must_use]
    pub fn optimizer_wrote_outside(path: &Path) -> Self {
        OptimizerWroteOutsideSnafu { path: path_text(path) }.build().into()
    }

    /// The optimizer command failed or its answer is unusable: `OptimizerFailed`.
    #[must_use]
    pub fn optimizer_failed(message: impl std::fmt::Display) -> Self {
        OptimizerFailedSnafu { message: message.to_string() }.build().into()
    }

    /// A `TrainNotResumable` error: `reason` says what differs or is missing.
    #[must_use]
    pub fn train_not_resumable(reason: NotResumable) -> Self {
        TrainNotResumableSnafu { reason }.build().into()
    }

    /// Its kind.
    #[must_use]
    pub fn kind(&self) -> ReplayErrorKind {
        match *self.inner {
            Inner::Read { .. } => ReplayErrorKind::Read,
            Inner::Toml { .. } => ReplayErrorKind::Toml,
            Inner::MissingFile { .. } => ReplayErrorKind::MissingFile,
            Inner::PathOutsideScenario { .. } => ReplayErrorKind::PathOutsideScenario,
            Inner::UnsortedSteps { .. } => ReplayErrorKind::UnsortedSteps,
            Inner::EmptyScenario { .. } => ReplayErrorKind::EmptyScenario,
            Inner::BadRange { .. } => ReplayErrorKind::BadRange,
            Inner::BadWeights { .. } => ReplayErrorKind::BadWeights,
            Inner::UnansweredAsk { .. } => ReplayErrorKind::UnansweredAsk,
            Inner::ChoiceNotOffered { .. } => ReplayErrorKind::ChoiceNotOffered,
            Inner::RuleKindMismatch { .. } => ReplayErrorKind::RuleKindMismatch,
            Inner::BadAgent { .. } => ReplayErrorKind::BadAgent,
            Inner::RunRecordInvalid { .. } => ReplayErrorKind::RunRecordInvalid,
            Inner::Write { .. } => ReplayErrorKind::Write,
            Inner::VerdictParse { .. } => ReplayErrorKind::VerdictParse,
            Inner::JudgeFailed { .. } => ReplayErrorKind::JudgeError,
            Inner::JudgeTimeout { .. } => ReplayErrorKind::JudgeTimeout,
            Inner::CompareTooFew { .. } => ReplayErrorKind::CompareTooFew,
            Inner::CompareMismatch { .. } => ReplayErrorKind::CompareMismatch,
            Inner::VariantLayout { .. } => ReplayErrorKind::VariantLayout,
            Inner::BadTrainConfig { .. } => ReplayErrorKind::BadTrainConfig,
            Inner::BaselineFailed { .. } => ReplayErrorKind::BaselineFailed,
            Inner::UnknownCost { .. } => ReplayErrorKind::UnknownCost,
            Inner::OptimizerWroteOutside { .. } => ReplayErrorKind::OptimizerWroteOutside,
            Inner::OptimizerFailed { .. } => ReplayErrorKind::OptimizerFailed,
            Inner::TrainNotResumable { .. } => ReplayErrorKind::TrainNotResumable,
        }
    }

    /// The fields of the error, named for the Fluent message.
    #[must_use]
    pub fn args(&self) -> Vec<(&'static str, String)> {
        match &*self.inner {
            Inner::Read { path, message, .. }
            | Inner::Toml { path, message, .. }
            | Inner::RunRecordInvalid { path, message, .. }
            | Inner::Write { path, message, .. } => {
                vec![("path", path.clone()), ("message", message.clone())]
            }
            Inner::MissingFile { step, path, .. } | Inner::PathOutsideScenario { step, path, .. } => {
                vec![("step", step.clone()), ("path", path.clone())]
            }
            Inner::UnsortedSteps { step, .. } => vec![("step", step.to_string())],
            Inner::EmptyScenario { path, .. } | Inner::OptimizerWroteOutside { path, .. } => {
                vec![("path", path.clone())]
            }
            Inner::BadRange { text, .. } | Inner::BadAgent { text, .. } => vec![("text", text.clone())],
            Inner::BadWeights { reason, .. }
            | Inner::BadTrainConfig { reason, .. }
            | Inner::BaselineFailed { reason, .. } => vec![("reason", reason.clone())],
            Inner::TrainNotResumable { reason, .. } => {
                let path = reason.path().map(|p| ("path", p.to_owned()));
                [("reason", reason.id().to_owned())].into_iter().chain(path).collect()
            }
            Inner::VariantLayout { path, reason, .. } => vec![("path", path.clone()), ("reason", reason.clone())],
            Inner::UnknownCost { turns, .. } => vec![("turns", turns.to_string())],
            Inner::UnansweredAsk { question, .. } => vec![("question", question.clone())],
            Inner::ChoiceNotOffered { question, labels, .. } => {
                vec![("question", question.clone()), ("labels", labels.join(", "))]
            }
            Inner::VerdictParse { message, .. }
            | Inner::JudgeFailed { message, .. }
            | Inner::OptimizerFailed { message, .. } => {
                vec![("message", message.clone())]
            }
            Inner::JudgeTimeout { seconds, .. } => vec![("seconds", seconds.to_string())],
            Inner::CompareTooFew { .. } => Vec::new(),
            Inner::CompareMismatch { field, .. } => vec![("field", (*field).to_owned())],
            Inner::RuleKindMismatch { question, rule, field, ask, .. } => vec![
                ("question", question.clone()),
                ("rule", rule.clone()),
                ("field", (*field).to_owned()),
                ("ask", (*ask).to_owned()),
            ],
        }
    }
}

impl From<Inner> for ReplayError {
    fn from(inner: Inner) -> Self {
        Self { inner: Box::new(inner) }
    }
}

/// `step` as shown in messages: its id, or `scenario` for a scenario-level path.
pub(crate) fn step_label(step: Option<u32>) -> String {
    step.map_or_else(|| "scenario".to_owned(), |id| id.to_string())
}

pub(crate) fn path_text(path: &Path) -> String {
    path.display().to_string()
}

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum Inner {
    #[snafu(display("cannot read {path}: {message}"))]
    Read { path: String, message: String, backtrace: Backtrace },
    #[snafu(display("invalid scenario {path}: {message}"))]
    Toml { path: String, message: String, backtrace: Backtrace },
    #[snafu(display("step {step}: file {path} does not exist"))]
    MissingFile { step: String, path: String, backtrace: Backtrace },
    #[snafu(display("step {step}: path {path} is outside the scenario folder"))]
    PathOutsideScenario { step: String, path: String, backtrace: Backtrace },
    #[snafu(display("step ids must be strictly increasing, got {step}"))]
    UnsortedSteps { step: u32, backtrace: Backtrace },
    #[snafu(display("scenario {path} has no step"))]
    EmptyScenario { path: String, backtrace: Backtrace },
    #[snafu(display("bad step range {text:?}: expected N, N.. or N..M"))]
    BadRange { text: String, backtrace: Backtrace },
    #[snafu(display("bad weights: {reason}"))]
    BadWeights { reason: String, backtrace: Backtrace },
    #[snafu(display("no rule answers the question {question:?}"))]
    UnansweredAsk { question: String, backtrace: Backtrace },
    #[snafu(display("the question {question:?} does not offer the chosen option (offered: {})", labels.join(", ")))]
    ChoiceNotOffered { question: String, labels: Vec<String>, backtrace: Backtrace },
    #[snafu(display("the rule {rule:?} gives a {field} to a {ask} question ({question:?})"))]
    RuleKindMismatch { question: String, rule: String, field: &'static str, ask: &'static str, backtrace: Backtrace },
    #[snafu(display("bad agent {text:?}: expected preset or preset:model"))]
    BadAgent { text: String, backtrace: Backtrace },
    #[snafu(display("invalid run record {path}: {message}"))]
    RunRecordInvalid { path: String, message: String, backtrace: Backtrace },
    #[snafu(display("cannot write {path}: {message}"))]
    Write { path: String, message: String, backtrace: Backtrace },
    #[snafu(display("the judge's answer is not a valid verdict: {message}"))]
    VerdictParse { message: String, backtrace: Backtrace },
    #[snafu(display("the judge failed: {message}"))]
    JudgeFailed { message: String, backtrace: Backtrace },
    #[snafu(display("the judge did not answer within {seconds} s"))]
    JudgeTimeout { seconds: u64, backtrace: Backtrace },
    #[snafu(display("at least two runs are needed to compare them"))]
    CompareTooFew { backtrace: Backtrace },
    #[snafu(display("the runs cannot be compared: they differ in {field}"))]
    CompareMismatch { field: &'static str, backtrace: Backtrace },
    #[snafu(display("variant file {path} refused: {reason}"))]
    VariantLayout { path: String, reason: String, backtrace: Backtrace },
    #[snafu(display("bad training option: {reason}"))]
    BadTrainConfig { reason: String, backtrace: Backtrace },
    #[snafu(display("the baseline replay gave no score: {reason}"))]
    BaselineFailed { reason: String, backtrace: Backtrace },
    #[snafu(display("{turns} turns or calls have an unknown cost"))]
    UnknownCost { turns: usize, backtrace: Backtrace },
    #[snafu(display("the optimizer changed {path}, outside its variant folder"))]
    OptimizerWroteOutside { path: String, backtrace: Backtrace },
    #[snafu(display("the optimizer failed: {message}"))]
    OptimizerFailed { message: String, backtrace: Backtrace },
    #[snafu(display("the training cannot be resumed ({}{})", reason.id(), reason.path().map(|p| format!(": {p}")).unwrap_or_default()))]
    TrainNotResumable { reason: NotResumable, backtrace: Backtrace },
}
