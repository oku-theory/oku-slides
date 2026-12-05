//! Thresholds of the slide lint: the one place they live, each documented.

/// Thresholds and bounds of the lint rules ([`lint`](super::lint)).
///
/// A constant, never deserialized: tuning one is a code change, reviewed with the
/// replay counts it moves (t-1971, plan:2026-12-05-slide-lint).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LintThresholds {
    /// `underfilled`: the lowest element of a slide's body zone must end at least this far
    /// down the zone, as a share of its height (0 to 1).
    pub min_fill: f64,
    /// `underfilled`: values of a slide's `layout` parameter that center their content on
    /// purpose (a quote, a single centered statement) and are not checked.
    pub sparse_layouts: &'static [&'static str],
    /// `overflow`: how far, in pt, a box may pass its limit (zone, frame or page) before it
    /// counts, so rounding and descenders do not.
    pub tolerance_pt: f64,
    /// `overlap`: share of the smaller of two texts they may share before it counts (0 to 1).
    pub max_overlap: f64,
    /// `overlap`: texts compared per page at most (the rest is logged and skipped); the
    /// pairs grow with its square.
    pub max_texts_per_page: usize,
    /// `placeholder`: characters of the bracketed text quoted in a finding at most.
    pub max_quote_chars: usize,
    /// `title_count`: the smallest count a title can announce (1 is "a", "one" or "the").
    pub min_title_count: u32,
    /// `title_count`: the largest count a title can announce; more is a statistic.
    pub max_title_count: u32,
    /// `title_count`: characters of a title read at most.
    pub max_title_chars: usize,
    /// Findings of a deck at most, in deck order; the rest is logged and dropped.
    pub max_findings: usize,
}

impl LintThresholds {
    /// The thresholds the app and the worker use.
    pub const DEFAULT: Self = Self {
        min_fill: 0.6,
        sparse_layouts: &["center", "quote"],
        tolerance_pt: 2.0,
        max_overlap: 0.1,
        max_texts_per_page: 64,
        max_quote_chars: 40,
        min_title_count: 2,
        max_title_count: 10,
        max_title_chars: 200,
        max_findings: 200,
    };
}
