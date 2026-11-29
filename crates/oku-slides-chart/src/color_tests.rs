use rstest::rstest;
use speculoos::prelude::*;

use super::{color_echo, hex_color};

#[rstest]
#[case::short("#abc", "#abc")]
#[case::sixteen("0123456789abcdef", "0123456789abcdef")]
#[case::cut("0123456789abcdefg", "0123456789abcdef…")]
#[case::bidi("#a\u{202e}b", "#a?b")]
#[case::control("#a\nb\u{0}", "#a?b?")]
#[case::boundary("0123456789abcdeé🎨", "0123456789abcdeé…")]
fn color_echo_input_returns_a_bounded_visible_echo(#[case] input: &str, #[case] expected: &str) {
    assert_that!(color_echo(input)).is_equal_to(expected.to_owned());
}

#[test]
fn color_echo_megabyte_input_returns_sixteen_chars_and_an_ellipsis() {
    let echo = color_echo(&"\u{202e}x".repeat(500_000));
    assert_that!(echo.chars().count()).is_equal_to(17);
    assert_that!(echo.contains('\u{202e}')).is_false();
}

#[rstest]
#[case::short("#abc", "#aabbcc")]
#[case::short_upper("#ABC", "#aabbcc")]
#[case::long_upper("#AABBCC", "#aabbcc")]
#[case::long("#1f4e79", "#1f4e79")]
fn hex_color_valid_input_returns_lowercase_long_form(#[case] input: &str, #[case] expected: &str) {
    assert_that!(hex_color(input)).is_equal_to(Some(expected.to_owned()));
    assert_that!(hex_color(expected)).is_equal_to(Some(expected.to_owned()));
}

#[rstest]
#[case::alpha("#aabbccdd")]
#[case::alpha_short("#abcd")]
#[case::functional("rgb(1,2,3)")]
#[case::no_hash("abc")]
#[case::empty("")]
#[case::hash_only("#")]
#[case::not_hex("#ggg")]
#[case::accent("#é1")]
#[case::accents("#ééé")]
#[case::emoji("#🎨")]
#[case::padded(" #abc ")]
#[case::five_digits("#abcde")]
#[case::long_no_hash("aabbcc")]
fn hex_color_invalid_input_returns_none(#[case] input: &str) {
    assert_that!(hex_color(input)).is_none();
}
