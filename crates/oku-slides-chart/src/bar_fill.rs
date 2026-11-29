//! Per-bar colors of a waterfall, which charts-rs 1.1 can only set by kind.
//!
//! charts-rs draws one `<rect>` per waterfall bar, in data order, the only
//! ones with a `data-total` attribute, painted by `fill` and `stroke` alike.
//! A bar with a color of its own gets both repainted.

use oku_slides_i18n::Message;
use snafu::{OptionExt, ensure};

use crate::color::{color_echo, hex_color};
use crate::error::{BarLayoutSnafu, Result, SvgShapeSnafu};
use crate::model::inconsistent;
use crate::svg_rects::{rects, with_text};

/// `svg` with bar `i` painted `colors[i]` where set; unchanged when none is.
///
/// # Errors
///
/// Fails if charts-rs drew another number of bars than `colors` has, or a
/// colored bar without its `fill` or `stroke` attribute, or if a color is not hex.
pub(crate) fn paint(svg: String, colors: &[Option<String>]) -> Result<String> {
    if colors.iter().all(Option::is_none) {
        return Ok(svg);
    }
    let bars = rects(&svg, "data-total");
    ensure!(bars.len() == colors.len(), BarLayoutSnafu { expected: colors.len(), found: bars.len() });
    let mut out = String::with_capacity(svg.len());
    let mut done = 0;
    for (range, color) in bars.iter().zip(colors) {
        let Some(color) = color else { continue };
        // Only a hex color reaches the SVG, whatever the caller passed.
        let color = hex_color(color)
            .ok_or_else(|| inconsistent(Message::new("chart-bad-color").arg("color", color_echo(color))))?;
        let tag = &svg[range.clone()];
        let filled = with_text(tag, "fill", &color).context(SvgShapeSnafu { what: "fill" })?;
        out.push_str(&svg[done..range.start]);
        out.push_str(&with_text(&filled, "stroke", &color).context(SvgShapeSnafu { what: "stroke" })?);
        done = range.end;
    }
    out.push_str(&svg[done..]);
    Ok(out)
}

#[cfg(test)]
#[path = "bar_fill_tests.rs"]
mod bar_fill_tests;
