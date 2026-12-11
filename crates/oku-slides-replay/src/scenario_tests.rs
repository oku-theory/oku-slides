use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_platform::storage::Storage;
use speculoos::prelude::*;

use super::*;
use crate::{ReplayErrorKind, StepRange};

fn storage() -> Storage {
    Storage::local().unwrap_or_else(|e| panic!("storage: {e}"))
}

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/replay/smoke")
}

/// A scenario folder holding `body` as `scenario.toml`, plus `logo.png`.
fn folder(body: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    fs::write(dir.path().join("scenario.toml"), body).unwrap_or_else(|e| panic!("write: {e}"));
    fs::write(dir.path().join("logo.png"), b"png").unwrap_or_else(|e| panic!("write: {e}"));
    dir
}

fn load(dir: &tempfile::TempDir) -> Result<Scenario, crate::ReplayError> {
    Scenario::load(&storage(), &dir.path().join("scenario.toml"))
}

fn with_step(extra: &str) -> String {
    format!("name = \"t\"\n[[steps]]\nid = 1\nprompt = \"p\"\n{extra}\n")
}

fn kind(body: &str) -> ReplayErrorKind {
    let dir = folder(body);
    load(&dir).expect_err("must be refused").kind()
}

#[test]
fn scenario_load_smoke_fixture_resolves_paths() {
    let scenario = Scenario::load(&storage(), &fixture_dir().join("scenario.toml")).expect("smoke");
    let dir = fs::canonicalize(fixture_dir()).expect("canonical");
    assert_that!(scenario.dir).is_equal_to(dir.clone());
    assert_that!(scenario.steps.len()).is_equal_to(3);
    assert_that!(scenario.steps[0].attachments).is_equal_to(vec![dir.join("logo.png")]);
    assert_that!(scenario.defaults.confirm).is_equal_to(Toggle::Accept);
    assert_that!(scenario.steps[1].answers[0].pattern.as_str()).is_equal_to("which layout");
    assert_that!(scenario.steps[2].substitute[0].target.as_str()).is_equal_to("logo.png");
    assert_that!(scenario.steps[2].manual_edit).is_true();
}

#[test]
fn scenario_load_missing_attachment_is_missing_file_with_step() {
    let dir = folder(&with_step("attachments = [\"nope.png\"]"));
    let err = load(&dir).expect_err("missing");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::MissingFile);
    assert_that!(err.args()).contains(("step", "1".to_owned()));
}

#[test]
fn scenario_load_dotdot_path_is_refused() {
    let body = with_step("attachments = [\"../scenario.toml\"]");
    assert_that!(kind(&body)).is_equal_to(ReplayErrorKind::PathOutsideScenario);
}

#[test]
fn scenario_load_absolute_path_is_refused() {
    let body = with_step("attachments = [\"/etc/hosts\"]");
    assert_that!(kind(&body)).is_equal_to(ReplayErrorKind::PathOutsideScenario);
}

#[cfg(unix)]
#[test]
fn scenario_load_symlink_escaping_dir_is_refused() {
    let outside = tempfile::tempdir().expect("outside");
    fs::write(outside.path().join("secret.png"), b"x").expect("write");
    let dir = folder(&with_step("attachments = [\"link.png\"]"));
    std::os::unix::fs::symlink(outside.path().join("secret.png"), dir.path().join("link.png")).expect("link");
    let err = load(&dir).expect_err("escape");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::PathOutsideScenario);
}

#[test]
fn scenario_load_reference_outside_dir_is_refused() {
    let body = with_step("reference = [\"../x.png\"]");
    assert_that!(kind(&body)).is_equal_to(ReplayErrorKind::PathOutsideScenario);
}

#[test]
fn scenario_load_substitute_file_outside_dir_is_refused() {
    let body = with_step("[[steps.substitute]]\nfor = \"logo.png\"\nfile = \"../x.png\"");
    assert_that!(kind(&body)).is_equal_to(ReplayErrorKind::PathOutsideScenario);
}

#[test]
fn scenario_load_reference_dir_outside_dir_is_refused() {
    let body = "name = \"t\"\nreference_dir = \"../other\"\n[[steps]]\nid = 1\nprompt = \"p\"\n";
    assert_that!(kind(body)).is_equal_to(ReplayErrorKind::PathOutsideScenario);
}

#[test]
fn scenario_load_oversized_file_is_refused() {
    let body = format!("{}# {}\n", with_step(""), "x".repeat(1024 * 1024));
    assert_that!(kind(&body)).is_equal_to(ReplayErrorKind::Read);
}

#[test]
fn scenario_load_ids_with_gap_are_accepted() {
    let body = "name = \"t\"\n[[steps]]\nid = 1\nprompt = \"a\"\n[[steps]]\nid = 40\nprompt = \"b\"\n";
    let dir = folder(body);
    assert_that!(load(&dir).expect("gap").steps.len()).is_equal_to(2);
}

#[test]
fn scenario_load_unknown_key_is_refused() {
    assert_that!(kind(&with_step("colour = 3"))).is_equal_to(ReplayErrorKind::Toml);
}

#[test]
fn scenario_load_equal_ids_are_refused() {
    let body = "name = \"t\"\n[[steps]]\nid = 2\nprompt = \"a\"\n[[steps]]\nid = 2\nprompt = \"b\"\n";
    assert_that!(kind(body)).is_equal_to(ReplayErrorKind::UnsortedSteps);
}

#[test]
fn scenario_load_no_steps_is_refused() {
    assert_that!(kind("name = \"t\"\n")).is_equal_to(ReplayErrorKind::EmptyScenario);
}

#[test]
fn scenario_load_zero_weights_are_refused() {
    let body = format!(
        "{}[weights]\nlayout_richness = 0\nwidget_craft = 0\nhierarchy_polish = 0\ndefects = 0\ninstruction_fidelity = 0\nfact_fidelity = 0\n",
        "name = \"t\"\n"
    );
    let body = format!("{body}[[steps]]\nid = 1\nprompt = \"p\"\n");
    assert_that!(kind(&body)).is_equal_to(ReplayErrorKind::BadWeights);
}

#[test]
fn steps_in_open_range_keeps_existing_steps() {
    let body = "name = \"t\"\n[[steps]]\nid = 1\nprompt = \"a\"\n[[steps]]\nid = 40\nprompt = \"b\"\n[[steps]]\nid = 70\nprompt = \"c\"\n";
    let scenario = load(&folder(body)).expect("load");
    let ids = |r: Option<&StepRange>| scenario.steps_in(r).iter().map(|s| s.id).collect::<Vec<_>>();
    assert_that!(ids(Some(&StepRange::parse("23..").expect("r")))).is_equal_to(vec![40, 70]);
    assert_that!(ids(Some(&StepRange::parse("1..40").expect("r")))).is_equal_to(vec![1, 40]);
    assert_that!(ids(None)).is_equal_to(vec![1, 40, 70]);
}

/// Exhaustive on purpose: a new kind fails to compile here until it is listed below.
fn listed(kind: ReplayErrorKind) -> ReplayErrorKind {
    match kind {
        ReplayErrorKind::Read
        | ReplayErrorKind::Toml
        | ReplayErrorKind::MissingFile
        | ReplayErrorKind::PathOutsideScenario
        | ReplayErrorKind::UnsortedSteps
        | ReplayErrorKind::EmptyScenario
        | ReplayErrorKind::BadRange
        | ReplayErrorKind::BadWeights
        | ReplayErrorKind::UnansweredAsk
        | ReplayErrorKind::ChoiceNotOffered
        | ReplayErrorKind::RuleKindMismatch
        | ReplayErrorKind::BadAgent
        | ReplayErrorKind::RunRecordInvalid
        | ReplayErrorKind::Write
        | ReplayErrorKind::VerdictParse
        | ReplayErrorKind::JudgeError
        | ReplayErrorKind::JudgeTimeout
        | ReplayErrorKind::CompareTooFew
        | ReplayErrorKind::CompareMismatch
        | ReplayErrorKind::VariantLayout
        | ReplayErrorKind::BadTrainConfig
        | ReplayErrorKind::BaselineFailed
        | ReplayErrorKind::UnknownCost
        | ReplayErrorKind::OptimizerWroteOutside
        | ReplayErrorKind::OptimizerFailed
        | ReplayErrorKind::TrainNotResumable => kind,
    }
}

#[test]
fn error_kinds_all_lists_every_kind_once() {
    let every = [
        ReplayErrorKind::Read,
        ReplayErrorKind::Toml,
        ReplayErrorKind::MissingFile,
        ReplayErrorKind::PathOutsideScenario,
        ReplayErrorKind::UnsortedSteps,
        ReplayErrorKind::EmptyScenario,
        ReplayErrorKind::BadRange,
        ReplayErrorKind::BadWeights,
        ReplayErrorKind::UnansweredAsk,
        ReplayErrorKind::ChoiceNotOffered,
        ReplayErrorKind::RuleKindMismatch,
        ReplayErrorKind::BadAgent,
        ReplayErrorKind::RunRecordInvalid,
        ReplayErrorKind::Write,
        ReplayErrorKind::VerdictParse,
        ReplayErrorKind::JudgeError,
        ReplayErrorKind::JudgeTimeout,
        ReplayErrorKind::CompareTooFew,
        ReplayErrorKind::CompareMismatch,
        ReplayErrorKind::VariantLayout,
        ReplayErrorKind::BadTrainConfig,
        ReplayErrorKind::BaselineFailed,
        ReplayErrorKind::UnknownCost,
        ReplayErrorKind::OptimizerWroteOutside,
        ReplayErrorKind::OptimizerFailed,
        ReplayErrorKind::TrainNotResumable,
    ];
    for kind in every {
        let count = ReplayErrorKind::ALL.iter().filter(|k| **k == listed(kind)).count();
        assert_that!(count).is_equal_to(1);
    }
    assert_that!(ReplayErrorKind::ALL.len()).is_equal_to(every.len());
}
