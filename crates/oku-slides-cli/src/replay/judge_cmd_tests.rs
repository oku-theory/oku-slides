use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_platform::storage::Storage;
use oku_slides_replay::{PageShot, ReplayErrorKind, Scenario, SlideShot};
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
        final_samples: std::num::NonZeroU8::MIN,
        timeout: std::time::Duration::from_secs(1),
        final_timeout: std::time::Duration::from_secs(1),
        final_only: false,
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

/// A shot of slide `id` at deck position `n` (from 1), written at `step`.
fn shot(n: u32, id: &str, step: u32, changed: bool) -> SlideShot {
    SlideShot { slide: id.into(), file: format!("step-{step:03}/slides/{n:02}-{id}.png"), sha256: "00".into(), changed }
}

fn page(page: u32, file: &str) -> PageShot {
    PageShot { page, file: PathBuf::from(file) }
}

/// A `deck.json` as the driver writes it: the session snapshot, here with its slides only.
fn deck(slides: &[(&str, &str)]) -> StepDeck {
    let slides: Vec<serde_json::Value> = slides
        .iter()
        .enumerate()
        .map(|(i, (id, kind))| serde_json::json!({ "id": id, "kind": kind, "title": "Contents", "page": i + 1, "hash": null }))
        .collect();
    let text = serde_json::json!({ "name": "deck", "dirty": false, "slides": slides }).to_string();
    StepDeck::parse(text.as_bytes(), Path::new("step-002/deck.json")).unwrap_or_else(|e| panic!("parse: {e}"))
}

const TOC: &str = oku_slides_core::kinds::essentiel::TOC;
const CHAPTER: &str = oku_slides_core::kinds::essentiel::CHAPTER;
const CONTENT: &str = oku_slides_core::kinds::essentiel::CONTENT;

#[test]
fn step_slides_changed_slides_judged_with_contents_and_dividers_as_context() {
    let deck = deck(&[("toc", TOC), ("ch1", CHAPTER), ("a", CONTENT), ("ch2", CHAPTER), ("b", CONTENT)]);
    let shots = [
        shot(1, "toc", 1, false),
        shot(2, "ch1", 2, true),
        shot(3, "a", 1, false),
        shot(4, "ch2", 1, false),
        shot(5, "b", 2, true),
    ];
    let got = step_slides(&deck, &shots, false).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.slides)
        .is_equal_to(vec![page(2, "step-002/slides/02-ch1.png"), page(5, "step-002/slides/05-b.png")]);
    assert_that!(got.context)
        .is_equal_to(vec![page(1, "step-001/slides/01-toc.png"), page(4, "step-001/slides/04-ch2.png")]);
    assert_that!(got.omitted).is_equal_to(0);
}

#[test]
fn step_slides_deck_without_contents_or_dividers_sends_no_context() {
    let deck = deck(&[("t", oku_slides_core::kinds::essentiel::TITLE), ("a", CONTENT), ("b", "other/chapter")]);
    let shots = [shot(1, "t", 1, false), shot(2, "a", 2, true), shot(3, "b", 1, false)];
    let got = step_slides(&deck, &shots, false).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.slides).is_equal_to(vec![page(2, "step-002/slides/02-a.png")]);
    assert_that!(got.context).is_empty();
    assert_that!(got.omitted).is_equal_to(0);
}

/// A deck of one changed content slide, then `dividers` chapters and, last, a contents slide.
fn many(dividers: u32) -> (StepDeck, Vec<SlideShot>) {
    let ids: Vec<String> = (1..=dividers).map(|i| format!("ch{i}")).collect();
    let mut slides = vec![("a", CONTENT)];
    slides.extend(ids.iter().map(|id| (id.as_str(), CHAPTER)));
    slides.push(("toc", TOC));
    let shots = slides.iter().zip(1..).map(|((id, _), n)| shot(n, id, 1, *id == "a")).collect();
    (deck(&slides), shots)
}

#[test]
fn step_slides_context_capped_contents_first() {
    let (deck, shots) = many(8);
    let got = step_slides(&deck, &shots, false).unwrap_or_else(|e| panic!("{e}"));
    let pages: Vec<u32> = got.context.iter().map(|s| s.page).collect();
    assert_that!(pages).is_equal_to(vec![2, 3, 4, 5, 6, 7, 8, 10]);
    assert_that!(got.omitted).is_equal_to(1);
}

#[test]
fn step_slides_context_at_the_cap_omits_nothing() {
    let (deck, shots) = many(7);
    let got = step_slides(&deck, &shots, false).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.context.len()).is_equal_to(MAX_CONTEXT_SLIDES);
    assert_that!(got.omitted).is_equal_to(0);
}

#[test]
fn step_slides_whole_deck_sends_no_context() {
    let deck = deck(&[("toc", TOC), ("a", CONTENT)]);
    let shots = [shot(1, "toc", 1, false), shot(2, "a", 1, false)];
    for whole in [true, false] {
        // No changed slide judges the whole deck, as the final pass does.
        let got = step_slides(&deck, &shots, whole).unwrap_or_else(|e| panic!("{e}"));
        assert_that!(got.slides)
            .is_equal_to(vec![page(1, "step-001/slides/01-toc.png"), page(2, "step-001/slides/02-a.png")]);
        assert_that!(got.context).is_empty();
        assert_that!(got.omitted).is_equal_to(0);
    }
}

#[test]
fn step_slides_context_slide_without_shot_is_refused() {
    let deck = deck(&[("toc", TOC), ("a", CONTENT)]);
    let err = step_slides(&deck, &[shot(2, "a", 2, true)], false).err().unwrap_or_else(|| panic!("no error"));
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn step_slides_unrendered_page_is_refused() {
    let text = r#"{"slides":[{"id":"a","kind":"essentiel/content","page":0}]}"#;
    let deck = StepDeck::parse(text.as_bytes(), Path::new("deck.json")).unwrap_or_else(|e| panic!("parse: {e}"));
    let err = step_slides(&deck, &[shot(1, "a", 1, true)], false).err().unwrap_or_else(|| panic!("no error"));
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn step_deck_malformed_is_refused() {
    for text in [r#"{"slides":[{"id":"a","page":1}]}"#, r#"{"name":"deck"}"#, "not json"] {
        let err = StepDeck::parse(text.as_bytes(), Path::new("deck.json")).err().unwrap_or_else(|| panic!("parsed"));
        assert_that!(err.kind()).is_equal_to(ReplayErrorKind::RunRecordInvalid);
    }
}

#[test]
fn step_deck_missing_file_is_refused() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let err = StepDeck::load(&storage(), dir.path(), 3).err().unwrap_or_else(|| panic!("loaded"));
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::RunRecordInvalid);
}

#[test]
fn step_deck_load_reads_the_step_folder() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    fs::create_dir_all(dir.path().join("step-003")).unwrap_or_else(|e| panic!("dir: {e}"));
    let text = r#"{"slides":[{"id":"toc","kind":"essentiel/toc","page":1,"title":null}]}"#;
    fs::write(dir.path().join("step-003/deck.json"), text).unwrap_or_else(|e| panic!("deck: {e}"));
    let deck = StepDeck::load(&storage(), dir.path(), 3).unwrap_or_else(|e| panic!("load: {e}"));
    let got = step_slides(&deck, &[shot(1, "toc", 3, true)], false).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.slides).is_equal_to(vec![page(1, "step-003/slides/01-toc.png")]);
}
