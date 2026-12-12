//! Errors of `oku-slides replay`: the CLI's own kinds, and the library's, localized.

use std::fmt::Debug;
use std::path::Path;

use oku_slides_i18n::{Localize, Localizer};
use oku_slides_platform::config::AgentSettingsError;
use oku_slides_replay::{ReplayError, ReplayErrorKind};
use snafu::{Backtrace, Snafu};

/// What went wrong in the CLI's replay, to pick the localized message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReplayCliErrorKind {
    /// A replay library error: its own message.
    Replay,
    /// The agent settings refused an edit: their own message.
    AgentSettings,
    /// The agent names no preset of the settings.
    UnknownPreset,
    /// A variant's pack was refused by the library.
    PackRefused,
    /// The output folder is in a git work tree and not ignored.
    OutDirTracked,
    /// Whether git would track the output folder cannot be told.
    OutDirCheck,
    /// The checkpoint a resumed run starts from is missing.
    MissingCheckpoint,
    /// A step failed; the run stopped after it.
    StepFailed,
    /// The scenario's theme cannot be applied.
    ThemeRefused,
    /// The start deck refused a pack or theme update (on unless `--keep-pins`).
    PackUpdateRefused,
    /// No step of the scenario is in the range asked for.
    NoStepInRange,
    /// The run's folder already exists.
    RunExists,
    /// A child process did not end in time; its process group was killed.
    ChildTimeout,
    /// A child process exited with a failure status.
    ChildFailed,
    /// A child process wrote more than the output cap.
    ChildOutputTooLarge,
    /// A child process could not be started.
    ChildSpawn,
    /// `--judge` is not a command line.
    BadJudgeCommand,
    /// The judge's program is not found.
    JudgeNotFound,
    /// A run folder was not made from the scenario given.
    ScenarioMismatch,
    /// Two `--agent` values give the same run folder.
    DuplicateAgent,
    /// Some agents of a multi-agent run failed.
    AgentsFailed,
    /// A child process's output or exit status cannot be read.
    ChildIo,
    /// A folder the write guard watches holds too many entries.
    GuardTooManyFiles,
    /// Training asks for fewer than two judge samples.
    JudgeSamplesTooFew,
    /// The base run's step a resumed run starts after failed.
    BaseStepFailed,
    /// `--optimizer` is not a command line.
    BadOptimizerCommand,
    /// The optimizer's program is not found.
    OptimizerNotFound,
    /// The router model needed by a routed pair cannot be loaded.
    RouterUnavailable,
}

#[cfg(test)]
impl ReplayCliErrorKind {
    /// Every kind, for the key checks; the first two take the message of their source.
    pub(crate) const ALL: &'static [Self] = &[
        Self::Replay,
        Self::AgentSettings,
        Self::UnknownPreset,
        Self::PackRefused,
        Self::OutDirTracked,
        Self::OutDirCheck,
        Self::MissingCheckpoint,
        Self::StepFailed,
        Self::ThemeRefused,
        Self::PackUpdateRefused,
        Self::NoStepInRange,
        Self::RunExists,
        Self::ChildTimeout,
        Self::ChildFailed,
        Self::ChildOutputTooLarge,
        Self::ChildSpawn,
        Self::BadJudgeCommand,
        Self::JudgeNotFound,
        Self::ScenarioMismatch,
        Self::DuplicateAgent,
        Self::AgentsFailed,
        Self::ChildIo,
        Self::GuardTooManyFiles,
        Self::JudgeSamplesTooFew,
        Self::BaseStepFailed,
        Self::BadOptimizerCommand,
        Self::OptimizerNotFound,
        Self::RouterUnavailable,
    ];
}

/// `CamelCase` → `camel-case`.
fn kebab(name: &str) -> String {
    let mut out = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

fn key_of(kind: impl Debug) -> String {
    format!("cli-replay-error-{}", kebab(&format!("{kind:?}")))
}

/// The Fluent key of a library error kind.
pub(crate) fn replay_key(kind: ReplayErrorKind) -> String {
    key_of(kind)
}

/// The Fluent key of a CLI kind; `None` for a kind that takes its source's message.
#[cfg(test)]
pub(crate) fn cli_key(kind: ReplayCliErrorKind) -> Option<String> {
    match kind {
        ReplayCliErrorKind::Replay | ReplayCliErrorKind::AgentSettings => None,
        other => Some(key_of(other)),
    }
}

/// A replay error of the CLI.
#[derive(Debug, Snafu)]
#[snafu(display("{inner}"))]
pub(crate) struct ReplayCliError {
    inner: Box<Inner>,
}

#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub(crate) enum Inner {
    #[snafu(display("{source}"))]
    Replay { source: ReplayError },
    #[snafu(display("{source}"))]
    AgentSettings { source: AgentSettingsError },
    #[snafu(display("no agent preset {preset:?} (known: {known})"))]
    UnknownPreset { preset: String, known: String, backtrace: Backtrace },
    #[snafu(display("pack {pack} refused: {diagnostics}"))]
    PackRefused { pack: String, diagnostics: String, backtrace: Backtrace },
    #[snafu(display("output folder {path} is tracked by git: ignore it or choose another"))]
    OutDirTracked { path: String, backtrace: Backtrace },
    #[snafu(display("cannot tell whether git tracks output folder {path}: {message}"))]
    OutDirCheck { path: String, message: String, backtrace: Backtrace },
    #[snafu(display("missing checkpoint of step {step}: {path}"))]
    MissingCheckpoint { step: u32, path: String, backtrace: Backtrace },
    #[snafu(display("step {step} failed: {error}"))]
    StepFailed { step: u32, error: String, backtrace: Backtrace },
    #[snafu(display("theme {theme:?} refused: {message}"))]
    ThemeRefused { theme: String, message: String, backtrace: Backtrace },
    #[snafu(display("pack update refused: {message}"))]
    PackUpdateRefused { message: String, backtrace: Backtrace },
    #[snafu(display("no step of the scenario in {range}"))]
    NoStepInRange { range: String, backtrace: Backtrace },
    #[snafu(display("run folder {path} already exists"))]
    RunExists { path: String, backtrace: Backtrace },
    #[snafu(display("the child process did not end within {seconds} s"))]
    ChildTimeout { seconds: u64, backtrace: Backtrace },
    #[snafu(display("the child process failed ({status}): {stderr}"))]
    ChildFailed { status: String, stderr: String, backtrace: Backtrace },
    #[snafu(display("the child process wrote more than {limit} bytes"))]
    ChildOutputTooLarge { limit: u64, backtrace: Backtrace },
    #[snafu(display("cannot start {program}: {source}"))]
    ChildSpawn { program: String, source: std::io::Error, backtrace: Backtrace },
    #[snafu(display("bad judge command {text:?}: {message}"))]
    BadJudgeCommand { text: String, message: String, backtrace: Backtrace },
    #[snafu(display("judge program {program} not found"))]
    JudgeNotFound { program: String, backtrace: Backtrace },
    #[snafu(display("run of scenario {run:?} does not match scenario {scenario:?}: {reason}"))]
    ScenarioMismatch { scenario: String, run: String, reason: String, backtrace: Backtrace },
    #[snafu(display("agent {agent} given twice"))]
    DuplicateAgent { agent: String, backtrace: Backtrace },
    #[snafu(display("agents failed: {agents}"))]
    AgentsFailed { agents: String, backtrace: Backtrace },
    #[snafu(display("cannot read the output of {program}: {source}"))]
    ChildIo { program: String, source: std::io::Error, backtrace: Backtrace },
    #[snafu(display("{root} holds more than {limit} entries to guard"))]
    GuardTooManyFiles { root: String, limit: usize, backtrace: Backtrace },
    #[snafu(display("training needs at least two judge samples, not {samples}"))]
    JudgeSamplesTooFew { samples: u8, backtrace: Backtrace },
    #[snafu(display("step {step} of the base run {path} failed"))]
    BaseStepFailed { step: u32, path: String, backtrace: Backtrace },
    #[snafu(display("the optimizer command {text:?} cannot be read: {message}"))]
    BadOptimizerCommand { text: String, message: String, backtrace: Backtrace },
    #[snafu(display("the optimizer program {program} is not found"))]
    OptimizerNotFound { program: String, backtrace: Backtrace },
    #[snafu(display("the turn router is unavailable: {message}"))]
    RouterUnavailable { message: String, backtrace: Backtrace },
}

impl From<Inner> for ReplayCliError {
    fn from(inner: Inner) -> Self {
        Self { inner: Box::new(inner) }
    }
}

impl From<ReplayError> for ReplayCliError {
    fn from(source: ReplayError) -> Self {
        Inner::Replay { source }.into()
    }
}

impl From<AgentSettingsError> for ReplayCliError {
    fn from(source: AgentSettingsError) -> Self {
        Inner::AgentSettings { source }.into()
    }
}

impl ReplayCliError {
    /// A resumed run's checkpoint of step `step`, at `path`, is missing.
    pub(crate) fn missing_checkpoint(step: u32, path: &Path) -> Self {
        MissingCheckpointSnafu { step, path: path.display().to_string() }.build().into()
    }

    /// This error as the library's: its own when it wraps one, `OptimizerFailed` otherwise (the
    /// optimizer call is the only CLI work the training loop runs).
    pub(crate) fn into_replay(self) -> ReplayError {
        match *self.inner {
            Inner::Replay { source } => source,
            other => ReplayError::optimizer_failed(Self::from(other).to_string()),
        }
    }

    /// The kind, for tests and the Fluent key.
    pub(crate) fn kind(&self) -> ReplayCliErrorKind {
        match *self.inner {
            Inner::Replay { .. } => ReplayCliErrorKind::Replay,
            Inner::AgentSettings { .. } => ReplayCliErrorKind::AgentSettings,
            Inner::UnknownPreset { .. } => ReplayCliErrorKind::UnknownPreset,
            Inner::PackRefused { .. } => ReplayCliErrorKind::PackRefused,
            Inner::OutDirTracked { .. } => ReplayCliErrorKind::OutDirTracked,
            Inner::OutDirCheck { .. } => ReplayCliErrorKind::OutDirCheck,
            Inner::MissingCheckpoint { .. } => ReplayCliErrorKind::MissingCheckpoint,
            Inner::StepFailed { .. } => ReplayCliErrorKind::StepFailed,
            Inner::ThemeRefused { .. } => ReplayCliErrorKind::ThemeRefused,
            Inner::PackUpdateRefused { .. } => ReplayCliErrorKind::PackUpdateRefused,
            Inner::NoStepInRange { .. } => ReplayCliErrorKind::NoStepInRange,
            Inner::RunExists { .. } => ReplayCliErrorKind::RunExists,
            Inner::ChildTimeout { .. } => ReplayCliErrorKind::ChildTimeout,
            Inner::ChildFailed { .. } => ReplayCliErrorKind::ChildFailed,
            Inner::ChildOutputTooLarge { .. } => ReplayCliErrorKind::ChildOutputTooLarge,
            Inner::ChildSpawn { .. } => ReplayCliErrorKind::ChildSpawn,
            Inner::BadJudgeCommand { .. } => ReplayCliErrorKind::BadJudgeCommand,
            Inner::JudgeNotFound { .. } => ReplayCliErrorKind::JudgeNotFound,
            Inner::ScenarioMismatch { .. } => ReplayCliErrorKind::ScenarioMismatch,
            Inner::DuplicateAgent { .. } => ReplayCliErrorKind::DuplicateAgent,
            Inner::AgentsFailed { .. } => ReplayCliErrorKind::AgentsFailed,
            Inner::ChildIo { .. } => ReplayCliErrorKind::ChildIo,
            Inner::GuardTooManyFiles { .. } => ReplayCliErrorKind::GuardTooManyFiles,
            Inner::JudgeSamplesTooFew { .. } => ReplayCliErrorKind::JudgeSamplesTooFew,
            Inner::BaseStepFailed { .. } => ReplayCliErrorKind::BaseStepFailed,
            Inner::BadOptimizerCommand { .. } => ReplayCliErrorKind::BadOptimizerCommand,
            Inner::OptimizerNotFound { .. } => ReplayCliErrorKind::OptimizerNotFound,
            Inner::RouterUnavailable { .. } => ReplayCliErrorKind::RouterUnavailable,
        }
    }

    /// The fields of a CLI kind, named for its Fluent message.
    fn args(&self) -> Vec<(&'static str, String)> {
        match &*self.inner {
            Inner::Replay { .. } | Inner::AgentSettings { .. } => Vec::new(),
            Inner::UnknownPreset { preset, known, .. } => vec![("preset", preset.clone()), ("known", known.clone())],
            Inner::PackRefused { pack, diagnostics, .. } => {
                vec![("pack", pack.clone()), ("diagnostics", diagnostics.clone())]
            }
            Inner::OutDirTracked { path, .. } | Inner::RunExists { path, .. } => vec![("path", path.clone())],
            Inner::OutDirCheck { path, message, .. } => vec![("path", path.clone()), ("message", message.clone())],
            Inner::MissingCheckpoint { step, path, .. } | Inner::BaseStepFailed { step, path, .. } => {
                vec![("step", step.to_string()), ("path", path.clone())]
            }
            Inner::StepFailed { step, error, .. } => vec![("step", step.to_string()), ("error", error.clone())],
            Inner::ThemeRefused { theme, message, .. } => vec![("theme", theme.clone()), ("message", message.clone())],
            Inner::NoStepInRange { range, .. } => vec![("range", range.clone())],
            Inner::ChildTimeout { seconds, .. } => vec![("seconds", seconds.to_string())],
            Inner::ChildFailed { status, stderr, .. } => vec![("status", status.clone()), ("stderr", stderr.clone())],
            Inner::ChildOutputTooLarge { limit, .. } => vec![("limit", limit.to_string())],
            Inner::ChildSpawn { program, source, .. } | Inner::ChildIo { program, source, .. } => {
                vec![("program", program.clone()), ("message", source.to_string())]
            }
            Inner::BadJudgeCommand { text, message, .. } | Inner::BadOptimizerCommand { text, message, .. } => {
                vec![("text", text.clone()), ("message", message.clone())]
            }
            Inner::JudgeNotFound { program, .. } | Inner::OptimizerNotFound { program, .. } => {
                vec![("program", program.clone())]
            }
            Inner::RouterUnavailable { message, .. } | Inner::PackUpdateRefused { message, .. } => {
                vec![("message", message.clone())]
            }
            Inner::DuplicateAgent { agent, .. } => vec![("agent", agent.clone())],
            Inner::AgentsFailed { agents, .. } => vec![("agents", agents.clone())],
            Inner::GuardTooManyFiles { root, limit, .. } => vec![("root", root.clone()), ("limit", limit.to_string())],
            Inner::JudgeSamplesTooFew { samples, .. } => vec![("samples", samples.to_string())],
            Inner::ScenarioMismatch { scenario, run, reason, .. } => {
                vec![("scenario", scenario.clone()), ("run", run.clone()), ("reason", reason.clone())]
            }
        }
    }
}

fn message(l: &Localizer, key: &str, args: &[(&'static str, String)]) -> String {
    let args: Vec<(&str, _)> = args.iter().map(|(name, value)| (*name, value.as_str().into())).collect();
    l.tr_with(key, &args)
}

/// A library error in the language of `l`.
pub(crate) fn localize_replay(e: &ReplayError, l: &Localizer) -> String {
    message(l, &replay_key(e.kind()), &e.args())
}

impl Localize for ReplayCliError {
    fn localize(&self, l: &Localizer) -> String {
        match &*self.inner {
            Inner::Replay { source } => localize_replay(source, l),
            Inner::AgentSettings { source } => source.localize(l),
            _ => message(l, &key_of(self.kind()), &self.args()),
        }
    }
}

#[cfg(test)]
#[path = "errors_tests.rs"]
mod errors_tests;
