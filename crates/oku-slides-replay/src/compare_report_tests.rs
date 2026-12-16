use std::path::PathBuf;

use speculoos::prelude::*;
use time::OffsetDateTime;

use oku_slides_i18n::english;

use super::*;
use crate::compare::compare;
use crate::run::{AgentSpec, CacheTokens, FulfilmentStep, RunMeta, SlideShot, StepRecord, StopReason};
use crate::scores::{Scores, Verdict};
use crate::{Judged, StepRange};
use oku_slides_core::{FulfilmentFailure, FulfilmentOutcome, UsageRoute};
use oku_slides_platform::config::Target;

const EVIL: &str = "<script>alert(1)</script>\"q\"";

fn verdict(v: f32, text: &str) -> Judged {
    let scores = Scores::from_values([v; 6]);
    Judged::Verdict {
        samples: vec![Verdict { scores, per_slide: Vec::new(), summary: text.into() }],
        mean: scores,
        headline: v,
        spread: 0.0,
        cost_usd: None,
    }
}

fn run(agent: &str, headline: f32, answer: bool) -> RunRecord {
    let decision = crate::ask::Decision {
        surface: "ask-1".into(),
        action: "choose".into(),
        context: serde_json::Map::new(),
        flagged: answer,
        rule: None,
        summary: EVIL.into(),
    };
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
        steps: vec![StepRecord {
            id: 1,
            skipped: false,
            manual_edit: false,
            substitutions: Vec::new(),
            shots: vec![SlideShot {
                slide: EVIL.into(),
                file: "step-001/slides/01-s1.png".into(),
                sha256: "ab".into(),
                changed: true,
            }],
            answers: if answer { vec![decision] } else { Vec::new() },
            cost_usd: Some(1.0),
            tokens: None,
            duration_ms: 1000,
            warnings: Vec::new(),
            stop: StopReason::EndTurn,
            judged: Some(verdict(headline, EVIL)),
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
        final_judged: Some(verdict(headline, EVIL)),
    }
}

fn render(dirs: [&str; 2]) -> String {
    let runs = [run("<b>claude</b>", 3.0, false), run("codex", 4.0, true)];
    let pairs: Vec<(PathBuf, RunRecord)> = dirs.iter().map(PathBuf::from).zip(runs.iter().cloned()).collect();
    let c = compare(&pairs).unwrap_or_else(|e| panic!("{e}"));
    render_comparison(&c, &runs, english())
}

#[test]
fn comparison_escapes_and_has_csp_and_no_external_url() {
    let html = render(["../a/fake", "../b/fake"]);
    assert_that!(html.as_str()).does_not_contain("<script");
    assert_that!(html.as_str()).does_not_contain("<b>claude");
    assert_that!(html.as_str()).contains("default-src 'none'; img-src 'self' file:; style-src 'unsafe-inline'");
    assert_that!(html.as_str()).does_not_contain("http://");
    assert_that!(html.as_str()).does_not_contain("https://");
}

#[test]
fn comparison_shows_signed_coloured_deltas_and_side_by_side_thumbnails() {
    let html = render(["../a/fake", "../b/fake"]);
    assert_that!(html.as_str()).contains("class=\"delta pos\">+1.00<");
    assert_that!(html.as_str()).contains("src=\"../a/fake/step-001/slides/01-s1.png\"");
    assert_that!(html.as_str()).contains("src=\"../b/fake/step-001/slides/01-s1.png\"");
    assert_that!(html.as_str()).contains("id=\"final\"");
    assert_that!(html.matches("class=\"answer flagged\"").count()).is_equal_to(1);
}

#[test]
fn comparison_refuses_unsafe_run_folder_in_src() {
    let html = render(["/abs/a", "x/./y"]);
    assert_that!(html.as_str()).does_not_contain("src=\"/abs");
    assert_that!(html.as_str()).does_not_contain("src=\"x/./y");
    assert_that!(html.as_str()).contains("picture unavailable");
}

#[test]
fn comparison_shot_file_climbing_out_of_the_run_folder_is_unavailable() {
    let mut runs = [run("claude", 3.0, false), run("codex", 4.0, true)];
    runs[0].steps[0].shots[0].file = "../../x.png".to_owned();
    let pairs: Vec<(PathBuf, RunRecord)> =
        ["t1/fake", "t2/fake"].iter().map(PathBuf::from).zip(runs.iter().cloned()).collect();
    let c = compare(&pairs).unwrap_or_else(|e| panic!("{e}"));
    let html = render_comparison(&c, &runs, english());
    assert_that!(html.as_str()).does_not_contain("x.png");
    assert_that!(html.as_str()).contains("(picture unavailable)");
    assert_that!(html.as_str()).contains("src=\"t2/fake/step-001/slides/01-s1.png\"");
}

#[test]
fn comparison_in_fr_has_translated_labels_and_lang() {
    let runs = [run("claude", 3.0, false), run("codex", 4.0, true)];
    let pairs: Vec<(PathBuf, RunRecord)> = ["a", "b"].iter().map(PathBuf::from).zip(runs.iter().cloned()).collect();
    let c = compare(&pairs).unwrap_or_else(|e| panic!("{e}"));
    let html = render_comparison(&c, &runs, &oku_slides_i18n::Localizer::new(Some("fr")));
    assert_that!(html.as_str()).contains("<html lang=\"fr\">");
    assert_that!(html.as_str()).contains("Decks finaux");
    assert_that!(html.as_str()).does_not_contain("Final decks");
}

#[test]
fn comparison_shows_the_routes_of_a_routed_run_only() {
    let mut runs = [run("claude", 3.0, false), run("codex", 4.0, true)];
    let step = runs[1].steps[0].clone();
    let route = |role: &str, reason: &str| Some(UsageRoute { role: role.into(), reason: reason.into() });
    runs[1].steps = vec![
        StepRecord { id: 1, route: route("simple", "decided:0.91"), ..step.clone() },
        StepRecord { id: 2, route: route("complex", "fallback:too-slow"), ..step.clone() },
        StepRecord { id: 3, route: route("complex", "decided:0.02"), ..step },
    ];
    let pairs: Vec<(PathBuf, RunRecord)> = ["a", "b"].iter().map(PathBuf::from).zip(runs.iter().cloned()).collect();
    let c = compare(&pairs).unwrap_or_else(|e| panic!("{e}"));
    let html = render_comparison(&c, &runs, english());
    assert_that!(html.as_str()).contains("<td>simple 1/3, 1 fallback</td>");
    // The first run's routes, and both runs' unknown cache share.
    assert_that!(html.matches("<td>-</td>").count()).is_equal_to(3);
}

#[test]
fn comparison_shows_the_cache_share_in_french() {
    let mut runs = [run("claude", 3.0, false), run("codex", 4.0, true)];
    runs[0].steps[0].cache = Some(CacheTokens { input: 1, read: 1, write: 0 });
    let pairs: Vec<(PathBuf, RunRecord)> = ["a", "b"].iter().map(PathBuf::from).zip(runs.iter().cloned()).collect();
    let c = compare(&pairs).unwrap_or_else(|e| panic!("{e}"));
    let html = render_comparison(&c, &runs, &oku_slides_i18n::Localizer::new(Some("fr")));
    assert_that!(html.as_str()).contains("<th>lu du cache</th>");
    assert_that!(html.as_str()).contains("<td>50.0 %</td>");
}

fn judged(outcomes: Vec<FulfilmentOutcome>, cost_usd: Option<f64>) -> RunRecord {
    let mut r = run("claude", 3.0, false);
    r.meta.fulfilment_judge = Some("fake-confined".into());
    r.steps[0].fulfilment = Some(FulfilmentStep { cost_usd, outcomes });
    r
}

fn render_judged(first: RunRecord, second: RunRecord) -> String {
    let runs = [first, second];
    let pairs: Vec<(PathBuf, RunRecord)> =
        ["../a/fake", "../b/fake"].iter().map(PathBuf::from).zip(runs.iter().cloned()).collect();
    let c = compare(&pairs).unwrap_or_else(|e| panic!("{e}"));
    render_comparison(&c, &runs, english())
}

fn fulfilment_section(html: &str) -> &str {
    let from = html.find("<section class=\"fulfilment\">").unwrap_or_else(|| panic!("no fulfilment section"));
    let len = html[from..].find("</section>").unwrap_or_else(|| panic!("unclosed section"));
    &html[from..from + len + "</section>".len()]
}

#[test]
fn compare_reports_fulfilment_cost_share_and_outcomes() {
    let outcomes = vec![
        FulfilmentOutcome::Found(2),
        FulfilmentOutcome::Nothing,
        FulfilmentOutcome::Failed(FulfilmentFailure::Timeout),
        FulfilmentOutcome::Failed(FulfilmentFailure::Invalid),
        FulfilmentOutcome::Failed(FulfilmentFailure::Timeout),
    ];
    let html = render_judged(judged(outcomes, Some(0.25)), run("codex", 4.0, false));
    insta::assert_snapshot!(fulfilment_section(&html));
}

#[test]
fn compare_without_a_judge_prints_no_fulfilment_line() {
    let html = render(["../a/fake", "../b/fake"]);
    assert_that!(html.as_str()).does_not_contain("fulfilment");
}

#[test]
fn compare_fulfilment_line_in_french_and_with_unknown_cost() {
    let runs = [judged(vec![FulfilmentOutcome::Nothing], None), run("codex", 4.0, false)];
    let pairs: Vec<(PathBuf, RunRecord)> =
        ["../a/fake", "../b/fake"].iter().map(PathBuf::from).zip(runs.iter().cloned()).collect();
    let c = compare(&pairs).unwrap_or_else(|e| panic!("{e}"));
    let row = c.rows()[0].fulfilment.clone().unwrap_or_else(|| panic!("no fulfilment row"));
    assert_that!(row.unknown).is_equal_to(1);
    assert_that!(row.share.as_str()).is_equal_to("0.0");
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    let html = render_comparison(&c, &runs, &fr);
    assert_that!(fulfilment_section(&html)).contains("juge de complétude");
}
