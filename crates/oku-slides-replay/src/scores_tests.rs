use speculoos::prelude::*;

use super::*;
use crate::ReplayErrorKind;

fn scores(v: [f32; 6]) -> Scores {
    Scores {
        layout_richness: v[0],
        widget_craft: v[1],
        hierarchy_polish: v[2],
        defects: v[3],
        instruction_fidelity: v[4],
        fact_fidelity: v[5],
    }
}

#[test]
fn weights_headline_default_weights() {
    let headline = Weights::default().headline(&scores([5.0, 5.0, 3.0, 3.0, 1.0, 1.0]));
    assert_that!(headline).is_close_to(3.667, 0.001);
}

#[test]
fn weights_validate_zero_sum_is_refused() {
    let zero = Weights {
        layout_richness: 0.0,
        widget_craft: 0.0,
        hierarchy_polish: 0.0,
        defects: 0.0,
        instruction_fidelity: 0.0,
        fact_fidelity: 0.0,
    };
    let err = zero.validate().expect_err("zero sum");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::BadWeights);
}

#[test]
fn weights_validate_nan_is_refused() {
    let nan = Weights { defects: f32::NAN, ..Weights::default() };
    let err = nan.validate().expect_err("nan");
    assert_that!(err.kind()).is_equal_to(ReplayErrorKind::BadWeights);
}

#[test]
fn weights_validate_negative_is_refused() {
    let negative = Weights { defects: -1.0, ..Weights::default() };
    assert_that!(negative.validate().expect_err("negative").kind()).is_equal_to(ReplayErrorKind::BadWeights);
}

#[test]
fn weights_validate_defaults_are_accepted() {
    assert_that!(Weights::default().validate()).is_ok();
}

#[test]
fn judged_unjudged_round_trips() {
    let judged = Judged::Unjudged { raw: "x".into(), reason: "judge-timeout".into() };
    let back: Judged = round_trip(&judged);
    assert_that!(back).is_equal_to(judged);
}

fn round_trip(j: &Judged) -> Judged {
    let text = toml_edit::ser::to_string(&Wrapper { j: j.clone() }).expect("serialize");
    toml_edit::de::from_str::<Wrapper>(&text).expect("deserialize").j
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Wrapper {
    j: Judged,
}

#[test]
fn judged_verdict_round_trips_through_json() {
    let sample = Verdict {
        scores: scores([4.0, 3.5, 3.0, 5.0, 4.0, 4.5]),
        per_slide: vec![SlideComment { slide: 1, comment: "clear title".into() }],
        summary: "tidy".into(),
    };
    let judged = Judged::Verdict {
        samples: vec![sample.clone()],
        mean: sample.scores,
        headline: 3.9,
        spread: 0.0,
        cost_usd: Some(0.25),
    };
    let text = serde_json::to_string(&judged).expect("serialize");
    assert_that!(text.as_str()).contains("\"status\":\"verdict\"");
    let back: Judged = serde_json::from_str(&text).expect("deserialize");
    assert_that!(back).is_equal_to(judged);
}
