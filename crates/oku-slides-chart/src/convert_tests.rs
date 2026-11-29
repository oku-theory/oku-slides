use serde_json::json;
use speculoos::prelude::*;

use super::convert;
use crate::labels::ChartLabels;
use crate::model::{ChartKind, normalize};
use crate::option::{ChartOption, SeriesType};
use oku_slides_data::DataCell;

fn opt(v: serde_json::Value) -> ChartOption {
    serde_json::from_value(v).unwrap()
}

fn bars() -> ChartOption {
    opt(json!({
        "title": { "text": "Ventes" },
        "dataset": { "source": [["Mois", "Nord", "Sud"], ["Jan", 3, 4], ["Fév", 5, null], ["Mar", 7, 6]] },
        "xAxis": { "type": "category" },
        "series": [{ "type": "bar" }, { "type": "bar" }]
    }))
}

fn en() -> &'static ChartLabels {
    ChartLabels::english()
}

#[test]
fn convert_waterfall_to_bars_drops_the_waterfall_colors() {
    let w = opt(json!({
        "dataset": { "source": [["Item", "Amount", "Total"], ["a", 1, false], ["t", null, true]] },
        "series": [{ "type": "waterfall" }],
        "waterfall": { "colors": { "total": "#000000" } }
    }));
    let bars = convert(&w, SeriesType::Bar, en()).unwrap();
    assert_that!(bars.waterfall).is_none();
}

#[test]
fn convert_bars_to_radar_keeps_the_table_and_the_title() {
    let radar = convert(&bars(), SeriesType::Radar, en()).unwrap();
    assert_that!(radar.dataset).is_equal_to(bars().dataset);
    assert_that!(radar.title).is_equal_to(bars().title);
    let ChartKind::Radar(r) = normalize(&radar, en()).unwrap().kind else { panic!("radar attendu") };
    assert_that!(r.indicators.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>())
        .is_equal_to(vec!["Jan", "Fév", "Mar"]);
    assert_that!(r.series.len()).is_equal_to(2);
}

#[test]
fn convert_bars_to_scatter_pairs_each_series_with_numbered_x() {
    let scatter = convert(&bars(), SeriesType::Scatter, en()).unwrap();
    let ChartKind::Scatter(s) = normalize(&scatter, en()).unwrap().kind else { panic!("nuage attendu") };
    assert_that!(s.series[0].name.as_str()).is_equal_to("Nord");
    assert_that!(s.series[0].points).is_equal_to(vec![(1.0, 3.0), (2.0, 5.0), (3.0, 7.0)]);
    // Une valeur absente n'est pas un point.
    assert_that!(s.series[1].points).is_equal_to(vec![(1.0, 4.0), (3.0, 6.0)]);
    let header = &scatter.dataset.as_ref().unwrap().source[0];
    assert_that!(header[0].clone()).is_equal_to(DataCell::Text("Nord (x)".into()));
}

#[test]
fn convert_scatter_back_to_lines_uses_x_as_categories() {
    let scatter = convert(&bars(), SeriesType::Scatter, en()).unwrap();
    let lines = convert(&scatter, SeriesType::Line, en()).unwrap();
    let ChartKind::Cartesian(c) = normalize(&lines, en()).unwrap().kind else { panic!("lignes attendues") };
    assert_that!(c.categories).is_equal_to(vec!["1".to_owned(), "2".to_owned(), "3".to_owned()]);
    assert_that!(c.series[0].values).is_equal_to(vec![Some(3.0), Some(5.0), Some(7.0)]);
    assert_that!(c.series[1].values).is_equal_to(vec![Some(4.0), None, Some(6.0)]);
    // Le nuage n'a pas de colonne de libellés : l'en-tête par défaut la nomme.
    assert_that!(c.category_label.as_str()).is_equal_to("Category");
}

#[test]
fn convert_to_pie_keeps_the_first_series() {
    let pie = convert(&bars(), SeriesType::Pie, en()).unwrap();
    let ChartKind::Pie(p) = normalize(&pie, en()).unwrap().kind else { panic!("secteurs attendus") };
    assert_that!(p.slices).is_equal_to(vec![
        ("Jan".to_owned(), Some(3.0)),
        ("Fév".to_owned(), Some(5.0)),
        ("Mar".to_owned(), Some(7.0)),
    ]);
    assert_that!(pie.x_axis).is_none();
}

#[test]
fn convert_scatter_with_numeric_categories_keeps_them_as_x() {
    let lines = opt(json!({
        "dataset": { "source": [["Année", "CA"], ["2024", 1], ["2026", 3]] },
        "xAxis": { "type": "category" },
        "series": [{ "type": "line" }]
    }));
    let scatter = convert(&lines, SeriesType::Scatter, en()).unwrap();
    let ChartKind::Scatter(s) = normalize(&scatter, en()).unwrap().kind else { panic!("nuage attendu") };
    assert_that!(s.series[0].points).is_equal_to(vec![(2024.0, 1.0), (2026.0, 3.0)]);
}

#[test]
fn convert_scatter_with_signed_categories_keeps_them_as_x() {
    let lines = opt(json!({
        "dataset": { "source": [["Écart", "CA"], ["-2,5", 1], ["-1", 2], ["+3", 3]] },
        "xAxis": { "type": "category" },
        "series": [{ "type": "line" }]
    }));
    let scatter = convert(&lines, SeriesType::Scatter, en()).unwrap();
    let ChartKind::Scatter(s) = normalize(&scatter, en()).unwrap().kind else { panic!("nuage attendu") };
    assert_that!(s.series[0].points).is_equal_to(vec![(-2.5, 1.0), (-1.0, 2.0), (3.0, 3.0)]);
}

#[test]
fn convert_every_kind_to_every_kind_stays_drawable() {
    let kinds = [SeriesType::Bar, SeriesType::Line, SeriesType::Pie, SeriesType::Scatter, SeriesType::Radar];
    for from in kinds {
        let start = convert(&bars(), from, en()).unwrap();
        for to in kinds {
            let converted = convert(&start, to, en());
            asserting(&format!("{from:?} → {to:?}")).that(&converted.is_ok()).is_true();
        }
    }
}

#[test]
fn convert_stacked_bars_to_lines_keeps_the_stack() {
    let mut stacked = bars();
    for s in &mut stacked.series {
        s.stack = Some("total".into());
    }
    let lines = convert(&stacked, SeriesType::Line, en()).unwrap();
    assert_that!(lines.series.iter().map(|s| s.stack.as_deref()).collect::<Vec<_>>())
        .is_equal_to(vec![Some("total"), Some("total")]);
}

#[test]
fn convert_unstacked_bars_to_lines_stays_unstacked() {
    let lines = convert(&bars(), SeriesType::Line, en()).unwrap();
    assert_that!(lines.series.iter().all(|s| s.stack.is_none())).is_true();
}

#[test]
fn convert_bars_to_waterfall_keeps_the_first_value_column_and_adds_totals() {
    let waterfall = convert(&bars(), SeriesType::Waterfall, en()).unwrap();
    assert_that!(waterfall.dataset.map(|d| d.source)).is_equal_to(Some(vec![
        vec![DataCell::Text("Mois".into()), DataCell::Text("Nord".into()), DataCell::Text("Total".into())],
        vec![DataCell::Text("Jan".into()), DataCell::Number(3.0), DataCell::Bool(false)],
        vec![DataCell::Text("Fév".into()), DataCell::Number(5.0), DataCell::Bool(false)],
        vec![DataCell::Text("Mar".into()), DataCell::Number(7.0), DataCell::Bool(false)],
    ]));
    assert_that!(waterfall.series.len()).is_equal_to(1);
}

#[test]
fn convert_waterfall_to_bars_drops_the_total_column_and_keeps_total_values() {
    let waterfall = opt(json!({
        "dataset": { "source": [
            ["Poste", "Montant", "Total"], ["Début", 90, true], ["Hausse", 10, false], ["Fin", null, true]
        ] },
        "series": [{ "type": "waterfall" }]
    }));
    let bars = convert(&waterfall, SeriesType::Bar, en()).unwrap();
    assert_that!(bars.dataset.map(|d| d.source)).is_equal_to(Some(vec![
        vec![DataCell::Text("Poste".into()), DataCell::Text("Montant".into())],
        vec![DataCell::Text("Début".into()), DataCell::Number(90.0)],
        vec![DataCell::Text("Hausse".into()), DataCell::Number(10.0)],
        vec![DataCell::Text("Fin".into()), DataCell::Null],
    ]));
}

fn bars_with_ids() -> ChartOption {
    let mut o = bars();
    if let Some(d) = o.dataset.as_mut() {
        d.ids = ["h", "zz", "qq", "rr"].map(String::from).to_vec();
        d.columns = ["c9", "c1", "c5"].map(String::from).to_vec();
    }
    o
}

#[test]
fn convert_bar_to_line_keeps_ids() {
    let line = convert(&bars_with_ids(), SeriesType::Line, en()).unwrap();
    assert_that!(line.dataset).is_equal_to(bars_with_ids().dataset);
}

#[test]
fn convert_to_pie_keeps_row_ids_and_drops_column_ids() {
    let d = convert(&bars_with_ids(), SeriesType::Pie, en()).unwrap().dataset.unwrap();
    assert_that!(d.ids).is_equal_to(bars_with_ids().dataset.unwrap().ids);
    assert_that!(d.columns.is_empty()).is_true();
}

#[test]
fn convert_to_scatter_with_changed_row_count_mints_new_ids() {
    let mut o = bars_with_ids();
    if let Some(d) = o.dataset.as_mut() {
        for (row, x) in [(1, "1"), (2, "1"), (3, "2")] {
            d.source[row][0] = DataCell::Text(x.into());
        }
    }
    let scatter = convert(&o, SeriesType::Scatter, en()).unwrap();
    let d = scatter.dataset.clone().unwrap();
    asserting("même nombre de lignes : ids gardés").that(&d.ids).is_equal_to(o.dataset.clone().unwrap().ids);
    asserting("largeur changée : colonnes tirées à neuf").that(&d.columns.is_empty()).is_true();
    let back = convert(&scatter, SeriesType::Bar, en()).unwrap().dataset.unwrap();
    asserting("le nuage regroupe les abscisses").that(&back.source.len()).is_equal_to(3);
    assert_that!(back.ids.is_empty()).is_true();
}

#[test]
fn convert_bars_to_lines_keeps_a_hidden_grid_hidden() {
    let mut option = bars();
    option.y_axis = Some(serde_json::from_value(json!({ "type": "value", "splitLine": { "show": false } })).unwrap());
    let out = convert(&option, SeriesType::Line, en()).unwrap();
    assert_that!(normalize(&out, en()).unwrap().grid_show).is_false();
}

#[test]
fn convert_horizontal_bars_to_lines_keeps_their_hidden_grid_hidden() {
    let option = opt(json!({
        "dataset": { "source": [["Mois", "Nord"], ["Jan", 3], ["Fév", 5]] },
        "xAxis": { "type": "value", "splitLine": { "show": false } },
        "yAxis": { "type": "category" },
        "series": [{ "type": "bar" }]
    }));
    let out = convert(&option, SeriesType::Line, en()).unwrap();
    assert_that!(normalize(&out, en()).unwrap().grid_show).is_false();
}

#[test]
fn convert_bars_to_lines_keeps_hidden_axes_hidden() {
    let mut option = bars();
    option.x_axis = Some(serde_json::from_value(json!({ "type": "category", "show": false })).unwrap());
    option.y_axis = Some(serde_json::from_value(json!({ "type": "value", "show": false })).unwrap());
    let out = convert(&option, SeriesType::Line, en()).unwrap();
    assert_that!(normalize(&out, en()).unwrap().axes_show).is_equal_to(crate::AxesShown { x: false, y: false });
}

#[test]
fn convert_bars_to_lines_leaves_shown_axes_without_show() {
    let out = convert(&bars(), SeriesType::Line, en()).unwrap();
    assert_that!((out.x_axis.and_then(|a| a.show), out.y_axis.and_then(|a| a.show))).is_equal_to((None, None));
}
