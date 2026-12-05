use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_platform::storage::Storage;
use speculoos::prelude::*;
use time::OffsetDateTime;

use super::*;
use crate::{Judged, ReplayErrorKind, Scores, StepRange, Verdict};

fn storage() -> Storage {
    Storage::local().unwrap_or_else(|e| panic!("storage: {e}"))
}

fn tempdir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

fn step(id: u32, cost_usd: Option<f64>) -> StepRecord {
    StepRecord {
        id,
        skipped: false,
        manual_edit: false,
        substitutions: Vec::new(),
        shots: vec![SlideShot {
            slide: "s1".into(),
            file: "step-001/slides/01-s1.png".into(),
            sha256: "ab".into(),
            changed: true,
        }],
        answers: Vec::new(),
        cost_usd,
        tokens: Some(12),
        duration_ms: 40,
        warnings: vec!["usage-missing".into()],
        stop: StopReason::EndTurn,
        judged: None,
        error: None,
        checkpoint: Some("step-001/deck.oku-slides.pdf".into()),
        lint: None,
    }
}

fn record(steps: Vec<StepRecord>) -> RunRecord {
    RunRecord {
        meta: RunMeta {
            scenario: "smoke".into(),
            agent: AgentSpec { preset: "fake".into(), model: Some("m1".into()) },
            git_sha: Some("abc".into()),
            start_step: 1,
            base: Some(BaseRef { run: PathBuf::from("/runs/a/fake"), checkpoint_sha256: "cd".into() }),
            range: StepRange { first: 1, last: u32::MAX },
            started_at: OffsetDateTime::UNIX_EPOCH,
            judge_model: None,
            rubric_sha256: None,
            variant_sha256: None,
        },
        steps,
        final_judged: None,
    }
}

fn scenario(ids: &[u32]) -> Scenario {
    let dir = tempdir();
    let steps = ids.iter().map(|id| format!("[[steps]]\nid = {id}\nprompt = \"p{id}\"\n")).collect::<Vec<_>>().concat();
    fs::write(dir.path().join("scenario.toml"), format!("name = \"s\"\n{steps}"))
        .unwrap_or_else(|e| panic!("write: {e}"));
    Scenario::load(&storage(), &dir.path().join("scenario.toml")).unwrap_or_else(|e| panic!("load: {e}"))
}

fn load(dir: &Path) -> Result<RunRecord, ReplayError> {
    RunRecord::load(&storage(), dir)
}

#[test]
fn agent_spec_parse_with_and_without_model() {
    let bare = AgentSpec::parse("codex").unwrap_or_else(|e| panic!("{e}"));
    assert_that!(bare).is_equal_to(AgentSpec { preset: "codex".into(), model: None });
    let with = AgentSpec::parse("codex:o3").unwrap_or_else(|e| panic!("{e}"));
    assert_that!(with).is_equal_to(AgentSpec { preset: "codex".into(), model: Some("o3".into()) });
}

#[test]
fn agent_spec_parse_splits_at_first_colon() {
    let spec = AgentSpec::parse("a:b:c").unwrap_or_else(|e| panic!("{e}"));
    assert_that!(spec).is_equal_to(AgentSpec { preset: "a".into(), model: Some("b:c".into()) });
}

#[test]
fn agent_spec_parse_empty_part_is_refused() {
    for text in ["", ":o3", "codex:"] {
        let kind = AgentSpec::parse(text).map_err(|e| e.kind());
        assert_that!(kind).is_err_containing(ReplayErrorKind::BadAgent);
    }
}

#[test]
fn agent_spec_dir_name_includes_model() {
    let spec = AgentSpec { preset: "codex".into(), model: Some("o3".into()) };
    assert_that!(spec.dir_name()).is_equal_to("codex-o3".to_owned());
    let odd = AgentSpec { preset: "../x".into(), model: Some("a/b c".into()) };
    assert_that!(odd.dir_name()).is_equal_to("___x-a_b_c".to_owned());
}

#[test]
fn start_checkpoint_from_first_step_is_none() {
    assert_that!(start_checkpoint(&scenario(&[1, 2, 5]), 1)).is_none();
}

#[test]
fn start_checkpoint_with_gap_takes_greatest_below() {
    assert_that!(start_checkpoint(&scenario(&[1, 2, 5]), 5)).is_some().is_equal_to(2);
}

#[test]
fn checkpoint_for_names_the_step_folder() {
    let path = checkpoint_for(Path::new("/r"), 7);
    assert_that!(path).is_equal_to(PathBuf::from("/r/step-007/deck.oku-slides.pdf"));
}

#[test]
fn run_record_load_oversized_is_refused() {
    let dir = tempdir();
    let file = fs::File::create(dir.path().join(RUN_FILE)).unwrap_or_else(|e| panic!("create: {e}"));
    file.set_len(16 * 1024 * 1024 + 1).unwrap_or_else(|e| panic!("set_len: {e}"));
    assert_that!(load(dir.path()).map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn run_record_load_nan_is_refused() {
    let dir = tempdir();
    let json = serde_json::to_string(&record(vec![step(1, Some(0.5))])).unwrap_or_else(|e| panic!("json: {e}"));
    let nan = json.replace("\"cost_usd\":0.5", "\"cost_usd\":NaN");
    assert_that!(nan.contains("NaN")).is_true();
    fs::write(dir.path().join(RUN_FILE), nan).unwrap_or_else(|e| panic!("write: {e}"));
    assert_that!(load(dir.path()).map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn run_record_load_negative_cost_is_refused() {
    let dir = tempdir();
    let json = serde_json::to_string(&record(vec![step(1, Some(-1.0))])).unwrap_or_else(|e| panic!("json: {e}"));
    fs::write(dir.path().join(RUN_FILE), json).unwrap_or_else(|e| panic!("write: {e}"));
    assert_that!(load(dir.path()).map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn run_record_round_trips_through_storage() {
    let dir = tempdir();
    let mut original = record(vec![step(1, Some(0.25)), step(2, None)]);
    original.steps[1].stop = StopReason::Other("error".into());
    original.save(&storage(), dir.path()).unwrap_or_else(|e| panic!("save: {e}"));
    assert_that!(load(dir.path())).is_ok().is_equal_to(original);
}

#[test]
fn run_record_cost_counts_unknown_turns() {
    let mut skipped = step(3, None);
    skipped.skipped = true;
    let total = record(vec![step(1, Some(0.25)), step(2, None), skipped, step(4, Some(0.5))]).cost();
    assert_that!(total.known_usd).is_close_to(0.75, 1e-9);
    assert_that!(total.unknown_turns).is_equal_to(1);
}

#[test]
fn stop_reason_from_acp_maps_known_reasons() {
    assert_that!(StopReason::from_acp("end_turn")).is_equal_to(StopReason::EndTurn);
    assert_that!(StopReason::from_acp("cancelled")).is_equal_to(StopReason::Cancelled);
    assert_that!(StopReason::from_acp("refusal")).is_equal_to(StopReason::Refused);
    assert_that!(StopReason::from_acp("max_tokens")).is_equal_to(StopReason::Other("max_tokens".into()));
}

#[test]
fn write_json_unwritable_path_is_a_write_error() {
    let dir = tempdir();
    let blocker = dir.path().join("file");
    fs::write(&blocker, b"x").unwrap_or_else(|e| panic!("write: {e}"));
    let Err(err) = write_json(&storage(), &blocker.join("sub/run.json"), &serde_json::json!({})) else {
        panic!("a file is not a folder");
    };
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::Write);
    assert_that!(err.args()[0].1.as_str()).contains("sub");
}

#[test]
fn read_error_names_the_path() {
    let err = ReplayError::read(Path::new("/nope/x.png"), "gone");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::Read);
    assert_that!(err.args()).is_equal_to(vec![("path", "/nope/x.png".to_owned()), ("message", "gone".to_owned())]);
}

fn verdict(score: f32, cost_usd: Option<f64>) -> Judged {
    let scores = Scores {
        layout_richness: score,
        widget_craft: score,
        hierarchy_polish: score,
        defects: score,
        instruction_fidelity: score,
        fact_fidelity: score,
    };
    Judged::Verdict {
        samples: vec![Verdict { scores, per_slide: Vec::new(), summary: "ok".into() }],
        mean: scores,
        headline: score,
        spread: 0.0,
        cost_usd,
    }
}

fn save_and_load(record: &RunRecord) -> Result<RunRecord, ReplayError> {
    let dir = tempdir();
    let json = serde_json::to_string(record).unwrap_or_else(|e| panic!("json: {e}"));
    fs::write(dir.path().join(RUN_FILE), json).unwrap_or_else(|e| panic!("write: {e}"));
    load(dir.path())
}

#[test]
fn run_record_cost_counts_judge_costs() {
    let mut judged = step(1, Some(0.25));
    judged.judged = Some(verdict(4.0, Some(0.5)));
    let mut unknown_judge = step(2, Some(0.25));
    unknown_judge.judged = Some(verdict(4.0, None));
    let mut run = record(vec![judged, unknown_judge]);
    run.final_judged = Some(Judged::Unjudged { raw: String::new(), reason: "judge-timeout".into() });
    let total = run.cost();
    assert_that!(total.known_usd).is_close_to(1.0, 1e-9);
    assert_that!(total.unknown_turns).is_equal_to(2);
}

#[test]
fn run_record_load_without_judge_or_variant_meta_defaults_to_none() {
    let dir = tempdir();
    let mut value = serde_json::to_value(record(vec![step(1, None)])).unwrap_or_else(|e| panic!("json: {e}"));
    let meta = value["meta"].as_object_mut().unwrap_or_else(|| panic!("meta"));
    meta.remove("judge_model");
    meta.remove("rubric_sha256");
    meta.remove("variant_sha256");
    fs::write(dir.path().join(RUN_FILE), value.to_string()).unwrap_or_else(|e| panic!("write: {e}"));
    let loaded = load(dir.path()).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(loaded.meta.judge_model).is_none();
    assert_that!(loaded.meta.rubric_sha256).is_none();
    assert_that!(loaded.meta.variant_sha256).is_none();
}

#[test]
fn run_record_load_score_out_of_range_is_refused() {
    let mut judged = step(1, None);
    judged.judged = Some(verdict(7.0, None));
    let result = save_and_load(&record(vec![judged]));
    assert_that!(result.map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn run_record_load_final_judge_negative_cost_is_refused() {
    let mut run = record(vec![step(1, None)]);
    run.final_judged = Some(verdict(4.0, Some(-1.0)));
    assert_that!(save_and_load(&run).map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn run_record_load_shot_leaving_the_run_is_refused() {
    let mut escaping = step(1, None);
    escaping.shots[0].file = "../../secret.png".into();
    let result = save_and_load(&record(vec![escaping]));
    assert_that!(result.map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn run_record_load_judged_verdict_round_trips() {
    let mut judged = step(1, Some(0.25));
    judged.judged = Some(verdict(4.0, Some(0.5)));
    let mut run = record(vec![judged]);
    run.meta.judge_model = Some("opus".into());
    run.meta.rubric_sha256 = Some("ab".into());
    assert_that!(save_and_load(&run)).is_ok().is_equal_to(run);
}

#[test]
fn step_record_older_run_without_lint_reads_none() {
    let mut json = serde_json::to_value(step(1, None)).unwrap_or_else(|e| panic!("{e}"));
    json.as_object_mut().map(|o| o.remove("lint"));
    let read: StepRecord = serde_json::from_value(json).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(read.lint).is_none();
    assert_that!(read.lint_total()).is_none();
}

#[test]
fn step_record_lint_total_sums_every_rule() {
    let mut s = step(1, None);
    s.lint = Some([("overflow".to_owned(), 2), ("placeholder".to_owned(), 1), ("overlap".to_owned(), 0)].into());
    assert_that!(s.lint_total()).is_equal_to(Some(3));
}
