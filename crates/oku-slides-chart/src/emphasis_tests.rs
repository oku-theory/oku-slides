use oku_slides_i18n::{Arg, Localize, Localizer};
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

fn row_ids(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("t{i}")).collect()
}

#[test]
fn listed_row_ids_past_twenty_count_the_rest() {
    let Some(Arg::Message(m)) = listed_row_ids(&row_ids(25)) else { unreachable!("25 ids make a message") };
    assert_that!(m.id()).is_equal_to("chart-row-ids-more");
    assert_that!(m.number("rest")).is_equal_to(Some(5.0));
}

#[test]
fn listed_row_ids_of_twenty_ids_count_none() {
    let Some(Arg::Message(m)) = listed_row_ids(&row_ids(20)) else { unreachable!("20 ids make a message") };
    assert_that!(m.id()).is_equal_to("chart-row-ids-next");
}

#[test]
fn listed_row_ids_without_ids_is_none() {
    assert_that!(listed_row_ids(&[])).is_none();
}

#[test]
fn check_row_ids_lists_twenty_ids_at_most_in_chinese() {
    let o = option(json!({ "data": "d", "series": [{ "type": "bar", "rowColors": { "x": "#abc" } }] }));
    let err = check_row_ids(&o, &row_ids(25)).err().unwrap_or_else(|| panic!("x names no row"));
    let message = err.localize(&Localizer::new(Some("zh-Hans")));
    assert_that!(message.as_str()).ends_with(
        "行 ID：t1、t2、t3、t4、t5、t6、t7、t8、t9、t10、t11、t12、t13、t14、t15、t16、t17、t18、t19、t20，另有5个",
    );
    assert_that!(check_row_ids(&o, &["x".to_owned()])).is_ok();
}

#[test]
fn check_row_ids_leaving_one_id_out_agrees_in_french() {
    let o = option(json!({ "data": "d", "series": [{ "type": "bar", "rowColors": { "x": "#abc" } }] }));
    let err = check_row_ids(&o, &row_ids(21)).err().unwrap_or_else(|| panic!("x names no row"));
    assert_that!(err.localize(&Localizer::new(Some("fr"))).as_str()).ends_with("t19, t20 et 1 autre");
}

#[rstest]
#[case::kept(json!({ "annotations": { "r-b": "Peak" } }), None)]
#[case::five_of_them(json!({ "annotations": { "r-a": "1", "r-b": "2", "r-c": "3", "h": "4", "x": "5" } }), Some(ChartErrorKind::Inconsistent))]
#[case::empty_text(json!({ "annotations": { "r-b": "  " } }), Some(ChartErrorKind::Inconsistent))]
#[case::long_text(json!({ "annotations": { "r-b": "x".repeat(61) } }), Some(ChartErrorKind::Inconsistent))]
#[case::malformed_id(json!({ "annotations": { "r b": "Peak" } }), Some(ChartErrorKind::Inconsistent))]
fn annotations_are_checked_by_count_text_and_id(#[case] extra: Value, #[case] expected: Option<ChartErrorKind>) {
    assert_that!(refusal(&bars(&extra)).0).is_equal_to(expected);
}

#[test]
fn annotations_off_a_pie_or_a_horizontal_chart_are_refused_in_french() {
    let mut pie = bars(&json!({ "annotations": { "r-b": "Peak" } }));
    pie.series[0].kind = SeriesType::Pie;
    let (kind, fr) = refusal(&pie);
    assert_that!(kind).is_equal_to(Some(ChartErrorKind::Inconsistent));
    let en = normalize(&pie, ChartLabels::english())
        .err()
        .map(|e| e.localize(&Localizer::new(Some("en"))))
        .unwrap_or_default();
    assert_that!(fr).is_not_equal_to(en);
}

#[test]
fn annotation_keys_naming_no_row_are_refused_by_the_row_check() {
    let o = bars(&json!({ "annotations": { "r-zz": "Peak" } }));
    let ids = ["h", "r-a", "r-b", "r-c"].map(String::from);
    let err = check_row_ids(&o, &ids).unwrap_err();
    assert_that!(err.kind()).is_equal_to(ChartErrorKind::Inconsistent);
    assert_that!(err.localize(&Localizer::new(Some("de"))).contains("r-zz")).is_true();
}
