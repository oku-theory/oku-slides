use std::path::PathBuf;

use oku_slides_core::UsageRoute;
use speculoos::prelude::*;
use time::OffsetDateTime;

use super::*;
use crate::run::{AdoptedVersion, AgentSpec, BaseRef, RunMeta, SlideShot, StepRecord, StopReason};
use crate::scores::{Scores, Verdict};
use crate::{Judged, ReplayErrorKind, StepRange};
use oku_slides_platform::config::Target;

fn scores(v: f32) -> Scores {
    Scores::from_values([v; 6])
}

fn verdict(v: f32) -> Judged {
    Judged::Verdict {
        samples: vec![Verdict { scores: scores(v), per_slide: Vec::new(), summary: String::new() }],
        mean: scores(v),
        headline: v,
        spread: 0.0,
        cost_usd: Some(0.25),
    }
}

fn step(id: u32, headline: Option<f32>) -> StepRecord {
    StepRecord {
        id,
        skipped: false,
        manual_edit: false,
        substitutions: Vec::new(),
        shots: vec![SlideShot {
            slide: "s1".into(),
            file: format!("step-{id:03}/slides/01-s1.png"),
            sha256: "ab".into(),
            changed: true,
        }],
        answers: Vec::new(),
        cost_usd: Some(1.0),
        tokens: None,
        duration_ms: 1000,
        warnings: Vec::new(),
        stop: StopReason::EndTurn,
        judged: headline.map(verdict),
        error: None,
        checkpoint: None,
        route: None,
        agent: None,
        model: None,
        lint: None,
        lint_blocking: None,
        cache: None,
        fulfilment: None,
    }
}

/// A run of agent `agent` with the step headlines `steps` and final headline `last`.
fn run(agent: &str, steps: &[(u32, Option<f32>)], last: Option<f32>) -> RunRecord {
    RunRecord {
        meta: RunMeta {
            scenario: "smoke".into(),
            agent: AgentSpec::single(Target::new(agent, None)),
            git_sha: None,
            start_step: 1,
            base: None,
            range: StepRange { first: 1, last: u32::MAX },
            started_at: OffsetDateTime::UNIX_EPOCH,
            judge_model: Some("opus".into()),
            rubric_sha256: Some("rub".into()),
            variant_sha256: None,
            packs_updated: false,
            adopted: Vec::new(),
            fulfilment_judge: None,
        },
        steps: steps.iter().map(|(id, h)| step(*id, *h)).collect(),
        final_judged: last.map(verdict),
    }
}

fn dirs(runs: Vec<RunRecord>) -> Vec<(PathBuf, RunRecord)> {
    runs.into_iter().enumerate().map(|(i, r)| (PathBuf::from(format!("run{i}")), r)).collect()
}

fn mismatch_field(runs: Vec<RunRecord>) -> Vec<(&'static str, String)> {
    let err = compare(&dirs(runs)).err().unwrap_or_else(|| panic!("compared runs that differ"));
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::CompareMismatch);
    err.args()
}

#[test]
fn compare_single_run_is_too_few() {
    let err = compare(&dirs(vec![run("a", &[], None)])).err().unwrap_or_else(|| panic!("compared one run"));
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::CompareTooFew);
    let err = compare(&[]).err().unwrap_or_else(|| panic!("compared no run"));
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::CompareTooFew);
}

#[test]
fn compare_different_scenarios_is_mismatch() {
    let mut b = run("b", &[], None);
    b.meta.scenario = "other".into();
    assert_that!(mismatch_field(vec![run("a", &[], None), b])).is_equal_to(vec![("field", "scenario".to_owned())]);
}

#[test]
fn compare_different_start_steps_is_mismatch() {
    let mut b = run("b", &[], None);
    b.meta.start_step = 4;
    assert_that!(mismatch_field(vec![run("a", &[], None), b])).is_equal_to(vec![("field", "start_step".to_owned())]);
}

#[test]
fn compare_different_checkpoint_is_mismatch() {
    let base = |sha: &str| Some(BaseRef { run: PathBuf::from("/r"), checkpoint_sha256: sha.into() });
    let (mut a, mut b) = (run("a", &[], None), run("b", &[], None));
    a.meta.base = base("aa");
    b.meta.base = base("bb");
    let field = vec![("field", "checkpoint".to_owned())];
    assert_that!(mismatch_field(vec![a.clone(), b])).is_equal_to(field.clone());
    // One side fresh, the other resumed.
    assert_that!(mismatch_field(vec![a.clone(), run("c", &[], None)])).is_equal_to(field);
    // Same checkpoint from two different run folders compares fine.
    let mut same = run("d", &[], None);
    same.meta.base = Some(BaseRef { run: PathBuf::from("/elsewhere"), checkpoint_sha256: "aa".into() });
    assert_that!(compare(&dirs(vec![a, same])).is_ok()).is_true();
}

#[test]
fn compare_different_judge_model_is_mismatch() {
    let mut b = run("b", &[], None);
    b.meta.judge_model = Some("sonnet".into());
    assert_that!(mismatch_field(vec![run("a", &[], None), b])).is_equal_to(vec![("field", "judge_model".to_owned())]);
}

#[test]
fn compare_different_rubric_is_mismatch() {
    let mut b = run("b", &[], None);
    b.meta.rubric_sha256 = Some("other".into());
    assert_that!(mismatch_field(vec![run("a", &[], None), b])).is_equal_to(vec![("field", "rubric".to_owned())]);
}

#[test]
fn compare_packs_updated_against_pinned_is_mismatch() {
    let mut b = run("b", &[], None);
    b.meta.packs_updated = true;
    assert_that!(mismatch_field(vec![run("a", &[], None), b])).is_equal_to(vec![("field", "packs_updated".to_owned())]);
}

#[test]
fn compare_both_packs_updated_with_other_versions_compares_fine() {
    let (mut a, mut b) = (run("a", &[], None), run("b", &[], None));
    a.meta.packs_updated = true;
    b.meta.packs_updated = true;
    b.meta.adopted =
        vec![AdoptedVersion { pin: "theme".into(), namespace: "pro".into(), from: "aa".into(), to: "bb".into() }];
    assert_that!(compare(&dirs(vec![a, b])).is_ok()).is_true();
}

#[test]
fn compare_unjudged_run_headline_is_none() {
    let mut a = run("a", &[(1, None)], None);
    let mut b = run("b", &[(1, None)], None);
    a.meta.judge_model = None;
    a.meta.rubric_sha256 = None;
    b.meta.judge_model = None;
    b.meta.rubric_sha256 = None;
    let c = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(c.runs[0].headline).is_none();
    assert_that!(c.runs[0].steps_mean).is_none();
    assert_that!(c.runs[0].scores).is_none();
    assert_that!(c.runs[1].headline_delta).is_none();
    assert_that!(c.per_step[&1].clone()).is_equal_to(vec![None, None]);
}

#[test]
fn compare_two_agents_same_start_gives_rows() {
    let a = run("claude", &[(1, Some(3.0)), (2, Some(4.0))], Some(4.0));
    let mut b = run("codex", &[(1, Some(4.0)), (2, Some(5.0))], Some(4.5));
    b.steps[1].answers = vec![crate::ask::Decision {
        surface: "ask-1".into(),
        action: "choose".into(),
        context: serde_json::Map::new(),
        flagged: true,
        rule: None,
        summary: "x".into(),
    }];
    let c = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    let rows = c.rows();
    assert_that!(rows.len()).is_equal_to(2);
    let row = |agent: &str, headline: &str, delta: &str, steps: &str, flagged: usize| CompareRow {
        agent: agent.to_owned(),
        headline: headline.to_owned(),
        delta: delta.to_owned(),
        steps: steps.to_owned(),
        cost: "2.7500".to_owned(),
        unknown_turns: 0,
        flagged,
        simple: 0,
        routed: 0,
        fallbacks: 0,
        cache: None,
        fulfilment: None,
    };
    assert_that!(rows[0]).is_equal_to(row("claude", "4.00", "+0.00", "3.50", 0));
    assert_that!(rows[1]).is_equal_to(row("codex", "4.50", "+0.50", "4.50", 1));
    assert_that!(c.runs[1].duration_ms).is_equal_to(2000);
    assert_that!(c.runs[1].dir).is_equal_to(PathBuf::from("run1"));
}

#[test]
fn compare_rows_show_unknown_cost_apart() {
    let mut a = run("a", &[(1, Some(3.0))], Some(3.0));
    a.steps[0].cost_usd = None;
    let c = compare(&dirs(vec![a, run("b", &[(1, Some(3.0))], Some(3.0))])).unwrap_or_else(|e| panic!("{e}"));
    let row = &c.rows()[0];
    assert_that!(row.cost.as_str()).is_equal_to("0.5000");
    assert_that!(row.unknown_turns).is_equal_to(1);
}

#[test]
fn compare_deltas_are_against_first_run() {
    let a = run("a", &[(1, Some(3.0)), (2, Some(4.0))], Some(3.0));
    let b = run("b", &[(1, Some(4.0)), (3, Some(2.0))], Some(2.0));
    let c = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(c.runs[1].headline_delta).is_equal_to(Some(-1.0));
    let delta = c.runs[1].delta.unwrap_or_else(|| panic!("no delta"));
    assert_that!(delta).is_equal_to(Scores::from_values([-1.0; 6]));
    assert_that!(c.runs[0].delta).is_equal_to(Some(Scores::from_values([0.0; 6])));
    assert_that!(c.per_step[&1].clone()).is_equal_to(vec![Some(3.0), Some(4.0)]);
    assert_that!(c.per_step_delta[&1].clone()).is_equal_to(vec![Some(0.0), Some(1.0)]);
    // Step 2 only in the first run, step 3 only in the second: the missing side gives None.
    assert_that!(c.per_step[&2].clone()).is_equal_to(vec![Some(4.0), None]);
    assert_that!(c.per_step_delta[&2].clone()).is_equal_to(vec![Some(0.0), None]);
    assert_that!(c.per_step[&3].clone()).is_equal_to(vec![None, Some(2.0)]);
    assert_that!(c.per_step_delta[&3].clone()).is_equal_to(vec![None, None]);
}

#[test]
fn compare_delta_is_none_when_the_first_run_is_unjudged_at_the_end() {
    let a = run("a", &[(1, Some(3.0))], None);
    let b = run("b", &[(1, Some(3.0))], Some(4.0));
    let c = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(c.runs[1].headline_delta).is_none();
    assert_that!(c.runs[1].delta).is_none();
    assert_that!(c.rows()[1].delta.as_str()).is_equal_to("-");
}

#[test]
fn compare_counts_fallback_steps() {
    let routed = |reason: &str| StepRecord {
        route: Some(UsageRoute { role: "complex".into(), reason: reason.into() }),
        ..step(1, None)
    };
    let mut a = run("a", &[(1, Some(3.0)), (2, Some(3.0)), (3, Some(3.0))], Some(3.0));
    a.steps[0] = StepRecord { id: 1, ..routed("fallback:not-ready") };
    a.steps[1] = StepRecord {
        id: 2,
        route: Some(UsageRoute { role: "simple".into(), reason: "decided:0.4".into() }),
        ..step(2, None)
    };
    a.steps[2] = StepRecord { id: 3, ..routed("fallback:too-slow") };
    let b = run("b", &[(1, Some(3.0))], Some(3.0));
    let comparison = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(comparison.runs.iter().map(|r| r.fallbacks).collect::<Vec<_>>()).is_equal_to(vec![2, 0]);
    assert_that!(comparison.rows().iter().map(|r| r.fallbacks).collect::<Vec<_>>()).is_equal_to(vec![2, 0]);
    let simple: Vec<_> = comparison.rows().iter().map(|r| (r.simple, r.routed)).collect();
    assert_that!(simple).is_equal_to(vec![(1, 3), (0, 0)]);
}

#[test]
fn compare_cache_share_against_a_run_without_cache_data() {
    let mut a = run("a", &[(1, Some(3.0))], Some(3.0));
    a.steps[0].cache = Some(CacheTokens { input: 1, read: 3, write: 0 });
    let b = run("b", &[(1, Some(3.0))], Some(3.0));
    let comparison = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(comparison.runs[1].cache).is_none();
    let rows: Vec<_> = comparison.rows().into_iter().map(|r| r.cache).collect();
    assert_that!(rows).is_equal_to(vec![Some("75.0".to_owned()), None]);
}

#[test]
fn compare_lint_delta_is_the_last_steps_against_first_run() {
    let mut a = run("claude", &[(1, None)], None);
    let mut b = run("codex", &[(1, None)], None);
    a.steps[0].lint = Some([("overflow".to_owned(), 3)].into());
    a.steps[0].lint_blocking = Some(3);
    b.steps[0].lint = Some([("overflow".to_owned(), 1), ("placeholder".to_owned(), 0)].into());
    b.steps[0].lint_blocking = Some(1);
    let c = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(c.runs[1].lint).is_equal_to(Some(1));
    assert_that!(c.runs[1].lint_delta).is_equal_to(Some(-2));
}

#[test]
fn compare_lint_unrecorded_has_no_delta() {
    let a = run("claude", &[(1, None)], None);
    let mut b = run("codex", &[(1, None)], None);
    b.steps[0].lint = Some([("overflow".to_owned(), 1)].into());
    let c = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(c.runs[0].lint).is_none();
    assert_that!(c.runs[1].lint_delta).is_none();
}

#[test]
fn compare_lint_of_an_older_run_with_counts_but_no_blocking_figure_is_unknown() {
    let mut a = run("claude", &[(1, None)], None);
    let mut b = run("codex", &[(1, None)], None);
    a.steps[0].lint = Some([("overflow".to_owned(), 1), ("underfilled".to_owned(), 5)].into());
    b.steps[0].lint = Some([("overflow".to_owned(), 1)].into());
    b.steps[0].lint_blocking = Some(1);
    let c = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(c.runs[0].lint).is_none();
    assert_that!(c.runs[1].lint_delta).is_none();
}

#[test]
fn compare_lint_counts_blocking_findings_only() {
    let mut a = run("claude", &[(1, None)], None);
    let mut b = run("codex", &[(1, None)], None);
    a.steps[0].lint = Some([("overflow".to_owned(), 1), ("underfilled".to_owned(), 5)].into());
    a.steps[0].lint_blocking = Some(1);
    b.steps[0].lint = Some([("overflow".to_owned(), 1), ("underfilled".to_owned(), 0)].into());
    b.steps[0].lint_blocking = Some(1);
    let c = compare(&dirs(vec![a, b])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(c.runs[0].lint).is_equal_to(Some(1));
    assert_that!(c.runs[1].lint_delta).is_equal_to(Some(0));
}

#[test]
fn compare_summarizes_the_fulfilment_judge_per_run() {
    use crate::run::FulfilmentStep;
    use oku_slides_core::{FulfilmentFailure, FulfilmentOutcome};
    let mut a = run("a", &[(1, Some(3.0))], Some(3.0));
    let plain =
        compare(&dirs(vec![a.clone(), run("b", &[(1, Some(3.0))], Some(3.0))])).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(plain.rows().iter().all(|r| r.fulfilment.is_none())).is_true();
    a.steps[0].fulfilment = Some(FulfilmentStep {
        cost_usd: Some(0.5),
        outcomes: vec![FulfilmentOutcome::Found(1), FulfilmentOutcome::Failed(FulfilmentFailure::GivenUp)],
    });
    let c = compare(&dirs(vec![a, run("b", &[(1, Some(3.0))], Some(3.0))])).unwrap_or_else(|e| panic!("{e}"));
    let rows = c.rows();
    let f = rows[0].fulfilment.clone().unwrap_or_else(|| panic!("no row"));
    assert_that!(f.cost.as_str()).is_equal_to("0.5000");
    assert_that!(f.found).is_equal_to(1);
    assert_that!(f.nothing).is_equal_to(0);
    assert_that!(f.failed.as_str()).is_equal_to("1 (given_up 1)");
    assert_that!(rows[1].fulfilment.clone()).is_none();
}

#[test]
fn compare_fulfilment_share_leaves_the_scoring_judge_out() {
    use crate::run::FulfilmentStep;
    // Agent 1.0, fulfilment 0.5, scoring judge 0.25 per step and final: 0.5 of 1.5.
    let mut a = run("a", &[(1, Some(3.0))], Some(3.0));
    a.steps[0].fulfilment = Some(FulfilmentStep { cost_usd: Some(0.5), outcomes: vec![FulfilmentOutcome::Nothing] });
    let c = compare(&dirs(vec![a, run("b", &[(1, None)], None)])).unwrap_or_else(|e| panic!("{e}"));
    let f = c.runs[0].fulfilment.clone().unwrap_or_else(|| panic!("no fulfilment"));
    assert_that!(f.share.map(|s| format!("{s:.1}"))).is_equal_to(Some("33.3".to_owned()));
}

#[test]
fn compare_fulfilment_share_with_unknown_costs_is_over_the_known_ones() {
    use crate::run::FulfilmentStep;
    let mut a = run("a", &[(1, None), (2, None), (3, None)], None);
    a.steps[0].fulfilment = Some(FulfilmentStep { cost_usd: Some(0.5), outcomes: vec![FulfilmentOutcome::Nothing] });
    a.steps[1].cost_usd = None;
    a.steps[1].fulfilment = Some(FulfilmentStep { cost_usd: None, outcomes: vec![FulfilmentOutcome::Nothing] });
    // Known: agent 1.0 + 1.0 (step 2's is unknown), fulfilment 0.5 (step 2's is unknown).
    let c = compare(&dirs(vec![a, run("b", &[(1, None)], None)])).unwrap_or_else(|e| panic!("{e}"));
    let f = c.runs[0].fulfilment.clone().unwrap_or_else(|| panic!("no fulfilment"));
    assert_that!(f.unknown).is_equal_to(1);
    assert_that!(f.share.map(|s| format!("{s:.1}"))).is_equal_to(Some("20.0".to_owned()));
}

#[test]
fn compare_fulfilment_unknown_counts_a_step_whose_agent_cost_alone_is_unknown() {
    use crate::run::FulfilmentStep;
    let mut a = run("a", &[(1, None), (2, None)], None);
    a.steps[0].fulfilment = Some(FulfilmentStep { cost_usd: Some(0.5), outcomes: vec![FulfilmentOutcome::Nothing] });
    // Step 2's agent cost is unknown, its judge's is known: the share is partial all the same.
    a.steps[1].cost_usd = None;
    a.steps[1].fulfilment = Some(FulfilmentStep { cost_usd: Some(0.5), outcomes: vec![FulfilmentOutcome::Nothing] });
    let c = compare(&dirs(vec![a, run("b", &[(1, None)], None)])).unwrap_or_else(|e| panic!("{e}"));
    let f = c.runs[0].fulfilment.clone().unwrap_or_else(|| panic!("no fulfilment"));
    assert_that!(f.unknown).is_equal_to(1);
    assert_that!(f.share.map(|s| format!("{s:.1}"))).is_equal_to(Some("50.0".to_owned()));
}

#[test]
fn compare_fulfilment_share_without_a_known_cost_is_none() {
    use crate::run::FulfilmentStep;
    let mut a = run("a", &[(1, None)], None);
    a.steps[0].cost_usd = None;
    a.steps[0].fulfilment = Some(FulfilmentStep { cost_usd: None, outcomes: vec![FulfilmentOutcome::Nothing] });
    let c = compare(&dirs(vec![a, run("b", &[(1, None)], None)])).unwrap_or_else(|e| panic!("{e}"));
    let rows = c.rows();
    let f = rows[0].fulfilment.clone().unwrap_or_else(|| panic!("no fulfilment"));
    assert_that!(f.share.as_str()).is_equal_to("-");
}

#[test]
fn compare_counts_an_outcome_of_a_newer_app_apart() {
    use crate::run::FulfilmentStep;
    let mut a = run("a", &[(1, None)], None);
    let future = FulfilmentOutcome::Unknown(serde_json::json!({ "partial": 2 }));
    a.steps[0].fulfilment =
        Some(FulfilmentStep { cost_usd: Some(0.1), outcomes: vec![future, FulfilmentOutcome::Nothing] });
    let c = compare(&dirs(vec![a, run("b", &[(1, None)], None)])).unwrap_or_else(|e| panic!("{e}"));
    let rows = c.rows();
    let f = rows[0].fulfilment.clone().unwrap_or_else(|| panic!("no fulfilment"));
    assert_that!(f.other).is_equal_to(1);
    assert_that!(f.nothing).is_equal_to(1);
    assert_that!(f.failed.as_str()).is_equal_to("0");
}
