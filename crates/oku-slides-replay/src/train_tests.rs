use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_platform::storage::Storage;
use speculoos::prelude::*;
use time::OffsetDateTime;

use super::*;
use crate::run::{AgentSpec, RunMeta, StepRecord, StopReason};
use crate::scores::{Judged, Scores, Verdict, Weights};
use crate::{ReplayError, ReplayErrorKind, StepRange};
use oku_slides_platform::config::Target;

pub(crate) const TRAIN: StepRange = StepRange { first: 2, last: 2 };
pub(crate) const HOLDOUT: StepRange = StepRange { first: 3, last: 3 };

pub(crate) fn tempdir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

pub(crate) fn storage() -> Storage {
    Storage::local().unwrap_or_else(|e| panic!("storage: {e}"))
}

pub(crate) fn agent(name: &str) -> AgentSpec {
    AgentSpec::single(Target::new(name, None))
}

/// The setup of a training from the start variant of [`dirs`].
pub(crate) fn setup() -> TrainSetup {
    let d = dirs();
    let files = validate_variant(&d.start, &storage()).unwrap_or_else(|e| panic!("{e}"));
    TrainSetup {
        scenario: "s".into(),
        train: TRAIN,
        holdout: HOLDOUT,
        variant_sha256: variant_hash(&files),
        judge_model: "judge".into(),
        judge_samples: 1,
        final_judge_samples: 2,
        rubric_sha256: "rubric".into(),
        packs_updated: false,
        train_base: None,
        holdout_base: Some("base".into()),
    }
}

pub(crate) fn config(agents: &[&str], iterations: u32) -> TrainConfig {
    TrainConfig {
        setup: setup(),
        agents: agents.iter().map(|a| agent(a)).collect(),
        iterations,
        max_cost_usd: 100.0,
        patience: 3,
        min_margin: 0.1,
        z: 1.645,
        weights: Weights::default(),
        allow_unknown_cost: false,
    }
}

/// A record whose one step cost 1 USD, judged for 0.25 USD, and whose final pass `final_judged`.
pub(crate) fn record(final_judged: Option<Judged>) -> RunRecord {
    let step_verdict = verdict(3.0, 0.0, Some(0.25));
    RunRecord {
        meta: RunMeta {
            scenario: "s".into(),
            agent: agent("a"),
            git_sha: None,
            start_step: 2,
            base: None,
            range: TRAIN,
            started_at: OffsetDateTime::UNIX_EPOCH,
            judge_model: None,
            rubric_sha256: None,
            variant_sha256: None,
            packs_updated: false,
            adopted: Vec::new(),
            fulfilment_judge: None,
        },
        steps: vec![StepRecord {
            id: 2,
            skipped: false,
            manual_edit: false,
            substitutions: Vec::new(),
            shots: Vec::new(),
            answers: Vec::new(),
            cost_usd: Some(1.0),
            tokens: None,
            duration_ms: 0,
            warnings: Vec::new(),
            stop: StopReason::EndTurn,
            judged: Some(step_verdict),
            error: None,
            checkpoint: None,
            route: None,
            agent: None,
            model: None,
            lint: None,
            lint_blocking: None,
            cache: None,
            fulfilment: None,
        }],
        final_judged,
    }
}

/// Two samples scoring `headline ∓ spread / 2` on every criterion, whatever the weights.
pub(crate) fn verdict(headline: f32, spread: f32, cost_usd: Option<f64>) -> Judged {
    let sample =
        |v: f32| Verdict { scores: Scores::from_values([v; 6]), per_slide: Vec::new(), summary: String::new() };
    Judged::Verdict {
        samples: vec![sample(headline - spread / 2.0), sample(headline + spread / 2.0)],
        mean: Scores::from_values([headline; 6]),
        headline,
        spread,
        cost_usd,
    }
}

pub(crate) fn range_of(record: RunRecord) -> RangeRun {
    RangeRun { cost: record.cost(), record: Some(record), error: None }
}

/// A run judged `headline` with no spread: costs 1.5 USD (turn, step judge, final judge).
pub(crate) fn ok(headline: f32) -> RangeRun {
    spread(headline, 0.0)
}

pub(crate) fn spread(headline: f32, spread: f32) -> RangeRun {
    range_of(record(Some(verdict(headline, spread, Some(0.25)))))
}

pub(crate) fn unjudged(reason: &str) -> RangeRun {
    range_of(record(Some(Judged::Unjudged { raw: String::new(), reason: reason.into() })))
}

pub(crate) fn failed(error: &str) -> RangeRun {
    RangeRun { record: None, cost: CostTotal { known_usd: 0.5, unknown_turns: 0 }, error: Some(error.into()) }
}

/// What the scripted optimizer does at one call.
pub(crate) enum Plan {
    /// Writes `text` into `instructions/design.md` of the new variant, at `cost`.
    Write(&'static str, Option<f64>),
    /// Leaves a stray file in the new variant.
    Stray,
    /// Fails with this error.
    Fail(ReplayError),
}

#[derive(Default)]
pub(crate) struct Script {
    pub(crate) replays: VecDeque<RangeRun>,
    pub(crate) plans: VecDeque<Plan>,
    pub(crate) calls: Vec<(PathBuf, AgentSpec, StepRange)>,
    pub(crate) evidence: Vec<Vec<PathBuf>>,
}

impl Script {
    pub(crate) fn new(replays: Vec<RangeRun>, plans: Vec<Plan>) -> Self {
        Self { replays: replays.into(), plans: plans.into(), ..Self::default() }
    }
}

impl Bench for Script {
    fn replay(&mut self, variant: &Path, agent: &AgentSpec, range: &StepRange) -> RangeRun {
        self.calls.push((variant.to_path_buf(), agent.clone(), *range));
        self.replays.pop_front().unwrap_or_else(|| panic!("unscripted replay {} {range:?}", agent.dir_name()))
    }

    fn propose(&mut self, _best: &Path, evidence: &[PathBuf], out: &Path) -> Result<Proposal, ReplayError> {
        self.evidence.push(evidence.to_vec());
        let plan = self.plans.pop_front().unwrap_or_else(|| panic!("unscripted proposal"));
        let cost_usd = match plan {
            Plan::Write(text, cost) => {
                fs::write(out.join("instructions/design.md"), text).unwrap_or_else(|e| panic!("write: {e}"));
                cost
            }
            Plan::Stray => {
                fs::write(out.join("stray.txt"), "x").unwrap_or_else(|e| panic!("write: {e}"));
                Some(0.0)
            }
            Plan::Fail(e) => return Err(e),
        };
        Ok(Proposal { variant: out.to_path_buf(), rationale: format!("try {}", self.evidence.len()), cost_usd })
    }
}

/// A start variant and an output folder.
pub(crate) struct Dirs {
    _root: tempfile::TempDir,
    pub(crate) start: PathBuf,
    pub(crate) out: PathBuf,
}

pub(crate) fn dirs() -> Dirs {
    let root = tempdir();
    let start = root.path().join("start");
    fs::create_dir_all(start.join("instructions")).unwrap_or_else(|e| panic!("mkdir: {e}"));
    fs::write(start.join("instructions/design.md"), "Start.\n").unwrap_or_else(|e| panic!("write: {e}"));
    let out = root.path().join("train");
    fs::create_dir_all(&out).unwrap_or_else(|e| panic!("mkdir: {e}"));
    Dirs { start, out, _root: root }
}

pub(crate) fn run_train(script: &mut Script, cfg: &TrainConfig, d: &Dirs) -> Result<TrainLog, ReplayError> {
    train(script, cfg, &d.start, &d.out, &storage(), None)
}

pub(crate) fn trained(script: &mut Script, cfg: &TrainConfig, d: &Dirs) -> TrainLog {
    run_train(script, cfg, d).unwrap_or_else(|e| panic!("{e}"))
}

pub(crate) fn saved(d: &Dirs) -> TrainLog {
    TrainLog::load(&storage(), &d.out).unwrap_or_else(|e| panic!("{e}"))
}

pub(crate) fn kept(log: &TrainLog) -> Vec<bool> {
    log.iterations.iter().map(|i| i.kept).collect()
}

#[test]
fn train_baseline_sets_bests() {
    let d = dirs();
    let mut script = Script::new(vec![ok(3.0), ok(3.2), ok(3.5)], vec![]);
    let log = trained(&mut script, &config(&["a"], 0), &d);
    let ranges: Vec<StepRange> = script.calls.iter().map(|c| c.2).collect();
    assert_that!(ranges).is_equal_to(vec![TRAIN, TRAIN, HOLDOUT]);
    let base = &log.iterations[0];
    assert_that!(base.n).is_equal_to(0);
    assert_that!(base.train[0].map(|h| (h - 3.1).abs() < 1e-5)).is_equal_to(Some(true));
    assert_that!(base.holdout.clone()).is_equal_to(vec![Some(3.5)]);
    assert_that!(log.best.clone()).is_equal_to(d.out.join("variant-00"));
    assert_that!(script.calls[0].0.clone()).is_equal_to(d.out.join("variant-00"));
}

#[test]
fn train_margin_uses_baseline_replay_noise() {
    let d = dirs();
    // Baseline 3.0 and 3.4: best 3.2, replay variance 0.08, margin 1.645 · √(0.08 · 1.5) ≈ 0.57.
    let mut script = Script::new(vec![ok(3.0), ok(3.4), ok(3.0), ok(3.5), ok(3.0)], vec![Plan::Write("v1", Some(0.0))]);
    let log = trained(&mut script, &config(&["a"], 1), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, false]);
}

#[test]
fn train_holdout_floor_does_not_drift_after_kept_variant() {
    let d = dirs();
    // margin 0.1, floor 3.0: 2.91 (floor - 0.9 margin) passes, then 2.85 (floor - 1.5 margin)
    // fails, although it is within the margin of the kept variant's 2.91.
    let replays = vec![ok(3.0), ok(3.0), ok(3.0), ok(3.5), ok(2.91), ok(4.0), ok(2.85)];
    let plans = vec![Plan::Write("v1", Some(0.0)), Plan::Write("v2", Some(0.0))];
    let mut script = Script::new(replays, plans);
    let log = trained(&mut script, &config(&["a"], 2), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, true, false]);
    assert_that!(log.best.clone()).is_equal_to(d.out.join("variant-01"));
}

#[test]
fn train_cost_includes_judge_and_optimizer() {
    let d = dirs();
    let mut script = Script::new(vec![ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0)], vec![Plan::Write("v1", Some(0.2))]);
    let log = trained(&mut script, &config(&["a"], 1), &d);
    // Five runs of 1.5 USD (turn 1, step judge 0.25, final judge 0.25) and the optimizer's 0.2.
    assert_that!((log.cost.known_usd - 7.7).abs() < 1e-9).is_true();
    assert_that!(log.cost.unknown_turns).is_equal_to(0);
}

#[test]
fn train_unknown_optimizer_cost_counts_as_unknown_turn() {
    let d = dirs();
    let mut script = Script::new(vec![ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0)], vec![Plan::Write("v1", None)]);
    let cfg = TrainConfig { allow_unknown_cost: true, ..config(&["a"], 1) };
    let log = trained(&mut script, &cfg, &d);
    assert_that!(log.cost.unknown_turns).is_equal_to(1);
}

#[test]
fn train_optimizer_wrote_outside_stops_best_unchanged() {
    let d = dirs();
    let outside = ReplayError::optimizer_wrote_outside(Path::new("/elsewhere"));
    let mut script = Script::new(vec![ok(3.0), ok(3.0), ok(3.0)], vec![Plan::Fail(outside)]);
    let got = run_train(&mut script, &config(&["a"], 3), &d).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayErrorKind::OptimizerWroteOutside);
    let log = saved(&d);
    assert_that!(log.best.clone()).is_equal_to(d.out.join("variant-00"));
    assert_that!(kept(&log)).is_equal_to(vec![true, false]);
    assert_that!(script.calls.len()).is_equal_to(3);
}

#[test]
fn train_judge_timeout_reason_is_logged() {
    let d = dirs();
    let replays = vec![ok(3.0), ok(3.0), ok(3.0), unjudged("judge-timeout")];
    let mut script = Script::new(replays, vec![Plan::Write("v1", Some(0.0))]);
    let log = trained(&mut script, &config(&["a"], 1), &d);
    assert_that!(log.iterations[1].reason.as_str()).contains("judge-timeout");
    assert_that!(log.iterations[1].kept).is_false();
}

#[test]
fn train_config_negative_or_nan_max_cost_is_refused() {
    for max_cost_usd in [-1.0, f64::NAN, f64::INFINITY] {
        let cfg = TrainConfig { max_cost_usd, ..config(&["a"], 1) };
        assert_that!(cfg.validate().map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::BadTrainConfig);
        let d = dirs();
        let mut script = Script::default();
        let got = run_train(&mut script, &cfg, &d).map_err(|e| e.kind());
        assert_that!(got).is_err_containing(ReplayErrorKind::BadTrainConfig);
        assert_that!(script.calls.len()).is_equal_to(0);
    }
}

#[test]
fn train_config_no_agent_is_refused() {
    let cfg = TrainConfig { agents: Vec::new(), ..config(&["a"], 1) };
    assert_that!(cfg.validate().map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::BadTrainConfig);
}

#[test]
fn train_keeps_variant_beating_margin() {
    let d = dirs();
    let mut script = Script::new(vec![ok(3.0), ok(3.0), ok(3.0), ok(3.2), ok(3.0)], vec![Plan::Write("v1", Some(0.0))]);
    let log = trained(&mut script, &config(&["a"], 1), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, true]);
    assert_that!(log.best.clone()).is_equal_to(d.out.join("variant-01"));
    assert_that!(script.calls[3].0.clone()).is_equal_to(d.out.join("variant-01"));
}

#[test]
fn train_rejects_gain_equal_to_margin() {
    let d = dirs();
    let mut script =
        Script::new(vec![ok(3.0), ok(3.0), ok(3.0), ok(3.25), ok(3.0)], vec![Plan::Write("v1", Some(0.0))]);
    let cfg = TrainConfig { min_margin: 0.25, ..config(&["a"], 1) };
    let log = trained(&mut script, &cfg, &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, false]);
}

#[test]
fn train_margin_uses_judge_noise_of_the_samples() {
    let d = dirs();
    // Samples 2.8 and 3.8: pooled sample variance 0.5 / 5, over 2 samples 0.05; margin ≈ 0.45.
    let replays = vec![ok(3.0), ok(3.0), ok(3.0), spread(3.3, 1.0), ok(3.0)];
    let mut script = Script::new(replays, vec![Plan::Write("v1", Some(0.0))]);
    let log = trained(&mut script, &config(&["a"], 1), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, false]);
}

#[test]
fn train_keeps_gain_above_standard_error_though_below_largest_spread() {
    let d = dirs();
    // Two ranges' samples 0.4 apart: the old margin (largest spread) was 0.4. Pooled over the five
    // ranges, the judge variance of a mean is 0.016 and the margin 1.645 · √(0.016 · 1.5) ≈ 0.25.
    let replays = vec![spread(3.0, 0.4), ok(3.0), spread(3.0, 0.4), ok(3.3), ok(3.0)];
    let mut script = Script::new(replays, vec![Plan::Write("v1", Some(0.0))]);
    let log = trained(&mut script, &config(&["a"], 1), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, true]);
}

#[test]
fn train_regression_margin_is_per_agent_wider_than_the_gain_margin() {
    let d = dirs();
    // Replay variance 0.02 per agent: gain margin over two agents 1.645 · √(0.02 · 1.5 / 2) ≈ 0.20,
    // train regression margin of one agent ≈ 0.28. Agent b drops 0.25: within its own noise.
    let baseline = vec![ok(3.0), ok(3.2), ok(3.0), ok(3.0), ok(3.2), ok(3.0)];
    let iteration = vec![ok(3.9), ok(3.0), ok(2.85), ok(3.0)];
    let mut script = Script::new([baseline, iteration].concat(), vec![Plan::Write("v1", Some(0.0))]);
    let log = trained(&mut script, &config(&["a", "b"], 1), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, true]);
}

#[test]
fn train_config_one_final_judge_sample_is_refused() {
    let mut cfg = config(&["a"], 1);
    cfg.setup.final_judge_samples = 1;
    assert_that!(cfg.validate().map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::BadTrainConfig);
}

#[test]
fn train_config_zero_z_is_refused() {
    let cfg = TrainConfig { z: 0.0, ..config(&["a"], 1) };
    assert_that!(cfg.validate().map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::BadTrainConfig);
}

#[test]
fn train_rejects_when_one_agent_regresses_on_holdout() {
    let d = dirs();
    let baseline = vec![ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0)];
    let iteration = vec![ok(3.5), ok(3.0), ok(3.5), ok(2.5)];
    let mut script = Script::new([baseline, iteration].concat(), vec![Plan::Write("v1", Some(0.0))]);
    let log = trained(&mut script, &config(&["a", "b"], 1), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, false]);
    assert_that!(log.iterations[1].holdout.clone()).is_equal_to(vec![Some(3.0), Some(2.5)]);
}

#[test]
fn train_failed_replay_rejects_and_feeds_evidence() {
    let d = dirs();
    let replays = vec![ok(3.0), ok(3.0), ok(3.0), failed("the agent crashed"), ok(3.0), ok(3.0)];
    let plans = vec![Plan::Write("v1", Some(0.0)), Plan::Write("v2", Some(0.0))];
    let mut script = Script::new(replays, plans);
    let log = trained(&mut script, &config(&["a"], 2), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, false, false]);
    assert_that!(log.iterations[1].reason.as_str()).contains("the agent crashed");
    let notes: String = script.evidence[1]
        .iter()
        .map(|p| fs::read_to_string(p).unwrap_or_else(|e| panic!("read {}: {e}", p.display())))
        .collect();
    assert_that!(notes.as_str()).contains("the agent crashed");
}

#[test]
fn train_refused_layout_rejects_and_continues() {
    let d = dirs();
    let replays = vec![ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0)];
    let mut script = Script::new(replays, vec![Plan::Stray, Plan::Write("v2", Some(0.0))]);
    let log = trained(&mut script, &config(&["a"], 2), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, false, false]);
    assert_that!(log.iterations[1].reason.as_str()).contains("stray.txt");
    assert_that!(script.calls.len()).is_equal_to(5);
}

#[test]
fn train_duplicate_variant_is_skipped_without_replay() {
    let d = dirs();
    let replays = vec![ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0)];
    let mut script = Script::new(replays, vec![Plan::Write("same", Some(0.0)), Plan::Write("same", Some(0.0))]);
    let log = trained(&mut script, &config(&["a"], 2), &d);
    assert_that!(kept(&log)).is_equal_to(vec![true, false, false]);
    assert_that!(script.calls.len()).is_equal_to(5);
    assert_that!(log.iterations[2].variant_hash.clone()).is_equal_to(log.iterations[1].variant_hash.clone());
}

#[test]
fn train_stops_on_cost_cap_before_next_iteration() {
    let d = dirs();
    // The baseline costs 4.5 USD: no iteration starts under a 4 USD cap.
    let mut script = Script::new(vec![ok(3.0), ok(3.0), ok(3.0)], vec![]);
    let cfg = TrainConfig { max_cost_usd: 4.0, ..config(&["a"], 5) };
    let log = trained(&mut script, &cfg, &d);
    assert_that!(log.iterations.len()).is_equal_to(1);
    assert_that!(script.evidence.len()).is_equal_to(0);
}

#[test]
fn train_unknown_cost_stops_without_flag() {
    let d = dirs();
    let unknown = range_of(record(Some(verdict(3.0, 0.0, None))));
    let mut script = Script::new(vec![unknown, ok(3.0), ok(3.0)], vec![]);
    let got = run_train(&mut script, &config(&["a"], 3), &d).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayErrorKind::UnknownCost);
    assert_that!(script.evidence.len()).is_equal_to(0);
    assert_that!(saved(&d).iterations.len()).is_equal_to(1);
}

#[test]
fn train_stops_after_patience() {
    let d = dirs();
    let replays = vec![ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0), ok(3.0)];
    let plans = vec![Plan::Write("v1", Some(0.0)), Plan::Write("v2", Some(0.0))];
    let mut script = Script::new(replays, plans);
    let cfg = TrainConfig { patience: 2, ..config(&["a"], 8) };
    let log = trained(&mut script, &cfg, &d);
    assert_that!(log.iterations.len()).is_equal_to(3);
}

#[test]
fn train_failed_baseline_stops() {
    let d = dirs();
    let mut script = Script::new(vec![ok(3.0), failed("no checkpoint"), ok(3.0)], vec![]);
    let got = run_train(&mut script, &config(&["a"], 3), &d).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayErrorKind::BaselineFailed);
    assert_that!(script.evidence.len()).is_equal_to(0);
}

#[test]
fn train_invalid_start_variant_is_refused() {
    let d = dirs();
    fs::write(d.start.join("stray.txt"), "x").unwrap_or_else(|e| panic!("write: {e}"));
    let mut script = Script::default();
    let got = run_train(&mut script, &config(&["a"], 1), &d).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayErrorKind::VariantLayout);
    assert_that!(script.calls.len()).is_equal_to(0);
}

#[test]
fn optimizer_prompt_with_evidence_files_lists_them_after_the_variant_files() {
    let variant = Path::new("/out/variant-01");
    let evidence = Path::new("/out/evidence-01");
    let files = ["instructions/agent.md".to_owned()];
    let found = ["iteration-00.md".to_owned(), "claude-run.json".to_owned()];

    let prompt = optimizer_prompt(variant, evidence, &files, &found);

    assert_that!(prompt).ends_with(
        "Files of the variant:\n- instructions/agent.md\nFiles of the evidence:\n- iteration-00.md\n- claude-run.json\n",
    );
}

#[test]
fn optimizer_prompt_without_evidence_files_says_none() {
    let files = ["instructions/agent.md".to_owned()];

    let prompt = optimizer_prompt(Path::new("/out/variant-01"), Path::new("/out/evidence-01"), &files, &[]);

    assert_that!(prompt).ends_with("Files of the evidence:\n- (none)\n");
}
