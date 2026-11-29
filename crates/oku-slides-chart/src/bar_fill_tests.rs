use rstest::rstest;
use speculoos::prelude::*;

use super::paint;
use crate::ChartErrorKind;

/// A charts-rs waterfall bar of category `cat`.
fn bar(cat: &str, color: &str) -> String {
    format!(
        r#"<rect x="1" y="2" width="3" height="4" rx="2" ry="2" stroke="{color}" fill="{color}" class="ct-trigger" data-category="{cat}" data-value="1" data-total="false"/>"#
    )
}

#[test]
fn paint_without_colors_returns_the_svg_unchanged() {
    let svg = format!("<svg>{}</svg>", bar("a", "#FFFFFF"));
    assert_that!(paint(svg.clone(), &[None]).ok()).is_equal_to(Some(svg));
}

#[test]
fn paint_repaints_fill_and_stroke_of_colored_bars_only() {
    let svg = format!("<svg>{}{}<rect x=\"0\" fill=\"#000\"/></svg>", bar("a", "#FFFFFF"), bar("b", "#FFFFFF"));
    let out = paint(svg, &[None, Some("#ABC".to_owned())]).unwrap_or_else(|e| panic!("{e}"));
    let expected = format!("<svg>{}{}<rect x=\"0\" fill=\"#000\"/></svg>", bar("a", "#FFFFFF"), bar("b", "#aabbcc"));
    assert_that!(out).is_equal_to(expected);
}

#[test]
fn paint_keeps_a_hostile_category_untouched() {
    let cat = "&quot;&gt;&lt;rect data-total=&quot;1&quot; fill=&quot;#000&quot;";
    let svg = bar(cat, "#FFFFFF");
    let out = paint(svg, &[Some("#123456".to_owned())]).unwrap_or_else(|e| panic!("{e}"));
    assert_that!(out).is_equal_to(bar(cat, "#123456"));
}

#[rstest]
#[case::injection("#fff\" onload=\"x")]
#[case::named("red")]
fn paint_non_hex_color_fails_as_inconsistent(#[case] color: &str) {
    let err = paint(bar("a", "#FFFFFF"), &[Some(color.to_owned())]).err().map(|e| e.kind());
    assert_that!(err).is_equal_to(Some(ChartErrorKind::Inconsistent));
}

#[rstest]
#[case::fewer_bars(1, 2)]
#[case::more_bars(2, 1)]
fn paint_bar_count_off_fails_as_a_render_error(#[case] bars: usize, #[case] colors: usize) {
    let svg = bar("a", "#FFF").repeat(bars);
    let err = paint(svg, &vec![Some("#000".to_owned()); colors]).err().map(|e| e.kind());
    assert_that!(err).is_equal_to(Some(ChartErrorKind::Render));
}

#[rstest]
#[case::no_fill(r##"<rect stroke="#FFF" data-total="false"/>"##)]
#[case::no_stroke(r##"<rect fill="#FFF" data-total="false"/>"##)]
fn paint_bar_without_paint_attribute_fails_as_a_render_error(#[case] svg: &str) {
    let err = paint(svg.to_owned(), &[Some("#000".to_owned())]).err().map(|e| e.kind());
    assert_that!(err).is_equal_to(Some(ChartErrorKind::Render));
}
