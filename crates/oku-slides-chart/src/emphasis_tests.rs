use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::*;
use crate::ChartErrorKind;
use crate::labels::ChartLabels;
use crate::model::{ChartKind, normalize};

fn option(v: Value) -> ChartOption {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("{e}"))
}

/// A bar chart of three rows, ids `h`, `r-a`, `r-b`, `r-c`, with `extra` merged into its bar series.
fn bars(extra: &Value) -> ChartOption {
    let mut series = json!({ "type": "bar" });
    if let (Some(s), Some(e)) = (series.as_object_mut(), extra.as_object()) {
        s.extend(e.clone());
    }
    option(json!({
        "dataset": { "source": [["Year", "Sales"], ["a", 1], ["b", 2], ["c", 3]], "ids": ["h", "r-a", "r-b", "r-c"] },
        "series": [series]
    }))
}

/// Kind and French message of the refusal of `o`.
fn refusal(o: &ChartOption) -> (Option<ChartErrorKind>, String) {
    let err = normalize(o, ChartLabels::english()).err();
    let fr = Localizer::new(Some("fr"));
    (err.as_ref().map(crate::ChartError::kind), err.map(|e| e.localize(&fr)).unwrap_or_default())
}

#[test]
fn row_colors_follow_the_rows_by_id() {
    let o = bars(&json!({ "rowColors": { "r-b": "#ABC" } }));
    let model = normalize(&o, ChartLabels::english()).unwrap_or_else(|e| panic!("{e}"));
    let ChartKind::Cartesian(c) = model.kind else { panic!("bars expected") };
    assert_that!(c.series[0].row_colors).is_equal_to(vec![None, Some("#aabbcc".to_owned()), None]);
}

#[test]
fn row_colors_without_row_ids_are_refused_in_french() {
    let o = option(json!({
        "dataset": { "source": [["Year", "Sales"], ["a", 1]] },
        "series": [{ "type": "bar", "rowColors": { "r-a": "#abc" } }]
    }));
    let (kind, fr) = refusal(&o);
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr.as_str()).starts_with("pas de ligne « r-a » pour rowColors");
    assert_that!(fr.as_str()).contains("data_read");
}

#[rstest]
#[case::unknown_id("gone")]
#[case::header_id("h")]
fn row_colors_naming_no_row_list_the_row_ids_in_french(#[case] id: &str) {
    let (kind, fr) = refusal(&bars(&json!({ "rowColors": { id: "#abc" } })));
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr).is_equal_to(format!(
        "rowColors d’une série nomme « {id} », qui n’est aucune ligne du graphique ; \
         ses identifiants de ligne : r-a, r-b, r-c"
    ));
}

#[test]
fn row_colors_of_a_stored_view_wait_for_its_data() {
    let o = option(json!({ "data": "d", "series": [{ "type": "bar", "rowColors": { "t4": "#abc" } }] }));
    assert_that!(check(&o)).is_ok();
}

#[test]
fn check_row_ids_lists_twenty_ids_at_most() {
    let ids: Vec<String> = (1..=25).map(|i| format!("t{i}")).collect();
    let o = option(json!({ "data": "d", "series": [{ "type": "bar", "rowColors": { "x": "#abc" } }] }));
    let err = check_row_ids(&o, &ids).err().unwrap_or_else(|| panic!("x names no row"));
    let message = err.localize(&Localizer::new(Some("en")));
    assert_that!(message.as_str()).ends_with("t19, t20, …");
    assert_that!(check_row_ids(&o, &["x".to_owned()])).is_ok();
}

#[rstest]
#[case::pie("pie")]
#[case::radar("radar")]
fn naming_an_axis_of_an_axisless_chart_is_refused_in_french(#[case] kind: &str) {
    let o = option(json!({
        "dataset": { "source": [["Part", "Share"], ["a", 1]] },
        "yAxis": { "name": "EUR" },
        "series": [{ "type": kind }]
    }));
    let (error, fr) = refusal(&o);
    assert_that!(error).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr.contains("pas d’axes")).is_true();
}

#[test]
fn fine_ticks_beyond_a_thousand_are_refused_in_french() {
    let o = option(json!({
        "dataset": { "source": [["Year", "Sales"], ["a", 1900]] },
        "yAxis": { "interval": 0.5 },
        "series": [{ "type": "bar" }]
    }));
    let (kind, fr) = refusal(&o);
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr.contains("inférieur à 1")).is_true();
}

#[rstest]
#[case::named_color(json!({ "r-a": "red" }), "couleur invalide : red (attendu : #rgb ou #rrggbb)")]
#[case::bad_id(
    json!({ "r a": "#abc" }),
    "une clé de rowColors d’une série n’est pas un identifiant de ligne (1 à 64 lettres, chiffres, - ou _) : \
     lisez les identifiants avec data_read"
)]
fn bad_row_colors_are_refused_in_french(#[case] rows: Value, #[case] message: &str) {
    let (kind, fr) = refusal(&bars(&json!({ "rowColors": rows })));
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr).is_equal_to(message.to_owned());
}

#[test]
fn row_colors_off_a_bar_series_are_refused_in_french() {
    let o = option(json!({
        "dataset": { "source": [["Year", "Sales"], ["a", 1]], "ids": ["h", "r-a"] },
        "xAxis": { "type": "category" },
        "series": [{ "type": "line", "rowColors": { "r-a": "#abc" } }]
    }));
    let (kind, fr) = refusal(&o);
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr).is_equal_to("rowColors ne va que sur une série de barres".to_owned());
}

#[rstest]
#[case::vertical_category_axis(json!({ "xAxis": { "type": "category", "name": "Year" } }))]
#[case::horizontal_category_axis(json!({ "yAxis": { "type": "category", "name": "Year" } }))]
fn naming_the_category_axis_is_refused_in_french(#[case] axes: Value) {
    let mut o = json!({
        "dataset": { "source": [["Year", "Sales"], ["a", 1]] },
        "series": [{ "type": "bar" }]
    });
    if let (Some(o), Some(a)) = (o.as_object_mut(), axes.as_object()) {
        o.extend(a.clone());
    }
    let (kind, fr) = refusal(&option(o));
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    assert_that!(fr.contains("l’axe des valeurs")).is_true();
}

#[rstest]
#[case::vertical(json!({ "yAxis": { "name": "EUR" } }), "EUR")]
#[case::horizontal(json!({ "yAxis": { "type": "category" }, "xAxis": { "name": "EUR" } }), "EUR")]
#[case::unnamed(json!({}), "")]
fn the_value_axis_name_reaches_the_model(#[case] axes: Value, #[case] expected: &str) {
    let mut o = json!({
        "dataset": { "source": [["Year", "Sales"], ["a", 1]] },
        "series": [{ "type": "bar" }]
    });
    if let (Some(o), Some(a)) = (o.as_object_mut(), axes.as_object()) {
        o.extend(a.clone());
    }
    let model = normalize(&option(o), ChartLabels::english()).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(model.axis_name.as_str()).is_equal_to(expected);
}

#[test]
fn colors_series_rows_sees_only_a_non_empty_map() {
    let map = |v: Value| v.as_object().cloned().unwrap_or_default();
    assert_that!(colors_series_rows(&map(json!({ "series": [{ "type": "bar", "rowColors": { "a": "#abc" } }] }))))
        .is_true();
    assert_that!(colors_series_rows(&map(json!({ "series": [{ "type": "bar", "rowColors": {} }] })))).is_false();
    assert_that!(colors_series_rows(&map(json!({ "series": [{ "type": "bar" }] })))).is_false();
}
