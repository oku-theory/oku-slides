//! t-1202: `AgentSettings` had public `selected` and `presets` fields, so code (mostly tests)
//! could point `selected` at no preset, and `active()` then panicked. The invariant now
//! holds by construction (t-1997: for both the simple and the complex target): every way to
//! build or change the settings checks it.

use std::collections::BTreeMap;

use oku_slides_i18n::{Localize, Localizer};
use oku_slides_platform::config::{AgentPreset, AgentSettings, Settings, Target};
use speculoos::prelude::*;

/// Fragment of the unknown-target rule's English text.
const UNKNOWN_TARGET: &str = "names no [agent.presets] entry";
/// Fragment of the one-launch rule's English text.
const PRESET_LAUNCH: &str = "needs a command";

fn faux() -> AgentPreset {
    AgentPreset::new("Faux", "/bin/faux", Vec::new())
}

fn only(id: &str) -> Target {
    Target::new(id, None)
}

fn defaults() -> AgentSettings {
    Settings::defaults().unwrap_or_else(|e| panic!("defaults: {e}")).agent
}

fn ids(agent: &AgentSettings) -> Vec<&str> {
    agent.presets().map(|(id, _)| id).collect()
}

#[test]
fn agent_settings_set_targets_unknown_preset_is_refused_and_keeps_the_targets() {
    let mut agent = defaults();
    let before = agent.clone();
    let err = agent.set_targets(only("claude"), only("mistral")).err().unwrap_or_else(|| panic!("must fail"));
    assert_that!(err.to_string()).contains(UNKNOWN_TARGET);
    assert_that!(agent).is_equal_to(before);
}

#[test]
fn agent_settings_new_with_unknown_target_is_refused_by_the_target_rule() {
    let presets = BTreeMap::from([("faux".to_owned(), faux())]);
    let err =
        AgentSettings::new(only("mistral"), only("faux"), None, presets).err().unwrap_or_else(|| panic!("must fail"));
    assert_that!(err.to_string()).contains(UNKNOWN_TARGET);
    let fr = Localizer::new(Some("fr"));
    let expected = fr.tr_with(
        "agent-settings-target-unknown-preset",
        &[("side", "simple".into()), ("target", "mistral".into()), ("known", "faux".into())],
    );
    assert_that!(err.localize(&fr)).is_equal_to(expected);
}

#[test]
fn agent_settings_new_with_preset_without_launch_is_refused_by_the_launch_rule() {
    let presets = BTreeMap::from([("x".to_owned(), AgentPreset::new("X", "", Vec::new()))]);
    let err = AgentSettings::new(only("x"), only("x"), None, presets).err().unwrap_or_else(|| panic!("new must fail"));
    assert_that!(err.to_string()).contains(PRESET_LAUNCH);
    let fr = Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr)).is_equal_to(fr.tr_with("agent-settings-preset-launch", &[("id", "x".into())]));
}

#[test]
fn agent_settings_insert_then_set_targets_makes_the_preset_the_complex_one() {
    let mut agent = defaults();
    agent.insert_preset("faux", faux()).unwrap_or_else(|e| panic!("insert: {e}"));
    agent.set_targets(only("claude"), only("faux")).unwrap_or_else(|e| panic!("set: {e}"));
    assert_that!(agent.complex_preset()).is_equal_to(&faux());
    assert_that!(agent.preset("claude")).is_some();
    assert_that!(ids(&agent)).is_equal_to(vec!["claude", "codex", "faux", "gemini", "omp"]);
}

#[test]
fn agent_settings_insert_preset_on_the_complex_id_replaces_it() {
    let mut agent = defaults();
    let count = agent.presets().count();
    agent.insert_preset("claude", faux()).unwrap_or_else(|e| panic!("insert: {e}"));
    assert_that!(agent.complex().preset.as_str()).is_equal_to("claude");
    assert_that!(agent.complex_preset()).is_equal_to(&faux());
    assert_that!(agent.presets().count()).is_equal_to(count);
}

#[test]
fn agent_settings_invalid_preset_on_the_complex_id_leaves_the_complex_preset() {
    let mut agent = defaults();
    let before = agent.complex_preset().clone();
    let err = agent
        .insert_preset("claude", AgentPreset::new("X", "", Vec::new()))
        .err()
        .unwrap_or_else(|| panic!("insert must fail"));
    assert_that!(err.to_string()).contains(PRESET_LAUNCH);
    assert_that!(agent.complex_preset()).is_equal_to(&before);
}

#[test]
fn agent_settings_presets_keep_id_order_when_a_target_sorts_last() {
    let mut agent = defaults();
    agent.insert_preset("zed", faux()).unwrap_or_else(|e| panic!("insert: {e}"));
    agent.set_targets(only("zed"), only("zed")).unwrap_or_else(|e| panic!("set: {e}"));
    assert_that!(ids(&agent)).is_equal_to(vec!["claude", "codex", "gemini", "omp", "zed"]);
}

#[test]
fn agent_settings_set_targets_back_and_forth_keeps_every_preset() {
    let mut agent = defaults();
    for id in ["omp", "codex", "claude", "omp"] {
        agent.set_targets(only(id), only(id)).unwrap_or_else(|e| panic!("set: {e}"));
        assert_that!(ids(&agent)).is_equal_to(vec!["claude", "codex", "gemini", "omp"]);
    }
}
