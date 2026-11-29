use rstest::rstest;
use speculoos::prelude::*;

use super::engine_f32;

#[rstest]
#[case::exact(1.5, 1.5)]
#[case::rounded(0.1, 0.1_f32)]
#[case::too_large(1e300, f32::INFINITY)]
#[case::too_small(-1e300, f32::NEG_INFINITY)]
fn engine_f32_value_returns_nearest_f32(#[case] x: f64, #[case] expected: f32) {
    assert_that!(engine_f32(x)).is_equal_to(expected);
}

#[test]
fn engine_f32_nan_returns_nan() {
    assert_that!(engine_f32(f64::NAN).is_nan()).is_true();
}
