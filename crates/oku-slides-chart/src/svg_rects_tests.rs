use rstest::rstest;
use speculoos::prelude::*;

use super::{attr, number, rects, with_attr, with_text};

#[test]
fn rects_marked_tags_returns_only_their_ranges() {
    let svg = r#"<svg><rect x="1" data-series="0"/><rect x="2"/><rect x="3" data-series="1"/></svg>"#;
    let found: Vec<&str> = rects(svg, "data-series").into_iter().map(|r| &svg[r]).collect();
    assert_that!(found).is_equal_to(vec![r#"<rect x="1" data-series="0"/>"#, r#"<rect x="3" data-series="1"/>"#]);
}

#[test]
fn rects_marker_outside_a_rect_tag_returns_nothing() {
    let svg = r#"<svg><rectangle data-series="0"/><text data-series="0">x</text><rect x="1"/></svg>"#;
    assert_that!(rects(svg, "data-series")).is_empty();
}

#[test]
fn rects_marker_as_a_suffix_of_another_attribute_returns_nothing() {
    let svg = r#"<svg><rect my-data-series="0"/></svg>"#;
    assert_that!(rects(svg, "data-series")).is_empty();
}

#[test]
fn rects_unterminated_tag_returns_it_to_the_end() {
    let svg = r#"<rect data-series="0""#;
    let found = rects(svg, "data-series");
    assert_that!(found.len()).is_equal_to(1);
    assert_that!(found.first().cloned()).is_equal_to(Some(0..svg.len()));
}

#[rstest]
#[case::number(r#"<rect x="12.5"/>"#, "x", Some(12.5))]
#[case::missing(r#"<rect x="12.5"/>"#, "y", None)]
#[case::text(r#"<rect fill="red"/>"#, "fill", None)]
#[case::suffix_only(r#"<rect data-x="3"/>"#, "x", None)]
#[case::unterminated(r#"<rect x="1"#, "x", None)]
fn attr_tag_returns_the_number_or_none(#[case] tag: &str, #[case] name: &str, #[case] expected: Option<f32>) {
    assert_that!(attr(tag, name)).is_equal_to(expected);
}

#[rstest]
#[case::whole(r#"<rect x="12.5" width="4"/>"#, "width", 3.0, Some(r#"<rect x="12.5" width="3"/>"#))]
#[case::rounded(r#"<rect x="12.5" width="4"/>"#, "x", 1.26, Some(r#"<rect x="1.3" width="4"/>"#))]
#[case::missing(r#"<rect x="12.5"/>"#, "y", 1.0, None)]
#[case::suffix_only(r#"<rect data-x="3"/>"#, "x", 1.0, None)]
#[case::unterminated(r#"<rect width="4"#, "width", 1.0, None)]
fn with_attr_tag_returns_the_rewritten_tag_or_none(
    #[case] tag: &str,
    #[case] name: &str,
    #[case] value: f32,
    #[case] expected: Option<&str>,
) {
    assert_that!(with_attr(tag, name, value)).is_equal_to(expected.map(str::to_owned));
}

#[rstest]
#[case::whole(30.0, "30")]
#[case::rounded(12.34, "12.3")]
#[case::negative_zero(-0.04, "-0")]
fn number_value_returns_one_decimal_without_trailing_zero(#[case] v: f32, #[case] expected: &str) {
    assert_that!(number(v)).is_equal_to(expected.to_owned());
}

#[rstest]
#[case::set(r##"<rect fill="#FFF" x="1"/>"##, Some(r##"<rect fill="#000000" x="1"/>"##))]
#[case::missing(r#"<rect x="1"/>"#, None)]
#[case::suffix_only(r##"<rect data-fill="#FFF"/>"##, None)]
#[case::unterminated(r##"<rect fill="#FFF"##, None)]
fn with_text_tag_returns_the_rewritten_tag_or_none(#[case] tag: &str, #[case] expected: Option<&str>) {
    assert_that!(with_text(tag, "fill", "#000000")).is_equal_to(expected.map(str::to_owned));
}
