use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_core::{FulfilmentFailure, FulfilmentOutcome, UsageRoute};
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
        route: None,
        agent: None,
        model: None,
        lint: None,
        lint_blocking: None,
        cache: None,
        fulfilment: None,
    }
}

fn record(steps: Vec<StepRecord>) -> RunRecord {
    RunRecord {
        meta: RunMeta {
            scenario: "smoke".into(),
            agent: AgentSpec::single(target("fake", Some("m1"))),
            git_sha: Some("abc".into()),
            start_step: 1,
            base: Some(BaseRef { run: PathBuf::from("/runs/a/fake"), checkpoint_sha256: "cd".into() }),
            range: StepRange { first: 1, last: u32::MAX },
            started_at: OffsetDateTime::UNIX_EPOCH,
            judge_model: None,
            rubric_sha256: None,
            variant_sha256: None,
            packs_updated: false,
            adopted: Vec::new(),
            fulfilment_judge: None,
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

fn target(preset: &str, model: Option<&str>) -> Target {
    Target::new(preset, model.map(str::to_owned))
}

fn parsed(text: &str) -> AgentSpec {
    AgentSpec::parse(text).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn parse_one_target_sets_both_sides() {
    let bare = parsed("codex");
    assert_that!(bare).is_equal_to(AgentSpec { simple: target("codex", None), complex: target("codex", None) });
    assert_that!(bare.routed()).is_false();
    let with = parsed("codex:o3");
    assert_that!(with).is_equal_to(AgentSpec::single(target("codex", Some("o3"))));
}

#[test]
fn parse_splits_a_side_at_first_colon() {
    assert_that!(parsed("a:b:c")).is_equal_to(AgentSpec::single(target("a", Some("b:c"))));
}

#[test]
fn parse_pair() {
    let spec = parsed("claude:haiku+codex:o3");
    assert_that!(spec)
        .is_equal_to(AgentSpec { simple: target("claude", Some("haiku")), complex: target("codex", Some("o3")) });
    assert_that!(spec.routed()).is_true();
    assert_that!(spec.model_of("simple")).is_equal_to(Some("haiku"));
    assert_that!(spec.model_of("complex")).is_equal_to(Some("o3"));
}

#[test]
fn parse_two_plus_is_bad_agent() {
    for text in ["a+b+c", "a+", "+b", "+", "", ":o3", "codex:", "a+b:", "a:+b"] {
        let kind = AgentSpec::parse(text).map_err(|e| e.kind());
        assert_that!(kind).is_err_containing(ReplayErrorKind::BadAgent);
    }
}

#[test]
fn single_dir_name_includes_model() {
    let spec = AgentSpec::single(target("codex", Some("o3")));
    assert_that!(spec.dir_name()).is_equal_to("codex-o3".to_owned());
    let odd = AgentSpec::single(target("../x", Some("a/b c")));
    assert_that!(odd.dir_name()).is_equal_to("___x-a_b_c".to_owned());
}

#[test]
fn pair_dir_name() {
    assert_that!(parsed("claude:haiku+claude:sonnet").dir_name()).is_equal_to("claude-haiku+claude-sonnet".to_owned());
    let odd = AgentSpec { simple: target("../x", None), complex: target("a/b", Some("c d")) };
    assert_that!(odd.dir_name()).is_equal_to("___x+a_b-c_d".to_owned());
    // The same target on both sides is one agent, not a pair.
    assert_that!(parsed("codex+codex").dir_name()).is_equal_to("codex".to_owned());
}

#[test]
fn agent_spec_json_round_trips_and_reads_the_single_form() {
    let spec = parsed("claude:haiku+codex:o3");
    let json = serde_json::to_string(&spec).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(json.as_str()).is_equal_to(r#"{"simple":"claude:haiku","complex":"codex:o3"}"#);
    let back: AgentSpec = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(back).is_equal_to(spec);
    let old: AgentSpec = serde_json::from_str(r#"{"preset":"codex","model":"o3"}"#).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(old).is_equal_to(AgentSpec::single(target("codex", Some("o3"))));
    assert_that!(serde_json::from_str::<AgentSpec>(r#"{"preset":"","model":null}"#).is_err()).is_true();
}

#[test]
fn step_record_keeps_the_route_and_target() {
    let routed = StepRecord {
        route: Some(UsageRoute { role: "simple".into(), reason: "decided:0.91".into() }),
        agent: Some("claude".into()),
        model: Some("claude-haiku-4-5".into()),
        ..step(1, Some(0.5))
    };
    let json = serde_json::to_string(&routed).unwrap_or_else(|e| panic!("{e}"));
    let back: StepRecord = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(back.clone()).is_equal_to(routed);
    assert_that!(back.fell_back()).is_false();
    let fell = StepRecord {
        route: Some(UsageRoute { role: "complex".into(), reason: "fallback:too-slow".into() }),
        ..step(2, None)
    };
    assert_that!(fell.fell_back()).is_true();
    // A step of an older run has none of the three.
    let plain = serde_json::to_string(&step(3, None)).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(plain.contains("route")).is_false();
    let old: StepRecord = serde_json::from_str(&plain).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(old.route).is_none();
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
    meta.remove("packs_updated");
    meta.remove("adopted");
    fs::write(dir.path().join(RUN_FILE), value.to_string()).unwrap_or_else(|e| panic!("write: {e}"));
    let loaded = load(dir.path()).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(loaded.meta.judge_model).is_none();
    assert_that!(loaded.meta.rubric_sha256).is_none();
    assert_that!(loaded.meta.variant_sha256).is_none();
    assert_that!(loaded.meta.packs_updated).is_false();
    assert_that!(loaded.meta.adopted).is_empty();
}

#[test]
fn run_record_packs_updated_meta_round_trips_with_its_versions() {
    let mut run = record(vec![step(1, None)]);
    run.meta.packs_updated = true;
    run.meta.adopted = vec![AdoptedVersion {
        pin: "widgets".into(),
        namespace: "ma-marque".into(),
        from: "aa".into(),
        to: "bb".into(),
    }];
    let json = serde_json::to_string(&run).unwrap_or_else(|e| panic!("json: {e}"));
    let back: RunRecord = serde_json::from_str(&json).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(back.meta).is_equal_to(run.meta);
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
fn routed_simple_counts_the_simple_steps_out_of_the_routed_ones() {
    let routed = |id: u32, role: &str, reason: &str| StepRecord {
        route: Some(UsageRoute { role: role.into(), reason: reason.into() }),
        ..step(id, None)
    };
    let mut record = record(vec![
        routed(1, "simple", "decided:0.91"),
        routed(2, "complex", "fallback:too-slow"),
        routed(3, "complex", "rule:first-turn"),
        step(4, None),
    ]);
    assert_that!(record.routed_simple()).is_equal_to((1, 3));
    assert_that!(record.fallbacks()).is_equal_to(1);
    record.steps.clear();
    assert_that!(record.routed_simple()).is_equal_to((0, 0));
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

fn cache(input: u64, read: u64, write: u64) -> CacheTokens {
    CacheTokens { input, read, write }
}

#[test]
fn cache_tokens_read_share_is_read_over_all_input() {
    assert_that!(cache(10, 60, 30).read_share()).is_some().is_close_to(0.6, 1e-9);
}

#[test]
fn cache_tokens_read_share_without_input_is_none() {
    assert_that!(CacheTokens::default().read_share()).is_none();
}

#[test]
fn run_record_cache_sums_the_replayed_steps() {
    let mut skipped = step(2, None);
    skipped.skipped = true;
    let mut steps = vec![step(1, None), skipped, step(3, None)];
    steps[0].cache = Some(cache(10, 20, 5));
    steps[2].cache = Some(cache(1, 2, 3));
    assert_that!(record(steps).cache()).is_equal_to(Some(cache(11, 22, 8)));
}

#[test]
fn run_record_cache_with_one_unknown_step_is_none() {
    let mut steps = vec![step(1, None), step(2, None)];
    steps[0].cache = Some(cache(10, 20, 5));
    assert_that!(record(steps).cache()).is_none();
}

#[test]
fn run_record_cache_without_replayed_steps_is_none() {
    let mut skipped = step(1, None);
    skipped.skipped = true;
    assert_that!(record(vec![skipped]).cache()).is_none();
    assert_that!(record(Vec::new()).cache()).is_none();
}

#[test]
fn step_record_cache_round_trips_and_is_absent_when_unknown() {
    let mut known = step(1, None);
    known.cache = Some(cache(1, 2, 3));
    let json = serde_json::to_value(&known).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(json["cache"]).is_equal_to(serde_json::json!({"input": 1, "read": 2, "write": 3}));
    assert_that!(serde_json::from_value::<StepRecord>(json).map(|s| s.cache)).is_ok().is_equal_to(Some(cache(1, 2, 3)));
    let old = serde_json::to_value(step(2, None)).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(old.get("cache")).is_none();
    assert_that!(serde_json::from_value::<StepRecord>(old).map(|s| s.cache)).is_ok().is_none();
}

#[test]
fn step_record_lint_errors_are_the_recorded_blocking_figure() {
    let mut s = step(1, None);
    s.lint = Some([("overflow".to_owned(), 2), ("placeholder".to_owned(), 1), ("underfilled".to_owned(), 4)].into());
    s.lint_blocking = Some(3);
    assert_that!(s.lint_errors()).is_equal_to(Some(3));
    assert_that!(s.lint_total()).is_equal_to(Some(7));
    // A run recorded before the figure: unknown, never guessed from the counts.
    let mut json = serde_json::to_value(&s).unwrap_or_else(|e| panic!("{e}"));
    json.as_object_mut().map(|o| o.remove("lint_blocking"));
    let old: StepRecord = serde_json::from_value(json).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(old.lint_total()).is_equal_to(Some(7));
    assert_that!(old.lint_errors()).is_none();
}

fn judged_step(id: u32, cost_usd: Option<f64>, fulfilment_cost: Option<f64>) -> StepRecord {
    let outcomes = vec![FulfilmentOutcome::Found(2), FulfilmentOutcome::Failed(FulfilmentFailure::Timeout)];
    StepRecord { fulfilment: Some(FulfilmentStep { cost_usd: fulfilment_cost, outcomes }), ..step(id, cost_usd) }
}

#[test]
fn run_cost_adds_the_judge() {
    let total = record(vec![judged_step(1, Some(0.25), Some(0.125)), step(2, Some(0.5))]).cost();
    assert_that!(total.known_usd).is_close_to(0.875, 1e-9);
    assert_that!(total.unknown_turns).is_equal_to(0);
    let unknown = record(vec![judged_step(1, Some(0.25), None)]).cost();
    assert_that!(unknown.known_usd).is_close_to(0.25, 1e-9);
    assert_that!(unknown.unknown_turns).is_equal_to(1);
}

#[test]
fn run_meta_records_the_judge() {
    let dir = tempdir();
    let mut original = record(vec![judged_step(1, Some(0.25), Some(0.125))]);
    original.meta.fulfilment_judge = Some("claude:claude-haiku-5-5".into());
    original.save(&storage(), dir.path()).unwrap_or_else(|e| panic!("save: {e}"));
    assert_that!(load(dir.path())).is_ok().is_equal_to(original);
}

#[test]
fn old_step_json_without_fulfilment_reads() {
    let dir = tempdir();
    let mut json = serde_json::to_value(record(vec![step(1, Some(0.25))])).unwrap_or_else(|e| panic!("json: {e}"));
    // A run made before the judge holds neither key: they are not written when empty.
    assert_that!(json["meta"].get("fulfilment_judge")).is_none();
    assert_that!(json["steps"][0].get("fulfilment")).is_none();
    json["meta"].as_object_mut().map(|m| m.remove("fulfilment_judge"));
    fs::write(dir.path().join(RUN_FILE), json.to_string()).unwrap_or_else(|e| panic!("write: {e}"));
    let read = load(dir.path()).unwrap_or_else(|e| panic!("load: {e}"));
    assert_that!(read.meta.fulfilment_judge).is_none();
    assert_that!(read.steps[0].fulfilment).is_none();
}

#[test]
fn load_refuses_a_bad_fulfilment_cost() {
    // The judge's cost is 0.125; a run read from elsewhere may hold anything in its place.
    let json = serde_json::to_string(&record(vec![judged_step(1, Some(0.25), Some(0.125))]))
        .unwrap_or_else(|e| panic!("json: {e}"));
    for bad in ["-1.0", "NaN"] {
        let dir = tempdir();
        let text = json.replace("\"cost_usd\":0.125", &format!("\"cost_usd\":{bad}"));
        assert_that!(text.contains(bad)).is_true();
        fs::write(dir.path().join(RUN_FILE), text).unwrap_or_else(|e| panic!("write: {e}"));
        assert_that!(load(dir.path()).map_err(|e| e.kind())).is_err_containing(ReplayErrorKind::RunRecordInvalid);
    }
}
