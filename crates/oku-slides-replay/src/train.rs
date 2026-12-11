//! The training loop: an optimizer proposes variants, each is replayed and judged, and one is kept
//! only when it beats the best by more than the noise margin without regressing anywhere.
//!
//! The loop never runs an agent itself: a [`Bench`] replays ranges and calls the optimizer, so the
//! rules here are tested with a scripted bench.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use oku_slides_platform::storage::Storage;
use serde::{Deserialize, Serialize};

use crate::error::{BadTrainConfigSnafu, BaselineFailedSnafu, ReplayError, ReplayErrorKind, UnknownCostSnafu};
use crate::noise::Margin;
use crate::not_resumable::NotResumable;
use crate::range::StepRange;
use crate::run::{AgentSpec, CostTotal, RunRecord, write_bytes, write_json};
use crate::scores::{Judged, Weights};
use crate::train_resume::{Resume, Resumption, TrainSetup, TrainState, restore, take_reusable};
use crate::variant::{VariantFiles, copy_variant, validate_variant, variant_hash};

/// The training log, in the output folder.
pub const TRAIN_FILE: &str = "train.json";

/// The `train.json` format this version writes; an older one cannot be resumed.
const TRAIN_FORMAT: u32 = 1;
/// Largest `train.json` read back.
const MAX_TRAIN_BYTES: u64 = 16 * 1024 * 1024;
/// The optimizer's instructions; the paths and the variant's files follow them.
const OPTIMIZER_PROMPT: &str = include_str!("optimizer.md");

/// What `replay train` was asked for.
#[derive(Debug, Clone, PartialEq)]
pub struct TrainConfig {
    /// What every replay is made with: a resume must find the same.
    pub setup: TrainSetup,
    /// Every agent a variant is replayed with.
    pub agents: Vec<AgentSpec>,
    /// Most iterations after the baseline.
    pub iterations: u32,
    /// No iteration starts once the known cost reaches it, USD.
    pub max_cost_usd: f64,
    /// Iterations in a row without a kept variant before the loop stops.
    pub patience: u32,
    /// Smallest noise margin.
    pub min_margin: f32,
    /// Standard errors of the judged noise a gain must pass, and a regression must stay within.
    pub z: f32,
    /// The scenario's weights: each judge sample's headline, for the judge's noise.
    pub weights: Weights,
    /// Go on when some cost is unknown (the cap then undercounts).
    pub allow_unknown_cost: bool,
}

impl TrainConfig {
    /// Checks the cost cap is finite and not negative, the margin too, `z` finite and positive,
    /// the final deck judged twice at least, the weights valid and some agent given.
    ///
    /// # Errors
    /// `BadTrainConfig`; `BadWeights`.
    pub fn validate(&self) -> Result<(), ReplayError> {
        self.weights.validate()?;
        let reason = if !self.max_cost_usd.is_finite() || self.max_cost_usd < 0.0 {
            "the cost cap must be a finite number, not negative"
        } else if !self.min_margin.is_finite() || self.min_margin < 0.0 {
            "the margin must be a finite number, not negative"
        } else if !self.z.is_finite() || self.z <= 0.0 {
            "the standard errors of the margin must be a finite number above zero"
        } else if self.setup.final_judge_samples < 2 {
            "the final deck needs at least two judge samples, to measure the judge's noise"
        } else if self.agents.is_empty() {
            "at least one agent is needed"
        } else {
            return Ok(());
        };
        BadTrainConfigSnafu { reason }.fail().map_err(ReplayError::from)
    }
}

/// A variant the optimizer wrote.
#[derive(Debug, Clone, PartialEq)]
pub struct Proposal {
    /// Its folder.
    pub variant: PathBuf,
    /// Why the optimizer thinks it is better.
    pub rationale: String,
    /// The optimizer's cost; `None`: unknown.
    pub cost_usd: Option<f64>,
}

/// One range replayed with one agent.
#[derive(Debug, Clone, PartialEq)]
pub struct RangeRun {
    /// The run's record, when it got far enough to write one.
    pub record: Option<RunRecord>,
    /// Its cost (turns and judge calls), known even when the run failed.
    pub cost: CostTotal,
    /// Why it failed.
    pub error: Option<String>,
}

/// What the loop runs on: replays and optimizer calls.
pub trait Bench: Send {
    /// Replays `range` with `agent` and the variant in `variant`, judged.
    fn replay(&mut self, variant: &Path, agent: &AgentSpec, range: &StepRange) -> RangeRun;

    /// Lets the optimizer edit `out` (a fresh copy of `best`), reading the `evidence` files.
    ///
    /// # Errors
    /// `OptimizerWroteOutside` stops training; any other error rejects the iteration.
    fn propose(&mut self, best: &Path, evidence: &[PathBuf], out: &Path) -> Result<Proposal, ReplayError>;
}

/// One iteration of the log; `n` 0 is the baseline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Iteration {
    /// The iteration, from 0.
    pub n: u32,
    /// The variant's [`variant_hash`]; empty when it was refused before hashing.
    pub variant_hash: String,
    /// The optimizer's rationale.
    pub rationale: String,
    /// The train headline per agent, in the config's order; `None`: not replayed or not judged.
    pub train: Vec<Option<f32>>,
    /// The holdout headline per agent.
    pub holdout: Vec<Option<f32>>,
    /// Whether it became the best.
    pub kept: bool,
    /// Why it was kept or not.
    pub reason: String,
}

/// The whole training: every iteration, the best variant and the cost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrainLog {
    /// [`TRAIN_FORMAT`] when written; 0 in a log older than the judged noise margin.
    #[serde(default)]
    pub format: u32,
    /// The agents, in the order of each iteration's scores.
    pub agents: Vec<AgentSpec>,
    /// Every iteration, in order.
    pub iterations: Vec<Iteration>,
    /// The best variant's folder.
    pub best: PathBuf,
    /// Agent turns, judge calls and optimizer calls, saved after each; a resume starts from it.
    pub cost: CostTotal,
    /// What the replays were made with; `None` in a log older than `--resume`, which cannot resume.
    #[serde(default)]
    pub setup: Option<TrainSetup>,
    /// The loop's scores once the baseline is done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<TrainState>,
    /// Every resume of this training, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub resumes: Vec<Resumption>,
}

impl TrainLog {
    /// Reads `dir/train.json`.
    ///
    /// # Errors
    /// `Read` when it cannot be read, is too large or is not a training log;
    /// `TrainNotResumable` when an older version wrote it.
    pub fn load(storage: &Storage, dir: &Path) -> Result<Self, ReplayError> {
        /// The format alone: an older log's other fields may not parse.
        #[derive(Deserialize)]
        struct Format {
            #[serde(default)]
            format: u32,
        }
        let path = dir.join(TRAIN_FILE);
        let bytes = storage.read_limited(&path, MAX_TRAIN_BYTES).map_err(|e| ReplayError::read(&path, e))?;
        let Format { format } = serde_json::from_slice(&bytes).map_err(|e| ReplayError::read(&path, e))?;
        if format < TRAIN_FORMAT {
            return Err(ReplayError::train_not_resumable(NotResumable::OlderFormat));
        }
        serde_json::from_slice(&bytes).map_err(|e| ReplayError::read(&path, e))
    }
}

/// A judged range: its headline and each judge sample's.
struct Score {
    headline: f32,
    samples: Vec<f32>,
}

/// The headline of `run`, or why it has none (a `judge-timeout` reason is kept as is).
fn score(run: &RangeRun, weights: &Weights) -> Result<Score, String> {
    if let Some(error) = &run.error {
        return Err(error.clone());
    }
    match run.record.as_ref().and_then(|r| r.final_judged.as_ref()) {
        None => Err("the final deck was not judged".to_owned()),
        Some(Judged::Unjudged { reason, .. }) => Err(reason.clone()),
        Some(Judged::Verdict { headline, samples, .. }) => {
            Ok(Score { headline: *headline, samples: samples.iter().map(|v| weights.headline(&v.scores)).collect() })
        }
    }
}

fn add(total: &mut CostTotal, cost: CostTotal) {
    total.known_usd += cost.known_usd;
    total.unknown_turns += cost.unknown_turns;
}

fn mean(values: &[f32]) -> f32 {
    // At most a few agents: the count is exact as f32.
    #[expect(clippy::cast_precision_loss, reason = "a handful of agents")]
    let n = values.len() as f32;
    values.iter().sum::<f32>() / n
}

/// The loop's state between iterations.
pub(crate) struct State<'a> {
    pub(crate) cfg: &'a TrainConfig,
    pub(crate) out: &'a Path,
    pub(crate) storage: &'a Storage,
    pub(crate) log: TrainLog,
    pub(crate) best: VariantFiles,
    pub(crate) nums: TrainState,
    /// Whether the baseline is done: `nums` holds its scores.
    pub(crate) baselined: bool,
    pub(crate) seen: BTreeSet<String>,
    pub(crate) evidence: Vec<PathBuf>,
}

impl State<'_> {
    /// Writes `train.json`, the scores too once the baseline is done.
    pub(crate) fn save(&mut self) -> Result<(), ReplayError> {
        if self.baselined {
            self.log.state = Some(self.nums.clone());
        }
        write_json(self.storage, &self.out.join(TRAIN_FILE), &self.log)
    }

    /// Adds `cost` to the log and saves it, so `train.json` always holds what was spent.
    fn spend(&mut self, cost: CostTotal) -> Result<(), ReplayError> {
        add(&mut self.log.cost, cost);
        self.save()
    }

    /// Logs an iteration, writes its note for the next proposals and saves the log.
    fn record(&mut self, iteration: Iteration) -> Result<(), ReplayError> {
        let note = self.out.join(format!("iteration-{:02}.md", iteration.n));
        write_bytes(self.storage, &note, note_text(&iteration, &self.cfg.agents).into_bytes())?;
        if iteration.n > 0 {
            self.evidence.push(note);
        }
        self.log.iterations.push(iteration);
        self.save()
    }

    /// The margin of a mean of one replay per agent over `agents` against `best_runs` replays.
    fn margin(&self, best_runs: u32, agents: u32) -> f32 {
        let m = Margin { z: self.cfg.z, min: self.cfg.min_margin, new_runs: 1, best_runs, agents };
        self.nums.noise.margin(&m)
    }
}

/// The note an iteration leaves for the optimizer.
fn note_text(it: &Iteration, agents: &[AgentSpec]) -> String {
    let mut text = format!("# Iteration {}\n\nVariant {}\n\n", it.n, it.variant_hash);
    let _ = writeln!(text, "Kept: {}. Reason: {}\n", it.kept, it.reason);
    let _ = writeln!(text, "Rationale: {}\n", it.rationale);
    let show = |v: Option<f32>| v.map_or_else(|| "none".to_owned(), |h| format!("{h:.3}"));
    for (i, agent) in agents.iter().enumerate() {
        let train = show(it.train.get(i).copied().flatten());
        let holdout = show(it.holdout.get(i).copied().flatten());
        let _ = writeln!(text, "- {}: train {train}, holdout {holdout}", agent.dir_name());
    }
    text
}

/// Trains from the variant in `start`, writing `variant-NN/`, notes and `train.json` into `out`.
///
/// Stops at `iterations`, when the known cost reaches the cap before an iteration, or after
/// `patience` iterations without a kept variant: the log is returned. `train.json` is saved at
/// the start and after every replay, proposal and iteration, so it is there, its cost current,
/// even when training stops with an error. With `resume`, the training already in `out` goes on
/// (see [`restore`]): `iterations` and the cost cap count the whole training.
///
/// # Errors
/// `BadTrainConfig`; `VariantLayout` for a refused start variant; `TrainNotResumable`;
/// `BaselineFailed`; `UnknownCost` before an iteration when a cost is unknown without
/// `allow_unknown_cost`; `OptimizerWroteOutside`; `Write` when a file cannot be written.
pub fn train(
    bench: &mut dyn Bench,
    cfg: &TrainConfig,
    start: &Path,
    out: &Path,
    storage: &Storage,
    resume: Option<Resume>,
) -> Result<TrainLog, ReplayError> {
    cfg.validate()?;
    let start_files = validate_variant(start, storage)?;
    let start_hash = variant_hash(&start_files);
    if start_hash != cfg.setup.variant_sha256 {
        let reason = "the setup's variant hash is not the start variant's";
        return BadTrainConfigSnafu { reason }.fail().map_err(ReplayError::from);
    }
    let base_dir = out.join("variant-00");
    let mut state = State {
        cfg,
        out,
        storage,
        log: TrainLog {
            format: TRAIN_FORMAT,
            agents: cfg.agents.clone(),
            iterations: Vec::new(),
            best: base_dir.clone(),
            cost: CostTotal::default(),
            setup: Some(cfg.setup.clone()),
            state: None,
            resumes: Vec::new(),
        },
        best: start_files,
        nums: TrainState::default(),
        baselined: false,
        seen: BTreeSet::from([start_hash.clone()]),
        evidence: Vec::new(),
    };
    let mut reusable = Vec::new();
    match resume {
        Some(resume) => reusable = restore(&mut state, resume)?,
        None => copy_variant(&state.best, &base_dir, storage)?,
    }
    state.save()?;
    if !state.baselined {
        baseline(bench, &mut state, &base_dir, start_hash, &mut reusable)?;
    }
    // The baseline counts as kept: patience counts the iterations after the last kept one.
    let mut since_kept =
        u32::try_from(state.log.iterations.iter().rev().take_while(|i| !i.kept).count()).unwrap_or(u32::MAX);
    let next = u32::try_from(state.log.iterations.len()).unwrap_or(u32::MAX);
    for n in next..=cfg.iterations {
        if state.log.cost.known_usd >= cfg.max_cost_usd || since_kept >= cfg.patience {
            break;
        }
        if state.log.cost.unknown_turns > 0 && !cfg.allow_unknown_cost {
            return UnknownCostSnafu { turns: state.log.cost.unknown_turns }.fail().map_err(ReplayError::from);
        }
        let kept = iteration(bench, &mut state, n)?;
        since_kept = if kept { 0 } else { since_kept + 1 };
    }
    Ok(state.log)
}

/// Iteration 0: the train range twice and the holdout once per agent, with the start variant.
///
/// A run of `reusable` (a resumed training's finished, judged runs) that fits is taken instead of
/// a replay: its cost is in the log already.
fn baseline(
    bench: &mut dyn Bench,
    state: &mut State<'_>,
    dir: &Path,
    hash: String,
    reusable: &mut Vec<(PathBuf, RunRecord)>,
) -> Result<(), ReplayError> {
    let mut it = Iteration {
        n: 0,
        variant_hash: hash,
        rationale: String::new(),
        train: Vec::new(),
        holdout: Vec::new(),
        kept: true,
        reason: "baseline".to_owned(),
    };
    let cfg = state.cfg;
    let mut pairs = Vec::new();
    for agent in &cfg.agents {
        let mut runs = Vec::new();
        for range in [&cfg.setup.train, &cfg.setup.train, &cfg.setup.holdout] {
            let run = if let Some((path, record)) = take_reusable(reusable, &cfg.setup, agent, *range) {
                if let Some(resumption) = state.log.resumes.last_mut() {
                    resumption.reused.push(path);
                }
                state.save()?;
                RangeRun { record: Some(record), cost: CostTotal::default(), error: None }
            } else {
                let run = bench.replay(dir, agent, range);
                state.spend(run.cost)?;
                run
            };
            match score(&run, &cfg.weights) {
                Ok(s) => {
                    state.nums.noise.add_samples(&s.samples);
                    runs.push(s);
                }
                Err(reason) => {
                    let reason = format!("{} {}..{}: {reason}", agent.dir_name(), range.first, range.last);
                    it.kept = false;
                    it.reason.clone_from(&reason);
                    state.record(it)?;
                    return BaselineFailedSnafu { reason }.fail().map_err(ReplayError::from);
                }
            }
        }
        let [t1, t2, h] = [&runs[0], &runs[1], &runs[2]];
        let n = &mut state.nums;
        n.best_train.push(f32::midpoint(t1.headline, t2.headline));
        n.holdout_floor.push(h.headline);
        pairs.push((t1.headline, t2.headline));
        it.train.push(Some(f32::midpoint(t1.headline, t2.headline)));
        it.holdout.push(Some(h.headline));
    }
    state.nums.noise.set_replay_pairs(&pairs);
    state.nums.best_runs = 2;
    state.baselined = true;
    state.record(it)
}

/// Iteration `n`: propose, check, replay, keep or not. Returns whether the variant was kept.
fn iteration(bench: &mut dyn Bench, state: &mut State<'_>, n: u32) -> Result<bool, ReplayError> {
    let agents = state.cfg.agents.len();
    let mut it = Iteration {
        n,
        variant_hash: String::new(),
        rationale: String::new(),
        train: vec![None; agents],
        holdout: vec![None; agents],
        kept: false,
        reason: String::new(),
    };
    let dir = state.out.join(format!("variant-{n:02}"));
    copy_variant(&state.best, &dir, state.storage)?;
    let best = state.log.best.clone();
    let evidence = state.evidence.clone();
    let proposal = match bench.propose(&best, &evidence, &dir) {
        Ok(p) => p,
        Err(e) => {
            // An optimizer that ran but failed may still have cost something: unknown.
            state.log.cost.unknown_turns += 1;
            it.reason = format!("optimizer: {e}");
            state.record(it)?;
            return if e.kind() == ReplayErrorKind::OptimizerWroteOutside { Err(e) } else { Ok(false) };
        }
    };
    let unknown_turns = usize::from(proposal.cost_usd.is_none());
    state.spend(CostTotal { known_usd: proposal.cost_usd.unwrap_or(0.0), unknown_turns })?;
    it.rationale.clone_from(&proposal.rationale);
    let files = match validate_variant(&proposal.variant, state.storage) {
        Ok(files) => files,
        Err(e) => {
            it.reason = format!("refused: {e}");
            state.record(it)?;
            return Ok(false);
        }
    };
    it.variant_hash = variant_hash(&files);
    if !state.seen.insert(it.variant_hash.clone()) {
        "skipped: the same as an earlier variant".clone_into(&mut it.reason);
        state.record(it)?;
        return Ok(false);
    }
    let mut trains = Vec::new();
    let mut holdouts = Vec::new();
    let cfg = state.cfg;
    'agents: for (i, agent) in cfg.agents.iter().enumerate() {
        for (range, holdout) in [(&cfg.setup.train, false), (&cfg.setup.holdout, true)] {
            let run = bench.replay(&proposal.variant, agent, range);
            state.spend(run.cost)?;
            match score(&run, &cfg.weights) {
                Ok(s) => {
                    let slot = if holdout { &mut it.holdout[i] } else { &mut it.train[i] };
                    *slot = Some(s.headline);
                    if holdout { holdouts.push(s) } else { trains.push(s) }
                }
                Err(reason) => {
                    let which = if holdout { "holdout" } else { "train" };
                    it.reason = format!("{} {which}: {reason}", agent.dir_name());
                    break 'agents;
                }
            }
        }
    }
    if !it.reason.is_empty() {
        state.record(it)?;
        return Ok(false);
    }
    // Pooled only now: `spend` saves the state, and a resume reuses this iteration's finished runs.
    for s in trains.iter().chain(&holdouts) {
        state.nums.noise.add_samples(&s.samples);
    }
    // The best's train headlines rest on `best_runs` replays each, the holdout floor on one.
    let best_runs = state.nums.best_runs;
    #[expect(clippy::cast_possible_truncation, reason = "a handful of agents")]
    let agents = cfg.agents.len() as u32;
    let margin = state.margin(best_runs, agents);
    let train: Vec<f32> = trains.iter().map(|s| s.headline).collect();
    let holdout: Vec<f32> = holdouts.iter().map(|s| s.headline).collect();
    let gain = mean(&train) - mean(&state.nums.best_train);
    let regressed = regression(state, &train, &holdout);
    it.kept = gain > margin && regressed.is_none();
    it.reason = match regressed {
        Some(why) => why,
        None if it.kept => format!("gain {gain:.3} over margin {margin:.3}"),
        None => format!("gain {gain:.3} not over margin {margin:.3}"),
    };
    if it.kept {
        state.nums.best_train = train;
        state.nums.best_runs = 1;
        state.best = files;
        state.log.best = proposal.variant;
    }
    let kept = it.kept;
    state.record(it)?;
    Ok(kept)
}

/// The first agent whose `train` or `holdout` headline falls below the best's by more than its
/// per-agent margin, and why.
fn regression(state: &State<'_>, train: &[f32], holdout: &[f32]) -> Option<String> {
    let n = &state.nums;
    let (train_margin, holdout_margin) = (state.margin(n.best_runs, 1), state.margin(1, 1));
    state.cfg.agents.iter().enumerate().find_map(|(i, agent)| {
        let name = agent.dir_name();
        let (train_floor, holdout_floor) = (n.best_train[i] - train_margin, n.holdout_floor[i] - holdout_margin);
        if train[i] < train_floor {
            Some(format!("{name} regresses on train ({:.3} < {train_floor:.3})", train[i]))
        } else if holdout[i] < holdout_floor {
            Some(format!("{name} regresses on holdout ({:.3} < {holdout_floor:.3})", holdout[i]))
        } else {
            None
        }
    })
}

/// The optimizer's prompt: its instructions, the folders it works with and their files.
///
/// Both lists are inlined: the optimizer's Read tool cannot list a folder.
#[must_use]
pub fn optimizer_prompt(variant: &Path, evidence: &Path, files: &[String], evidence_files: &[String]) -> String {
    let mut text = OPTIMIZER_PROMPT.to_owned();
    let _ = write!(text, "\n\nVariant folder (edit here only): {}\n", variant.display());
    let _ = writeln!(text, "Evidence folder (read only): {}\n", evidence.display());
    for (title, list) in [("Files of the variant:", files), ("Files of the evidence:", evidence_files)] {
        let _ = writeln!(text, "{title}");
        if list.is_empty() {
            let _ = writeln!(text, "- (none)");
        }
        for file in list {
            let _ = writeln!(text, "- {file}");
        }
    }
    text
}

#[cfg(test)]
#[path = "train_tests.rs"]
pub(crate) mod train_tests;
