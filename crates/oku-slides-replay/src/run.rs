//! The record of a replay run: its metadata, each step's outcome, and where checkpoints live.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

use oku_slides_core::{FulfilmentOutcome, UsageRoute};
use oku_slides_platform::config::Target;
use oku_slides_platform::storage::{Storage, StorageErrorKind};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::ask::Decision;
use crate::error::{BadAgentSnafu, ReplayError, RunRecordInvalidSnafu, path_text};
use crate::range::StepRange;
use crate::scenario::Scenario;
use crate::scores::Judged;

/// Largest `run.json` read: a run folder may come from elsewhere.
const MAX_RUN_BYTES: u64 = 16 * 1024 * 1024;

/// The file of a run's record, in its agent folder.
pub const RUN_FILE: &str = "run.json";

/// The checkpoint file of a step, in its `step-NNN` folder.
pub const CHECKPOINT_FILE: &str = "deck.oku-slides.pdf";

/// The agents a run replays: where simple turns go and where complex ones go.
///
/// Written `a` (both sides the same, nothing is routed) or `a+b` (the router picks between
/// simple `a` and complex `b`); each side is `preset` or `preset:model`, as in the settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentSpec {
    /// Where the turns the router finds simple go.
    pub simple: Target,
    /// Where the other turns go.
    pub complex: Target,
}

/// One agent target, `preset` or `preset:model`.
///
/// # Errors
/// [`crate::ReplayErrorKind::BadAgent`] for an empty preset or model.
pub fn parse_target(text: &str) -> Result<Target, ReplayError> {
    Target::parse(text).ok_or_else(|| BadAgentSnafu { text }.build().into())
}

impl AgentSpec {
    /// Both sides on `target`: no routing.
    #[must_use]
    pub fn single(target: Target) -> Self {
        Self { simple: target.clone(), complex: target }
    }

    /// Parses `a` or `a+b`, each side `preset` or `preset:model` (split at the first `:`).
    ///
    /// # Errors
    /// [`crate::ReplayErrorKind::BadAgent`] for more than one `+`, or an empty side, preset or model.
    pub fn parse(text: &str) -> Result<Self, ReplayError> {
        let bad = || ReplayError::from(BadAgentSnafu { text }.build());
        match text.split('+').collect::<Vec<_>>().as_slice() {
            [one] => Ok(Self::single(parse_target(one)?)),
            [simple, complex] => Ok(Self { simple: parse_target(simple)?, complex: parse_target(complex)? }),
            _ => Err(bad()),
        }
    }

    /// Whether the router picks between two different targets.
    #[must_use]
    pub fn routed(&self) -> bool {
        self.simple != self.complex
    }

    /// The model asked on the side `role` names (`simple`; anything else is complex), if any.
    #[must_use]
    pub fn model_of(&self, role: &str) -> Option<&str> {
        let target = if role == "simple" { &self.simple } else { &self.complex };
        target.model.as_deref()
    }

    /// The folder name of this agent's run: `codex`, `codex-o3` or `<simple>+<complex>`, safe as a
    /// file name.
    #[must_use]
    pub fn dir_name(&self) -> String {
        let name = |t: &Target| match &t.model {
            None => safe_name(&t.preset),
            Some(model) => format!("{}-{}", safe_name(&t.preset), safe_name(model)),
        };
        if self.routed() { format!("{}+{}", name(&self.simple), name(&self.complex)) } else { name(&self.complex) }
    }
}

/// `AgentSpec` in `run.json`: both targets as the text `Target::parse` reads.
#[derive(Serialize, Deserialize)]
struct PairText {
    simple: String,
    complex: String,
}

/// The `run.json` of a run made before routing: one preset and model.
#[derive(Deserialize)]
struct SingleText {
    preset: String,
    model: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AgentText {
    Pair(PairText),
    Single(SingleText),
}

impl Serialize for AgentSpec {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        PairText { simple: self.simple.to_string(), complex: self.complex.to_string() }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for AgentSpec {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        let target =
            |text: &str| Target::parse(text).ok_or_else(|| D::Error::custom(format!("invalid target {text:?}")));
        Ok(match AgentText::deserialize(deserializer)? {
            AgentText::Pair(pair) => Self { simple: target(&pair.simple)?, complex: target(&pair.complex)? },
            AgentText::Single(one) => {
                if one.preset.is_empty() || one.model.as_deref().is_some_and(str::is_empty) {
                    return Err(D::Error::custom("empty preset or model"));
                }
                Self::single(Target::new(one.preset, one.model))
            }
        })
    }
}

/// `text` as one file name component: characters other than ASCII letters, digits, `-` and `_`
/// become `_`; never empty.
#[must_use]
pub fn safe_name(text: &str) -> String {
    let out: String =
        text.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') { c } else { '_' }).collect();
    if out.is_empty() { "_".to_owned() } else { out }
}

/// Why a step's turn ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    /// The agent finished its turn.
    EndTurn,
    /// The turn was cancelled.
    Cancelled,
    /// The step's timeout cancelled the turn.
    Timeout,
    /// The agent refused.
    Refused,
    /// Another ACP stop reason, or `error` for a failed turn.
    Other(String),
}

impl StopReason {
    /// The reason of an ACP `stop` string.
    #[must_use]
    pub fn from_acp(stop: &str) -> Self {
        match stop {
            "end_turn" => Self::EndTurn,
            "cancelled" => Self::Cancelled,
            "refusal" => Self::Refused,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// The checkpoint a run started from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseRef {
    /// The run folder (agent level) it came from.
    pub run: PathBuf,
    /// SHA-256 of the checkpoint file, hex.
    pub checkpoint_sha256: String,
}

/// What a run replayed, with what.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunMeta {
    /// The scenario's name.
    pub scenario: String,
    /// The agent replayed.
    pub agent: AgentSpec,
    /// The `git rev-parse HEAD` of the working folder, when known.
    pub git_sha: Option<String>,
    /// The first step replayed.
    pub start_step: u32,
    /// The checkpoint resumed from; `None`: a fresh deck.
    pub base: Option<BaseRef>,
    /// The steps asked for.
    pub range: StepRange,
    /// Start of the run, UTC.
    #[serde(with = "time::serde::rfc3339")]
    pub started_at: OffsetDateTime,
    /// The judge's model, or its command when it is not the default one; `None`: not judged.
    #[serde(default)]
    pub judge_model: Option<String>,
    /// SHA-256 of the rubric the run was judged with, hex; `None`: not judged.
    #[serde(default)]
    pub rubric_sha256: Option<String>,
    /// The `variant_hash` of the `--variant` the run installed; `None`: the built-in instructions.
    #[serde(default)]
    pub variant_sha256: Option<String>,
    /// Whether the start deck took every pack and theme update first (on unless `--keep-pins`).
    #[serde(default)]
    pub packs_updated: bool,
    /// The pins the default adoption moved, in order; empty when none was older.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub adopted: Vec<AdoptedVersion>,
    /// The fulfilment judge the run turned on (`preset` or `preset:model`); `None`: off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fulfilment_judge: Option<String>,
}

/// One pin the default adoption moved to the library's current version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdoptedVersion {
    /// What is pinned: `layouts`, `widgets` or `theme`.
    pub pin: String,
    /// The namespace the deck pins it under.
    pub namespace: String,
    /// The version pinned before, hex.
    pub from: String,
    /// The version pinned after, hex.
    pub to: String,
}

/// One slide's PNG after a step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlideShot {
    /// The slide id.
    pub slide: String,
    /// The PNG, relative to the agent folder (`step-001/slides/01-s1.png`).
    pub file: String,
    /// SHA-256 of the PNG, hex.
    pub sha256: String,
    /// Whether the slide changed at this step (else `file` is an earlier step's).
    pub changed: bool,
}

/// The outcome of one step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StepRecord {
    /// Step id.
    pub id: u32,
    /// Skipped by the scenario: no prompt was sent.
    pub skipped: bool,
    /// The reference deck was edited by hand before this step.
    pub manual_edit: bool,
    /// The substitutions made (`<for> -> <file>`).
    pub substitutions: Vec<String>,
    /// Every slide after the step, in order.
    pub shots: Vec<SlideShot>,
    /// The answers given to the agent's asks.
    pub answers: Vec<Decision>,
    /// Cost of the turn in USD; `None`: unknown (never counted as 0).
    pub cost_usd: Option<f64>,
    /// Total tokens of the turn; `None`: unknown.
    pub tokens: Option<u64>,
    /// Wall time of the step.
    pub duration_ms: u64,
    /// Deck warnings after the step, and the driver's own (`usage-missing`).
    pub warnings: Vec<String>,
    /// Why the turn ended.
    pub stop: StopReason,
    /// The judge's outcome, when judged.
    pub judged: Option<Judged>,
    /// Why the step failed; the run stops after it.
    pub error: Option<String>,
    /// The checkpoint, relative to the agent folder.
    pub checkpoint: Option<String>,
    /// The router's choice for the turn; `None`: not routed, or no usage record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<UsageRoute>,
    /// The agent that ran the turn, as its usage record names it; `None`: unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// The model that ran the turn, as its usage record names it; `None`: unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Slide lint findings of the deck after the step, per rule (`oku_slides_session::lint::counts`);
    /// `None`: not recorded (a run older than the lint, or a deck never rendered).
    #[serde(default)]
    pub lint: Option<BTreeMap<String, u32>>,
    /// How many of those findings block, as the lint's own severity says
    /// (`oku_slides_session::lint::blocking`), the others being advisories (t-2009); `None`: not
    /// recorded (a run older than the field), so unknown: never counted as 0 or as all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lint_blocking: Option<u32>,
    /// The turn's input tokens split by prompt cache; `None`: unknown (a run older than the
    /// field, or an agent that reports no cache read or write), never 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cache: Option<CacheTokens>,
    /// What the fulfilment judge spent and found on the step; `None`: it did not run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fulfilment: Option<FulfilmentStep>,
}

/// The fulfilment judge's work on one step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FulfilmentStep {
    /// What the judge cost in USD, over the step's records; `None`: unknown (never counted as 0).
    pub cost_usd: Option<f64>,
    /// What each judgement came to, one per record of the step that has one, in order.
    pub outcomes: Vec<FulfilmentOutcome>,
}

/// A turn's input tokens split by prompt cache, as the agent reported them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CacheTokens {
    /// Input tokens neither read from nor written to the cache.
    pub input: u64,
    /// Input tokens read from the cache.
    pub read: u64,
    /// Input tokens written to the cache.
    pub write: u64,
}

impl CacheTokens {
    /// The share of the input read from the cache, `read / (input + read + write)`, from 0 to
    /// 1; `None` when input, read and write are all 0.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "a share shown to a tenth of a percent")]
    pub fn read_share(&self) -> Option<f64> {
        let all = self.input.saturating_add(self.read).saturating_add(self.write);
        (all > 0).then(|| self.read as f64 / all as f64)
    }

    /// Both counts added, saturating.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        Self {
            input: self.input.saturating_add(other.input),
            read: self.read.saturating_add(other.read),
            write: self.write.saturating_add(other.write),
        }
    }
}

impl StepRecord {
    /// Whether the router failed to decide this turn and sent it to the complex agent.
    #[must_use]
    pub fn fell_back(&self) -> bool {
        self.route.as_ref().is_some_and(UsageRoute::is_fallback)
    }

    /// The number of slide lint findings after the step, every rule together.
    #[must_use]
    pub fn lint_total(&self) -> Option<u32> {
        self.lint.as_ref().map(|c| c.values().fold(0_u32, |sum, n| sum.saturating_add(*n)))
    }

    /// The number of blocking slide lint findings after the step: the ones an agent must fix, as
    /// opposed to advisories (t-2009); `None` when the run did not record it.
    #[must_use]
    pub fn lint_errors(&self) -> Option<u32> {
        self.lint_blocking
    }
}

/// Cost of a run's turns.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct CostTotal {
    /// Sum of the known costs, USD.
    pub known_usd: f64,
    /// Replayed steps, fulfilment judgements and judge passes whose cost is unknown.
    pub unknown_turns: usize,
}

/// A run: one agent over a scenario's steps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunRecord {
    /// What was replayed.
    pub meta: RunMeta,
    /// The steps done, in order.
    pub steps: Vec<StepRecord>,
    /// The judge's outcome on the final deck.
    pub final_judged: Option<Judged>,
}

impl RunRecord {
    /// Reads `dir/run.json` (16 MiB cap; the folder may come from elsewhere).
    ///
    /// # Errors
    /// [`crate::ReplayErrorKind::RunRecordInvalid`] when it cannot be read, is too large, is not a
    /// run record, or holds a cost that is not a finite non-negative number.
    pub fn load(storage: &Storage, dir: &Path) -> Result<Self, ReplayError> {
        let path = dir.join(RUN_FILE);
        let invalid =
            |message: String| ReplayError::from(RunRecordInvalidSnafu { path: path_text(&path), message }.build());
        let bytes = storage.read_limited(&path, MAX_RUN_BYTES).map_err(|e| match e.kind() {
            StorageErrorKind::TooLarge => invalid(format!("larger than {MAX_RUN_BYTES} bytes")),
            _ => invalid(e.to_string()),
        })?;
        let record: Self = serde_json::from_slice(&bytes).map_err(|e| invalid(e.to_string()))?;
        let bad_cost = |c: Option<f64>| c.is_some_and(|c| !c.is_finite() || c < 0.0);
        for step in &record.steps {
            if bad_cost(step.cost_usd) {
                return Err(invalid(format!("step {}: cost is not a finite non-negative number", step.id)));
            }
            if bad_cost(step.fulfilment.as_ref().and_then(|f| f.cost_usd)) {
                let message = format!("step {}: fulfilment judge cost is not a finite non-negative number", step.id);
                return Err(invalid(message));
            }
            if let Some(reason) = step.judged.as_ref().and_then(Judged::invalid) {
                return Err(invalid(format!("step {}: {reason}", step.id)));
            }
            if let Some(shot) = step.shots.iter().find(|s| !is_plain_relative(&s.file)) {
                return Err(invalid(format!("step {}: shot {} leaves the run folder", step.id, shot.file)));
            }
        }
        if let Some(reason) = record.final_judged.as_ref().and_then(Judged::invalid) {
            return Err(invalid(format!("final deck: {reason}")));
        }
        Ok(record)
    }

    /// Writes `dir/run.json` atomically.
    ///
    /// # Errors
    /// [`crate::ReplayErrorKind::Write`] when it cannot be written.
    pub fn save(&self, storage: &Storage, dir: &Path) -> Result<(), ReplayError> {
        write_json(storage, &dir.join(RUN_FILE), self)
    }

    /// How many answers were given by a default rather than a rule.
    #[must_use]
    pub fn flagged(&self) -> usize {
        self.steps.iter().flat_map(|s| &s.answers).filter(|a| a.flagged).count()
    }

    /// How many steps the router could not decide and sent to the complex agent.
    #[must_use]
    pub fn fallbacks(&self) -> usize {
        self.steps.iter().filter(|s| s.fell_back()).count()
    }

    /// How many steps went to the simple agent, out of the routed ones: `(simple, routed)`.
    #[must_use]
    pub fn routed_simple(&self) -> (usize, usize) {
        let routes = self.steps.iter().filter_map(|s| s.route.as_ref());
        routes.fold((0, 0), |(simple, routed), r| (simple + usize::from(r.is_simple()), routed + 1))
    }

    /// The known cost of the turns, the fulfilment judge's and the judge passes, and how many of
    /// them have none.
    #[must_use]
    pub fn cost(&self) -> CostTotal {
        let replayed = self.steps.iter().filter(|s| !s.skipped);
        let (mut known_usd, mut unknown_turns) = (0.0, 0);
        let judged = self.steps.iter().filter_map(|s| s.judged.as_ref()).chain(&self.final_judged);
        let fulfilment = self.steps.iter().filter_map(|s| s.fulfilment.as_ref()).map(|f| f.cost_usd);
        let costs = replayed.map(|s| s.cost_usd).chain(fulfilment).chain(judged.map(Judged::cost_usd));
        for cost in costs {
            match cost {
                Some(c) => known_usd += c,
                None => unknown_turns += 1,
            }
        }
        CostTotal { known_usd, unknown_turns }
    }

    /// The cache tokens of the replayed steps together; `None` when a replayed step's are
    /// unknown, or when no step was replayed.
    #[must_use]
    pub fn cache(&self) -> Option<CacheTokens> {
        let mut replayed = self.steps.iter().filter(|s| !s.skipped).peekable();
        replayed.peek()?;
        replayed.map(|s| s.cache).try_fold(CacheTokens::default(), |sum, c| Some(sum.plus(c?)))
    }
}

/// Whether `file` is a relative path of plain names, staying in the run folder.
fn is_plain_relative(file: &str) -> bool {
    let path = Path::new(file);
    !file.is_empty() && path.components().all(|c| matches!(c, Component::Normal(_)))
}

/// Writes `bytes` to `path` atomically, creating its folder.
///
/// # Errors
/// [`crate::ReplayErrorKind::Write`] when it cannot be written.
pub fn write_bytes(storage: &Storage, path: &Path, bytes: Vec<u8>) -> Result<(), ReplayError> {
    storage.write_atomic(path, bytes).map_err(|e| ReplayError::write(path, e))
}

/// Writes `value` to `path` as pretty JSON, atomically.
///
/// # Errors
/// [`crate::ReplayErrorKind::Write`] when it cannot be serialized or written.
pub fn write_json(storage: &Storage, path: &Path, value: &impl Serialize) -> Result<(), ReplayError> {
    let json = serde_json::to_vec_pretty(value).map_err(|e| ReplayError::write(path, e))?;
    write_bytes(storage, path, json)
}

/// The folder of step `step` in the agent folder `run_dir`: `step-NNN`.
#[must_use]
pub fn step_dir(run_dir: &Path, step: u32) -> PathBuf {
    run_dir.join(format!("step-{step:03}"))
}

/// The checkpoint of step `step` in the agent folder `run_dir`.
#[must_use]
pub fn checkpoint_for(run_dir: &Path, step: u32) -> PathBuf {
    step_dir(run_dir, step).join(CHECKPOINT_FILE)
}

/// The step whose checkpoint a run starting at `first` resumes from: the greatest id below it.
///
/// `None`: no step before `first`, the run starts on a fresh deck.
#[must_use]
pub fn start_checkpoint(scenario: &Scenario, first: u32) -> Option<u32> {
    scenario.steps.iter().map(|s| s.id).filter(|id| *id < first).max()
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod run_tests;
