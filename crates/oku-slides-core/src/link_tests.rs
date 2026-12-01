use speculoos::prelude::*;

use rstest::rstest;

use super::{encode_link_url, is_safe_link};

#[test]
fn encode_link_url_leading_lt_and_backslash() {
    assert_that!(encode_link_url("<x")).is_equal_to("%3Cx".to_owned());
    assert_that!(encode_link_url("a\\b\\")).is_equal_to("a%5Cb%5C".to_owned());
}

#[test]
fn encode_link_url_inner_lt_kept() {
    assert_that!(encode_link_url("a<b")).is_equal_to("a<b".to_owned());
}

#[test]
fn encode_link_url_space_and_parentheses_encoded() {
    assert_that!(encode_link_url("https://x.org/a (b)")).is_equal_to("https://x.org/a%20%28b%29".to_owned());
}

#[rstest]
#[case::http("http://oku.test", true)]
#[case::https_upper("HTTPS://oku.test", true)]
#[case::mailto("mailto:hi@oku.test", true)]
#[case::javascript("javascript:alert(1)", false)]
#[case::data("data:text/html,x", false)]
#[case::tab_inside_scheme("java\tscript:alert(1)", false)]
#[case::empty("", false)]
fn is_safe_link_accepts_web_and_mail_only(#[case] link: &str, #[case] safe: bool) {
    assert_that!(is_safe_link(link)).is_equal_to(safe);
}
