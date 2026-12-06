use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_platform::config::{Settings, Target};
use oku_slides_platform::storage::Storage;
use oku_slides_replay::{AgentSpec, Scenario};
use speculoos::prelude::*;

use super::*;
use crate::replay::errors::ReplayCliErrorKind;

fn tempdir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"))
}

fn scenario(dir: &Path, header: &str) -> Scenario {
    let path = dir.join("scenario.toml");
    fs::write(&path, format!("name = \"s\"\n{header}\n[[steps]]\nid = 1\nprompt = \"p\"\n"))
        .unwrap_or_else(|e| panic!("write: {e}"));
    let storage = Storage::local().unwrap_or_else(|e| panic!("storage: {e}"));
    Scenario::load(&storage, &path).unwrap_or_else(|e| panic!("load: {e}"))
}

fn base() -> Settings {
    Settings::defaults().unwrap_or_else(|e| panic!("defaults: {e}"))
}

fn known_preset(settings: &Settings) -> String {
    settings.agent.complex().preset.clone()
}

#[test]
fn settings_unknown_preset_is_refused() {
    let dir = tempdir();
    let spec = AgentSpec::single(Target::new("no-such-agent", None));
    let got = run_settings(&base(), dir.path(), &spec, &scenario(dir.path(), "")).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayCliErrorKind::UnknownPreset);
}

#[test]
fn settings_locale_from_scenario() {
    let dir = tempdir();
    let base = base();
    let spec = AgentSpec::single(Target::new(known_preset(&base), None));
    let got = run_settings(&base, dir.path(), &spec, &scenario(dir.path(), "locale = \"fr\"\n"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.i18n.locale).is_equal_to(Some("fr".to_owned()));
}

#[test]
fn settings_paths_and_model_are_the_run_own() {
    let dir = tempdir();
    let base = base();
    let preset = known_preset(&base);
    let spec = AgentSpec::single(Target::new(preset.clone(), Some("m-test".into())));
    let got = run_settings(&base, dir.path(), &spec, &scenario(dir.path(), "")).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.paths.data()).is_equal_to(dir.path().join("data"));
    assert_that!(got.paths.decks).is_equal_to(Some(dir.path().join("decks")));
    assert_that!(got.paths.instructions()).is_equal_to(dir.path().join("instructions"));
    assert_that!(got.paths.themes()).is_equal_to(dir.path().join("data").join("themes"));
    let run = Target::new(preset, Some("m-test".to_owned()));
    assert_that!((got.agent.simple().clone(), got.agent.complex().clone())).is_equal_to((run.clone(), run));
    assert_that!(got.usage.store_in_deck).is_true();
}

#[test]
fn run_settings_sets_both_targets() {
    let dir = tempdir();
    let base = base();
    let preset = known_preset(&base);
    let spec = AgentSpec {
        simple: Target::new(preset.clone(), Some("m-simple".into())),
        complex: Target::new(preset.clone(), Some("m-complex".into())),
    };
    let got = run_settings(&base, dir.path(), &spec, &scenario(dir.path(), "")).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.agent.simple().clone()).is_equal_to(spec.simple.clone());
    assert_that!(got.agent.complex().clone()).is_equal_to(spec.complex.clone());
    assert_that!(got.agent.routed()).is_true();
}

#[test]
fn run_settings_refuses_an_unknown_preset_on_either_side() {
    let dir = tempdir();
    let base = base();
    let spec =
        AgentSpec { simple: Target::new("no-such-agent", None), complex: Target::new(known_preset(&base), None) };
    let got = run_settings(&base, dir.path(), &spec, &scenario(dir.path(), "")).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayCliErrorKind::UnknownPreset);
}

#[test]
fn run_settings_keeps_the_base_models_folder() {
    let dir = tempdir();
    let mut base = base();
    base.paths.models = None;
    base.paths.data = Some(PathBuf::from("/base/data"));
    let preset = known_preset(&base);
    let spec = AgentSpec::single(Target::new(preset, None));
    let got = run_settings(&base, dir.path(), &spec, &scenario(dir.path(), "")).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.paths.models()).is_equal_to(PathBuf::from("/base/data/models"));
}
