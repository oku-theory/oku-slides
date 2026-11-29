//! A waterfall color is written into the SVG: anything but `#rgb`/`#rrggbb` must be refused, never written.

use oku_slides_chart::{ChartErrorKind, parse_option};
use oku_slides_i18n::{Localize, Localizer};
use rstest::rstest;
use serde_json::{Value, json};
use speculoos::prelude::*;

fn parse(style: &Value) -> Option<ChartErrorKind> {
    parse_option(&json!({
        "dataset": { "source": [["Item", "Amount", "Total"], ["a", 1, false]], "ids": ["", "r-a"] },
        "series": [{ "type": "waterfall" }],
        "waterfall": style
    }))
    .err()
    .map(|e| e.kind())
}

#[rstest]
#[case::attribute_break(json!({ "colors": { "total": "#fff\" onload=\"alert(1)" } }))]
#[case::tag_break(json!({ "colors": { "increase": "#fff\"/><script>x</script>" } }))]
#[case::row_attribute_break(json!({ "rowColors": { "r-a": "#000\" style=\"x" } }))]
#[case::named(json!({ "rowColors": { "r-a": "red" } }))]
#[case::url(json!({ "colors": { "decrease": "url(#x)" } }))]
#[case::padded(json!({ "colors": { "decrease": " #000" } }))]
fn waterfall_hostile_color_is_refused(#[case] style: Value) {
    assert_that!(parse(&style)).is_equal_to(Some(ChartErrorKind::Inconsistent));
}

#[rstest]
#[case::megabyte("z".repeat(1 << 20))]
#[case::bidi(format!("#\u{202e}fff{}", "\u{2066}".repeat(40)))]
fn waterfall_huge_or_bidi_color_error_echoes_a_bounded_visible_value(#[case] color: String) {
    let err = parse_option(&json!({
        "dataset": { "source": [["Item", "Amount", "Total"], ["a", 1, false]], "ids": ["", "r-a"] },
        "series": [{ "type": "waterfall" }],
        "waterfall": { "rowColors": { "r-a": color } }
    }))
    .err();
    let fr = err.map(|e| e.localize(&Localizer::new(Some("fr")))).unwrap_or_default();
    assert_that!(fr.starts_with("couleur invalide")).is_true();
    assert_that!(fr.chars().count()).is_less_than(120);
    assert_that!(fr.chars().any(|c| c.is_control() || c == '\u{2066}' || c == '\u{202e}')).is_false();
}
