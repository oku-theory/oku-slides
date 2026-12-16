use std::fs;
use std::path::{Path, PathBuf};

use oku_slides_i18n::Localize;
use oku_slides_platform::config::{AgentPreset, Settings, Target};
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
    let got = run_settings(&base(), dir.path(), &spec, None, &scenario(dir.path(), "")).map_err(|e| e.kind());
    assert_that!(got).is_err_containing(ReplayCliErrorKind::UnknownPreset);
}

#[test]
fn settings_locale_from_scenario() {
    let dir = tempdir();
    let base = base();
    let spec = AgentSpec::single(Target::new(known_preset(&base), None));
    let got = run_settings(&base, dir.path(), &spec, None, &scenario(dir.path(), "locale = \"fr\"\n"))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.i18n.locale).is_equal_to(Some("fr".to_owned()));
}

#[test]
fn settings_paths_and_model_are_the_run_own() {
    let dir = tempdir();
    let base = base();
    let preset = known_preset(&base);
    let spec = AgentSpec::single(Target::new(preset.clone(), Some("m-test".into())));
    let got = run_settings(&base, dir.path(), &spec, None, &scenario(dir.path(), "")).unwrap_or_else(|e| panic!("{e}"));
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
    let got = run_settings(&base, dir.path(), &spec, None, &scenario(dir.path(), "")).unwrap_or_else(|e| panic!("{e}"));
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
    let got = run_settings(&base, dir.path(), &spec, None, &scenario(dir.path(), "")).map_err(|e| e.kind());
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
    let got = run_settings(&base, dir.path(), &spec, None, &scenario(dir.path(), "")).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.paths.models()).is_equal_to(PathBuf::from("/base/data/models"));
}

fn judged_base() -> (Settings, String) {
    let mut base = base();
    let confined = base
        .agent
        .presets()
        .find(|(_, p)| p.confine().is_some())
        .map_or_else(|| panic!("no confined preset"), |(id, _)| id.to_owned());
    base.agent.set_fulfilment_judge(Some(Target::new(confined.clone(), None))).unwrap_or_else(|e| panic!("{e}"));
    (base, confined)
}

#[test]
fn run_settings_sets_the_fulfilment_judge() {
    let dir = tempdir();
    let base = base();
    let (_, confined) = judged_base();
    let spec = AgentSpec::single(Target::new(known_preset(&base), None));
    let judge = Target::new(confined, Some("m-judge".into()));
    let got = run_settings(&base, dir.path(), &spec, Some(&judge), &scenario(dir.path(), ""))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.agent.fulfilment_judge().cloned()).is_equal_to(Some(judge));
}

#[test]
fn run_settings_without_the_flag_turns_the_judge_off() {
    let dir = tempdir();
    let (base, _) = judged_base();
    assert_that!(base.agent.fulfilment_judge().is_some()).is_true();
    let spec = AgentSpec::single(Target::new(known_preset(&base), None));
    let got = run_settings(&base, dir.path(), &spec, None, &scenario(dir.path(), "")).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(got.agent.fulfilment_judge().cloned()).is_none();
}

#[test]
fn run_settings_refuses_an_unknown_or_unconfined_fulfilment_preset() {
    let dir = tempdir();
    let mut base = base();
    let unconfined = AgentPreset::new("plain", "plain-agent", Vec::new());
    base.agent.insert_preset("plain", unconfined).unwrap_or_else(|e| panic!("{e}"));
    let spec = AgentSpec::single(Target::new(known_preset(&base), None));
    for preset in ["no-such-agent", "plain"] {
        let judge = Target::new(preset, None);
        let got = run_settings(&base, dir.path(), &spec, Some(&judge), &scenario(dir.path(), "")).map_err(|e| e.kind());
        assert_that!(got).named(preset).is_err_containing(ReplayCliErrorKind::AgentSettings);
    }
    let judge = Target::new("plain", None);
    let err = run_settings(&base, dir.path(), &spec, Some(&judge), &scenario(dir.path(), ""))
        .err()
        .unwrap_or_else(|| panic!("accepted"));
    let fr = oku_slides_i18n::Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr).contains("agent.fulfilment_judge")).is_true();
    assert_that!(err.localize(&fr)).is_not_equal_to(err.localize(oku_slides_i18n::english()));
}
