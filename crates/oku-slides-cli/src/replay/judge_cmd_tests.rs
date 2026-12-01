use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_platform::storage::Storage;
use oku_slides_replay::{ReplayErrorKind, Scenario};
use speculoos::prelude::*;

use super::*;

fn platform(data: &Path) -> oku_slides_platform::Platform {
    let mut settings = oku_slides_session::Settings::defaults().unwrap_or_else(|e| panic!("settings: {e}"));
    settings.paths.data = Some(data.to_owned());
    settings.paths.decks = Some(data.join("decks"));
    oku_slides_platform::Platform::with_settings(settings).unwrap_or_else(|e| panic!("platform: {e}"))
}

fn options(command: &str) -> JudgeOptions {
    JudgeOptions {
        command: Some(command.into()),
        model: "opus".into(),
        samples: std::num::NonZeroU8::MIN,
        timeout: std::time::Duration::from_secs(1),
        final_timeout: std::time::Duration::from_secs(1),
    }
}

fn storage() -> Storage {
    Storage::local().unwrap_or_else(|e| panic!("storage: {e}"))
}

/// A scenario folder with `renders/s01.png`, `notes.md` and a run folder; returns (scenario, run).
fn setup(dir: &Path) -> (Scenario, PathBuf) {
    fs::create_dir_all(dir.join("scn/renders")).unwrap_or_else(|e| panic!("renders: {e}"));
    fs::write(dir.join("scn/renders/s01.png"), b"png one").unwrap_or_else(|e| panic!("png: {e}"));
    fs::write(dir.join("scn/notes.md"), "v001: title slide").unwrap_or_else(|e| panic!("notes: {e}"));
    let body = "name = \"s\"\nreference_dir = \"renders\"\n\n[[steps]]\nid = 1\nprompt = \"p\"\nreference = [\"notes.md\", \"renders/s01.png\"]\n";
    fs::write(dir.join("scn/scenario.toml"), body).unwrap_or_else(|e| panic!("scenario: {e}"));
    fs::create_dir_all(dir.join("run")).unwrap_or_else(|e| panic!("run: {e}"));
    let scenario = Scenario::load(&storage(), &dir.join("scn/scenario.toml")).unwrap_or_else(|e| panic!("load: {e}"));
    (scenario, dir.join("run"))
}

#[test]
fn reference_copy_names_files_under_the_run() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let (scenario, run) = setup(dir.path());
    let refs = copy_references(&storage(), &scenario, &[1], &run).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(refs.final_slides).is_equal_to(vec![PathBuf::from("reference/final/01-s01.png")]);
    let step = refs.steps.get(&1).unwrap_or_else(|| panic!("no step 1"));
    assert_that!(step.slides).is_equal_to(vec![PathBuf::from("reference/step-001/02-s01.png")]);
    assert_that!(step.text.as_str()).contains("v001: title slide");
    assert_that!(fs::read(run.join("reference/final/01-s01.png")).ok()).is_equal_to(Some(b"png one".to_vec()));
    assert_that!(run.join("reference/step-001/01-notes.md").is_file()).is_true();
}

#[cfg(unix)]
#[test]
fn reference_copy_symlink_is_refused() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let (scenario, run) = setup(dir.path());
    fs::write(dir.path().join("secret.txt"), "secret").unwrap_or_else(|e| panic!("secret: {e}"));
    std::os::unix::fs::symlink(dir.path().join("secret.txt"), dir.path().join("scn/renders/s02.png"))
        .unwrap_or_else(|e| panic!("symlink: {e}"));
    let err = copy_references(&storage(), &scenario, &[1], &run).err().unwrap_or_else(|| panic!("copied a symlink"));
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::PathOutsideScenario);
    assert_that!(run.join("reference/final/02-s02.png").exists()).is_false();
}

#[test]
fn judge_command_default_reads_only_the_run_folder() {
    let argv = default_argv(Path::new("/claude"), "opus", Path::new("/runs/a/fake"));
    assert_that!(argv).is_equal_to(
        [
            "/claude",
            "-p",
            "--output-format",
            "json",
            "--restricted",
            "--strict-mcp-config",
            "--permission-mode",
            "dontAsk",
            "--tools",
            "Read",
            "--allowedTools",
            "Read(//runs/a/fake/**)",
            "--model",
            "opus",
        ]
        .map(str::to_owned)
        .to_vec(),
    );
}

#[test]
fn judge_command_unbalanced_quote_is_refused() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let err = JudgeCommand::resolve(&platform(dir.path()), &options("judge \"open"))
        .err()
        .unwrap_or_else(|| panic!("resolved a bad command"));
    assert_that!(err.kind()).is_equal_to(crate::replay::errors::ReplayCliErrorKind::BadJudgeCommand);
}

#[test]
fn judge_command_missing_program_is_refused() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let err = JudgeCommand::resolve(&platform(dir.path()), &options("/nonexistent/judge --flag"))
        .err()
        .unwrap_or_else(|| panic!("resolved a missing program"));
    assert_that!(err.kind()).is_equal_to(crate::replay::errors::ReplayCliErrorKind::JudgeNotFound);
}

#[test]
fn final_references_only_for_a_run_reaching_the_last_step() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let (scenario, _) = setup(dir.path());
    let refs = References { final_slides: vec![PathBuf::from("reference/final/01-s01.png")], ..References::default() };
    assert_that!(final_references(&scenario, 1, &refs)).is_equal_to(refs.final_slides.clone());
    assert_that!(final_references(&scenario, 0, &refs)).is_empty();
}
