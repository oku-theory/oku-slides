use rstest::rstest;
use speculoos::prelude::*;

use super::*;
use crate::ReplayErrorKind;

#[rstest]
#[case("23..60", 23, 60)]
#[case("23", 23, 23)]
#[case("23..", 23, u32::MAX)]
#[case("23..23", 23, 23)]
fn range_parse_accepts(#[case] text: &str, #[case] first: u32, #[case] last: u32) {
    assert_that!(StepRange::parse(text).expect("range")).is_equal_to(StepRange { first, last });
}

#[rstest]
#[case("60..23")]
#[case("x")]
#[case("4294967296")]
#[case("")]
#[case("..5")]
fn range_parse_refuses(#[case] text: &str) {
    assert_that!(StepRange::parse(text).expect_err("bad").kind()).is_equal_to(ReplayErrorKind::BadRange);
}

#[test]
fn range_open_end_has_no_overflow() {
    let range = StepRange::parse("23..").expect("range");
    let len = u64::from(range.last) - u64::from(range.first) + 1;
    assert_that!(len).is_equal_to(u64::from(u32::MAX) - 22);
    assert_that!(range.contains(u32::MAX)).is_true();
    assert_that!(range.contains(22)).is_false();
}
