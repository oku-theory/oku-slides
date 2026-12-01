use std::fs;
use std::path::Path;

use oku_slides_platform::config::Settings;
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
    settings.agent.selected().to_owned()
}

#[test]
fn settings_unknown_preset_is_refused() {
    let dir = tempdir();
    let spec = AgentSpec { preset: "no-such-agent".into(), model: None };
    let got = run_settings(&base(), dir.path(), &spec, &scenario(dir.path(), "")).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayCliErrorKind::UnknownPreset);
}

#[test]
fn settings_locale_from_scenario() {
    let dir = tempdir();
    let base = base();
    let spec = AgentSpec { preset: known_preset(&base), model: None };
    let got = run_settings(&base, dir.path(), &spec, &scenario(dir.path(), "locale = \"fr\"\n"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.i18n.locale).is_equal_to(Some("fr".to_owned()));
}

#[test]
fn settings_paths_and_model_are_the_run_own() {
    let dir = tempdir();
    let base = base();
    let preset = known_preset(&base);
    let spec = AgentSpec { preset: preset.clone(), model: Some("m-test".into()) };
    let got = run_settings(&base, dir.path(), &spec, &scenario(dir.path(), "")).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.paths.data()).is_equal_to(dir.path().join("data"));
    assert_that!(got.paths.decks).is_equal_to(Some(dir.path().join("decks")));
    assert_that!(got.paths.instructions()).is_equal_to(dir.path().join("instructions"));
    assert_that!(got.paths.themes()).is_equal_to(dir.path().join("data").join("themes"));
    assert_that!(got.agent.selected()).is_equal_to(preset.as_str());
    let model = got.agent.preset(&preset).and_then(|p| p.model.clone());
    assert_that!(model).is_equal_to(Some("m-test".to_owned()));
    assert_that!(got.usage.store_in_deck).is_true();
}
