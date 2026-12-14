//! Annotations: a short comment and an arrow pointing at a data point, drawn above the plot.
//!
//! The comments sit in a band reserved between the header and the plot, only when the chart
//! has annotations. Each comment is centered over its point, clamped to the chart, in the row
//! nearest the plot where it meets no other comment and no arrow; an arrow runs from the
//! comment down to the point (the top of a bar, the dot of a line). The x positions of the
//! points do not depend on the band, so a first render fixes the rows and the band's height,
//! and a second draws the plot below the band.

use std::fmt::Write;

use snafu::{OptionExt, ensure};

use crate::error::{BarLayoutSnafu, PointLayoutSnafu, Result, SvgShapeSnafu};
use crate::header::{ellipsis, text_tag, text_width};
use crate::model::{Cartesian, CartesianMark};
use crate::svg_rects::{attr, rects};
use crate::theme::ChartTheme;

/// Height of a comment's row, in label sizes.
const LINE: f32 = 1.5;
/// Free width between two comments of a row, and around an arrow, in label sizes.
const CLEAR: f32 = 0.5;
/// Space between the arrow's head and its point, in points.
const TIP_GAP: f32 = 3.0;
/// Height of a value label above its point, in label sizes.
const LABEL_LIFT: f32 = 1.3;
/// Length of the arrow's head, in label sizes.
const HEAD_LENGTH: f32 = 0.6;
/// Half width of the arrow's head, in label sizes.
const HEAD_HALF_WIDTH: f32 = 0.25;
/// Space between the band and the plot, in label sizes.
const BAND_GAP: f32 = 0.3;

/// A data point to point at, in the SVG's coordinates.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Anchor {
    /// Center of the point, across.
    pub x: f32,
    /// Top of the point (of a bar), or its center (of a line).
    pub y: f32,
    /// The comment.
    pub text: String,
}

/// Where the comments go: a row for each anchor, and the band's height.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Layout {
    /// The row of each anchor, 0 nearest the plot.
    pub rows: Vec<usize>,
    /// Height of the band, the gap to the plot included; 0 without anchors.
    pub height: f32,
}

/// The comment's width and the left edge it is drawn from, clamped to the band `(left, width)`.
fn span(a: &Anchor, theme: &ChartTheme, (left, width): (f32, f32)) -> (f32, f32) {
    let w = text_width(&theme.font_family, theme.label_size, &a.text).min(width);
    let start = (a.x - w / 2.0).clamp(left, (left + width - w).max(left));
    (start, w)
}

/// The rows of the comments of `anchors` (in order of x) and the band's height for them.
pub(crate) fn layout(anchors: &[Anchor], theme: &ChartTheme, band: (f32, f32)) -> Layout {
    if anchors.is_empty() {
        return Layout { rows: Vec::new(), height: 0.0 };
    }
    let clear = theme.label_size * CLEAR;
    let spans: Vec<(f32, f32)> = anchors.iter().map(|a| span(a, theme, band)).collect();
    let mut order: Vec<usize> = (0..anchors.len()).collect();
    order.sort_by(|&a, &b| anchors[a].x.total_cmp(&anchors[b].x));
    let mut rows = vec![usize::MAX; anchors.len()];
    for &i in &order {
        let (start, w) = spans[i];
        let under = |x: f32, start: f32, w: f32| x >= start - clear && x <= start + w + clear;
        let free = |row: usize| {
            order.iter().filter(|&&j| rows[j] != usize::MAX).all(|&j| {
                let (other_start, other_w) = spans[j];
                match rows[j].cmp(&row) {
                    // The same row: the comments keep clear of each other.
                    std::cmp::Ordering::Equal => {
                        start >= other_start + other_w + clear || other_start >= start + w + clear
                    }
                    // A lower row: this arrow passes it.
                    std::cmp::Ordering::Less => !under(anchors[i].x, other_start, other_w),
                    // A higher row: its arrow passes this comment.
                    std::cmp::Ordering::Greater => !under(anchors[j].x, start, w),
                }
            })
        };
        // The nearest row that is free. Comments so close that every row meets an arrow or a
        // comment fall to the top row: the one known limit, an arrow crossing a lower comment (spec).
        rows[i] = (0..anchors.len()).find(|&row| free(row)).unwrap_or(anchors.len() - 1);
    }
    let used = rows.iter().max().map_or(0, |m| m + 1);
    Layout { rows, height: theme.label_size * (count(used) * LINE + BAND_GAP) }
}

/// The comments and arrows of `anchors` in `layout`, the band starting at `top`.
pub(crate) fn draw(anchors: &[Anchor], layout: &Layout, theme: &ChartTheme, band: (f32, f32), top: f32) -> String {
    let size = theme.label_size;
    let line = size * LINE;
    let mut svg = String::new();
    let rows_used = layout.rows.iter().max().map_or(0, |m| m + 1);
    for (a, &row) in anchors.iter().zip(&layout.rows) {
        let (start, w) = span(a, theme, band);
        // Row 0 is the lowest: the farther rows are higher.
        let cy = top + count(rows_used - 1 - row) * line + line / 2.0;
        let bottom = cy + line / 2.0;
        let color = &theme.text;
        let text = ellipsis(&theme.font_family, size, &a.text, w);
        text_tag(&mut svg, start + w / 2.0, cy, size, "middle", &theme.text, false, &theme.font_family, &text);
        // A point right under its comment, with no room for the arrow's head, gets no arrow.
        let tip = a.y - TIP_GAP;
        let head = size * HEAD_LENGTH;
        let half = size * HEAD_HALF_WIDTH;
        if tip - bottom > head {
            let _ = writeln!(
                svg,
                r#"<path d="M{x} {bottom} L{x} {base} M{x} {tip} L{l} {base} L{r} {base} Z" fill="{color}" stroke="{color}" stroke-width="{width}" stroke-linejoin="round"/>"#,
                x = a.x,
                base = tip - head,
                l = a.x - half,
                r = a.x + half,
                width = theme.stroke_width / 2.0,
            );
        }
    }
    svg
}

/// The points the annotations of `c` point at, read from the charts-rs `svg`.
///
/// charts-rs draws the bars series by series, a `<rect>` for each category with a value, then
/// the dots of each line series, a `<circle>` for each category with a value. The arrow of a
/// negative bar points at its far end, the bottom of the `<rect>`.
///
/// # Errors
///
/// Fails if charts-rs drew another number of bars or dots than `c` has values, or a bar
/// without its position.
pub(crate) fn anchors(svg: &str, c: &Cartesian, theme: &ChartTheme) -> Result<Vec<Anchor>> {
    let bars = rects(svg, "data-series");
    let dots = dots(svg);
    let count_of = |mark: CartesianMark| {
        c.series.iter().filter(|s| s.mark == mark).flat_map(|s| &s.values).filter(|v| v.is_some()).count()
    };
    let (expected_bars, expected_dots) = (count_of(CartesianMark::Bar), count_of(CartesianMark::Line));
    ensure!(bars.len() == expected_bars, BarLayoutSnafu { expected: expected_bars, found: bars.len() });
    ensure!(dots.len() == expected_dots, PointLayoutSnafu { expected: expected_dots, found: dots.len() });
    let mut bar_at = bars.iter();
    let mut dot_at = dots.iter();
    let mut out = Vec::new();
    for s in &c.series {
        for (i, value) in s.values.iter().enumerate() {
            let Some(value) = value else { continue };
            // The counts match: every value has its shape.
            let (x, y) = match s.mark {
                CartesianMark::Bar => {
                    let tag = &svg
                        [bar_at.next().context(BarLayoutSnafu { expected: expected_bars, found: 0_usize })?.clone()];
                    let top = attr(tag, "y").context(SvgShapeSnafu { what: "y" })?;
                    let x = attr(tag, "x").context(SvgShapeSnafu { what: "x" })?;
                    let width = attr(tag, "width").context(SvgShapeSnafu { what: "width" })?;
                    let y = if *value < 0.0 {
                        top + attr(tag, "height").context(SvgShapeSnafu { what: "height" })?
                    } else {
                        top
                    };
                    (x + width / 2.0, y)
                }
                CartesianMark::Line => {
                    *dot_at.next().context(PointLayoutSnafu { expected: expected_dots, found: 0_usize })?
                }
            };
            let Some(text) = s.annotations.get(i).and_then(Option::as_ref) else { continue };
            // A value label sits right above the point: the arrow stops above it.
            let y = if s.label { y - theme.label_size * LABEL_LIFT } else { y };
            out.push(Anchor { x, y, text: text.clone() });
        }
    }
    Ok(out)
}

/// The centers of the dots charts-rs draws on lines: the `<circle>`s with no `fill` of their own
/// (the legend's have one).
fn dots(svg: &str) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(start) = svg[from..].find("<circle ").map(|i| i + from) {
        let end = svg[start..].find('>').map_or(svg.len(), |i| start + i + 1);
        let tag = &svg[start..end];
        if !tag.contains(" fill=\"")
            && let (Some(x), Some(y)) = (attr(tag, "cx"), attr(tag, "cy"))
        {
            out.push((x, y));
        }
        from = end;
    }
    out
}

/// A count as `f32`, for geometry.
#[expect(clippy::cast_precision_loss, reason = "counts far below 2^24, exact in f32")]
fn count(n: usize) -> f32 {
    n as f32
}

#[cfg(test)]
#[path = "annotations_tests.rs"]
mod annotations_tests;
