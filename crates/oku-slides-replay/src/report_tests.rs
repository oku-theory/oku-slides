use std::fs;
use std::path::PathBuf;

use oku_slides_platform::storage::Storage;
use speculoos::prelude::*;
use time::OffsetDateTime;

use oku_slides_i18n::english;

use super::*;
use crate::ask::Decision;
use crate::run::{AgentSpec, BaseRef, RunMeta, SlideShot, StepRecord, StopReason};
use crate::scores::{Scores, SlideComment, Verdict};
use crate::{Judged, StepRange};
use oku_slides_platform::config::Target;

const EVIL: &str = "<script>alert(1)</script>\"q\"";

fn scores(v: f32) -> Scores {
    Scores::from_values([v; 6])
}

fn scenario(prompt: &str, note: &str) -> Scenario {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let toml = format!(
        "name = \"smoke\"\n[[steps]]\nid = 1\nprompt = {prompt:?}\nnote = {note:?}\n\n[[steps]]\nid = 2\nprompt = \"second\"\nmanual_edit = true\n\n[[steps]]\nid = 3\nprompt = \"third\"\nskip = true\n"
    );
    fs::write(dir.path().join("scenario.toml"), toml).unwrap_or_else(|e| panic!("write: {e}"));
    let storage = Storage::local().unwrap_or_else(|e| panic!("storage: {e}"));
    Scenario::load(&storage, &dir.path().join("scenario.toml")).unwrap_or_else(|e| panic!("load: {e}"))
}

fn shot(slide: &str, file: &str, changed: bool) -> SlideShot {
    SlideShot { slide: slide.into(), file: file.into(), sha256: "ab".into(), changed }
}

fn verdict(text: &str) -> Judged {
    Judged::Verdict {
        samples: vec![Verdict {
            scores: scores(4.0),
            per_slide: vec![SlideComment { slide: 1, comment: text.into() }],
            summary: text.into(),
        }],
        mean: scores(4.0),
        headline: 4.0,
        spread: 0.0,
        cost_usd: Some(0.01),
    }
}

fn step(id: u32) -> StepRecord {
    StepRecord {
        id,
        skipped: false,
        manual_edit: false,
        substitutions: Vec::new(),
        shots: vec![shot("s1", &format!("step-{id:03}/slides/01-s1.png"), true)],
        answers: Vec::new(),
        cost_usd: Some(0.5),
        tokens: Some(10),
        duration_ms: 2000,
        warnings: Vec::new(),
        stop: StopReason::EndTurn,
        judged: None,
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

fn run(steps: Vec<StepRecord>) -> RunRecord {
    RunRecord {
        meta: RunMeta {
            scenario: "smoke".into(),
            agent: AgentSpec::single(Target::new("fake", None)),
            git_sha: None,
            start_step: 1,
            base: None,
            range: StepRange { first: 1, last: u32::MAX },
            started_at: OffsetDateTime::UNIX_EPOCH,
            judge_model: Some("opus".into()),
            rubric_sha256: Some("feedbeef".into()),
            variant_sha256: None,
            packs_updated: false,
            adopted: Vec::new(),
            fulfilment_judge: None,
        },
        steps,
        final_judged: None,
    }
}

fn answer(flagged: bool, summary: &str) -> Decision {
    Decision {
        surface: "ask-1".into(),
        action: "choose".into(),
        context: serde_json::Map::new(),
        flagged,
        rule: if flagged { None } else { Some(0) },
        summary: summary.into(),
    }
}

#[test]
fn report_escapes_prompt_judge_text_and_slide_ids() {
    let scn = scenario(EVIL, EVIL);
    let mut s = step(1);
    s.shots = vec![shot(EVIL, "step-001/slides/01-s1.png", true)];
    s.judged = Some(verdict(EVIL));
    s.answers = vec![answer(true, EVIL)];
    s.warnings = vec![EVIL.into()];
    s.substitutions = vec![EVIL.into()];
    let mut r = run(vec![s]);
    r.final_judged = Some(verdict(EVIL));
    let html = render_report(&r, &scn, &References::default(), english());
    assert_that!(html.as_str()).does_not_contain("<script>alert");
    assert_that!(html.as_str()).does_not_contain("\"q\"");
    assert_that!(html.matches("&lt;script&gt;alert(1)&lt;/script&gt;&quot;q&quot;").count()).is_greater_than(6);
}

#[test]
fn report_escapes_error_unjudged_raw_and_agent() {
    let scn = scenario("p", "n");
    let mut s = step(1);
    s.error = Some(EVIL.into());
    s.judged = Some(Judged::Unjudged { raw: EVIL.into(), reason: EVIL.into() });
    let mut r = run(vec![s]);
    r.meta.agent = AgentSpec::single(Target::new(EVIL, None));
    r.meta.scenario = EVIL.into();
    let html = render_report(&r, &scn, &References::default(), english());
    assert_that!(html.as_str()).does_not_contain("<script>alert");
}

#[test]
fn report_has_csp_and_no_external_url() {
    let scn = scenario("p", "n");
    let html = render_report(&run(vec![step(1)]), &scn, &References::default(), english());
    assert_that!(html.as_str()).contains(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src 'self' file:; style-src 'unsafe-inline'\">",
    );
    assert_that!(html.as_str()).does_not_contain("http://");
    assert_that!(html.as_str()).does_not_contain("https://");
    assert_that!(html.as_str()).does_not_contain("<script");
}

#[test]
fn report_thumbnails_use_relative_sanitized_names_and_outline_changed_ones() {
    let scn = scenario("p", "n");
    let mut s = step(1);
    s.shots = vec![
        shot("a", "step-001/slides/01-a.png", true),
        shot("b", "step-001/slides/02-b.png", false),
        shot("c", "/etc/passwd", true),
        shot("d", "../../escape.png", true),
    ];
    let html = render_report(&run(vec![s]), &scn, &References::default(), english());
    assert_that!(html.as_str()).contains("src=\"step-001/slides/01-a.png\"");
    assert_that!(html.as_str()).contains("src=\"step-001/slides/02-b.png\"");
    assert_that!(html.as_str()).does_not_contain("/etc/passwd\"");
    assert_that!(html.as_str()).does_not_contain("escape.png\"");
    assert_that!(html.matches("class=\"shot changed\"").count()).is_equal_to(1);
    assert_that!(html.matches("picture unavailable").count()).is_equal_to(4); // two slides, in the step and in the final deck
}

#[test]
fn report_marks_flagged_answers_and_manual_edits() {
    let scn = scenario("p", "n");
    let mut first = step(1);
    first.answers = vec![answer(false, "ruled answer"), answer(true, "defaulted answer")];
    let mut second = step(2);
    second.manual_edit = true;
    let html = render_report(&run(vec![first, second]), &scn, &References::default(), english());
    assert_that!(html.matches("class=\"answer flagged\"").count()).is_equal_to(1);
    assert_that!(html.matches("class=\"answer\"").count()).is_equal_to(1);
    assert_that!(html.matches("class=\"badge manual\"").count()).is_equal_to(1);
    assert_that!(html.as_str()).contains("flagged answers: 1");
}

#[test]
fn report_shows_unjudged_error_and_skipped_steps() {
    let scn = scenario("p", "n");
    let mut first = step(1);
    first.judged = Some(Judged::Unjudged { raw: "raw out".into(), reason: "judge-timeout".into() });
    first.error = Some("boom".into());
    let mut skipped = step(3);
    skipped.skipped = true;
    skipped.shots = Vec::new();
    let html = render_report(&run(vec![first, skipped]), &scn, &References::default(), english());
    assert_that!(html.as_str()).contains("judge-timeout");
    assert_that!(html.as_str()).contains("raw out");
    assert_that!(html.as_str()).contains("class=\"error\"");
    assert_that!(html.as_str()).contains("boom");
    assert_that!(html.as_str()).contains("class=\"badge skipped\"");
}

#[test]
fn report_shows_resume_banner_totals_and_judge_identity() {
    let scn = scenario("p", "n");
    let mut r = run(vec![step(1)]);
    r.meta.start_step = 2;
    r.meta.base = Some(BaseRef { run: PathBuf::from("/runs/base"), checkpoint_sha256: "cafe01".into() });
    let mut unknown = step(2);
    unknown.cost_usd = None;
    r.steps.push(unknown);
    let html = render_report(&r, &scn, &References::default(), english());
    assert_that!(html.as_str()).contains("class=\"banner\"");
    assert_that!(html.as_str()).contains("cafe01");
    assert_that!(html.as_str()).contains("0.5000 USD");
    assert_that!(html.as_str()).contains("1 turns of unknown cost");
    assert_that!(html.as_str()).contains("opus");
    assert_that!(html.as_str()).contains("feedbeef");
}

#[test]
fn report_final_section_shows_deck_beside_reference() {
    let scn = scenario("p", "n");
    let mut r = run(vec![step(1)]);
    r.final_judged = Some(verdict("fine"));
    let refs = References {
        final_slides: vec![PathBuf::from("reference/final/01-s01.png")],
        steps: std::collections::BTreeMap::default(),
    };
    let html = render_report(&r, &scn, &refs, english());
    assert_that!(html.as_str()).contains("id=\"final\"");
    assert_that!(html.as_str()).contains("src=\"reference/final/01-s01.png\"");
}

#[test]
fn report_snapshot_smoke() {
    let scn = scenario("Make a title slide", "first");
    let mut first = step(1);
    first.judged = Some(verdict("clear title"));
    first.answers = vec![answer(true, "picked the first option")];
    let mut second = step(2);
    second.manual_edit = true;
    second.error = Some("timeout".into());
    let mut r = run(vec![first, second]);
    r.final_judged = Some(verdict("a tidy deck"));
    insta::assert_snapshot!(render_report(&r, &scn, &References::default(), english()));
}

#[test]
fn report_in_fr_has_translated_labels_and_lang() {
    let scn = scenario("p", "n");
    let mut s = step(1);
    s.answers = vec![answer(true, "x")];
    let html = render_report(&run(vec![s]), &scn, &References::default(), &oku_slides_i18n::Localizer::new(Some("fr")));
    assert_that!(html.as_str()).contains("<html lang=\"fr\">");
    assert_that!(html.as_str()).contains("Étape 1");
    assert_that!(html.as_str()).contains("signalée (par défaut)");
    assert_that!(html.as_str()).does_not_contain("flagged (default)");
}

#[test]
fn report_labels_exist_in_every_locale() {
    let src = include_str!("report.rs").to_owned() + include_str!("compare_report.rs") + include_str!("html.rs");
    let mut keys: Vec<String> = src
        .split('"')
        .filter(|s| s.starts_with("replay-report-") && !s.ends_with('-') && !s.contains([' ', '{']))
        .map(str::to_owned)
        .collect();
    keys.extend(
        ["agent", "headline", "steps-mean", "cost", "duration", "flagged"].map(|k| format!("replay-report-col-{k}")),
    );
    keys.sort();
    keys.dedup();
    assert_that!(keys.len()).is_greater_than(45);
    for locale in oku_slides_i18n::available() {
        let l = oku_slides_i18n::Localizer::new(Some(locale));
        let missing: Vec<&String> = keys.iter().filter(|k| !l.has(k)).collect();
        assert_that!(missing).named(locale).is_empty();
    }
}

#[test]
fn report_lint_counts_in_french_name_the_rules_found() {
    let mut s = step(1);
    s.lint = Some([("overflow".to_owned(), 2), ("overlap".to_owned(), 0)].into());
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    let html = render_report(&run(vec![s]), &scenario("p", "n"), &References::default(), &fr);
    assert_that!(html.as_str()).contains("lint des diapositives : overflow 2");
    assert_that!(html.as_str()).does_not_contain("overlap 0");
}

#[test]
fn report_lint_counts_say_how_many_findings_block() {
    let mut s = step(1);
    s.lint = Some([("overflow".to_owned(), 2), ("underfilled".to_owned(), 3)].into());
    s.lint_blocking = Some(2);
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    let html = render_report(&run(vec![s.clone()]), &scenario("p", "n"), &References::default(), &fr);
    assert_that!(html.as_str()).contains("overflow 2, underfilled 3 (2 bloquants)");
    s.lint = Some([("underfilled".to_owned(), 3)].into());
    s.lint_blocking = Some(0);
    let html = render_report(&run(vec![s.clone()]), &scenario("p", "n"), &References::default(), &fr);
    assert_that!(html.as_str()).does_not_contain("bloquants");
    // An older run recorded the counts but not the blocking figure: unknown, so not told.
    s.lint = Some([("overflow".to_owned(), 2)].into());
    s.lint_blocking = None;
    let html = render_report(&run(vec![s]), &scenario("p", "n"), &References::default(), &fr);
    assert_that!(html.as_str()).contains("overflow 2");
    assert_that!(html.as_str()).does_not_contain("bloquants");
}

#[test]
fn report_cache_share_in_french_per_step_and_in_totals() {
    let mut s = step(1);
    s.cache = Some(CacheTokens { input: 10, read: 60, write: 30 });
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    let html = render_report(&run(vec![s]), &scenario("p", "n"), &References::default(), &fr);
    assert_that!(html.matches("lu du cache 60.0 %").count()).is_equal_to(2);
}

#[test]
fn report_cache_share_unknown_is_absent() {
    let html = render_report(&run(vec![step(1)]), &scenario("p", "n"), &References::default(), english());
    assert_that!(html.as_str()).does_not_contain("cache read");
}

#[test]
fn report_lint_rule_keys_are_escaped() {
    let mut s = step(1);
    s.lint = Some([(EVIL.to_owned(), 1)].into());
    let html = render_report(&run(vec![s]), &scenario("p", "n"), &References::default(), english());
    assert_that!(html.as_str()).does_not_contain("<script>alert");
}

#[test]
fn report_and_train_totals_include_the_judge() {
    let mut r = run(vec![step(1)]);
    let before = r.cost().known_usd;
    r.steps[0].fulfilment = Some(crate::run::FulfilmentStep { cost_usd: Some(0.5), outcomes: Vec::new() });
    assert_that!((r.cost().known_usd - before - 0.5).abs() < 1e-9).is_true();
    let html = render_report(&r, &scenario("p", "n"), &References::default(), english());
    assert_that!(html.as_str()).contains(format!("{:.4} USD", before + 0.5));
    let ranged = crate::train::train_tests::range_of(r);
    assert_that!((ranged.cost.known_usd - before - 0.5).abs() < 1e-9).is_true();
}
