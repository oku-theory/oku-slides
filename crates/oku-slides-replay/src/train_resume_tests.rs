use std::fs;
use std::path::{Path, PathBuf};

use speculoos::prelude::*;

use super::*;
use crate::ReplayErrorKind;
use crate::run::{BaseRef, CostTotal};
use crate::train::train_tests::{
    Dirs, HOLDOUT, Plan, Script, TRAIN, config, dirs, failed, ok, record, saved, setup, storage, verdict,
};
use crate::train::{Bench, Proposal, RangeRun, TrainConfig, train};

/// A finished run of the start variant over `range`, judged `headline`, made with [`setup`].
fn finished(range: StepRange, headline: f32) -> RunRecord {
    let s = setup();
    let mut r = record(Some(verdict(headline, 0.0, Some(0.25))));
    r.meta.range = range;
    r.meta.judge_model = Some(s.judge_model);
    r.meta.rubric_sha256 = Some(s.rubric_sha256);
    r.meta.variant_sha256 = Some(s.variant_sha256);
    let base = if range == HOLDOUT { s.holdout_base } else { s.train_base };
    r.meta.base = base.map(|checkpoint_sha256| BaseRef { run: PathBuf::from("base"), checkpoint_sha256 });
    r
}

fn pool(records: Vec<RunRecord>) -> Vec<(PathBuf, RunRecord)> {
    records.into_iter().enumerate().map(|(i, r)| (PathBuf::from(format!("runs/{:03}/a", i + 1)), r)).collect()
}

fn resume(script: &mut Script, cfg: &TrainConfig, d: &Dirs, runs: Vec<RunRecord>) -> Result<TrainLog, ReplayError> {
    let r = Resume { log: saved(d), runs: pool(runs) };
    train(script, cfg, &d.start, &d.out, &storage(), Some(r))
}

/// The kind and Fluent arguments of a refusal.
fn refusal(e: &ReplayError) -> (ReplayErrorKind, Vec<(&'static str, String)>) {
    (e.kind(), e.args())
}

/// A `TrainNotResumable` refusal for `reason`, naming `path` if given.
fn not_resumable(reason: &str, path: Option<&Path>) -> (ReplayErrorKind, Vec<(&'static str, String)>) {
    let path = path.map(|p| ("path", p.display().to_string()));
    (ReplayErrorKind::TrainNotResumable, [("reason", reason.to_owned())].into_iter().chain(path).collect())
}

/// Trains once with a baseline whose holdout replay fails.
fn failed_baseline(d: &Dirs) {
    let mut first = Script::new(vec![ok(3.0), ok(3.0), failed("judge died")], vec![]);
    let got = train(&mut first, &config(&["a"], 0), &d.start, &d.out, &storage(), None).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayErrorKind::BaselineFailed);
}

#[test]
fn resume_after_failed_baseline_reuses_finished_runs_and_replays_the_rest() {
    let d = dirs();
    failed_baseline(&d);
    let mut script = Script::new(vec![ok(3.0)], vec![]);
    let runs = vec![finished(TRAIN, 3.0), finished(TRAIN, 3.5)];
    let log = resume(&mut script, &config(&["a"], 0), &d, runs).unwrap_or_else(|e| panic!("{e}"));
    let ranges: Vec<_> = script.calls.iter().map(|c| c.2).collect();
    assert_that!(ranges).is_equal_to(vec![HOLDOUT]);
    assert_that!(log.resumes.len()).is_equal_to(1);
    assert_that!(log.resumes[0].reused).is_equal_to(vec![PathBuf::from("runs/001/a"), PathBuf::from("runs/002/a")]);
    assert_that!(log.resumes[0].dropped.len()).is_equal_to(1);
    assert_that!(log.resumes[0].restored).is_equal_to(0);
    assert_that!(log.iterations[0].kept).is_true();
    assert_that!(log.iterations[0].train[0]).is_equal_to(Some(3.25));
}

#[test]
fn resume_cost_counts_what_was_already_spent() {
    let d = dirs();
    failed_baseline(&d);
    let mut script = Script::new(vec![ok(3.0)], vec![]);
    let runs = vec![finished(TRAIN, 3.0), finished(TRAIN, 3.0)];
    let log = resume(&mut script, &config(&["a"], 0), &d, runs).unwrap_or_else(|e| panic!("{e}"));
    // 1.5 + 1.5 + 0.5 before; the holdout replay adds 1.5; reused runs add nothing.
    assert_that!(log.cost.known_usd).is_close_to(5.0, 1e-9);
    assert_that!(saved(&d).cost.known_usd).is_close_to(5.0, 1e-9);
}

#[test]
fn resume_replays_failed_unjudged_and_mismatched_runs() {
    let d = dirs();
    failed_baseline(&d);
    let mut step_failed = finished(TRAIN, 3.0);
    step_failed.steps[0].error = Some("agent died".into());
    let mut unjudged = finished(TRAIN, 3.0);
    unjudged.final_judged = None;
    let mut other_judge = finished(TRAIN, 3.0);
    other_judge.meta.judge_model = Some("other".into());
    let mut other_base = finished(HOLDOUT, 3.0);
    other_base.meta.base = None;
    let mut other_variant = finished(HOLDOUT, 3.0);
    other_variant.meta.variant_sha256 = Some("other".into());
    let runs = vec![step_failed, unjudged, other_judge, other_base, other_variant];
    let mut script = Script::new(vec![ok(3.0), ok(3.0), ok(3.0)], vec![]);
    let log = resume(&mut script, &config(&["a"], 0), &d, runs).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(script.calls.len()).is_equal_to(3);
    assert_that!(log.resumes[0].reused.is_empty()).is_true();
}

#[test]
fn resume_restores_iterations_and_sets_aside_the_interrupted_one() {
    let d = dirs();
    let mut first =
        Script::new(vec![ok(3.0), ok(3.0), ok(3.0), ok(4.0), ok(3.0)], vec![Plan::Write("One.\n", Some(0.5))]);
    let cfg = config(&["a"], 1);
    train(&mut first, &cfg, &d.start, &d.out, &storage(), None).unwrap_or_else(|e| panic!("{e}"));
    // An iteration 2 that was interrupted after its optimizer wrote a variant.
    fs::create_dir_all(d.out.join("variant-02/instructions")).unwrap_or_else(|e| panic!("mkdir: {e}"));
    let mut script = Script::new(vec![ok(5.0), ok(3.0)], vec![Plan::Write("Two.\n", Some(0.5))]);
    let log = resume(&mut script, &config(&["a"], 2), &d, Vec::new()).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(log.iterations.iter().map(|i| i.kept).collect::<Vec<_>>()).is_equal_to(vec![true, true, true]);
    assert_that!(script.calls.len()).is_equal_to(2);
    assert_that!(script.evidence[0]).is_equal_to(vec![d.out.join("iteration-01.md")]);
    assert_that!(log.resumes[0].restored).is_equal_to(2);
    assert_that!(log.resumes[0].set_aside).is_equal_to(vec![d.out.join("variant-02-interrupted-1")]);
    assert_that!(log.best).is_equal_to(d.out.join("variant-02"));
    assert_that!(d.out.join("variant-02-interrupted-1").is_dir()).is_true();
}

#[test]
fn resume_with_a_different_setup_is_refused() {
    let d = dirs();
    failed_baseline(&d);
    let mut cfg = config(&["a"], 0);
    cfg.setup.judge_model = "other".into();
    let mut script = Script::default();
    let got = resume(&mut script, &cfg, &d, Vec::new()).map_err(|e| refusal(&e));
    assert_that!(got).is_err_containing(not_resumable("judge-differs", None));
    assert_that!(script.calls.len()).is_equal_to(0);
}

#[test]
fn resume_with_other_agents_is_refused() {
    let d = dirs();
    failed_baseline(&d);
    let mut script = Script::default();
    let got = resume(&mut script, &config(&["b"], 0), &d, Vec::new()).map_err(|e| refusal(&e));
    assert_that!(got).is_err_containing(not_resumable("agents-differ", None));
}

#[test]
fn resume_of_a_log_without_setup_is_refused() {
    let d = dirs();
    failed_baseline(&d);
    let mut log = saved(&d);
    log.setup = None;
    let mut script = Script::default();
    let r = Resume { log, runs: Vec::new() };
    let got = train(&mut script, &config(&["a"], 0), &d.start, &d.out, &storage(), Some(r)).map_err(|e| refusal(&e));
    assert_that!(got).is_err_containing(not_resumable("no-setup", None));
}

#[test]
fn resume_of_a_log_of_an_older_format_is_refused() {
    let d = dirs();
    failed_baseline(&d);
    // Written before the format was recorded: its scores are not this version's.
    let path = d.out.join(crate::TRAIN_FILE);
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("read: {e}"));
    let mut json: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("json: {e}"));
    json.as_object_mut().and_then(|o| o.remove("format")).unwrap_or_else(|| panic!("no format"));
    fs::write(&path, json.to_string()).unwrap_or_else(|e| panic!("write: {e}"));
    let got = TrainLog::load(&storage(), &d.out).map_err(|e| refusal(&e));
    assert_that!(got).is_err_containing(not_resumable("older-format", None));
}

#[test]
fn resume_with_a_changed_best_variant_is_refused() {
    let d = dirs();
    let mut first = Script::new(vec![ok(3.0), ok(3.0), ok(3.0)], vec![]);
    train(&mut first, &config(&["a"], 0), &d.start, &d.out, &storage(), None).unwrap_or_else(|e| panic!("{e}"));
    fs::write(d.out.join("variant-00/instructions/design.md"), "Edited.\n").unwrap_or_else(|e| panic!("write: {e}"));
    let mut script = Script::default();
    let got = resume(&mut script, &config(&["a"], 1), &d, Vec::new()).map_err(|e| refusal(&e));
    assert_that!(got).is_err_containing(not_resumable("best-variant-changed", Some(&d.out.join("variant-00"))));
}

#[test]
fn resume_with_a_missing_iteration_note_is_refused() {
    let d = dirs();
    let mut first =
        Script::new(vec![ok(3.0), ok(3.0), ok(3.0), ok(4.0), ok(3.0)], vec![Plan::Write("One.\n", Some(0.5))]);
    train(&mut first, &config(&["a"], 1), &d.start, &d.out, &storage(), None).unwrap_or_else(|e| panic!("{e}"));
    let note = d.out.join("iteration-01.md");
    fs::remove_file(&note).unwrap_or_else(|e| panic!("remove: {e}"));
    let mut script = Script::default();
    let got = resume(&mut script, &config(&["a"], 2), &d, Vec::new()).map_err(|e| refusal(&e));
    assert_that!(got).is_err_containing(not_resumable("note-missing", Some(&note)));
}

#[test]
fn setup_differs_names_the_first_differing_field() {
    let saved = config(&["a"], 0).setup;
    let mut other = saved.clone();
    other.holdout_base = Some("b".into());
    other.packs_updated = !saved.packs_updated;
    assert_that!(other.differs(&saved)).is_equal_to(Some(SetupField::PinsFrozen));
    let mut adopted = saved.clone();
    adopted.packs_updated = true;
    let mut frozen = adopted.clone();
    frozen.packs_updated = false;
    assert_that!(frozen.differs(&adopted)).is_equal_to(Some(SetupField::PinsAdopted));
    assert_that!(saved.differs(&saved)).is_none();
}

/// A bench that reads the saved cost and judge degrees of freedom before each replay.
struct Spy<'a> {
    inner: Script,
    out: &'a Path,
    costs: Vec<f64>,
    dfs: Vec<Option<u32>>,
}

impl Bench for Spy<'_> {
    fn replay(&mut self, variant: &Path, agent: &crate::run::AgentSpec, range: &StepRange) -> RangeRun {
        let log = TrainLog::load(&storage(), self.out).unwrap_or_else(|e| panic!("{e}"));
        self.costs.push(log.cost.known_usd);
        self.dfs.push(log.state.map(|s| s.noise.judge_df));
        self.inner.replay(variant, agent, range)
    }

    fn propose(&mut self, best: &Path, evidence: &[PathBuf], out: &Path) -> Result<Proposal, ReplayError> {
        self.inner.propose(best, evidence, out)
    }
}

#[test]
fn train_saves_its_cost_after_every_replay() {
    let d = dirs();
    let inner = Script::new(vec![ok(3.0), ok(3.0), ok(3.0)], vec![]);
    let mut spy = Spy { inner, out: &d.out, costs: Vec::new(), dfs: Vec::new() };
    train(&mut spy, &config(&["a"], 0), &d.start, &d.out, &storage(), None).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(spy.costs).is_equal_to(vec![0.0, 1.5, 3.0]);
    assert_that!(saved(&d).cost).is_equal_to(CostTotal { known_usd: 4.5, unknown_turns: 0 });
}

#[test]
fn train_saves_no_judge_noise_of_an_unfinished_iteration() {
    let d = dirs();
    // Saved mid-iteration, the train run's samples would be pooled again when a resume reuses it.
    let inner = Script::new(vec![ok(3.0); 10], vec![Plan::Write("v1", Some(0.0))]);
    let mut spy = Spy { inner, out: &d.out, costs: Vec::new(), dfs: Vec::new() };
    train(&mut spy, &config(&["a", "b"], 1), &d.start, &d.out, &storage(), None).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(spy.dfs).is_equal_to([vec![None; 6], vec![Some(6); 4]].concat());
    assert_that!(saved(&d).state.map(|s| s.noise.judge_df)).is_equal_to(Some(10));
}
