//! Emphasis and axis names: stress one bar with `rowColors`, name the value axis.
//!
//! A bar series colors single bars by dataset row id (`series.rowColors`), as a
//! waterfall does: `itemStyle.color` is then the muted color of the others, a
//! row color the accent. The value axis may carry a `name` (the unit), drawn
//! above the plot; the category axis may not, nothing draws it.

use oku_slides_data::limits::MAX_ROWS;
use oku_slides_data::valid_id;
use oku_slides_i18n::{Arg, Message};
use snafu::ensure;

use crate::color::{check_hex, hex_color};
use crate::error::{InconsistentSnafu, Result};
use crate::model::is_horizontal;
use crate::option::{Axis, ChartOption, Series, SeriesType};

/// Refuses `rowColors` off a bar series, a bad color, an excess, a malformed id, an id naming no row of
/// `dataset` (when it has one), and an axis `name` on a category axis or a chart without axes.
pub(crate) fn check(option: &ChartOption) -> Result<()> {
    check_annotations(option)?;
    for s in &option.series {
        let rows = &s.row_colors;
        if rows.is_empty() {
            continue;
        }
        ensure!(s.kind == SeriesType::Bar, InconsistentSnafu { reason: Message::new("chart-row-colors-bars-only") });
        ensure!(
            rows.len() <= MAX_ROWS,
            InconsistentSnafu { reason: Message::new("chart-too-many-row-colors").arg("max", MAX_ROWS) }
        );
        ensure!(
            rows.keys().all(|id| valid_id(id)),
            InconsistentSnafu { reason: Message::new("chart-malformed-series-row-id") }
        );
        check_hex(rows.values())?;
    }
    // A stored view names deck data and has no `dataset`: the core checks its ids
    // against that data's rows (`check_row_ids`).
    if let Some(d) = &option.dataset {
        check_row_ids(option, d.ids.get(1..).unwrap_or_default())?;
    }
    let named = |a: Option<&Axis>| a.is_some_and(|a| a.name.is_some());
    let category_named = match option.series.first().map(|s| s.kind) {
        Some(SeriesType::Bar | SeriesType::Line) if is_horizontal(option) => named(option.y_axis.as_ref()),
        // A scatter's horizontal axis holds numbers too, but only the vertical one is named.
        Some(SeriesType::Bar | SeriesType::Line | SeriesType::Waterfall | SeriesType::Scatter) => {
            named(option.x_axis.as_ref())
        }
        _ => false,
    };
    ensure!(!category_named, InconsistentSnafu { reason: Message::new("chart-axis-name-value-only") });
    let axisless = matches!(option.series.first().map(|s| s.kind), Some(SeriesType::Pie | SeriesType::Radar));
    ensure!(
        !(axisless && (named(option.x_axis.as_ref()) || named(option.y_axis.as_ref()))),
        InconsistentSnafu { reason: Message::new("chart-axis-name-no-axis") }
    );
    Ok(())
}

/// Most annotations of a chart.
const MAX_ANNOTATIONS: usize = 4;
/// Most characters of an annotation.
const MAX_ANNOTATION_CHARS: usize = 60;

/// Refuses `annotations` off the bar and line series of a vertical chart, more than
/// [`MAX_ANNOTATIONS`] of them in all, a malformed id, and a text empty or over [`MAX_ANNOTATION_CHARS`].
fn check_annotations(option: &ChartOption) -> Result<()> {
    let total: usize = option.series.iter().map(|s| s.annotations.len()).sum();
    if total == 0 {
        return Ok(());
    }
    let drawable = |s: &Series| matches!(s.kind, SeriesType::Bar | SeriesType::Line);
    ensure!(
        option.series.iter().all(|s| s.annotations.is_empty() || drawable(s)) && !is_horizontal(option),
        InconsistentSnafu { reason: Message::new("chart-annotations-unsupported") }
    );
    let limits =
        || Message::new("chart-annotations-limits").arg("max", MAX_ANNOTATIONS).arg("chars", MAX_ANNOTATION_CHARS);
    ensure!(total <= MAX_ANNOTATIONS, InconsistentSnafu { reason: limits() });
    for (id, text) in option.series.iter().flat_map(|s| &s.annotations) {
        ensure!(valid_id(id), InconsistentSnafu { reason: Message::new("chart-malformed-series-row-id") });
        let chars = text.trim().chars().count();
        ensure!((1..=MAX_ANNOTATION_CHARS).contains(&chars), InconsistentSnafu { reason: limits() });
    }
    Ok(())
}

/// Most row ids an error lists.
const LISTED_IDS: usize = 20;

/// Refuses a `series[].rowColors` or `annotations` key naming none of the rows `ids` (header excluded).
///
/// The error names the key and lists the row ids, the first [`LISTED_IDS`] of them.
///
/// # Errors
///
/// `chart-bad-series-row-id` when a `rowColors` key names no row of `ids`, `chart-bad-annotation-row-id`
/// when an `annotations` key does.
pub fn check_row_ids(option: &ChartOption, ids: &[String]) -> Result<()> {
    let unknown = option.series.iter().flat_map(|s| s.row_colors.keys()).find(|id| !ids.contains(id));
    let Some(id) = unknown else {
        let annotated = option.series.iter().flat_map(|s| s.annotations.keys()).find(|id| !ids.contains(id));
        return match annotated {
            None => Ok(()),
            Some(id) => {
                Err(InconsistentSnafu { reason: Message::new("chart-bad-annotation-row-id").arg("id", id.as_str()) }
                    .build()
                    .into())
            }
        };
    };
    let mut reason = Message::new("chart-bad-series-row-id").arg("id", id.as_str()).arg("count", ids.len());
    if let Some(listed) = listed_row_ids(ids) {
        reason = reason.arg("ids", listed);
    }
    Err(InconsistentSnafu { reason }.build().into())
}

/// The first [`LISTED_IDS`] of `ids` as one list, its separator and the count of the others said in Fluent.
///
/// `chart-row-ids-next` appends an id to the list, `chart-row-ids-more` counts the ids left out.
/// `None` without ids: `chart-bad-series-row-id` then says the chart has no row ids, listing none.
fn listed_row_ids(ids: &[String]) -> Option<Arg> {
    let (first, others) = ids.split_first()?;
    let list = others.iter().take(LISTED_IDS - 1).fold(Arg::from(first.as_str()), |list, id| {
        Message::new("chart-row-ids-next").arg("list", list).arg("id", id.as_str()).into()
    });
    let rest = ids.len().saturating_sub(LISTED_IDS);
    Some(if rest > 0 { Message::new("chart-row-ids-more").arg("list", list).arg("rest", rest).into() } else { list })
}

/// The name of the value axis (the unit); empty if it has none.
pub(crate) fn axis_name(option: &ChartOption, horizontal: bool) -> String {
    let axis = if horizontal { option.x_axis.as_ref() } else { option.y_axis.as_ref() };
    axis.and_then(|a| a.name.clone()).unwrap_or_default()
}

/// The color of each of `count` rows of series `s`, for rows of ids `ids[1..]`.
///
/// Takes colors [`check`] accepted. A row whose id is not in `rowColors` has none.
pub(crate) fn row_colors(s: &Series, ids: &[String], count: usize) -> Vec<Option<String>> {
    (0..count).map(|i| hex_color(s.row_colors.get(ids.get(i + 1)?)?)).collect()
}

/// The annotation of each of `count` rows of series `s`, for rows of ids `ids[1..]`.
///
/// Takes texts [`check`] accepted, trimmed. A row whose id is not in `annotations` has none.
pub(crate) fn annotations(s: &Series, ids: &[String], count: usize) -> Vec<Option<String>> {
    (0..count).map(|i| s.annotations.get(ids.get(i + 1)?).map(|t| t.trim().to_owned())).collect()
}

/// Does the JSON chart `option` key rows by id (a non-empty `series[].rowColors` or `annotations`)?
pub(crate) fn colors_series_rows(option: &serde_json::Map<String, serde_json::Value>) -> bool {
    let keyed = |s: &serde_json::Value, key: &str| {
        s.get(key).and_then(serde_json::Value::as_object).is_some_and(|m| !m.is_empty())
    };
    option
        .get("series")
        .and_then(serde_json::Value::as_array)
        .into_iter()
        .flatten()
        .any(|s| keyed(s, "rowColors") || keyed(s, "annotations"))
}

#[cfg(test)]
#[path = "emphasis_tests.rs"]
mod emphasis_tests;
