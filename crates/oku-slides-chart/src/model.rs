//! Normalization: ECharts options → [`ChartModel`], independent of the engine.
//!
//! Every engine (charts-rs today, maybe charming later) starts from this
//! model. This is where `dataset` + `encode`, inline data and the ECharts
//! defaults get resolved.

use oku_slides_data::{DataCell, Dataset};

use crate::color::check_hex;
use crate::emphasis;
use crate::error::{ChartError, InconsistentSnafu, InvalidOptionSnafu, Result};
use crate::ids::validate_ids;
use crate::labels::ChartLabels;
use crate::num::engine_f32;
use crate::option::{
    Axis, AxisType, ChartOption, ColumnRef, DataItem, HAlign, ItemValue, Length, NamedItem, Radius, RoseType, Series,
    SeriesType,
};
use crate::refs::{check_columns, check_ref_null};
use crate::scale::{check_axis, check_tick_precision, stacked_extent, value_scale};
use crate::waterfall_colors::{WaterfallColorsSet, check_style};
use oku_slides_i18n::Message;
use snafu::{ResultExt, ensure};

/// Which of the bottom and left axes a chart draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AxesShown {
    /// The bottom axis (`xAxis`).
    pub x: bool,
    /// The left axis (`yAxis`).
    pub y: bool,
}

/// Resolved chart, ready for an engine: data read, ECharts defaults applied.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartModel {
    /// Title; empty if there is none.
    pub title: String,
    /// Subtitle; empty if there is none.
    pub subtitle: String,
    /// Alignment of the title and subtitle (centered by default).
    pub title_align: HAlign,
    /// Legend shown: as requested, otherwise everywhere except pie and waterfall.
    pub legend_show: bool,
    /// Alignment of the legend (centered by default).
    pub legend_align: HAlign,
    /// Bottom (`xAxis`) and left (`yAxis`) axes drawn: shown unless `show` is false.
    pub axes_show: AxesShown,
    /// Gridlines drawn: unless the value axis (`yAxis` of a scatter) says `splitLine.show: false`.
    pub grid_show: bool,
    /// Shape of the chart and its data.
    pub kind: ChartKind,
    /// Palette des séries ; `None` = celle du thème.
    pub palette: Option<Vec<String>>,
    /// Name of the value axis (the unit); empty if it has none.
    pub axis_name: String,
}

/// Shape of a resolved chart, with its data.
#[derive(Debug, Clone, PartialEq)]
pub enum ChartKind {
    /// Bars and lines on a category axis.
    Cartesian(Cartesian),
    /// Pie, donut or rose.
    Pie(Pie),
    /// Scatter plot.
    Scatter(Scatter),
    /// Radar.
    Radar(RadarModel),
    /// Waterfall.
    Waterfall(Waterfall),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cartesian {
    /// Libellé de la colonne des catégories (en-tête du dataset).
    pub category_label: String,
    pub categories: Vec<String>,
    /// Barres horizontales : catégories sur l'axe Y.
    pub horizontal: bool,
    pub series: Vec<CartesianSeries>,
    pub smooth: bool,
    pub area: bool,
    pub value_min: Option<f64>,
    pub value_max: Option<f64>,
    /// Intervals of the value axis, from its `interval`.
    pub value_splits: Option<usize>,
    /// Free space of each category band (`barCategoryGap` of the first bar series that sets it).
    pub bar_gap: Option<Length>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CartesianMark {
    Bar,
    Line,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CartesianSeries {
    pub name: String,
    pub mark: CartesianMark,
    pub values: Vec<Option<f64>>,
    pub label: bool,
    /// Groupe d'empilement : les séries du même groupe s'empilent.
    pub stack: Option<String>,
    /// Couleur propre à la série ; `None` = la palette.
    pub color: Option<String>,
    /// Color of single bars, by dataset row (the category's); empty without any.
    pub row_colors: Vec<Option<String>>,
    /// Comment pointing at single data points, by dataset row (the category's); empty without any.
    pub annotations: Vec<Option<String>>,
}

/// Waterfall: one change per category; `totals[i]` makes bar `i` a total that
/// draws its own value and restarts the running sum, or, empty or 0, draws the
/// running sum.
#[derive(Debug, Clone, PartialEq)]
pub struct Waterfall {
    pub category_label: String,
    pub categories: Vec<String>,
    pub name: String,
    /// Changes, or a total's own value; an empty one counts as 0.
    pub steps: Vec<Option<f64>>,
    /// Bars drawn as totals, from the column after the values.
    pub totals: Vec<bool>,
    pub label: bool,
    pub value_min: Option<f64>,
    pub value_max: Option<f64>,
    /// Intervals of the value axis, from its `interval`.
    pub value_splits: Option<usize>,
    /// Colors set by bar kind and by row.
    pub(crate) colors: WaterfallColorsSet,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pie {
    pub name: String,
    pub name_label: String,
    pub slices: Vec<(String, Option<f64>)>,
    /// Rayons intérieur et extérieur, non résolus (dépendent de la taille).
    pub inner: Option<Length>,
    pub outer: Option<Length>,
    pub rose: bool,
    pub label: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Scatter {
    pub series: Vec<ScatterSeries>,
    pub x_min: Option<f64>,
    pub x_max: Option<f64>,
    pub y_min: Option<f64>,
    pub y_max: Option<f64>,
    /// Intervals of each axis, from its `interval`.
    pub x_splits: Option<usize>,
    pub y_splits: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScatterSeries {
    pub name: String,
    pub points: Vec<(f64, f64)>,
    /// Couleur propre à la série ; `None` = la palette.
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadarModel {
    pub indicator_label: String,
    /// Nom et maximum (résolu) de chaque axe.
    pub indicators: Vec<(String, f64)>,
    pub series: Vec<RadarSeries>,
    pub area: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RadarSeries {
    pub name: String,
    pub values: Vec<Option<f64>>,
}

/// Parses and validates raw options (JSON produced by the LLM).
///
/// # Errors
///
/// Fails if the JSON leaves the v1 subset, sets `data` to `null`, has invalid
/// `columns`, or if the options are inconsistent. Options without inline data
/// are checked for their shape only: their data come from the deck, and
/// options without any data are left to the caller ([`require_data_in_chart`]).
pub fn parse_option(json: &serde_json::Value) -> Result<ChartOption> {
    check_ref_null(json)?;
    let option: ChartOption = serde_json::from_value(json.clone()).context(InvalidOptionSnafu)?;
    check_columns(option.data.as_ref(), option.columns.as_deref())?;
    check_option(&option)?;
    Ok(option)
}

/// Normalizes options carrying inline data; checks the shape of the others.
pub(crate) fn check_option(option: &ChartOption) -> Result<()> {
    if option.has_inline() { normalize(option, ChartLabels::english()).map(|_| ()) } else { check_shape(option) }
}

/// Refuses options that have neither a data ref nor inline data.
///
/// # Errors
///
/// Fails with the reason `normalize` gives for a chart without data.
pub fn require_data_in_chart(option: &ChartOption) -> Result<()> {
    if option.data.is_none() && !option.has_inline() {
        normalize(option, ChartLabels::english())?;
    }
    Ok(())
}

/// Checks what does not depend on the data: series, colors, axes, bar gap.
fn check_shape(option: &ChartOption) -> Result<()> {
    ensure!(!option.series.is_empty(), InconsistentSnafu { reason: Message::new("chart-no-series") });
    check_colors(option)?;
    check_style(option)?;
    emphasis::check(option)?;
    check_axis(option.x_axis.as_ref())?;
    check_axis(option.y_axis.as_ref())?;
    check_bar_gap(option)
}

/// Resolves the options into a model.
///
/// `labels` names the series that have no name.
///
/// # Errors
///
/// Fails if the options are inconsistent: no series, mixed series
/// types, column not found, invalid color, invalid `dataset` identifiers…
pub fn normalize(option: &ChartOption, labels: &ChartLabels) -> Result<ChartModel> {
    check_shape(option)?;
    let first = option.series.first().ok_or_else(|| inconsistent(Message::new("chart-no-series")))?;
    if let Some(d) = &option.dataset {
        validate_ids(d)?;
    }
    let table = option.dataset.as_ref().map(Table::new);

    let kind = match first.kind {
        SeriesType::Bar | SeriesType::Line => ChartKind::Cartesian(cartesian(option, table.as_ref(), labels)?),
        SeriesType::Pie => ChartKind::Pie(pie(option, table.as_ref())?),
        SeriesType::Scatter => ChartKind::Scatter(scatter(option, table.as_ref(), labels)?),
        SeriesType::Radar => ChartKind::Radar(radar(option, table.as_ref())?),
        SeriesType::Waterfall => ChartKind::Waterfall(waterfall(option, table.as_ref())?),
    };

    let title = option.title.as_ref();
    let legend = option.legend.as_ref();
    let default_legend = !matches!(kind, ChartKind::Pie(_) | ChartKind::Waterfall(_));
    let horizontal = matches!(&kind, ChartKind::Cartesian(c) if c.horizontal);
    let value_axis = if horizontal { option.x_axis.as_ref() } else { option.y_axis.as_ref() };
    Ok(ChartModel {
        title: title.and_then(|t| t.text.clone()).unwrap_or_default(),
        subtitle: title.and_then(|t| t.subtext.clone()).unwrap_or_default(),
        title_align: title.and_then(|t| t.left).unwrap_or(HAlign::Center),
        legend_show: legend.and_then(|l| l.show).unwrap_or(default_legend),
        legend_align: legend.and_then(|l| l.left).unwrap_or(HAlign::Center),
        axes_show: AxesShown { x: shown(option.x_axis.as_ref()), y: shown(option.y_axis.as_ref()) },
        grid_show: value_axis.and_then(|a| a.split_line.as_ref()).and_then(|l| l.show).unwrap_or(true),
        kind,
        palette: option.color.clone(),
        axis_name: emphasis::axis_name(option, horizontal),
    })
}

/// Is `axis` drawn? Shown unless it says `show: false`.
fn shown(axis: Option<&Axis>) -> bool {
    axis.and_then(|a| a.show).unwrap_or(true)
}

/// Refuses a `barCategoryGap` off a bar series, negative, or as a share of 100 % or more.
fn check_bar_gap(option: &ChartOption) -> Result<()> {
    let valid = |s: &Series| match &s.bar_category_gap {
        None => true,
        Some(gap @ Length::Percent(_)) => {
            s.kind == SeriesType::Bar && gap.resolve(100.0).is_some_and(|g| (0.0..100.0).contains(&g))
        }
        Some(Length::Pixels(points)) => s.kind == SeriesType::Bar && points.is_finite() && *points >= 0.0,
    };
    if option.series.iter().all(valid) { Ok(()) } else { Err(inconsistent(Message::new("chart-bar-gap"))) }
}

/// Couleur d'une série (`itemStyle.color`), si elle en a une.
fn series_color(s: &Series) -> Option<String> {
    s.item_style.as_ref().and_then(|i| i.color.clone())
}

/// The palette and series colors are `#rgb` or `#rrggbb`.
fn check_colors(option: &ChartOption) -> Result<()> {
    let palette = option.color.iter().flatten();
    let series = option.series.iter().filter_map(|s| s.item_style.as_ref()?.color.as_ref());
    check_hex(palette.chain(series))
}

pub(crate) fn inconsistent(reason: Message) -> ChartError {
    InconsistentSnafu { reason }.build().into()
}

/// View on `dataset.source`: headers and data rows; an empty source has neither.
pub(crate) struct Table<'a> {
    pub headers: Vec<String>,
    pub rows: &'a [Vec<DataCell>],
}

impl<'a> Table<'a> {
    pub fn new(dataset: &'a Dataset) -> Self {
        let (header, rows) = dataset.source.split_first().map_or((&[][..], &[][..]), |(h, r)| (h.as_slice(), r));
        Table { headers: header.iter().map(DataCell::as_label).collect(), rows }
    }

    pub fn column(&self, r: &ColumnRef) -> Result<usize> {
        let index = match r {
            ColumnRef::Index(i) => *i,
            ColumnRef::Name(n) => self.headers.iter().position(|h| h == n).ok_or_else(|| {
                inconsistent(
                    Message::new("chart-unknown-column")
                        .arg("name", n.as_str())
                        .arg("columns", self.headers.join(", ")),
                )
            })?,
        };
        if index >= self.headers.len() {
            return Err(inconsistent(
                Message::new("chart-column-out-of-range").arg("index", index).arg("count", self.headers.len()),
            ));
        }
        Ok(index)
    }

    fn resolve(&self, r: Option<&ColumnRef>, default: usize) -> Result<usize> {
        match r {
            Some(r) => self.column(r),
            None if default < self.headers.len() => Ok(default),
            None => Err(inconsistent(Message::new("chart-no-default-column").arg("index", default))),
        }
    }

    fn labels(&self, col: usize) -> Vec<String> {
        self.rows.iter().map(|r| r.get(col).map(DataCell::as_label).unwrap_or_default()).collect()
    }

    fn numbers(&self, col: usize) -> Vec<Option<f64>> {
        self.rows.iter().map(|r| r.get(col).and_then(DataCell::as_f64)).collect()
    }
}

/// Bars along y: a category y axis and a value x axis.
pub(crate) fn is_horizontal(option: &ChartOption) -> bool {
    let y_cat = option.y_axis.as_ref().is_some_and(|a| a.kind == Some(AxisType::Category) || a.data.is_some());
    let x_val = option.x_axis.as_ref().is_none_or(|a| a.kind != Some(AxisType::Category) && a.data.is_none());
    y_cat && x_val
}

/// Libellé et valeurs de la colonne des catégories : celle de la première
/// série dans `dataset` (0 par défaut), sinon `data` de l'axe des catégories.
fn categories(option: &ChartOption, table: Option<&Table<'_>>, horizontal: bool) -> Result<(String, Vec<String>)> {
    if let Some(t) = table {
        let cat_ref =
            option.series[0].encode.as_ref().and_then(|e| if horizontal { e.y.as_ref() } else { e.x.as_ref() });
        let cat_col = t.resolve(cat_ref, 0)?;
        Ok((t.headers[cat_col].clone(), t.labels(cat_col)))
    } else {
        let cat_axis = if horizontal { option.y_axis.as_ref() } else { option.x_axis.as_ref() };
        let cats =
            cat_axis.and_then(|a| a.data.clone()).ok_or_else(|| inconsistent(Message::new("chart-category-data")))?;
        Ok((String::new(), cats))
    }
}

/// Nom et valeurs de la série `i` sur un axe de catégories : ses données en
/// ligne, sinon sa colonne de `dataset` (i + 1 par défaut).
fn series_values(
    s: &Series,
    i: usize,
    table: Option<&Table<'_>>,
    horizontal: bool,
    labels: &ChartLabels,
) -> Result<(String, Vec<Option<f64>>)> {
    match (table, &s.data) {
        (_, Some(data)) => {
            let values = data
                .iter()
                .map(|d| match d {
                    DataItem::Value(v) | DataItem::Named(NamedItem { value: ItemValue::Number(v), .. }) => Ok(Some(*v)),
                    DataItem::Null => Ok(None),
                    _ => Err(inconsistent(Message::new("chart-series-numbers").arg("index", i))),
                })
                .collect::<Result<Vec<_>>>()?;
            Ok((s.name.clone().unwrap_or_else(|| labels.series(i)), values))
        }
        (Some(t), None) => {
            let val_ref = s.encode.as_ref().and_then(|e| if horizontal { e.x.as_ref() } else { e.y.as_ref() });
            let col = t.resolve(val_ref, i + 1)?;
            Ok((s.name.clone().unwrap_or_else(|| t.headers[col].clone()), t.numbers(col)))
        }
        (None, None) => Err(inconsistent(Message::new("chart-series-empty").arg("index", i))),
    }
}

fn cartesian(option: &ChartOption, table: Option<&Table<'_>>, labels: &ChartLabels) -> Result<Cartesian> {
    let horizontal = is_horizontal(option);
    let val_axis = if horizontal { option.x_axis.as_ref() } else { option.y_axis.as_ref() };
    let (category_label, categories) = categories(option, table, horizontal)?;
    let ids = option.dataset.as_ref().map_or(&[][..], |d| d.ids.as_slice());

    let mut series = Vec::with_capacity(option.series.len());
    for (i, s) in option.series.iter().enumerate() {
        let mark = match s.kind {
            SeriesType::Bar => CartesianMark::Bar,
            SeriesType::Line => CartesianMark::Line,
            other => {
                return Err(inconsistent(Message::new("chart-mixed-series").arg("kind", format!("{other:?}"))));
            }
        };
        if horizontal && mark == CartesianMark::Line {
            return Err(inconsistent(Message::new("chart-horizontal-lines")));
        }
        let (name, values) = series_values(s, i, table, horizontal, labels)?;
        series.push(CartesianSeries {
            name,
            mark,
            values,
            label: s.label.as_ref().and_then(|l| l.show).unwrap_or(false),
            stack: s.stack.clone(),
            color: series_color(s),
            row_colors: emphasis::row_colors(s, ids, categories.len()),
            annotations: emphasis::annotations(s, ids, categories.len()),
        });
    }

    let (low, high) = stacked_extent(series.iter().map(|s| (s.stack.as_deref(), s.values.as_slice())));
    check_tick_precision(val_axis, low, high)?;
    let scale = value_scale(val_axis, low, high);
    Ok(Cartesian {
        category_label,
        categories,
        horizontal,
        smooth: option.series.iter().any(|s| s.smooth == Some(true)),
        area: option.series.iter().any(|s| s.area_style.is_some()),
        value_min: scale.min,
        value_max: scale.max,
        value_splits: scale.splits,
        bar_gap: option.series.iter().find_map(|s| s.bar_category_gap.clone()),
        series,
    })
}

/// Cascade : toujours verticale, une seule série lue dans `dataset` ; la
/// colonne qui suit les valeurs, si elle existe, coche les totaux. Les
/// valeurs s'affichent sauf `label.show: false`.
fn waterfall(option: &ChartOption, table: Option<&Table<'_>>) -> Result<Waterfall> {
    let s = single(option, "cascade")?;
    let (Some(t), None) = (table, &s.data) else {
        return Err(inconsistent(Message::new("chart-waterfall-dataset")));
    };
    let (category_label, categories) = categories(option, table, false)?;
    let col = t.resolve(s.encode.as_ref().and_then(|e| e.y.as_ref()), 1)?;
    let name = s.name.clone().unwrap_or_else(|| t.headers[col].clone());
    let steps = t.numbers(col);
    let totals = t.rows.iter().map(|r| r.get(col + 1).is_some_and(DataCell::is_checked)).collect::<Vec<_>>();
    let ids = option.dataset.as_ref().map_or(&[][..], |d| d.ids.as_slice());
    let style = option.waterfall.as_ref();
    let colors = WaterfallColorsSet::resolve(
        style.and_then(|w| w.colors.as_ref()),
        style.map(|w| &w.row_colors),
        ids,
        steps.len(),
    );
    let val_axis = option.y_axis.as_ref();
    // Where the engine keeps its own scale (no automatic step), charts-rs stops the
    // axis right at the highest bar and cuts its label: round beyond the running sums.
    let (low, high) = running_extent(&steps, &totals);
    check_tick_precision(val_axis, low, high)?;
    let scale = value_scale(val_axis, low, high);
    Ok(Waterfall {
        category_label,
        categories,
        name,
        totals,
        label: s.label.as_ref().and_then(|l| l.show).unwrap_or(true),
        value_min: scale.min.or_else(|| (low < 0.0).then(|| -nice_above(-low))),
        value_max: scale.max.or_else(|| (high > 0.0).then(|| nice_above(high))),
        value_splits: scale.splits,
        steps,
        colors,
    })
}

fn single<'a>(option: &'a ChartOption, what: &str) -> Result<&'a Series> {
    match option.series.as_slice() {
        [s] => Ok(s),
        _ => Err(inconsistent(Message::new("chart-single-series").arg("kind", what))),
    }
}

fn pie(option: &ChartOption, table: Option<&Table<'_>>) -> Result<Pie> {
    let s = single(option, "camembert")?;
    let (name_label, slices, default_name) = match (table, &s.data) {
        (_, Some(data)) => {
            let slices = data
                .iter()
                .map(|d| match d {
                    DataItem::Named(NamedItem { name, value: ItemValue::Number(v) }) => Ok((name.clone(), Some(*v))),
                    _ => Err(inconsistent(Message::new("chart-pie-item"))),
                })
                .collect::<Result<Vec<_>>>()?;
            (String::new(), slices, String::new())
        }
        (Some(t), None) => {
            let enc = s.encode.as_ref();
            let name_col = t.resolve(enc.and_then(|e| e.item_name.as_ref()), 0)?;
            let value_col = t.resolve(enc.and_then(|e| e.value.as_ref()), 1)?;
            let slices = t.labels(name_col).into_iter().zip(t.numbers(value_col)).collect();
            (t.headers[name_col].clone(), slices, t.headers[value_col].clone())
        }
        (None, None) => return Err(inconsistent(Message::new("chart-pie-empty"))),
    };
    let (inner, outer) = match &s.radius {
        None => (None, None),
        Some(Radius::Single(r)) => (None, Some(r.clone())),
        Some(Radius::Pair([i, o])) => (Some(i.clone()), Some(o.clone())),
    };
    Ok(Pie {
        name: s.name.clone().unwrap_or(default_name),
        name_label,
        slices,
        inner,
        outer,
        rose: s.rose_type.as_ref().is_some_and(RoseType::enabled),
        label: s.label.as_ref().and_then(|l| l.show).unwrap_or(true),
    })
}

fn scatter(option: &ChartOption, table: Option<&Table<'_>>, labels: &ChartLabels) -> Result<Scatter> {
    let mut series = Vec::new();
    for (i, s) in option.series.iter().enumerate() {
        if s.kind != SeriesType::Scatter {
            return Err(inconsistent(Message::new("chart-scatter-mixed")));
        }
        let (name, points) = match (table, &s.data) {
            (_, Some(data)) => {
                let points = data
                    .iter()
                    .filter_map(|d| match d {
                        DataItem::Point(p) if p.len() == 2 => Some(Ok((p[0], p[1]))),
                        DataItem::Null => None,
                        _ => Some(Err(inconsistent(Message::new("chart-scatter-point").arg("index", i)))),
                    })
                    .collect::<Result<Vec<_>>>()?;
                (s.name.clone().unwrap_or_else(|| labels.series(i)), points)
            }
            (Some(t), None) => {
                let enc = s.encode.as_ref();
                let xc = t.resolve(enc.and_then(|e| e.x.as_ref()), 0)?;
                let yc = t.resolve(enc.and_then(|e| e.y.as_ref()), i + 1)?;
                let points = t.numbers(xc).into_iter().zip(t.numbers(yc)).filter_map(|(x, y)| Some((x?, y?))).collect();
                (s.name.clone().unwrap_or_else(|| t.headers[yc].clone()), points)
            }
            (None, None) => return Err(inconsistent(Message::new("chart-series-empty").arg("index", i))),
        };
        series.push(ScatterSeries { name, points, color: series_color(s) });
    }
    let extent = |pick: fn(&(f64, f64)) -> f64| {
        let all = series.iter().flat_map(|s| &s.points).map(pick);
        all.fold((0.0_f64, 0.0_f64), |(lo, hi), v| (lo.min(v), hi.max(v)))
    };
    let ((x_low, x_high), (y_low, y_high)) = (extent(|p| p.0), extent(|p| p.1));
    check_tick_precision(option.x_axis.as_ref(), x_low, x_high)?;
    check_tick_precision(option.y_axis.as_ref(), y_low, y_high)?;
    let x = value_scale(option.x_axis.as_ref(), x_low, x_high);
    let y = value_scale(option.y_axis.as_ref(), y_low, y_high);
    Ok(Scatter {
        series,
        x_min: x.min,
        x_max: x.max,
        y_min: y.min,
        y_max: y.max,
        x_splits: x.splits,
        y_splits: y.splits,
    })
}

fn radar(option: &ChartOption, table: Option<&Table<'_>>) -> Result<RadarModel> {
    let s = single(option, "radar")?;
    let declared = option.radar.as_ref().map_or(&[][..], |r| r.indicator.as_slice());

    let (indicator_label, names, series) = match (table, &s.data) {
        (_, Some(data)) => {
            if declared.is_empty() {
                return Err(inconsistent(Message::new("chart-radar-indicators")));
            }
            let series = data
                .iter()
                .map(|d| match d {
                    DataItem::Named(NamedItem { name, value: ItemValue::Values(v) }) => {
                        Ok(RadarSeries { name: name.clone(), values: v.iter().copied().map(Some).collect() })
                    }
                    _ => Err(inconsistent(Message::new("chart-radar-item"))),
                })
                .collect::<Result<Vec<_>>>()?;
            let names = declared.iter().map(|d| d.name.clone()).collect();
            (String::new(), names, series)
        }
        // Avec dataset : colonne 0 = axes, chaque autre colonne = un polygone.
        (Some(t), None) => {
            let series = (1..t.headers.len())
                .map(|c| RadarSeries { name: t.headers[c].clone(), values: t.numbers(c) })
                .collect();
            (t.headers[0].clone(), t.labels(0), series)
        }
        (None, None) => return Err(inconsistent(Message::new("chart-radar-empty"))),
    };

    for rs in &series {
        if rs.values.len() != names.len() {
            return Err(inconsistent(
                Message::new("chart-radar-values")
                    .arg("name", rs.name.as_str())
                    .arg("values", rs.values.len())
                    .arg("axes", names.len()),
            ));
        }
    }

    let indicators = names
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            let declared_max = declared.iter().find(|d| d.name == name).and_then(|d| d.max);
            let max = declared_max.unwrap_or_else(|| {
                let m = series.iter().filter_map(|s| s.values[i]).fold(0.0_f64, f64::max);
                nice_ceiling(m)
            });
            (name, max)
        })
        .collect();

    Ok(RadarModel { indicator_label, indicators, series, area: s.area_style.is_some() })
}

/// Lowest and highest running sum of a waterfall, 0 included. A total with a
/// value other than 0 restarts the sum from it; an empty or 0 one keeps it, as
/// charts-rs draws them.
fn running_extent(steps: &[Option<f64>], totals: &[bool]) -> (f64, f64) {
    let mut sum = 0.0_f64;
    let (mut low, mut high) = (0.0_f64, 0.0_f64);
    for (step, total) in steps.iter().zip(totals) {
        match (step, total) {
            // Compared as drawn: a total that rounds to 0 in f32 draws the running sum.
            (Some(v), true) if engine_f32(*v) != 0.0 => sum = *v,
            (Some(v), false) => sum += v,
            // An empty step, or an empty or 0 total, keeps the running sum.
            _ => continue,
        }
        low = low.min(sum);
        high = high.max(sum);
    }
    (low, high)
}

/// Borne d'axe arrondie strictement au-delà de `v` (5 % de marge), pour
/// qu'une barre n'en touche jamais le bord.
fn nice_above(v: f64) -> f64 {
    nice_ceiling(v * 1.05)
}

/// Arrondit au-dessus vers 1, 2, 2.5 ou 5 × 10ⁿ.
fn nice_ceiling(v: f64) -> f64 {
    if v <= 0.0 {
        return 1.0;
    }
    let exp = v.log10().floor();
    let base = 10f64.powf(exp);
    let f = v / base;
    let nice = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().find(|n| f <= *n).unwrap_or(10.0);
    nice * base
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod model_tests;
