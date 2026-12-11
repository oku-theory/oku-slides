use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_i18n::{Localizer, english};
use oku_slides_platform::storage::Storage;
use speculoos::prelude::*;

use super::*;
use crate::run::{AgentSpec, CostTotal};
use crate::train::{Iteration, TrainLog};
use crate::variant::{VariantFiles, validate_variant};
use oku_slides_platform::config::Target;

const EVIL: &str = "<script>alert(1)</script>";

fn variant(dir: &Path, design: &str) -> VariantFiles {
    let path = dir.join("instructions/design.md");
    fs::create_dir_all(dir.join("instructions")).unwrap_or_else(|e| panic!("mkdir: {e}"));
    fs::write(&path, design).unwrap_or_else(|e| panic!("write: {e}"));
    let storage = Storage::local().unwrap_or_else(|e| panic!("storage: {e}"));
    validate_variant(dir, &storage).unwrap_or_else(|e| panic!("{e}"))
}

fn iteration(n: u32, train: Option<f32>, kept: bool, rationale: &str) -> Iteration {
    Iteration {
        n,
        variant_hash: format!("hash{n}"),
        rationale: rationale.into(),
        train: vec![train],
        holdout: vec![train],
        kept,
        reason: format!("reason {n}"),
    }
}

fn log() -> TrainLog {
    TrainLog {
        format: 1,
        agents: vec![AgentSpec::single(Target::new("claude", None))],
        iterations: vec![
            iteration(0, Some(3.0), true, ""),
            iteration(1, Some(3.5), true, EVIL),
            iteration(2, None, false, "failed one"),
            iteration(3, Some(3.2), false, "worse one"),
        ],
        best: PathBuf::from("variant-01"),
        cost: CostTotal { known_usd: 2.5, unknown_turns: 0 },
        setup: None,
        state: None,
        resumes: Vec::new(),
    }
}

fn render(start: &str, best: &str, l: &Localizer) -> String {
    let (a, b) =
        (tempfile::tempdir().unwrap_or_else(|e| panic!("{e}")), tempfile::tempdir().unwrap_or_else(|e| panic!("{e}")));
    render_train_report(&log(), &variant(a.path(), start), &variant(b.path(), best), l)
}

#[test]
fn render_train_report_curve_has_a_point_per_scored_iteration() {
    let html = render("a\n", "a\n", english());
    assert_that!(html.matches("<circle").count()).is_equal_to(3);
    assert_that!(html.matches("class=\"kept\"").count()).is_equal_to(2);
}

#[test]
fn render_train_report_escapes_rationale() {
    let html = render("a\n", "a\n", english());
    assert_that!(html.contains(EVIL)).is_false();
    assert_that!(html.contains("&lt;script&gt;")).is_true();
}

#[test]
fn render_train_report_diff_shows_changed_lines() {
    let html = render("keep\nold line\n", "keep\nnew line\n", english());
    assert_that!(html.contains("<del>- old line")).is_true();
    assert_that!(html.contains("<ins>+ new line")).is_true();
    assert_that!(html.contains("instructions/design.md")).is_true();
}

#[test]
fn render_train_report_same_variant_says_unchanged() {
    let html = render("a\n", "a\n", english());
    assert_that!(html.contains(&english().tr("replay-report-train-unchanged"))).is_true();
}

#[test]
fn render_train_report_follows_locale() {
    let fr = Localizer::new(Some("fr"));
    let html = render("a\n", "a\n", &fr);
    assert_that!(html.contains("<html lang=\"fr\">")).is_true();
    assert_that!(html.contains(&fr.tr("replay-report-train-title"))).is_true();
    assert_that!(fr.tr("replay-report-train-title")).is_not_equal_to(english().tr("replay-report-train-title"));
}
