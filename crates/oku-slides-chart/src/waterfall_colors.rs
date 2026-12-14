//! Colors of a waterfall's bars: by kind (rise, fall, total) and by row.
//!
//! `waterfall.colors` overrides the palette defaults (total = palette 0,
//! fall = 1, rise = 2); `waterfall.rowColors`, keyed by row id, colors one bar
//! and wins over its kind. A bar is classified as charts-rs draws it: total,
//! else a step of 0 or more (as `f32`, empty = 0) rises, else it falls (NaN
//! falls). The model keeps one bar per data row, so there are as many fills
//! as bar `<rect>`s.

use std::collections::BTreeMap;

use oku_slides_data::limits::MAX_ROWS;
use oku_slides_data::{Dataset, valid_id};
use oku_slides_i18n::Message;
use serde::Deserialize;
use snafu::ensure;

use crate::color::{check_hex, hex_color};
use crate::emphasis::colors_series_rows;
use crate::error::{InconsistentSnafu, Result};
use crate::labels::ChartLabels;
use crate::model::{ChartKind, Waterfall, normalize};
use crate::num::engine_f32;
use crate::option::{ChartOption, SeriesType, WaterfallColors, WaterfallStyle};

/// The colors a waterfall option sets, normalized, by bar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct WaterfallColorsSet {
    /// Rise, fall and total colors set in `waterfall.colors`.
    pub kinds: KindColors<Option<String>>,
    /// Color set for each data row, in order.
    pub rows: Vec<Option<String>>,
}

/// One value per kind of waterfall bar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KindColors<T> {
    /// Bars that rise.
    pub increase: T,
    /// Bars that fall.
    pub decrease: T,
    /// Total bars.
    pub total: T,
}

/// Color of a bar or a kind: the one set, and the one it has without it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fill {
    /// Without a set color (lowercase `#rrggbb`); `None` when the engine keeps its default.
    pub auto: Option<String>,
    /// Set in the option (lowercase `#rrggbb`).
    pub set: Option<String>,
}

impl Fill {
    /// The color drawn: the set one, else the automatic one.
    #[must_use]
    pub fn drawn(&self) -> Option<&str> {
        self.set.as_deref().or(self.auto.as_deref())
    }
}

/// Colors of a waterfall's kinds and bars, defaults included.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WaterfallFills {
    /// Each kind: set in `waterfall.colors`, else the palette's.
    pub kinds: KindColors<Fill>,
    /// Each bar, in data row order: its row color, its kind's color as `auto`.
    pub rows: Vec<Fill>,
}

/// Kind of a waterfall bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BarKind {
    Increase,
    Decrease,
    Total,
}

impl<T> KindColors<T> {
    pub(crate) fn get(&self, kind: BarKind) -> &T {
        match kind {
            BarKind::Increase => &self.increase,
            BarKind::Decrease => &self.decrease,
            BarKind::Total => &self.total,
        }
    }
}

/// Kind of each bar of `w`, as charts-rs classifies it.
pub(crate) fn bar_kinds(w: &Waterfall) -> impl Iterator<Item = BarKind> + '_ {
    w.steps.iter().zip(&w.totals).map(|(step, &total)| {
        if total {
            BarKind::Total
        } else if engine_f32(step.unwrap_or(0.0)) >= 0.0 {
            BarKind::Increase
        } else {
            BarKind::Decrease
        }
    })
}

/// Refuses `waterfall` off a waterfall chart, a bad color, a bad or excess row id.
pub(crate) fn check_style(option: &ChartOption) -> Result<()> {
    let Some(style) = &option.waterfall else { return Ok(()) };
    let is_waterfall = option.series.first().is_some_and(|s| s.kind == SeriesType::Waterfall);
    ensure!(is_waterfall, InconsistentSnafu { reason: Message::new("chart-waterfall-colors-only") });
    let kinds = style.colors.iter().flat_map(|c| [&c.increase, &c.decrease, &c.total]).flatten();
    check_hex(kinds)?;
    let rows = &style.row_colors;
    ensure!(
        rows.len() <= MAX_ROWS,
        InconsistentSnafu { reason: Message::new("chart-too-many-row-colors").arg("max", MAX_ROWS) }
    );
    ensure!(rows.keys().all(|id| valid_id(id)), InconsistentSnafu { reason: Message::new("chart-bad-row-id") });
    check_hex(rows.values())
}

/// Does the JSON chart `option` key rows by id (a non-empty `waterfall.rowColors`, `series[].rowColors` or `annotations`)?
///
/// Only such an option needs its dataset's row ids to be drawn.
#[must_use]
pub fn colors_rows(option: &serde_json::Map<String, serde_json::Value>) -> bool {
    option.get("waterfall").and_then(|w| WaterfallStyle::deserialize(w).ok()).is_some_and(|w| !w.row_colors.is_empty())
        || colors_series_rows(option)
}

impl WaterfallColorsSet {
    /// The colors `colors` and `rows` set, for data rows of ids `ids[1..]`.
    ///
    /// Takes colors [`check_style`] accepted, so normalizing them never fails.
    /// Missing ids (empty or short `ids`) and ids absent from `rows` color nothing.
    pub(crate) fn resolve(
        colors: Option<&WaterfallColors>,
        rows: Option<&BTreeMap<String, String>>,
        ids: &[String],
        count: usize,
    ) -> Self {
        let set = |c: Option<&String>| c.and_then(|c| hex_color(c));
        let kinds = colors.map_or_else(KindColors::default, |c| KindColors {
            increase: set(c.increase.as_ref()),
            decrease: set(c.decrease.as_ref()),
            total: set(c.total.as_ref()),
        });
        let row = |i: usize| set(rows?.get(ids.get(i + 1)?));
        WaterfallColorsSet { kinds, rows: (0..count).map(row).collect() }
    }
}

/// The fills of `w` with `palette`, the effective one ([`effective_palette`]).
pub(crate) fn fills(w: &Waterfall, palette: &[String]) -> WaterfallFills {
    let kind =
        |set: &Option<String>, i: usize| Fill { auto: palette.get(i).and_then(|c| hex_color(c)), set: set.clone() };
    let kinds = KindColors {
        total: kind(&w.colors.kinds.total, 0),
        decrease: kind(&w.colors.kinds.decrease, 1),
        increase: kind(&w.colors.kinds.increase, 2),
    };
    let rows = bar_kinds(w)
        .zip(&w.colors.rows)
        .map(|(k, set)| Fill { auto: kinds.get(k).drawn().map(str::to_owned), set: set.clone() })
        .collect();
    WaterfallFills { kinds, rows }
}

/// Series palette: the option's when it has colors, else the theme's.
#[must_use]
pub fn effective_palette<'a>(option: Option<&'a [String]>, theme: &'a [String]) -> &'a [String] {
    option.filter(|p| !p.is_empty()).unwrap_or(theme)
}

/// The fills of a waterfall `option` drawn from `dataset` with the theme palette `theme`.
///
/// `None` when `option` is not a waterfall.
///
/// # Errors
///
/// Fails if `option` is inconsistent with `dataset` (as [`normalize`] does).
pub fn waterfall_fills(option: &ChartOption, dataset: &Dataset, theme: &[String]) -> Result<Option<WaterfallFills>> {
    if option.series.first().is_none_or(|s| s.kind != SeriesType::Waterfall) {
        return Ok(None);
    }
    let resolved = ChartOption { data: None, columns: None, dataset: Some(dataset.clone()), ..option.clone() };
    let model = normalize(&resolved, ChartLabels::english())?;
    let ChartKind::Waterfall(w) = &model.kind else { return Ok(None) };
    Ok(Some(fills(w, effective_palette(model.palette.as_deref(), theme))))
}

#[cfg(test)]
#[path = "waterfall_colors_tests.rs"]
mod waterfall_colors_tests;
