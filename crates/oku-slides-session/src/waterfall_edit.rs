//! Colors in the data pane of a chart, and the waterfall's edits of them. It also holds the
//! generic series swatches (and `cell_text`, their header names) of the other chart kinds.
//!
//! A waterfall has three swatches (rises, falls, totals), set in `waterfall.colors`, and a color
//! per row, set in `waterfall.rowColors` by row id; neither touches `itemStyle.color`, which a
//! waterfall ignores. The pane shows each row's color only for the rows it shows. An edit
//! patches the keys it changes alone, so concurrent picks on other rows merge; clearing the
//! last key drops `waterfall`, and an edit that changes nothing is no patch at all.

use oku_slides_a2ui::{RowColor, SeriesSwatch};
use oku_slides_chart::{ChartOption, KindColors, WaterfallFills, hex_color, waterfall_fills};
use oku_slides_data::limits::MAX_ROWS;
use oku_slides_data::{Dataset, Rows, valid_id};
use oku_slides_i18n::Localizer;
use serde_json::{Map, Value, json};
use snafu::OptionExt;
use std::collections::BTreeSet;

use crate::Result;
use crate::data_panel::{cartesian, kind_of, row_ids, series, source};
use crate::error::{HostKeySnafu, WaterfallKindUnknownSnafu};

/// The keys of `waterfall.colors`, in the order of the swatches.
const KINDS: [&str; 3] = ["increase", "decrease", "total"];
/// `waterfall.colors`, by kind of bar.
const COLORS: &str = "colors";
/// `waterfall.rowColors`, by row id.
const ROW_COLORS: &str = "rowColors";

/// What the pane shows of a chart's colors.
#[derive(Debug)]
pub(crate) struct PaneColors {
    /// The swatches: a series each, or a waterfall's rises, falls and totals.
    pub(crate) series: Vec<SeriesSwatch>,
    /// A waterfall's rows that can be colored, one per row id shown.
    pub(crate) row_colors: Option<Vec<RowColor>>,
    /// The theme's chart palette, as `#rrggbb`.
    pub(crate) palette: Vec<String>,
}

impl PaneColors {
    /// The colors of chart `option` showing `dataset`, with the theme's `palette`; `names` are
    /// the waterfall's swatch names. A view over a query data (`over_query`) shows no grid, so
    /// it has no row colors.
    pub(crate) fn new(
        option: &Value,
        dataset: &Dataset,
        palette: &[String],
        names: &KindColors<String>,
        over_query: bool,
    ) -> Self {
        let source = source(dataset);
        let header = source.first().map(Vec::as_slice).unwrap_or_default();
        let (series, row_colors) =
            waterfall(option, dataset, palette, names, over_query).unwrap_or_else(|| (swatches(option, header), None));
        let palette = palette.iter().map(String::as_str).filter_map(hex_color).collect();
        PaneColors { series, row_colors, palette }
    }
}

/// The names of a waterfall's swatches.
pub(crate) fn swatch_names(l: &Localizer) -> KindColors<String> {
    KindColors {
        increase: l.tr("session-chart-waterfall-increase"),
        decrease: l.tr("session-chart-waterfall-decrease"),
        total: l.tr("session-chart-waterfall-total"),
    }
}

/// Is `option` a waterfall?
pub(crate) fn is_waterfall(option: &Value) -> bool {
    series(option).first().and_then(kind_of) == Some("waterfall")
}

/// A waterfall's swatches and row colors; `None`, logged, for any other chart and for an option
/// the deck's issues report.
fn waterfall(
    option: &Value,
    dataset: &Dataset,
    palette: &[String],
    names: &KindColors<String>,
    over_query: bool,
) -> Option<(Vec<SeriesSwatch>, Option<Vec<RowColor>>)> {
    if !is_waterfall(option) {
        return None;
    }
    let fills = serde_json::from_value::<ChartOption>(option.clone())
        .map_err(|e| e.to_string())
        .and_then(|parsed| waterfall_fills(&parsed, dataset, palette).map_err(|e| e.to_string()));
    let fills = match fills {
        Ok(fills) => fills?,
        Err(error) => {
            tracing::warn!(%error, "no waterfall colors in the data pane");
            return None;
        }
    };
    let swatch = |name: &String, fill: &oku_slides_chart::Fill| SeriesSwatch {
        name: name.clone(),
        color: fill.set.clone(),
        auto: fill.auto.clone(),
    };
    let swatches = vec![
        swatch(&names.increase, &fills.kinds.increase),
        swatch(&names.decrease, &fills.kinds.decrease),
        swatch(&names.total, &fills.kinds.total),
    ];
    Some((swatches, if over_query { None } else { row_colors(dataset, &fills) }))
}

/// One entry per row id of `dataset`, in order; `None` when the rows cannot be told apart by
/// id: no id, an id the UI refuses or repeated, or fills that do not cover the rows.
fn row_colors(dataset: &Dataset, fills: &WaterfallFills) -> Option<Vec<RowColor>> {
    let ids = row_ids(dataset);
    if ids.is_empty() {
        return None;
    }
    let mut seen = BTreeSet::new();
    let distinct = ids.iter().all(|id| valid_id(id) && seen.insert(id));
    if !distinct || ids.len() != fills.rows.len() {
        tracing::warn!(rows = ids.len(), fills = fills.rows.len(), distinct, "no row colors in the data pane");
        return None;
    }
    Some(
        ids.into_iter()
            .zip(&fills.rows)
            .map(|(row, f)| RowColor { row, color: f.set.clone(), auto: f.auto.clone() })
            .collect(),
    )
}

/// The series one can color, named by their header: bars and lines read column i + 1, a
/// scatter the pair (2i, 2i + 1); pie and radar follow the palette.
fn swatches(option: &Value, header: &[Value]) -> Vec<SeriesSwatch> {
    let all = series(option);
    let column = |i: usize| -> Option<usize> {
        if all.iter().all(cartesian) {
            Some(i + 1)
        } else if all.iter().all(|s| kind_of(s) == Some("scatter")) {
            Some(2 * i + 1)
        } else {
            None
        }
    };
    let name = |col: usize| header.get(col).map(cell_text).unwrap_or_default();
    all.iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let color = s.pointer("/itemStyle/color").and_then(Value::as_str).and_then(hex_color);
            column(i).map(|col| SeriesSwatch { name: name(col), color, auto: None })
        })
        .collect()
}

/// The text of a header cell.
fn cell_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

/// The patch coloring the bars of kind `index` (0 rises, 1 falls, 2 totals) of waterfall
/// `option`, or handing them back to the palette; `None` when nothing changes.
///
/// # Errors
///
/// `WaterfallKindUnknown` for an index past 2.
pub(crate) fn kind_patch(option: &Value, index: usize, color: Option<&str>) -> Result<Option<Value>> {
    let kind = KINDS.get(index).context(WaterfallKindUnknownSnafu)?;
    Ok(patch(option, COLORS, kind, color, Vec::new()))
}

/// The color of a color edit, trimmed and normalized.
///
/// # Errors
///
/// `HostKey` for a color that is not `#rgb` or `#rrggbb`.
pub(crate) fn hex_param(color: Option<String>) -> Result<Option<String>> {
    let Some(c) = color else { return Ok(None) };
    Ok(Some(hex_color(c.trim()).context(HostKeySnafu { key: c })?))
}

/// The patch coloring the bar of `row` of waterfall `option`, or handing it back to its kind's
/// color; `None` when nothing changes. `ids` are all the ids of the chart's data: a pick that
/// would push `rowColors` past [`MAX_ROWS`] also deletes the keys they lack (the deleted rows'
/// stale colors, kept until then so an undo gets them back); no id prunes nothing.
pub(crate) fn row_patch(option: &Value, row: &str, color: Option<&str>, ids: &Rows) -> Option<Value> {
    let stored = option.pointer("/waterfall/rowColors").and_then(Value::as_object);
    // A new key past the cap would make the chart refuse the option: only then drop the stale ones.
    let full = stored.filter(|m| m.len() >= MAX_ROWS && !m.contains_key(row) && !ids.is_empty());
    let stale = full.into_iter().flat_map(|m| m.keys()).filter(|k| !ids.contains(k)).map(String::as_str).collect();
    patch(option, ROW_COLORS, row, color, stale)
}

/// The patch setting `key` of `group` (`colors` or `rowColors`) to `color`, or clearing it, and
/// deleting the `stale` keys with a set; `None` when it changes nothing. A clear deletes the
/// whole group, or `waterfall`, when `key` is the last one.
fn patch(option: &Value, group: &str, key: &str, color: Option<&str>, stale: Vec<&str>) -> Option<Value> {
    let whole = option.get("waterfall");
    let own = whole.and_then(|w| w.get(group)).and_then(Value::as_object);
    let Some(color) = color else {
        let own = own.filter(|m| m.contains_key(key))?;
        let other = if group == COLORS { ROW_COLORS } else { COLORS };
        let other_left = whole.and_then(|w| w.get(other)).and_then(Value::as_object).is_some_and(|m| !m.is_empty());
        return Some(match (own.len(), other_left) {
            (1, false) => json!({ "waterfall": null }),
            (1, true) => json!({ "waterfall": { group: null } }),
            _ => json!({ "waterfall": { group: { key: null } } }),
        });
    };
    if own.and_then(|m| m.get(key)).and_then(Value::as_str) == Some(color) {
        return None;
    }
    let mut entries = Map::new();
    entries.insert(key.to_owned(), json!(color));
    entries.extend(stale.into_iter().map(|k| (k.to_owned(), Value::Null)));
    Some(json!({ "waterfall": { group: entries } }))
}

#[cfg(test)]
#[path = "waterfall_edit_tests.rs"]
mod waterfall_edit_tests;
