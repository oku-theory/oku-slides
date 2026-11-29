//! Numbers handed to charts-rs, which draws in `f32`.

/// `x` as `f32`, the engine's precision; out of range becomes infinite.
#[expect(
    clippy::cast_possible_truncation,
    reason = "charts-rs only takes f32: rounding is intended, an out-of-range value becomes infinite"
)]
pub(crate) fn engine_f32(x: f64) -> f32 {
    x as f32
}

#[cfg(test)]
#[path = "num_tests.rs"]
mod num_tests;
