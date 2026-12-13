use rstest::rstest;
use speculoos::prelude::*;

use super::{base_colors, foreign_colors, named_colors};

#[rstest]
#[case::plain(r#"color-of(t, "accent")"#, &["accent"])]
#[case::spaced(r#"color-of( ctx.tokens ,  "ink-muted" )"#, &["ink-muted"])]
#[case::nested_first_argument(r#"color-of(ctx.at("tokens", default: t), "rule")"#, &["rule"])]
#[case::hex_skipped(r##"color-of(t, "#ff0000")"##, &[])]
#[case::computed_name_skipped("color-of(t, args.color)", &[])]
#[case::one_argument_skipped("color-of(t)", &[])]
#[case::longer_identifier_skipped(r#"my-color-of(t, "x") + nocolor-of(t, "y")"#, &[])]
#[case::nested_call_first_argument(r#"color-of(f(a, b), "ink")"#, &["ink"])]
#[case::several(r#"(color-of(t, "surface"), color-of(t, "accent-soft").darken(8%))"#, &["accent-soft", "surface"])]
fn named_colors_reads_literal_second_arguments(#[case] source: &str, #[case] expected: &[&str]) {
    let names: Vec<&str> = named_colors(source).into_iter().collect();
    assert_that!(names).is_equal_to(expected.to_vec());
}

#[test]
fn base_colors_are_the_default_token_colors() {
    assert_that!(base_colors()).is_equal_to(
        [
            "accent",
            "accent-on-dark",
            "accent-soft",
            "accent-text",
            "bg",
            "ink",
            "ink-muted",
            "negative",
            "on-accent",
            "positive",
            "rule",
            "surface",
        ]
        .map(String::from)
        .to_vec(),
    );
}

#[test]
fn foreign_colors_new_theme_only_name_is_reported() {
    let source = r#"color-of(t, "surface-dark") + color-of(t, "accent")"#;
    assert_that!(foreign_colors(source, None, &base_colors())).is_equal_to(vec!["surface-dark".to_owned()]);
}

#[test]
fn foreign_colors_name_the_previous_source_used_is_kept() {
    let previous = r#"color-of(t, "accent-3")"#;
    let source = r#"color-of(t, "accent-3").lighten(10%)"#;
    assert_that!(foreign_colors(source, Some(previous), &base_colors())).is_empty();
}
