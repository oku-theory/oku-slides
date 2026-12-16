use oku_slides_platform::config::{AgentPreset, AgentSettings, Target};
use oku_slides_router::{Fallback, HardRule};
use oku_slides_session::{Platform, Settings};
use speculoos::prelude::*;

use super::*;
use crate::choice::AgentChoice;

/// A platform on `data` with presets `faux` and `bis`, turns sent to `simple` or `complex`.
fn platform(data: &std::path::Path, simple: Target, complex: Target) -> Platform {
    let mut settings = Settings::defaults().unwrap_or_else(|e| panic!("settings: {e}"));
    settings.paths.data = Some(data.to_path_buf());
    settings.paths.decks = Some(data.join("decks"));
    let presets = [
        ("faux".to_owned(), AgentPreset::new("Faux", "fake", vec![])),
        ("bis".to_owned(), AgentPreset::new("Bis", "true", vec![])),
    ]
    .into_iter()
    .collect();
    settings.agent = AgentSettings::new(simple, complex, None, presets).unwrap_or_else(|e| panic!("agent: {e}"));
    Platform::with_settings(settings).unwrap_or_else(|e| panic!("platform: {e}"))
}

fn complex_link(platform: &Platform) -> Link {
    let complex = platform.settings.agent.complex();
    let launch = AgentChoice::launch_of(platform.settings.agent.complex_preset(), platform);
    Link::for_preset(&complex.preset, launch, complex.model.clone(), platform.storage.clone())
}

#[test]
fn equal_targets_never_start_the_router() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temp dir: {e}"));
    let platform = platform(dir.path(), Target::new("faux", Some("m".into())), Target::new("faux", Some("m".into())));
    let link = complex_link(&platform);
    assert_that!(Routing::from_settings(&platform, &link)).is_none();
}

#[test]
fn same_preset_targets_route_on_the_complex_link_with_the_simple_model() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temp dir: {e}"));
    let platform = platform(dir.path(), Target::new("faux", Some("small".into())), Target::new("faux", None));
    let link = complex_link(&platform);
    let routing = Routing::from_settings(&platform, &link);
    assert_that!(routing.as_ref().is_some_and(|r| r.simple.shares(&link))).is_true();
    assert_that!(routing.and_then(|r| r.simple_model)).is_equal_to(Some("small".to_owned()));
}

#[test]
fn other_preset_targets_route_on_a_link_of_their_own() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temp dir: {e}"));
    let platform = platform(dir.path(), Target::new("bis", None), Target::new("faux", None));
    let link = complex_link(&platform);
    let routing = Routing::from_settings(&platform, &link);
    assert_that!(routing.as_ref().is_some_and(|r| !r.simple.shares(&link))).is_true();
    assert_that!(routing.as_ref().and_then(|r| r.simple.preset())).is_equal_to(Some("bis".to_owned()));
}

#[test]
fn simple_lane_sharing_the_complex_link_keeps_its_session_under_its_own_key() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temp dir: {e}"));
    let platform = platform(dir.path(), Target::new("faux", Some("small".into())), Target::new("faux", None));
    let link = complex_link(&platform);
    let routing = Routing::from_settings(&platform, &link).unwrap_or_else(|| panic!("routed"));
    let lane = Lane::simple(&routing, &link);
    assert_that!(lane.agent).is_equal_to(link.simple_agent_id());
    assert_that!(lane.model).is_equal_to(Some("small".to_owned()));
    assert_that!(Lane::of(&link, None).agent).is_equal_to(link.agent_id());
}

#[test]
fn simple_lane_on_its_own_link_keeps_its_session_under_that_agent() {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("temp dir: {e}"));
    let platform = platform(dir.path(), Target::new("bis", None), Target::new("faux", None));
    let link = complex_link(&platform);
    let routing = Routing::from_settings(&platform, &link).unwrap_or_else(|| panic!("routed"));
    assert_that!(Lane::simple(&routing, &link).agent).is_equal_to(routing.simple.agent_id());
}

#[test]
fn usage_route_names_the_role_and_the_reason() {
    let decided = Route { role: Role::Simple, reason: RouteReason::Decided { p_simple: 0.734 } };
    let rule = Route { role: Role::Complex, reason: RouteReason::Rule(HardRule::NotDeck) };
    let fallback = Route { role: Role::Complex, reason: RouteReason::Fallback(Fallback::TooSlow) };
    let named = |r: &Route| {
        let u = usage_route(r);
        (u.role, u.reason)
    };
    assert_that!(named(&decided)).is_equal_to(("simple".to_owned(), "decided:0.73".to_owned()));
    assert_that!(named(&rule)).is_equal_to(("complex".to_owned(), "rule:not_deck".to_owned()));
    assert_that!(named(&fallback)).is_equal_to(("complex".to_owned(), "fallback:too_slow".to_owned()));
}
