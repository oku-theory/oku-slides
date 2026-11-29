use oku_slides_a2ui::{ComponentKind, RowColor, SeriesSwatch, ServerBody};
use oku_slides_core::Op;
use oku_slides_data::limits::MAX_ROWS;
use oku_slides_data::{Dataset, Rows};
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use super::{PaneColors, is_waterfall, kind_patch, row_patch, swatch_names};
use crate::data_edit::DataEdit;
use crate::test_support::{session, undo_label};
use crate::{Session, SessionErrorKind};

const PALETTE: [&str; 3] = ["#111111", "#222222", "#333333"];

fn palette() -> Vec<String> {
    PALETTE.iter().map(|c| (*c).to_owned()).collect()
}

/// A dataset of `n` rows `r1`..`rn`, one number each.
fn dataset(n: usize) -> Dataset {
    let mut source = vec![json!(["Item", "Amount", "Total"])];
    source.extend((1..=n).map(|i| json!([format!("m{i}"), 5, false])));
    let ids: Vec<String> = std::iter::once(String::new()).chain((1..=n).map(|i| format!("r{i}"))).collect();
    serde_json::from_value(json!({ "source": source, "ids": ids })).unwrap_or_else(|e| panic!("{e}"))
}

fn colors(option: &Value, dataset: &Dataset, over_query: bool) -> PaneColors {
    let names = swatch_names(&Localizer::new(Some("en")));
    PaneColors::new(option, dataset, &palette(), &names, over_query)
}

fn waterfall(style: Value) -> Value {
    let mut option = json!({ "series": [{ "type": "waterfall" }] });
    option["waterfall"] = style;
    option
}

/// `kind_patch`, which must accept `index`.
fn kind(option: &Value, index: usize, color: Option<&str>) -> Option<Value> {
    kind_patch(option, index, color).unwrap_or_else(|e| panic!("{}", e.one_line()))
}

/// A patch that must exist.
fn some(patch: Option<Value>) -> Value {
    let Some(p) = patch else { panic!("a patch was expected") };
    p
}

fn rows(ids: &[&str]) -> Rows {
    Rows::repaired(ids.iter().map(|i| (*i).to_owned()))
}

/// Applies the merge patch `patch` to `option`, as an `ElementParam` patch does.
fn merged(option: &Value, patch: &Value) -> Value {
    let mut out = option.clone();
    json_patch::merge(&mut out, patch);
    out
}

#[test]
fn swatches_of_a_waterfall_map_one_per_kind_with_the_palette_as_auto() {
    let option = waterfall(json!({ "colors": { "increase": "#0F0", "total": "#ABCDEF" } }));
    let swatches = colors(&option, &dataset(2), false).series;
    let expected = |name: &str, color: Option<&str>, auto: &str| SeriesSwatch {
        name: name.into(),
        color: color.map(str::to_owned),
        auto: Some(auto.to_owned()),
    };
    assert_that!(swatches).is_equal_to(vec![
        expected("Positives", Some("#00ff00"), "#333333"),
        expected("Negatives", None, "#222222"),
        expected("Totals", Some("#abcdef"), "#111111"),
    ]);
}

#[test]
fn swatches_of_another_chart_kind_stay_the_series_ones() {
    let option = json!({ "series": [{ "type": "bar", "itemStyle": { "color": "#112233" } }, { "type": "bar" }] });
    let pane = colors(&option, &dataset(2), false);
    let names: Vec<_> = pane.series.iter().map(|s| (s.name.as_str(), s.color.as_deref(), s.auto.clone())).collect();
    assert_that!(names).is_equal_to(vec![("Amount", Some("#112233"), None), ("Total", None, None)]);
    assert_that!(pane.row_colors).is_none();
}

#[test]
fn row_colors_are_one_per_row_in_order_with_auto_and_set() {
    // A rise, a fall and a total: the auto color of each row is the one of its kind.
    let source = json!([["Item", "Amount", "Total"], ["m1", 5, false], ["m2", -3, false], ["m3", 2, true]]);
    let data: Dataset = serde_json::from_value(json!({ "source": source, "ids": ["", "r1", "r2", "r3"] }))
        .unwrap_or_else(|e| panic!("{e}"));
    let option = waterfall(json!({ "rowColors": { "r2": "#ABC" } }));
    let Some(got) = colors(&option, &data, false).row_colors else { panic!("row colors expected") };
    let ids: Vec<_> = got.iter().map(|r| r.row.as_str()).collect();
    assert_that!(ids).is_equal_to(vec!["r1", "r2", "r3"]);
    let own: Vec<_> = got.iter().map(|r| r.color.clone()).collect();
    assert_that!(own).is_equal_to(vec![None, Some("#aabbcc".to_owned()), None]);
    // The test palette: totals #111111, falls #222222, rises #333333.
    let auto: Vec<_> = got.iter().map(|r| r.auto.clone()).collect();
    let expected = ["#333333", "#222222", "#111111"].map(|c| Some(c.to_owned()));
    assert_that!(auto).is_equal_to(expected.to_vec());
}

#[test]
fn row_colors_are_absent_on_a_query_view_and_off_a_waterfall() {
    let option = waterfall(Value::Null);
    assert_that!(colors(&option, &dataset(3), true).row_colors).is_none();
    assert_that!(colors(&option, &dataset(3), true).series.len()).is_equal_to(3);
    assert_that!(colors(&json!({ "series": [{ "type": "line" }] }), &dataset(3), false).row_colors).is_none();
}

#[test]
fn row_colors_are_absent_when_rows_cannot_be_told_apart() {
    let mut repeated = dataset(2);
    repeated.ids[2] = "r1".into();
    let mut hostile = dataset(2);
    hostile.ids[1] = "r 1".into();
    let mut none = dataset(2);
    none.ids.clear();
    for d in [repeated, hostile, none] {
        assert_that!(colors(&waterfall(Value::Null), &d, false).row_colors).is_none();
    }
}

#[test]
fn kind_patch_sets_clears_and_ignores_no_change() {
    let option = waterfall(Value::Null);
    let set = some(kind(&option, 2, Some("#112233")));
    assert_that!(set.clone()).is_equal_to(json!({ "waterfall": { "colors": { "total": "#112233" } } }));
    let after = merged(&option, &set);
    assert_that!(kind(&after, 2, Some("#112233"))).is_none();
    assert_that!(kind(&after, 0, None)).is_none();
}

#[test]
fn kind_patch_refuses_an_index_past_the_three_kinds() {
    let Err(e) = kind_patch(&waterfall(Value::Null), 3, Some("#112233")) else { panic!("index 3 was accepted") };
    assert_that!(e.kind()).is_equal_to(SessionErrorKind::WaterfallKindUnknown);
}

#[test]
fn clearing_drops_the_key_then_the_group_then_waterfall() {
    let both =
        waterfall(json!({ "colors": { "increase": "#111111", "total": "#222222" }, "rowColors": { "r1": "#333333" } }));
    let one = kind(&both, 0, None);
    assert_that!(one).is_equal_to(Some(json!({ "waterfall": { "colors": { "increase": null } } })));
    let last_kind = waterfall(json!({ "colors": { "total": "#222222" }, "rowColors": { "r1": "#333333" } }));
    assert_that!(kind(&last_kind, 2, None)).is_equal_to(Some(json!({ "waterfall": { "colors": null } })));
    let alone = waterfall(json!({ "colors": { "total": "#222222" } }));
    let patch = some(kind(&alone, 2, None));
    assert_that!(merged(&alone, &patch).get("waterfall").cloned()).is_none();
    let row = waterfall(json!({ "rowColors": { "r1": "#333333" } }));
    let patch = some(row_patch(&row, "r1", None, &rows(&["r1"])));
    assert_that!(merged(&row, &patch)).is_equal_to(json!({ "series": [{ "type": "waterfall" }] }));
}

#[test]
fn row_patch_touches_only_its_row_and_never_item_style() {
    let option = waterfall(json!({ "rowColors": { "r1": "#111111" } }));
    let patch = row_patch(&option, "r2", Some("#222222"), &rows(&["r1", "r2"]));
    assert_that!(patch).is_equal_to(Some(json!({ "waterfall": { "rowColors": { "r2": "#222222" } } })));
    let set = some(kind(&option, 0, Some("#333333"))).to_string();
    assert_that!(set.as_str()).does_not_contain("itemStyle");
}

#[test]
fn row_patch_at_the_cap_prunes_stale_keys_only() {
    let mut map = serde_json::Map::new();
    map.insert("keep".into(), json!("#111111"));
    for i in 0..MAX_ROWS - 1 {
        map.insert(format!("old{i}"), json!("#222222"));
    }
    assert_that!(map.len()).is_equal_to(MAX_ROWS);
    let option = waterfall(json!({ "rowColors": map }));
    let patch = some(row_patch(&option, "new", Some("#333333"), &rows(&["keep", "new"])));
    let after = merged(&option, &patch);
    let left = after["waterfall"]["rowColors"].as_object().map(serde_json::Map::len);
    assert_that!(left).is_equal_to(Some(2));
    assert_that!(after["waterfall"]["rowColors"]["keep"].clone()).is_equal_to(json!("#111111"));
}

#[test]
fn row_patch_below_the_cap_and_with_no_ids_never_prunes() {
    let mut map = serde_json::Map::new();
    for i in 0..MAX_ROWS {
        map.insert(format!("old{i}"), json!("#222222"));
    }
    let full = waterfall(json!({ "rowColors": map }));
    let patch = row_patch(&full, "new", Some("#333333"), &Rows::default());
    assert_that!(patch).is_equal_to(Some(json!({ "waterfall": { "rowColors": { "new": "#333333" } } })));
    let few = waterfall(json!({ "rowColors": { "gone": "#222222" } }));
    let patch = row_patch(&few, "new", Some("#333333"), &rows(&["new"]));
    assert_that!(patch).is_equal_to(Some(json!({ "waterfall": { "rowColors": { "new": "#333333" } } })));
}

#[test]
fn is_waterfall_reads_the_first_series() {
    assert_that!(is_waterfall(&waterfall(Value::Null))).is_true();
    assert_that!(is_waterfall(&json!({ "series": [{ "type": "bar" }] }))).is_false();
    assert_that!(is_waterfall(&json!({}))).is_false();
}

// --- through the session ---------------------------------------------------------------

fn op(v: Value) -> Op {
    serde_json::from_value(v).unwrap_or_else(|e| panic!("{e}"))
}

/// A session with data `d9` of `n` rows `r1`..`rn` (columns text, number, bool) and the chart
/// `ch1` on `s-libre`, showing it as `option`.
fn with_chart(n: usize, option: Value) -> Session {
    let rows: Vec<Value> =
        (1..=n).map(|i| json!({ "id": format!("r{i}"), "cells": [format!("m{i}"), 5, false] })).collect();
    let table = json!({ "generation": "g1", "columns": [{ "id": "c1", "name": "Item", "type": "text" },
        { "id": "c2", "name": "Amount", "type": "number" }, { "id": "c3", "name": "Total", "type": "bool" }],
        "rows": rows });
    let mut option = option;
    option["data"] = json!("d9");
    let mut s = session();
    let ops = vec![
        op(json!({ "op": "add_data", "id": "d9", "name": "ventes", "table": table })),
        op(json!({ "op": "add_element", "slot": { "owner": { "slide": "s-libre" }, "param": "elements" },
            "element": { "id": "ch1", "frame": { "x": 0, "y": 0, "w": 400, "h": 300 }, "kind": "base/chart",
                "params": { "option": option } } })),
    ];
    s.apply("setup", ops, None).unwrap_or_else(|e| panic!("apply: {}", e.one_line()));
    s
}

fn waterfall_session(n: usize) -> Session {
    with_chart(n, json!({ "series": [{ "type": "waterfall" }] }))
}

fn option(s: &Session) -> Value {
    let deck = s.deck();
    let located = deck.slide("s-libre").and_then(|sl| sl.locate("ch1")).unwrap_or_else(|| panic!("no ch1"));
    match located.element.params.get("option") {
        Some(oku_slides_core::ParamValue::Value(v)) => v.clone(),
        other => panic!("option expected, got {other:?}"),
    }
}

fn edit(s: &mut Session, edit: DataEdit) -> crate::Result<()> {
    s.data_edit("s-libre".into(), "ch1", edit)
}

fn row_color(row: &str, color: Option<&str>) -> DataEdit {
    DataEdit::RowColor { row: row.into(), color: color.map(str::to_owned) }
}

/// The swatches and row colors of the pane of `ch1`.
fn pane(s: &Session) -> (Vec<SeriesSwatch>, Option<Vec<RowColor>>) {
    let surface = s.data_panel("s-libre", "ch1").unwrap_or_else(|| panic!("no pane"));
    let found = surface.messages.iter().find_map(|m| match &m.body {
        ServerBody::UpdateComponents(u) => u.components.iter().find_map(|c| match &c.kind {
            ComponentKind::ChartData { series, row_colors, .. } => Some((series.clone(), row_colors.clone())),
            _ => None,
        }),
        _ => None,
    });
    found.unwrap_or_else(|| panic!("ChartData expected"))
}

fn own(s: &Session) -> Vec<(String, Option<String>)> {
    pane(s).1.unwrap_or_default().into_iter().map(|r| (r.row, r.color)).collect()
}

#[test]
fn color_edit_on_a_waterfall_patches_its_kind_and_leaves_item_style() {
    let mut s = waterfall_session(2);
    edit(&mut s, DataEdit::Color { index: 1, color: Some(" #1F4E79 ".into()) })
        .unwrap_or_else(|e| panic!("{}", e.one_line()));
    let o = option(&s);
    assert_that!(o["waterfall"]["colors"]["decrease"].clone()).is_equal_to(json!("#1f4e79"));
    assert_that!(o["series"][0].get("itemStyle")).is_none();
    assert_that!(pane(&s).0[1].color.clone()).is_equal_to(Some("#1f4e79".to_owned()));
    edit(&mut s, DataEdit::Color { index: 1, color: None }).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(option(&s).get("waterfall")).is_none();
}

#[test]
fn clearing_an_uncolored_role_or_row_is_no_op_and_no_undo_step() {
    let mut s = waterfall_session(2);
    let before = (s.deck().clone(), undo_label(&s));
    edit(&mut s, DataEdit::Color { index: 0, color: None }).unwrap_or_else(|e| panic!("{}", e.one_line()));
    edit(&mut s, row_color("r1", None)).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!((s.deck().clone(), undo_label(&s))).is_equal_to(before);
}

#[test]
fn row_color_sets_trims_clears_and_undoes_with_its_label() {
    let mut s = waterfall_session(3);
    edit(&mut s, row_color("r2", Some(" #ABC "))).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(option(&s)["waterfall"]["rowColors"].clone()).is_equal_to(json!({ "r2": "#aabbcc" }));
    assert_that!(undo_label(&s)).is_equal_to(Some(s.localizer.tr("session-undo-chart-row-color")));
    assert_that!(own(&s)[1].1.clone()).is_equal_to(Some("#aabbcc".to_owned()));
    s.undo().unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(option(&s).get("waterfall")).is_none();
    s.redo().unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(option(&s)["waterfall"]["rowColors"].clone()).is_equal_to(json!({ "r2": "#aabbcc" }));
    edit(&mut s, row_color("r2", None)).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(option(&s).get("waterfall")).is_none();
}

#[rstest]
#[case::unknown("r9", Some("#112233"), SessionErrorKind::RowColorUnknownRow, "pas dans les données")]
#[case::hostile(&format!("a\u{202e}{}", "b".repeat(62)), Some("#112233"), SessionErrorKind::RowColorUnknownRow, "pas dans les données")]
#[case::bad_color("r1", Some("bleu"), SessionErrorKind::HostKey, "Réglage inconnu : bleu")]
#[case::bad_id("r 1", Some("#112233"), SessionErrorKind::RowColorUnknownRow, "pas dans les données")]
fn row_color_refusals_leave_the_deck_and_carry_no_row_id(
    #[case] row: &str,
    #[case] color: Option<&str>,
    #[case] kind: SessionErrorKind,
    #[case] fr_text: &str,
) {
    let mut s = waterfall_session(2);
    let before = s.deck().clone();
    let Err(e) = edit(&mut s, row_color(row, color)) else { panic!("{row} was accepted") };
    assert_that!(e.kind()).is_equal_to(kind);
    let fr = e.localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).contains(fr_text);
    if kind == SessionErrorKind::RowColorUnknownRow {
        assert_that!(fr.contains(row)).is_false();
        assert_that!(e.localize(&Localizer::new(Some("en"))).contains(row)).is_false();
        assert_that!(e.localize(&Localizer::new(Some("en"))))
            .is_equal_to(Localizer::new(Some("en")).tr("session-row-color-unknown-row"));
    }
    assert_that!(*s.deck()).is_equal_to(&before);
}

#[test]
fn row_color_on_a_chart_that_is_not_a_waterfall_is_refused_and_changes_nothing() {
    let mut s = with_chart(2, json!({ "series": [{ "type": "bar" }] }));
    let before = s.deck().clone();
    let Err(e) = edit(&mut s, row_color("r1", Some("#112233"))) else { panic!("a non-waterfall was colored") };
    assert_that!(e.kind()).is_equal_to(SessionErrorKind::Op);
    let fr = e.localize(&Localizer::new(Some("fr")));
    assert_that!(fr.as_str()).contains("qu’à une cascade");
    assert_that!(*s.deck()).is_equal_to(&before);
}

#[test]
fn a_kind_index_past_two_is_refused_with_a_localized_error_and_changes_nothing() {
    let mut s = waterfall_session(2);
    let before = (s.deck().clone(), undo_label(&s));
    let Err(e) = edit(&mut s, DataEdit::Color { index: 3, color: Some("#112233".into()) }) else {
        panic!("index 3 was accepted")
    };
    assert_that!(e.kind()).is_equal_to(SessionErrorKind::WaterfallKindUnknown);
    let en = Localizer::new(Some("en")).tr("session-waterfall-kind-unknown");
    assert_that!(e.localize(&Localizer::new(Some("en")))).is_equal_to(en);
    assert_that!(e.localize(&Localizer::new(Some("fr"))).as_str()).contains("n’existe pas");
    assert_that!((s.deck().clone(), undo_label(&s))).is_equal_to(before);
}

#[test]
fn an_unrelated_edit_leaves_a_chart_without_waterfall_byte_identical() {
    let mut s = with_chart(2, json!({ "series": [{ "type": "bar" }, { "type": "bar" }] }));
    let before = option(&s);
    edit(&mut s, DataEdit::Color { index: 0, color: Some("#112233".into()) })
        .unwrap_or_else(|e| panic!("{}", e.one_line()));
    let mut expected = before;
    expected["series"][0]["itemStyle"] = json!({ "color": "#112233" });
    assert_that!(option(&s)).is_equal_to(expected);
}

#[test]
fn pane_row_colors_are_unique_equal_to_row_ids_in_order_and_at_most_99() {
    let s = waterfall_session(200);
    let got = own(&s).into_iter().map(|(r, _)| r).collect::<Vec<_>>();
    let expected: Vec<_> = (1..=crate::data_panel::PANE_ROWS).map(|i| format!("r{i}")).collect();
    assert_that!(got).is_equal_to(expected);
}

#[test]
fn a_color_on_row_150_survives_a_pick_on_row_1() {
    let mut s = waterfall_session(200);
    edit(&mut s, row_color("r150", Some("#112233"))).unwrap_or_else(|e| panic!("{}", e.one_line()));
    edit(&mut s, row_color("r1", Some("#445566"))).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(option(&s)["waterfall"]["rowColors"].clone())
        .is_equal_to(json!({ "r1": "#445566", "r150": "#112233" }));
}

#[test]
fn flipping_total_keeps_the_color_in_the_option_and_the_pane() {
    let mut s = waterfall_session(3);
    edit(&mut s, row_color("r2", Some("#112233"))).unwrap_or_else(|e| panic!("{}", e.one_line()));
    let flip = serde_json::from_value(json!({ "op": "set_cell", "row": "r2", "column": "c3", "value": true }))
        .unwrap_or_else(|e| panic!("{e}"));
    edit(&mut s, DataEdit::Cells { change: flip }).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(option(&s)["waterfall"]["rowColors"].clone()).is_equal_to(json!({ "r2": "#112233" }));
    assert_that!(own(&s)[1]).is_equal_to(("r2".to_owned(), Some("#112233".to_owned())));
}

#[test]
fn a_waterfall_over_a_query_data_has_swatches_but_no_row_colors() {
    let (mut s, _dir) = crate::derived::derived_tests::with_query("SELECT a, b FROM ventes");
    let waterfall = json!({ "op": "set_chart_option", "target": { "slide": "s-libre", "element": "ch" },
        "param": "option", "patch": { "series": [{ "type": "waterfall" }] } });
    crate::derived::derived_tests::apply(&mut s, vec![waterfall]);
    s.settle_queries();
    let surface = s.data_panel("s-libre", "ch").unwrap_or_else(|| panic!("no pane"));
    let found = surface.messages.iter().find_map(|m| match &m.body {
        ServerBody::UpdateComponents(u) => u.components.iter().find_map(|c| match &c.kind {
            ComponentKind::ChartData { series, row_colors, .. } => Some((series.len(), row_colors.clone())),
            _ => None,
        }),
        _ => None,
    });
    assert_that!(found).is_equal_to(Some((3, None)));
}

/// An invalid option cannot be stored (the chart refuses it), so the failure branch is pure.
#[test]
fn an_invalid_waterfall_option_leaves_the_pane_without_swatches_or_row_colors() {
    let bad = waterfall(json!({ "rowColors": { "r 1": "#112233" } }));
    let pane = colors(&bad, &dataset(2), false);
    assert_that!(pane.series).is_equal_to(Vec::new());
    assert_that!(pane.row_colors).is_none();
}

#[test]
fn a_pick_at_the_cap_through_the_session_prunes_the_stale_keys() {
    let mut keys = serde_json::Map::new();
    keys.insert("r1".into(), json!("#111111"));
    for i in 0..MAX_ROWS - 1 {
        keys.insert(format!("old{i}"), json!("#222222"));
    }
    let mut s = with_chart(3, json!({ "series": [{ "type": "waterfall" }], "waterfall": { "rowColors": keys } }));
    assert_that!(option(&s)["waterfall"]["rowColors"].as_object().map(serde_json::Map::len))
        .is_equal_to(Some(MAX_ROWS));
    edit(&mut s, row_color("r2", Some("#445566"))).unwrap_or_else(|e| panic!("{}", e.one_line()));
    assert_that!(option(&s)["waterfall"]["rowColors"].clone()).is_equal_to(json!({ "r1": "#111111", "r2": "#445566" }));
}
