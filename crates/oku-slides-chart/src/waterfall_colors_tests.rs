use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::*;
use crate::ChartErrorKind;

fn option(v: Value) -> ChartOption {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("{e}"))
}

/// Rows `a` (+10), `b` (-4), `c` (empty), `t` (total), ids `r-a`…`r-t`.
fn dataset() -> Value {
    json!({
        "source": [["Item", "Amount", "Total"], ["a", 10, false], ["b", -4, false], ["c", null, false], ["t", null, true]],
        "ids": ["h", "r-a", "r-b", "r-c", "r-t"]
    })
}

fn waterfall(style: &Value) -> ChartOption {
    option(json!({ "dataset": dataset(), "series": [{ "type": "waterfall" }], "waterfall": style }))
}

fn palette() -> Vec<String> {
    vec!["#111111".into(), "#222222".into(), "#333333".into()]
}

fn fills_of(o: &ChartOption) -> WaterfallFills {
    let dataset = o.dataset.clone().unwrap_or_default();
    match waterfall_fills(o, &dataset, &palette()) {
        Ok(Some(f)) => f,
        other => panic!("waterfall fills expected: {other:?}"),
    }
}

fn fill(auto: &str, set: Option<&str>) -> Fill {
    Fill { auto: Some(auto.into()), set: set.map(str::to_owned) }
}

#[test]
fn waterfall_fills_without_style_takes_the_palette_by_kind() {
    let f = fills_of(&waterfall(&Value::Null));
    assert_that!(f.kinds).is_equal_to(KindColors {
        increase: fill("#333333", None),
        decrease: fill("#222222", None),
        total: fill("#111111", None),
    });
    let drawn: Vec<_> = f.rows.iter().map(Fill::drawn).collect();
    assert_that!(drawn).is_equal_to(vec![Some("#333333"), Some("#222222"), Some("#333333"), Some("#111111")]);
}

#[test]
fn waterfall_fills_kind_colors_override_the_palette_normalized() {
    let f = fills_of(&waterfall(&json!({ "colors": { "increase": "#0F0", "total": "#ABCDEF" } })));
    assert_that!(f.kinds.increase).is_equal_to(fill("#333333", Some("#00ff00")));
    assert_that!(f.kinds.decrease).is_equal_to(fill("#222222", None));
    assert_that!(f.kinds.total).is_equal_to(fill("#111111", Some("#abcdef")));
    let drawn: Vec<_> = f.rows.iter().map(Fill::drawn).collect();
    assert_that!(drawn).is_equal_to(vec![Some("#00ff00"), Some("#222222"), Some("#00ff00"), Some("#abcdef")]);
}

#[test]
fn waterfall_fills_row_color_wins_over_its_kind_and_keeps_it_as_auto() {
    let f = fills_of(&waterfall(&json!({
        "colors": { "decrease": "#ff0000" },
        "rowColors": { "r-b": "#00F", "r-t": "#123456", "gone": "#999999" }
    })));
    assert_that!(f.rows).is_equal_to(vec![
        fill("#333333", None),
        fill("#ff0000", Some("#0000ff")),
        fill("#333333", None),
        fill("#111111", Some("#123456")),
    ]);
}

#[test]
fn waterfall_fills_without_row_ids_colors_no_row() {
    let mut o = waterfall(&json!({ "rowColors": { "r-a": "#000000" } }));
    if let Some(d) = o.dataset.as_mut() {
        d.ids.clear();
    }
    let f = fills_of(&o);
    assert_that!(f.rows.iter().all(|r| r.set.is_none())).is_true();
}

#[test]
fn waterfall_fills_option_palette_replaces_the_theme_one() {
    let mut o = waterfall(&Value::Null);
    o.color = Some(vec!["#aaaaaa".into()]);
    let f = fills_of(&o);
    assert_that!(f.kinds.total).is_equal_to(fill("#aaaaaa", None));
    assert_that!(f.kinds.decrease).is_equal_to(Fill::default());
}

#[test]
fn waterfall_fills_other_series_type_returns_none() {
    let o = option(json!({ "dataset": dataset(), "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] }));
    let d = o.dataset.clone().unwrap_or_default();
    assert_that!(waterfall_fills(&o, &d, &palette()).ok()).is_equal_to(Some(None));
}

#[rstest]
#[case::zero(Some(0.0), BarKind::Increase)]
#[case::empty(None, BarKind::Increase)]
#[case::negative(Some(-1.0), BarKind::Decrease)]
#[case::nan(Some(f64::NAN), BarKind::Decrease)]
#[case::tiny_negative(Some(-1e-60), BarKind::Increase)]
#[case::huge(Some(1e39), BarKind::Increase)]
#[case::inf(Some(f64::INFINITY), BarKind::Increase)]
#[case::neg_inf(Some(f64::NEG_INFINITY), BarKind::Decrease)]
fn bar_kinds_step_classifies_as_charts_rs(#[case] step: Option<f64>, #[case] expected: BarKind) {
    let mut w = match normalize(&waterfall(&Value::Null), ChartLabels::english()).map(|m| m.kind) {
        Ok(ChartKind::Waterfall(w)) => w,
        other => panic!("waterfall expected: {other:?}"),
    };
    w.steps = vec![step];
    w.totals = vec![false];
    assert_that!(bar_kinds(&w).collect::<Vec<_>>()).is_equal_to(vec![expected]);
}

/// Error key of `normalize(o)`, in `fr`.
fn error_of(o: &ChartOption) -> (Option<ChartErrorKind>, String) {
    let err = normalize(o, ChartLabels::english()).err();
    let fr = Localizer::new(Some("fr"));
    (err.as_ref().map(crate::ChartError::kind), err.map(|e| e.localize(&fr)).unwrap_or_default())
}

#[test]
fn check_style_on_another_series_type_fails_with_the_waterfall_only_key() {
    let o = option(json!({
        "dataset": dataset(), "xAxis": { "type": "category" },
        "series": [{ "type": "bar" }], "waterfall": { "colors": { "total": "#000" } }
    }));
    let (kind, fr) = error_of(&o);
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr.contains("cascade")).is_true();
}

#[rstest]
#[case::kind(json!({ "colors": { "increase": "red" } }), "red")]
#[case::row(json!({ "rowColors": { "r-a": "#12345" } }), "#12345")]
fn check_style_bad_color_fails_with_the_bad_color_key(#[case] style: Value, #[case] echo: &str) {
    let (kind, fr) = error_of(&waterfall(&style));
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr.starts_with("couleur invalide")).is_true();
    assert_that!(fr.contains(echo)).is_true();
}

#[rstest]
#[case::space("r a")]
#[case::empty("")]
#[case::too_long(&"x".repeat(65))]
fn check_style_bad_row_id_fails_with_the_bad_row_id_key(#[case] id: &str) {
    let (kind, fr) = error_of(&waterfall(&json!({ "rowColors": { id: "#000" } })));
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr.starts_with("identifiant de ligne invalide")).is_true();
}

#[test]
fn check_style_too_many_row_colors_fails_before_reading_the_ids() {
    let rows: serde_json::Map<String, Value> =
        (0..=MAX_ROWS).map(|i| (format!("bad id {i}"), Value::from("#000"))).collect();
    let (kind, fr) = error_of(&waterfall(&json!({ "rowColors": rows })));
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr.starts_with("trop de couleurs de ligne")).is_true();
}

#[test]
fn check_style_max_rows_entries_pass() {
    let rows: serde_json::Map<String, Value> = (0..MAX_ROWS).map(|i| (format!("r{i}"), Value::from("#000"))).collect();
    assert_that!(normalize(&waterfall(&json!({ "rowColors": rows })), ChartLabels::english()).is_ok()).is_true();
}

#[test]
fn check_style_huge_bad_color_echoes_it_bounded() {
    let bad = format!("\u{202e}{}", "z".repeat(1 << 20));
    let (_, fr) = error_of(&waterfall(&json!({ "colors": { "total": bad } })));
    assert_that!(fr.contains('\u{202e}')).is_false();
    assert_that!(fr.chars().count()).is_less_than(120);
}

#[test]
fn check_style_valid_style_passes() {
    let o = waterfall(&json!({ "colors": { "increase": "#0a0" }, "rowColors": { "r-a": "#ABC", "unknown": "#000" } }));
    assert_that!(normalize(&o, ChartLabels::english()).is_ok()).is_true();
}

#[rstest]
#[case::unknown_field(json!({ "colours": {} }))]
#[case::unknown_kind(json!({ "colors": { "incr": "#000" } }))]
#[case::null_row_color(json!({ "rowColors": { "r-a": null } }))]
#[case::number_color(json!({ "colors": { "total": 3 } }))]
fn waterfall_style_bad_shape_fails_to_parse(#[case] style: Value) {
    let parsed =
        serde_json::from_value::<ChartOption>(json!({ "series": [{ "type": "waterfall" }], "waterfall": style }));
    assert_that!(parsed.is_err()).is_true();
}

#[rstest]
#[case::empty(0, [None, None, None])]
#[case::one(1, [None, None, Some("#111111")])]
#[case::two(2, [None, Some("#222222"), Some("#111111")])]
fn waterfall_fills_short_palette_leaves_missing_kinds_without_auto(
    #[case] len: usize,
    #[case] expected: [Option<&str>; 3],
) {
    let o = waterfall(&Value::Null);
    let d = o.dataset.clone().unwrap_or_default();
    let f = match waterfall_fills(&o, &d, &palette()[..len]) {
        Ok(Some(f)) => f,
        other => panic!("waterfall fills expected: {other:?}"),
    };
    let autos = [f.kinds.increase.auto, f.kinds.decrease.auto, f.kinds.total.auto];
    assert_that!(autos).is_equal_to(expected.map(|c| c.map(str::to_owned)));
}

#[test]
fn waterfall_fills_count_matches_the_bars_on_a_ragged_dataset() {
    let o = option(json!({
        "dataset": { "source": [["Item", "Amount", "Total"], ["a", "x"], ["b", 3, false, 9]], "ids": ["", "r-a", "r-b"] },
        "series": [{ "type": "waterfall" }],
        "waterfall": { "rowColors": { "r-b": "#000" } }
    }));
    let sets: Vec<_> = fills_of(&o).rows.into_iter().map(|r| r.set).collect();
    assert_that!(sets).is_equal_to(vec![None, Some("#000000".to_owned())]);
}

#[test]
fn waterfall_style_serializes_camel_case_and_skips_empties() {
    let o = waterfall(&json!({ "colors": { "total": "#000" }, "rowColors": {} }));
    let v = serde_json::to_value(&o).unwrap_or_default();
    assert_that!(v["waterfall"].clone()).is_equal_to(json!({ "colors": { "total": "#000" } }));
}

#[rstest]
#[case::row_colors(json!({ "waterfall": { "rowColors": { "r-a": "#000" } } }), true)]
#[case::kind_colors_only(json!({ "waterfall": { "colors": { "total": "#000" } } }), false)]
#[case::empty_row_colors(json!({ "waterfall": { "rowColors": {} } }), false)]
#[case::no_waterfall(json!({ "series": [{ "type": "bar" }] }), false)]
#[case::annotations(json!({ "series": [{ "type": "bar", "annotations": { "r-a": "Peak" } }] }), true)]
#[case::empty_annotations(json!({ "series": [{ "type": "bar", "annotations": {} }] }), false)]
#[case::malformed(json!({ "waterfall": { "rowColors": "r-a" } }), false)]
fn colors_rows_option_says_whether_row_ids_are_needed(#[case] option: Value, #[case] expected: bool) {
    let map = option.as_object().cloned().unwrap_or_default();
    assert_that!(colors_rows(&map)).is_equal_to(expected);
}
