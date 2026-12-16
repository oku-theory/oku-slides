use std::collections::{BTreeMap, HashMap};

use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use speculoos::prelude::*;

use super::*;
use crate::config::Settings;

fn faux() -> AgentPreset {
    AgentPreset::new("Faux", "/bin/faux", Vec::new())
}

fn target(text: &str) -> Target {
    Target::parse(text).unwrap()
}

fn defaults() -> AgentSettings {
    Settings::defaults().unwrap().agent
}

fn load(toml: &str, vars: &[(&str, &str)]) -> Result<Settings, crate::config::ConfigError> {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("config.toml");
    std::fs::write(&file, toml).unwrap();
    let map: HashMap<String, String> = vars.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    Settings::from_sources(Some(&file), Settings::environment().source(Some(map)))
}

#[test]
fn target_parse_preset_only() {
    assert_that!(Target::parse("claude")).is_equal_to(Some(Target::new("claude", None)));
}

#[test]
fn target_parse_model_keeps_slashes_and_colons() {
    let t = target("omp:deepseek/deepseek-chat:v3");
    assert_that!((t.preset.as_str(), t.model.as_deref())).is_equal_to(("omp", Some("deepseek/deepseek-chat:v3")));
}

#[rstest]
#[case::empty_model("omp:")]
#[case::empty_preset(":model")]
#[case::empty("")]
#[case::only_colon(":")]
fn target_parse_empty_part_is_malformed(#[case] text: &str) {
    assert_that!(Target::parse(text)).is_none();
}

#[rstest]
#[case("claude")]
#[case("omp:deepseek/deepseek-chat:v3")]
fn target_displays_as_it_parses(#[case] text: &str) {
    assert_that!(target(text).to_string()).is_equal_to(text.to_owned());
}

#[test]
fn default_targets_are_claude_and_equal() {
    let agent = defaults();
    assert_that!((agent.simple().clone(), agent.complex().clone()))
        .is_equal_to((Target::new("claude", None), Target::new("claude", None)));
    assert_that!(agent.routed()).is_false();
}

#[test]
fn different_targets_are_routed() {
    let mut agent = defaults();
    agent.set_targets(target("omp:deepseek/deepseek-chat"), target("claude:claude-sonnet-5-5")).unwrap();
    assert_that!(agent.routed()).is_true();
    let same_preset_other_model = load("[agent]\nsimple = \"claude:haiku\"\n", &[]).unwrap();
    assert_that!(same_preset_other_model.agent.routed()).is_true();
}

#[test]
fn unknown_preset_target_is_refused() {
    let presets = BTreeMap::from([("faux".to_owned(), faux())]);
    let err = AgentSettings::new(target("faux"), target("mistral:x"), None, presets).unwrap_err();
    assert_that!(err.to_string()).contains("agent.complex = \"mistral:x\" names no [agent.presets] entry");
    let fr = Localizer::new(Some("fr"));
    let expected = fr.tr_with(
        "agent-settings-target-unknown-preset",
        &[("side", "complex".into()), ("target", "mistral:x".into()), ("known", "faux".into())],
    );
    assert_that!(err.localize(&fr)).is_equal_to(expected);
    assert_that!(err.localize(&fr)).contains("connus");
    assert_that!(err.localize(&fr)).contains("complex");
}

#[test]
fn unknown_preset_on_the_simple_side_names_simple() {
    let err = load("[agent]\nsimple = \"mistral\"\n", &[]).unwrap_err();
    assert_that!(crate::errors::one_line(&err)).contains("agent.simple = \"mistral\"");
}

#[rstest]
#[case::empty_model("omp:", "simple")]
#[case::empty_preset(":model", "complex")]
fn malformed_target_is_refused_naming_the_side(#[case] text: &str, #[case] side: &str) {
    let toml = format!("[agent]\n{side} = \"{text}\"\n");
    let err = load(&toml, &[]).unwrap_err();
    assert_that!(crate::errors::one_line(&err)).contains(format!("agent.{side} = \"{text}\" must be"));
}

#[test]
fn malformed_target_error_speaks_the_fluent_message_in_french() {
    let raw = RawAgentSettings {
        simple: "omp:".to_owned(),
        complex: "claude".to_owned(),
        router_threshold: 0.168,
        fulfilment_judge: String::new(),
        presets: BTreeMap::new(),
        selected: None,
    };
    let err = raw.check().unwrap_err();
    let fr = Localizer::new(Some("fr"));
    let expected =
        fr.tr_with("agent-settings-target-malformed", &[("side", "simple".into()), ("target", "omp:".into())]);
    assert_that!(err.localize(&fr)).is_equal_to(expected);
    assert_that!(err.localize(&fr)).contains("sans partie vide");
}

#[test]
fn legacy_selected_and_preset_model_still_load() {
    let toml = "[agent]\nselected = \"codex\"\n[agent.presets.codex]\nmodel = \"gpt-5-codex\"\n";
    let s = load(toml, &[]).unwrap();
    assert_that!((s.agent.simple().clone(), s.agent.complex().clone()))
        .is_equal_to((Target::new("claude", None), Target::new("claude", None)));
    assert_that!(s.agent.preset("codex").map(|p| p.command.as_str())).is_equal_to(Some("npx"));
}

#[test]
fn legacy_selected_and_preset_model_are_logged_as_ignored() {
    use tracing_subscriber::filter::LevelFilter;
    use tracing_subscriber::layer::{Layer, SubscriberExt};
    let ring: &'static crate::log_ring::LogRing = Box::leak(Box::new(crate::log_ring::LogRing::new()));
    let layer = crate::log_ring::RingLayer::new(ring, None).with_filter(LevelFilter::WARN);
    let toml = "[agent]\nselected = \"codex\"\n[agent.presets.codex]\nmodel = \"gpt-5-codex\"\n";
    tracing::subscriber::with_default(tracing_subscriber::registry().with(layer), || {
        load(toml, &[]).unwrap();
    });
    let said: Vec<String> = ring.lines().into_iter().map(|l| l.message).collect();
    assert_that!(said.iter().any(|m| m.contains("agent.selected is ignored"))).is_true();
    assert_that!(said.iter().any(|m| m.contains("agent.presets.<id>.model is ignored") && m.contains("codex")))
        .is_true();
}

#[test]
fn a_config_without_removed_keys_logs_no_warning() {
    use tracing_subscriber::filter::LevelFilter;
    use tracing_subscriber::layer::{Layer, SubscriberExt};
    let ring: &'static crate::log_ring::LogRing = Box::leak(Box::new(crate::log_ring::LogRing::new()));
    let layer = crate::log_ring::RingLayer::new(ring, None).with_filter(LevelFilter::WARN);
    tracing::subscriber::with_default(tracing_subscriber::registry().with(layer), || {
        load("[agent]\nsimple = \"claude\"\n", &[]).unwrap();
    });
    assert_that!(ring.lines().iter().any(|l| l.message.contains("is ignored"))).is_false();
}

#[test]
fn legacy_selected_naming_a_retired_agent_still_loads() {
    let s = load("[agent]\nselected = \"local\"\n", &[]).unwrap();
    assert_that!(s.agent.complex().preset.as_str()).is_equal_to("claude");
}

#[test]
fn env_simple_overrides_the_simple_target() {
    let s = load("[agent]\nsimple = \"claude\"\n", &[("OKU_SLIDES_AGENT__SIMPLE", "omp:deepseek/deepseek-chat:v3")])
        .unwrap();
    assert_that!(s.agent.simple().clone()).is_equal_to(target("omp:deepseek/deepseek-chat:v3"));
    assert_that!(s.agent.complex().clone()).is_equal_to(target("claude"));
    assert_that!(s.agent.routed()).is_true();
}

#[test]
fn set_targets_with_an_unknown_preset_keeps_the_targets() {
    let mut agent = defaults();
    let before = agent.clone();
    assert_that!(agent.set_targets(target("claude"), target("mistral"))).is_err();
    assert_that!(agent).is_equal_to(before);
}

#[test]
fn insert_preset_on_the_complex_preset_replaces_it() {
    let mut agent = defaults();
    let count = agent.presets().count();
    agent.insert_preset("claude", faux()).unwrap();
    assert_that!(agent.complex_preset()).is_equal_to(&faux());
    assert_that!(agent.presets().count()).is_equal_to(count);
}

#[test]
fn default_router_threshold_is_0_168() {
    let s = load("", &[]).unwrap();
    assert_that!(s.agent.router_threshold()).is_equal_to(0.168_f32);
}

#[test]
fn env_router_threshold_overrides_the_default() {
    let s = load("", &[("OKU_SLIDES_AGENT__ROUTER_THRESHOLD", "0.4")]).unwrap();
    assert_that!(s.agent.router_threshold()).is_equal_to(0.4_f32);
}

#[rstest]
#[case::zero(0.0)]
#[case::one(1.0)]
#[case::negative(-0.1)]
#[case::above_one(1.5)]
#[case::nan(f32::NAN)]
fn router_threshold_out_of_range_is_refused(#[case] value: f32) {
    let mut agent = defaults();
    let err = agent.set_router_threshold(value).unwrap_err();
    assert_that!(agent.router_threshold()).is_equal_to(0.168_f32);
    assert_that!(err.to_string()).contains("agent.router_threshold");
    let fr = Localizer::new(Some("fr"));
    let expected = fr.tr_with("agent-settings-router-threshold-out-of-range", &[("value", value.to_string().into())]);
    assert_that!(err.localize(&fr)).is_equal_to(expected);
    assert_that!(err.localize(&fr)).contains("strictement entre 0 et 1");
}

#[test]
fn router_threshold_out_of_range_in_config_is_a_load_error() {
    let err = load("[agent]\nrouter_threshold = 1.0\n", &[]).unwrap_err();
    assert_that!(crate::errors::one_line(&err)).contains("agent.router_threshold = 1");
}

fn confined_faux() -> AgentPreset {
    faux().with_confine(Confinement::ClaudeCode)
}

#[test]
fn fulfilment_judge_empty_reads_as_none() {
    let s = load("[agent]\nfulfilment_judge = \"\"\n", &[]).unwrap();
    assert_that!(s.agent.fulfilment_judge()).is_none();
}

#[test]
fn fulfilment_judge_missing_key_reads_as_none() {
    let s = load("[agent]\nsimple = \"claude\"\n", &[]).unwrap();
    assert_that!(s.agent.fulfilment_judge()).is_none();
    assert_that!(defaults().fulfilment_judge()).is_none();
}

#[test]
fn fulfilment_judge_with_model_parses() {
    let s = load("[agent]\nfulfilment_judge = \"claude:claude-haiku-5-5\"\n", &[]).unwrap();
    assert_that!(s.agent.fulfilment_judge().cloned())
        .is_equal_to(Some(Target::new("claude", Some("claude-haiku-5-5".to_owned()))));
}

#[test]
fn fulfilment_judge_malformed_is_refused_naming_the_setting() {
    let err = load("[agent]\nfulfilment_judge = \"claude:\"\n", &[]).unwrap_err();
    assert_that!(crate::errors::one_line(&err)).contains("agent.fulfilment_judge = \"claude:\" must be");
}

#[test]
fn fulfilment_judge_unknown_preset_is_refused() {
    let presets = BTreeMap::from([("faux".to_owned(), confined_faux())]);
    let err = AgentSettings::new(target("faux"), target("faux"), Some(target("mistral")), presets).unwrap_err();
    assert_that!(matches!(&err.0, AgentSettingsInner::TargetUnknownPreset { side: Side::FulfilmentJudge, .. }))
        .is_true();
    let fr = Localizer::new(Some("fr"));
    let expected = fr.tr_with(
        "agent-settings-target-unknown-preset",
        &[("side", "fulfilment_judge".into()), ("target", "mistral".into()), ("known", "faux".into())],
    );
    assert_that!(err.localize(&fr)).is_equal_to(expected);
    assert_that!(err.localize(&fr)).contains("fulfilment_judge");
}

#[test]
fn fulfilment_judge_on_an_unconfined_preset_is_refused() {
    let presets = BTreeMap::from([("faux".to_owned(), faux())]);
    let err = AgentSettings::new(target("faux"), target("faux"), Some(target("faux")), presets).unwrap_err();
    assert_that!(matches!(&err.0, AgentSettingsInner::FulfilmentJudgeUnconfined { .. })).is_true();
    let fr = Localizer::new(Some("fr"));
    assert_that!(err.localize(&fr)).is_equal_to(fr.tr("agent-settings-fulfilment-judge-unconfined"));
    assert_that!(err.localize(&fr)).contains("fulfilment_judge");
    assert_that!(err.localize(&fr))
        .is_not_equal_to(Localizer::new(Some("en")).tr("agent-settings-fulfilment-judge-unconfined"));
}

#[test]
fn fulfilment_judge_in_config_on_an_unconfined_preset_is_a_load_error() {
    let toml = "[agent]\nfulfilment_judge = \"codex\"\n";
    assert_that!(load(toml, &[])).is_err();
}

#[test]
fn fulfilment_judge_env_override_sets_it() {
    let s = load("", &[("OKU_SLIDES_AGENT__FULFILMENT_JUDGE", "claude:claude-haiku-5-5")]).unwrap();
    assert_that!(s.agent.fulfilment_judge().cloned())
        .is_equal_to(Some(Target::new("claude", Some("claude-haiku-5-5".to_owned()))));
}

#[test]
fn preset_without_confine_reads_as_none() {
    assert_that!(faux().confine()).is_none();
    assert_that!(defaults().preset("codex").unwrap().confine()).is_none();
}

#[test]
fn claude_preset_is_confined() {
    assert_that!(defaults().preset("claude").unwrap().confine()).is_equal_to(Some(Confinement::ClaudeCode));
}

#[test]
fn a_user_preset_opts_in_with_confine() {
    let toml = "[agent.presets.mine]\nname = \"Mine\"\ncommand = \"/bin/mine\"\nconfine = \"claude_code\"\n";
    let s = load(toml, &[("OKU_SLIDES_AGENT__FULFILMENT_JUDGE", "mine")]).unwrap();
    assert_that!(s.agent.preset("mine").unwrap().confine()).is_equal_to(Some(Confinement::ClaudeCode));
    assert_that!(s.agent.fulfilment_judge().cloned()).is_equal_to(Some(target("mine")));
}

#[test]
fn set_fulfilment_judge_checks_and_can_clear() {
    let mut agent = defaults();
    agent.set_fulfilment_judge(Some(target("claude:claude-haiku-5-5"))).unwrap();
    assert_that!(agent.fulfilment_judge().cloned()).is_equal_to(Some(target("claude:claude-haiku-5-5")));
    let before = agent.clone();
    assert_that!(agent.set_fulfilment_judge(Some(target("codex")))).is_err();
    assert_that!(agent.set_fulfilment_judge(Some(target("mistral")))).is_err();
    assert_that!(agent.clone()).is_equal_to(before);
    agent.set_fulfilment_judge(None).unwrap();
    assert_that!(agent.fulfilment_judge()).is_none();
}

#[test]
fn inserting_an_unconfined_preset_under_the_judge_is_refused() {
    let mut agent = defaults();
    agent.set_fulfilment_judge(Some(target("claude"))).unwrap();
    let before = agent.clone();
    let err = agent.insert_preset("claude", faux()).unwrap_err();
    assert_that!(matches!(&err.0, AgentSettingsInner::FulfilmentJudgeUnconfined { .. })).is_true();
    assert_that!(agent).is_equal_to(before);
    agent.insert_preset("claude", confined_faux()).unwrap();
    assert_that!(agent.preset("claude").unwrap().confine()).is_equal_to(Some(Confinement::ClaudeCode));
}

#[test]
fn inserting_an_unconfined_preset_while_the_judge_is_off_is_allowed() {
    let mut agent = defaults();
    agent.insert_preset("claude", faux()).unwrap();
    assert_that!(agent.preset("claude").unwrap().confine()).is_none();
}

#[test]
fn side_keys_are_distinct() {
    let keys = [Side::Simple, Side::Complex, Side::FulfilmentJudge].map(Side::key);
    assert_that!(keys).is_equal_to(["simple", "complex", "fulfilment_judge"]);
}
