//! Step ranges of the command line: `23..60` (inclusive), `23`, `23..`.

use serde::{Deserialize, Serialize};
use snafu::ensure;

use crate::error::{BadRangeSnafu, ReplayError};

/// An inclusive range of step ids. An open end is `u32::MAX`; the range is never materialized.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepRange {
    /// First step id included.
    pub first: u32,
    /// Last step id included.
    pub last: u32,
}

impl StepRange {
    /// Parses `"23..60"`, `"23"` (that step alone) or `"23.."` (to the end).
    ///
    /// # Errors
    /// [`crate::ReplayErrorKind::BadRange`] when a bound is not a `u32` or `first > last`.
    pub fn parse(text: &str) -> Result<Self, ReplayError> {
        let bad = || ReplayError::from(BadRangeSnafu { text }.build());
        let number = |s: &str| s.parse::<u32>().map_err(|_| bad());
        let (first, last) = match text.split_once("..") {
            None => {
                let n = number(text)?;
                (n, n)
            }
            Some((a, "")) => (number(a)?, u32::MAX),
            Some((a, b)) => (number(a)?, number(b)?),
        };
        ensure!(first <= last, BadRangeSnafu { text });
        Ok(Self { first, last })
    }

    /// Whether `id` is in the range.
    #[must_use]
    pub fn contains(&self, id: u32) -> bool {
        (self.first..=self.last).contains(&id)
    }
}

#[cfg(test)]
#[path = "range_tests.rs"]
mod range_tests;
