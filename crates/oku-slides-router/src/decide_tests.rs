use speculoos::prelude::*;

use super::*;

const THRESHOLD: f32 = 0.168;

fn p_simple(route: &Route) -> f32 {
    match route.reason {
        RouteReason::Decided { p_simple } => p_simple,
        other => panic!("not decided: {other:?}"),
    }
}

#[test]
fn decide_equal_logits_at_threshold_0_5_is_complex() {
    let route = decide(1.0, 1.0, 0.5);
    assert_that!(route.role).is_equal_to(Role::Complex);
    assert_that!(p_simple(&route)).is_equal_to(0.5);
}

#[test]
fn decide_p_simple_equal_to_threshold_is_complex() {
    // Equal logits give exactly 0.5, the threshold: strict `>`.
    assert_that!(decide(0.0, 0.0, 0.5).role).is_equal_to(Role::Complex);
}

#[test]
fn decide_equal_logits_at_default_threshold_is_simple() {
    assert_that!(decide(2.0, 2.0, THRESHOLD).role).is_equal_to(Role::Simple);
}

#[test]
fn decide_simple_far_ahead_is_simple() {
    let route = decide(10.0, 0.0, 0.5);
    assert_that!(route.role).is_equal_to(Role::Simple);
    assert_that!(p_simple(&route)).is_greater_than(0.99);
}

#[test]
fn decide_complex_far_ahead_is_complex() {
    assert_that!(decide(0.0, 10.0, THRESHOLD).role).is_equal_to(Role::Complex);
}

#[test]
fn decide_nan_logit_is_complex() {
    assert_that!(decide(f32::NAN, 0.0, THRESHOLD).role).is_equal_to(Role::Complex);
}

#[test]
fn route_serializes_as_snake_case() {
    let routes = [
        decide(10.0, 0.0, THRESHOLD),
        Route { role: Role::Complex, reason: RouteReason::Rule(HardRule::NotDeck) },
        Route { role: Role::Complex, reason: RouteReason::Fallback(Fallback::TooSlow) },
    ];
    insta::assert_json_snapshot!(routes);
}
