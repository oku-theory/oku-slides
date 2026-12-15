use oku_slides_chart::ChartLabels;
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

use oku_slides_core::{
    WidgetRegistry,
    kinds::{base, essentiel},
};

use super::{Charts, ERROR_FIELD, MAX_REASON_CHARS, MAX_VALUES, SVG_FIELD, TextSizes, bounded, chart_ink, text_sizes};
use crate::error::RenderErrorKind;
use crate::fonts::Fonts;
use crate::world::file_id;

fn deck(option: &serde_json::Value, frame: Option<serde_json::Value>) -> serde_json::Value {
    let mut chart = json!({ "id": "g", "kind": base::CHART, "params": { "option": option } });
    if let Some(f) = frame {
        chart["frame"] = f;
    }
    json!({ "slides": [{ "id": "s", "kind": essentiel::CONTENT, "params": {
        "blocks": [{ "id": "grp", "kind": base::STACK, "params": { "children": [chart] } }] } }] })
}

/// Registre de base, lu dans sa sonde figée (`fixtures/widgets`).
fn registry() -> WidgetRegistry {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/widgets/builtin-registry.json");
    let text = std::fs::read_to_string(path).unwrap();
    WidgetRegistry::from_probe(serde_json::from_str(&text).unwrap()).unwrap()
}

fn bars() -> serde_json::Value {
    json!({
        "dataset": { "source": [["Mois", "Ventes"], ["Janvier", 3], ["Février", 5]] },
        "xAxis": { "type": "category" },
        "series": [{ "type": "bar" }]
    })
}

fn key(deck: &serde_json::Value) -> Option<String> {
    deck["slides"][0]["params"]["blocks"][0]["params"]["children"][0][SVG_FIELD].as_str().map(str::to_owned)
}

fn svg(charts: &Charts, key: &str) -> String {
    let id = file_id(&format!("/charts/{key}.svg")).unwrap();
    String::from_utf8(charts.file(id).unwrap().to_vec()).unwrap()
}

#[test]
fn attach_nested_chart_renders_its_svg() {
    let mut charts = Charts::default();
    let mut d = deck(&bars(), None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    let k = key(&d).unwrap();
    let svg = svg(&charts, &k);
    assert_that!(svg).starts_with("<svg");
    assert_that!(svg).contains("Janvier");
}

#[test]
fn attach_same_chart_twice_keeps_one_file_and_key() {
    let mut charts = Charts::default();
    let mut a = deck(&bars(), None);
    charts.attach(&mut a, &Fonts::default(), &registry()).unwrap();
    let mut b = deck(&bars(), None);
    charts.attach(&mut b, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&a)).is_equal_to(key(&b));
    assert_that!(charts.files.len()).is_equal_to(1);
}

#[test]
fn attach_frame_size_changes_the_key_and_drops_the_old_file() {
    let mut charts = Charts::default();
    let mut small = deck(&bars(), Some(json!({ "x": 0, "y": 0, "w": 400, "h": 300 })));
    charts.attach(&mut small, &Fonts::default(), &registry()).unwrap();
    let mut large = deck(&bars(), Some(json!({ "x": 0, "y": 0, "w": 900, "h": 500 })));
    charts.attach(&mut large, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&small)).is_not_equal_to(key(&large));
    assert_that!(charts.files.len()).is_equal_to(1);
    assert_that!(svg(&charts, &key(&large).unwrap())).contains("width=\"900\"");
}

#[test]
fn attach_unreadable_option_leaves_no_key() {
    let mut charts = Charts::default();
    let mut d = deck(&json!({ "series": "pas une liste" }), None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&d)).is_none();
    assert_that!(charts.files.len()).is_equal_to(0);
}

#[test]
fn set_labels_names_unnamed_series_in_the_user_language() {
    let inline = json!({
        "xAxis": { "type": "category", "data": ["A", "B"] },
        "series": [{ "type": "bar", "data": [1, 2] }, { "type": "bar", "data": [2, 1] }]
    });
    let mut charts = Charts::default();
    charts.set_labels(ChartLabels::new(&Localizer::new(Some("fr"))), "fr");
    let mut d = deck(&inline, None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    assert_that!(svg(&charts, &key(&d).unwrap())).contains("Série 2");
}

#[test]
fn set_labels_then_attach_redraws_with_new_key() {
    let mut charts = Charts::default();
    let mut d = deck(&bars(), None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    let english = key(&d);
    charts.set_labels(ChartLabels::new(&Localizer::new(Some("fr"))), "fr");
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&d)).is_not_equal_to(english);
    assert_that!(charts.files.len()).is_equal_to(1);
}

#[test]
fn attach_after_set_palette_draws_with_that_palette() {
    let mut charts = Charts::default();
    charts.set_palette(vec!["#123456".into()]);
    let mut d = deck(&bars(), None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    let svg = svg(&charts, &key(&d).unwrap()).to_lowercase();
    assert_that!(svg.contains("#123456") || svg.contains("rgb(18,52,86")).is_true();
}

#[test]
fn set_palette_changes_the_key_and_reports_the_change() {
    let mut charts = Charts::default();
    let mut a = deck(&bars(), None);
    charts.attach(&mut a, &Fonts::default(), &registry()).unwrap();
    assert_that!(charts.set_palette(vec!["#123456".into()])).is_true();
    assert_that!(charts.set_palette(vec!["#123456".into()])).is_false();
    let mut b = deck(&bars(), None);
    charts.attach(&mut b, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&a)).is_not_equal_to(key(&b));
}

#[test]
fn attach_element_without_a_chart_param_gets_no_key() {
    let mut charts = Charts::default();
    let mut d = deck(&bars(), None);
    d["slides"][0]["params"]["blocks"][0]["params"]["children"][0]["kind"] = json!(base::TEXT);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&d)).is_none();
    assert_that!(charts.files.len()).is_equal_to(0);
}

#[test]
fn attach_pack_widget_with_a_host_chart_param_renders_it() {
    let probe = json!({ "packs": [{ "namespace": "acme", "kind": "widgets", "widgets": [{ "name": "kpi", "category": "element",
        "params": [{ "name": "data", "type": "host", "host": "chart" }] }] }] });
    let reg = WidgetRegistry::from_probe(probe).unwrap();
    let mut d = json!({ "slides": [{ "id": "s", "kind": essentiel::BLANK, "params": {
        "elements": [{ "id": "k", "kind": "acme/kpi", "params": { "data": bars() } }] } }] });
    let mut charts = Charts::default();
    charts.attach(&mut d, &Fonts::default(), &reg).unwrap();
    assert_that!(d["slides"][0]["params"]["elements"][0][SVG_FIELD].as_str()).is_some();
}

#[test]
fn attach_with_theme_font_draws_the_chart_in_that_font() {
    let mut charts = Charts::default();
    assert_that!(charts.set_font(Some("Inter".into()))).is_true();
    let inter = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/inter-400.ttf")).unwrap();
    let mut d = deck(&bars(), None);
    charts.attach(&mut d, &Fonts::new([inter]), &registry()).unwrap();
    let svg = svg(&charts, &key(&d).unwrap());
    assert_that!(svg.contains("Inter")).is_true();
}

#[test]
fn attach_without_theme_font_uses_libertinus() {
    let mut charts = Charts::default();
    let mut d = deck(&bars(), None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    let svg = svg(&charts, &key(&d).unwrap());
    assert_that!(svg.contains("Libertinus Serif")).is_true();
}

#[test]
fn text_sizes_reads_body_and_lead_from_the_size_tokens() {
    let tokens = json!({ "size": { "body": 32, "lead": 40, "caption": 22 } });
    assert_that!(text_sizes(&tokens)).is_equal_to(Some(TextSizes { body: 32.0, title: 40.0 }));
}

#[test]
fn text_sizes_without_body_or_lead_is_none() {
    assert_that!(text_sizes(&json!({ "size": { "body": 32 } }))).is_none();
    assert_that!(text_sizes(&json!({ "color": {} }))).is_none();
}

#[test]
fn attach_after_set_text_sizes_draws_axes_and_legend_at_the_body_size() {
    let mut charts = Charts::default();
    assert_that!(charts.set_text_sizes(Some(TextSizes { body: 32.0, title: 40.0 }))).is_true();
    assert_that!(charts.set_text_sizes(Some(TextSizes { body: 32.0, title: 40.0 }))).is_false();
    let mut option = bars();
    option["title"] = json!({ "text": "Ventes" });
    let mut d = deck(&option, None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    let svg = svg(&charts, &key(&d).unwrap());
    assert_that!(svg).contains("font-size=\"40\"");
    assert_that!(svg).contains("font-size=\"32\"");
    assert_that!(svg).does_not_contain("font-size=\"12\"");
}

fn with_lang(mut d: serde_json::Value, lang: &str) -> serde_json::Value {
    d["params"] = json!({ "lang": lang });
    d
}

fn labelled() -> serde_json::Value {
    json!({
        "dataset": { "source": [["Mois", "Ventes"], ["Janvier", 12345.5]] },
        "xAxis": { "type": "category" },
        "series": [{ "type": "bar", "label": { "show": true } }]
    })
}

#[test]
fn attach_deck_language_changes_the_key_and_the_numbers() {
    let mut charts = Charts::default();
    let mut fr = with_lang(deck(&labelled(), None), "fr");
    charts.attach(&mut fr, &Fonts::default(), &registry()).unwrap();
    let fr_svg = svg(&charts, &key(&fr).unwrap());
    let mut en = with_lang(deck(&labelled(), None), "en");
    charts.attach(&mut en, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&fr)).is_not_equal_to(key(&en));
    assert_that!(fr_svg).contains("12\u{202F}345,5");
    assert_that!(svg(&charts, &key(&en).unwrap())).contains("12,345.5");
}

#[test]
fn attach_deck_without_language_keeps_plain_numbers() {
    let mut charts = Charts::default();
    let mut d = deck(&labelled(), None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    assert_that!(svg(&charts, &key(&d).unwrap())).contains("12345.5");
}

/// Bars over `rows` rows of two cells: `2 + 2 * rows` values, one more with a title.
fn bars_of(rows: usize, title: bool) -> serde_json::Value {
    let mut source = vec![json!(["Mois", "Ventes"])];
    source.extend((1..rows).map(|i| json!([format!("m{i}"), i])));
    let mut option =
        json!({ "dataset": { "source": source }, "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] });
    if title {
        option["title"] = json!({ "text": "t" });
    }
    option
}

fn chart_field(deck: &serde_json::Value, field: &str) -> serde_json::Value {
    deck["slides"][0]["params"]["blocks"][0]["params"]["children"][0][field].clone()
}

#[rstest::rstest]
#[case::at_the_bound(false, true)]
#[case::one_over(true, false)]
fn chart_max_values(#[case] title: bool, #[case] drawn: bool) {
    let option = bars_of(MAX_VALUES / 2 - 1, title);
    assert_that!(super::count_values(&option)).is_equal_to(MAX_VALUES + usize::from(title));
    let mut charts = Charts::default();
    let fr = Localizer::new(Some("fr"));
    charts.set_labels(ChartLabels::new(&fr), "fr");
    let mut d = deck(&option, None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&d).is_some()).is_equal_to(drawn);
    let expected = if drawn {
        serde_json::Value::Null
    } else {
        let args = [("count", (MAX_VALUES + 1).into()), ("max", MAX_VALUES.into())];
        json!(fr.tr_with("render-chart-too-many-values", &args))
    };
    assert_that!(chart_field(&d, ERROR_FIELD)).is_equal_to(expected);
}

#[test]
fn view_without_dataset_draws_failure_frame() {
    // A view whose data did not resolve keeps its option without a dataset: no drawing, no
    // too-many-values text, so Typst shows the plain failure frame.
    let option = json!({ "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] });
    let mut charts = Charts::default();
    let mut d = deck(&option, None);
    charts.attach(&mut d, &Fonts::default(), &registry()).unwrap();
    assert_that!(key(&d)).is_none();
    assert_that!(chart_field(&d, ERROR_FIELD)).is_equal_to(serde_json::Value::Null);
}

#[test]
fn attach_undrawn_chart_is_listed_with_its_localized_reason() {
    let option = json!({ "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] });
    let fr = Localizer::new(Some("fr"));
    let reason = {
        use oku_slides_i18n::Localize;
        let parsed: oku_slides_chart::ChartOption = serde_json::from_value(option.clone()).unwrap();
        oku_slides_chart::require_data_in_chart(&parsed).unwrap_err().localize(&fr)
    };
    let mut charts = Charts::default();
    charts.set_labels(ChartLabels::new(&fr), "fr");
    charts.attach(&mut deck(&option, None), &Fonts::default(), &registry()).unwrap();
    assert_that!(charts.undrawn().to_vec()).is_equal_to(vec![super::UndrawnChart { element: "g".to_owned(), reason }]);
}

#[test]
fn attach_drawn_chart_clears_the_undrawn_list() {
    let option = json!({ "xAxis": { "type": "category" }, "series": [{ "type": "bar" }] });
    let mut charts = Charts::default();
    charts.attach(&mut deck(&option, None), &Fonts::default(), &registry()).unwrap();
    charts.attach(&mut deck(&bars(), None), &Fonts::default(), &registry()).unwrap();
    assert_that!(charts.undrawn().to_vec()).is_empty();
}

#[rstest::rstest]
#[case::short("unknown field `x`".to_owned(), "unknown field `x`".to_owned())]
#[case::exact("é".repeat(MAX_REASON_CHARS), "é".repeat(MAX_REASON_CHARS))]
#[case::long("é".repeat(MAX_REASON_CHARS + 5), format!("{}…", "é".repeat(MAX_REASON_CHARS)))]
fn bounded_cuts_a_long_reason_on_a_char_boundary(#[case] reason: String, #[case] expected: String) {
    assert_that!(bounded(reason)).is_equal_to(expected);
}

#[test]
fn chart_ink_of_a_dark_scheme_follows_ink_muted_and_rule() {
    let tokens = json!({
        "app": { "scheme": "dark" },
        "color": { "ink": "#ece7dc", "ink-muted": "#9d9a92", "rule": "#2a2e38" }
    });
    let ink = chart_ink(&tokens).unwrap().unwrap();
    assert_that!(ink.text.to_lowercase()).is_equal_to("#ece7dc".to_owned());
    assert_that!(ink.muted.to_lowercase()).is_equal_to("#9d9a92".to_owned());
    assert_that!(ink.axis.to_lowercase()).is_equal_to("#2a2e38".to_owned());
    let mut charts = Charts::default();
    assert_that!(charts.set_ink(Some(ink))).is_true();
    assert_that!(charts.set_ink(chart_ink(&tokens).unwrap())).is_false();
}

#[test]
fn chart_ink_of_a_light_or_unset_scheme_is_none() {
    let colors = json!({ "ink": "#111111", "ink-muted": "#666666", "rule": "#cccccc" });
    assert_that!(chart_ink(&json!({ "app": { "scheme": "light" }, "color": colors })).unwrap()).is_none();
    assert_that!(chart_ink(&json!({ "color": colors })).unwrap()).is_none();
}

#[rstest]
#[case::no_rule(json!({ "ink": "#ece7dc", "ink-muted": "#9d9a92" }), "rule")]
#[case::no_muted(json!({ "ink": "#ece7dc", "rule": "#2a2e38" }), "ink-muted")]
#[case::not_a_color(json!({ "ink": "nope", "ink-muted": "#9d9a92", "rule": "#2a2e38" }), "ink")]
fn chart_ink_of_a_dark_scheme_without_a_usable_color_is_an_error(#[case] colors: Value, #[case] missing: &str) {
    let err = chart_ink(&json!({ "app": { "scheme": "dark" }, "color": colors })).unwrap_err();
    assert_that!(err.kind()).is_equal_to(RenderErrorKind::Setup);
    let fr = err.localize(&Localizer::new(Some("fr")));
    assert_that!(fr.contains(missing)).is_true();
    assert_that!(fr).is_not_equal_to(err.localize(&Localizer::new(Some("en"))));
}

#[test]
fn chart_ink_of_a_dark_scheme_without_colors_is_an_error() {
    assert_that!(chart_ink(&json!({ "app": { "scheme": "dark" } })).is_err()).is_true();
}
