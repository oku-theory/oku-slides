//! Rendu SVG. Le trait [`ChartRenderer`] isole le moteur : l'implémentation
//! v1 est [`ChartsRsRenderer`] ; une implémentation charming pourra partir du
//! même [`ChartModel`].

use charts_rs::{
    BarChart, ChartBase, HorizontalBarChart, LineChart, PieChart, RadarChart, RadarIndicator, ScatterChart, Series,
    SeriesCategory, WaterfallChart, WaterfallData, YAxisConfig,
};
use std::collections::HashSet;

use serde_json::json;

use snafu::ResultExt;

use crate::error::{RenderSnafu, Result};
use crate::header::{Header, append};
use crate::labels::ChartLabels;
use crate::model::{CartesianMark, CartesianSeries, ChartKind, ChartModel, Pie, RadarModel, Waterfall, normalize};
use crate::num::engine_f32;
use crate::numbers::{NumberFormat, PROTECT, numeric_texts, protect_categories};
use crate::option::ChartOption;
use crate::theme::{ChartTheme, color, transparent};
use crate::waterfall_colors::{self, effective_palette};
use crate::{annotations, bar_fill, bar_gap};

/// Share of the chart's size left around its plot area, as in LibreOffice (t-1514).
const PLOT_INSET: f32 = 0.02;
/// Tick format asking charts-rs for whole numbers ("2,000"), not its "2k" abbreviations;
/// [`NumberFormat`] then writes them in the deck language.
const AXIS_FORMATTER: &str = "{t}";

/// Least margin around the plot area: charts-rs's own, which its top axis label overhangs.
const MIN_PLOT_MARGIN: f32 = 5.0;

/// Taille du cadre du graphique, en points (1 pt Typst = 1 unité SVG).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    /// Width, in points.
    pub width: f32,
    /// Height, in points.
    pub height: f32,
}

/// Chart rendering engine, swappable behind the same [`ChartModel`].
pub trait ChartRenderer: Send + Sync {
    /// Renders the options as standalone SVG, at the requested size.
    ///
    /// # Errors
    ///
    /// Fails if the options are inconsistent or if the engine cannot draw them.
    fn render(&self, option: &ChartOption, size: Size) -> Result<String>;
}

/// Moteur v1 : charts-rs, Rust pur.
#[derive(Debug, Clone, Default)]
pub struct ChartsRsRenderer {
    /// Fonts, colors and sizes of the render.
    pub theme: ChartTheme,
    /// Noms des séries qui n'en ont pas.
    pub labels: ChartLabels,
    /// Écriture des nombres (langue du deck) : étiquettes, graduations,
    /// catégories numériques. charts-rs n'a pas de formateur à brancher : son
    /// SVG est réécrit ([`NumberFormat::localize_svg`]).
    pub numbers: NumberFormat,
}

impl ChartsRsRenderer {
    /// Engine with the given theme, English labels and English number format.
    #[must_use]
    pub fn new(theme: ChartTheme) -> Self {
        Self { theme, labels: ChartLabels::default(), numbers: NumberFormat::default() }
    }

    /// Renders a model; any SVG text that is only a number follows [`Self::numbers`].
    ///
    /// # Errors
    ///
    /// Fails if charts-rs cannot draw the model.
    pub fn render_model(&self, model: &ChartModel, size: Size) -> Result<String> {
        self.draw(model, size, &HashSet::new())
    }

    /// Rend un modèle ; les textes de `keep` (saisis en texte) ne sont pas réécrits.
    ///
    /// With annotations, the chart is drawn twice: the first pass fixes where the points are across
    /// the chart, so how many rows of comments the band above the plot needs; the second draws the
    /// plot below that band, and the comments and arrows in it.
    fn draw(&self, model: &ChartModel, size: Size, keep: &HashSet<String>) -> Result<String> {
        // Numeric categories (years) stay as written: marked, so the number pass skips them.
        let model = &protect_categories(model);
        let first = match self.pass(model, size, keep, 0.0)? {
            Pass::Done(svg) => return Ok(svg),
            Pass::Open(drawn) => drawn,
        };
        // A chart without annotations is never read back: its SVG stays what charts-rs drew.
        let ChartKind::Cartesian(c) = &model.kind else { return Ok(self.finish(&first, "", keep)) };
        if c.series.iter().all(|s| s.annotations.iter().all(Option::is_none)) {
            return Ok(self.finish(&first, "", keep));
        }
        let band = Self::band(size);
        let anchors = annotations::anchors(&first.svg, c, &self.theme)?;
        let layout = annotations::layout(&anchors, &self.theme, band);
        let Pass::Open(second) = self.pass(model, size, keep, layout.height)? else {
            return Ok(self.finish(&first, "", keep));
        };
        let anchors = annotations::anchors(&second.svg, c, &self.theme)?;
        let notes = annotations::draw(&anchors, &layout, &self.theme, band, second.band_top);
        Ok(self.finish(&second, &notes, keep))
    }

    /// The horizontal span of the plot area, `(left, width)`, which the band shares.
    fn band(size: Size) -> (f32, f32) {
        let inset = (size.width * PLOT_INSET).max(MIN_PLOT_MARGIN);
        (inset, (size.width - 2.0 * inset).max(0.0))
    }

    /// `drawn` with `notes` added to its header, its numbers in the deck language.
    fn finish(&self, drawn: &Drawn, notes: &str, keep: &HashSet<String>) -> String {
        append(self.localize(&drawn.svg, keep), &format!("{}{notes}", drawn.header))
    }

    /// One pass over `model`, with `reserve` points left under its header for annotations.
    fn pass(&self, model: &ChartModel, size: Size, keep: &HashSet<String>, reserve: f32) -> Result<Pass> {
        let mut band_top = 0.0;
        let (svg, header) = match &model.kind {
            ChartKind::Cartesian(c) if c.horizontal => {
                let series = c.series.iter().map(cartesian_series).collect();
                let mut chart = HorizontalBarChart::new_with_theme(series, c.categories.clone(), "light");
                let mut axes = std::mem::take(&mut chart.y_axis_configs);
                self.frame(&mut chart.base, &mut axes, model, size);
                self.series_colors(&mut chart.base, model, c.series.iter().map(|s| s.color.as_deref()));
                set_bounds(&mut axes, c.value_min, c.value_max, c.value_splits);
                chart.y_axis_configs = axes;
                let (header, top) = self.header_reserving(&mut chart.base, model, reserve);
                band_top = top;
                (chart.svg(), header)
            }
            ChartKind::Cartesian(c) if c.series.iter().all(|s| s.mark == CartesianMark::Line) => {
                let series = c.series.iter().map(cartesian_series).collect();
                let mut chart = LineChart::new_with_theme(series, c.categories.clone(), "light");
                let mut axes = std::mem::take(&mut chart.y_axis_configs);
                self.frame(&mut chart.base, &mut axes, model, size);
                self.series_colors(&mut chart.base, model, c.series.iter().map(|s| s.color.as_deref()));
                set_bounds(&mut axes, c.value_min, c.value_max, c.value_splits);
                chart.y_axis_configs = axes;
                chart.series_smooth = c.smooth;
                chart.series_fill = c.area;
                let (header, top) = self.header_reserving(&mut chart.base, model, reserve);
                band_top = top;
                (chart.svg(), header)
            }
            ChartKind::Cartesian(c) => {
                let series = c.series.iter().map(cartesian_series).collect();
                let mut chart = BarChart::new_with_theme(series, c.categories.clone(), "light");
                let mut axes = std::mem::take(&mut chart.y_axis_configs);
                self.frame(&mut chart.base, &mut axes, model, size);
                self.series_colors(&mut chart.base, model, c.series.iter().map(|s| s.color.as_deref()));
                set_bounds(&mut axes, c.value_min, c.value_max, c.value_splits);
                chart.y_axis_configs = axes;
                chart.series_smooth = c.smooth;
                chart.series_fill = c.area;
                let (header, top) = self.header_reserving(&mut chart.base, model, reserve);
                band_top = top;
                (chart.svg(), header)
            }
            ChartKind::Pie(p) => self.pie(p, model, size),
            ChartKind::Scatter(s) => {
                let series = s
                    .series
                    .iter()
                    .map(|ss| {
                        let flat = ss.points.iter().flat_map(|(x, y)| [engine_f32(*x), engine_f32(*y)]).collect();
                        Series::new(ss.name.clone(), flat)
                    })
                    .collect();
                let mut chart = ScatterChart::new_with_theme(series, "light");
                let mut axes = std::mem::take(&mut chart.y_axis_configs);
                self.frame(&mut chart.base, &mut axes, model, size);
                self.series_colors(&mut chart.base, model, s.series.iter().map(|ss| ss.color.as_deref()));
                set_bounds(&mut axes, s.y_min, s.y_max, s.y_splits);
                chart.y_axis_configs = axes;
                self.axis_style(&mut chart.x_axis_config);
                chart.x_axis_config.axis_min = s.x_min.map(engine_f32);
                chart.x_axis_config.axis_max = s.x_max.map(engine_f32);
                if let Some(splits) = s.x_splits {
                    chart.x_axis_config.axis_split_number = splits;
                }
                let header = self.header(&mut chart.base, model);
                (chart.svg(), header)
            }
            ChartKind::Radar(r) => self.radar(r, model, size),
            ChartKind::Waterfall(w) => return self.waterfall(w, model, size, keep).map(Pass::Done),
        };
        let svg = svg.context(RenderSnafu)?;
        let svg = match &model.kind {
            ChartKind::Cartesian(c) => bar_fill::paint_rows(bar_gap::narrow(svg, c)?, c)?,
            _ => svg,
        };
        Ok(Pass::Open(Drawn { svg, header, band_top }))
    }

    /// `svg` with its numbers in the deck language, thousands grouped from 1 000
    /// (axis and labels alike) and the marks of [`protect_categories`] removed.
    fn localize(&self, svg: &str, keep: &HashSet<String>) -> String {
        self.numbers.from_thousands().localize_svg(svg, keep).replace(PROTECT, "")
    }

    /// Pie: renders the raw charts-rs SVG and the header to add to it.
    fn pie(&self, p: &Pie, model: &ChartModel, size: Size) -> (charts_rs::Result<String>, String) {
        // One charts-rs series per slice (≠ ECharts: one series, n slices).
        let series =
            p.slices.iter().map(|(name, v)| Series::new(name.clone(), vec![engine_f32(v.unwrap_or(0.0))])).collect();
        let mut chart = PieChart::new_with_theme(series, "light");
        let mut axes = std::mem::take(&mut chart.y_axis_configs);
        self.frame(&mut chart.base, &mut axes, model, size);
        chart.y_axis_configs = axes;
        // charts-rs defaults: rose + a hole of 40. ECharts defaults: neither.
        let reference = f64::from(size.width.min(size.height)) / 2.0;
        chart.rose_type = Some(p.rose);
        chart.inner_radius = engine_f32(p.inner.as_ref().and_then(|l| l.resolve(reference)).unwrap_or(0.0));
        chart.radius = engine_f32(p.outer.as_ref().and_then(|l| l.resolve(reference)).unwrap_or(reference * 0.75));
        chart.border_radius = Some(0.0);
        if !p.label {
            chart.series_label_formatter = " ".into();
        }
        let header = self.header(&mut chart.base, model);
        (chart.svg(), header)
    }

    /// Radar: renders the raw charts-rs SVG and the header to add to it.
    fn radar(&self, r: &RadarModel, model: &ChartModel, size: Size) -> (charts_rs::Result<String>, String) {
        let series = r
            .series
            .iter()
            .map(|rs| {
                let values = rs.values.iter().map(|v| v.map(engine_f32)).collect();
                Series::new_nullable(rs.name.clone(), values)
            })
            .collect();
        let indicators = r
            .indicators
            .iter()
            .map(|(name, max)| RadarIndicator { name: name.clone(), max: engine_f32(*max) })
            .collect();
        let mut chart = RadarChart::new_with_theme(series, indicators, "light");
        let mut axes = std::mem::take(&mut chart.y_axis_configs);
        self.frame(&mut chart.base, &mut axes, model, size);
        chart.y_axis_configs = axes;
        chart.series_fill = r.area;
        let header = self.header(&mut chart.base, model);
        (chart.svg(), header)
    }

    /// Waterfall: the charts-rs `WaterfallChart`. Its axis can only be set
    /// through `from_json`; rise, fall and total take their set colors, else
    /// the palette; a row color repaints its bar afterwards.
    fn waterfall(&self, w: &Waterfall, model: &ChartModel, size: Size, keep: &HashSet<String>) -> Result<String> {
        let t = &self.theme;
        let mut axis = json!({
            "axis_font_size": t.axis_size,
            "axis_font_color": t.text_muted,
            "axis_stroke_color": t.axis,
            "axis_formatter": AXIS_FORMATTER,
        });
        if let Some(min) = w.value_min {
            axis["axis_min"] = json!(min);
        }
        if let Some(max) = w.value_max {
            axis["axis_max"] = json!(max);
        }
        if let Some(splits) = w.value_splits {
            axis["axis_split_number"] = json!(splits);
        }
        let mut chart =
            WaterfallChart::from_json(&json!({ "y_axis_configs": [axis] }).to_string()).context(RenderSnafu)?;
        chart.data = w
            .steps
            .iter()
            .zip(&w.totals)
            // A total's own value, or 0: charts-rs then draws the running sum.
            .map(|(step, total)| WaterfallData { value: engine_f32(step.unwrap_or(0.0)), is_total: *total })
            .collect();
        chart.x_axis_data.clone_from(&w.categories);
        self.frame(&mut chart.base, &mut [], model, size);
        chart.label_show = w.label;
        let fills = waterfall_colors::fills(w, self.palette(model));
        let kinds = [
            (&mut chart.total_color, &fills.kinds.total),
            (&mut chart.decrease_color, &fills.kinds.decrease),
            (&mut chart.increase_color, &fills.kinds.increase),
        ];
        for (slot, fill) in kinds {
            if let Some(c) = fill.drawn() {
                *slot = color(c);
            }
        }
        let header = self.header(&mut chart.base, model);
        let svg = bar_fill::paint(chart.svg().context(RenderSnafu)?, &w.colors.rows)?;
        Ok(append(self.localize(&svg, keep), &header))
    }

    /// Series palette: the option's, else the theme's.
    fn palette<'a>(&'a self, model: &'a ChartModel) -> &'a [String] {
        effective_palette(model.palette.as_deref(), &self.theme.palette)
    }

    /// Couleur de chaque série : la sienne, sinon la palette (en boucle).
    fn series_colors<'a>(&self, base: &mut ChartBase, model: &ChartModel, own: impl Iterator<Item = Option<&'a str>>) {
        let palette = self.palette(model);
        base.series_colors = own
            .enumerate()
            .map(|(i, c)| {
                color(c.or_else(|| palette.get(i % palette.len().max(1)).map(String::as_str)).unwrap_or("#000"))
            })
            .collect();
    }

    /// En-tête (titre, sous-titre, légende) dessiné hors de charts-rs, une
    /// fois les séries et leurs couleurs posées ; à ajouter au SVG.
    fn header(&self, base: &mut ChartBase, model: &ChartModel) -> String {
        self.header_reserving(base, model, 0.0).0
    }

    /// [`Self::header`] leaving `reserve` points under it for the annotations; also gives the
    /// top of that band.
    fn header_reserving(&self, base: &mut ChartBase, model: &ChartModel, reserve: f32) -> (String, f32) {
        let svg = Header {
            title: &model.title,
            subtitle: &model.subtitle,
            title_align: model.title_align,
            legend: model.legend_show,
            legend_align: model.legend_align,
            axis_name: &model.axis_name,
            reserve,
        }
        .place(base, &self.theme);
        (svg, base.margin.top - reserve)
    }

    /// Taille, axes, séries et thème, communs à tous les graphiques.
    fn frame(&self, base: &mut ChartBase, axes: &mut [YAxisConfig], model: &ChartModel, size: Size) {
        let t = &self.theme;
        base.width = size.width;
        base.height = size.height;
        let inset = |side: f32| (side * PLOT_INSET).max(MIN_PLOT_MARGIN);
        let (dx, dy) = (inset(size.width), inset(size.height));
        base.margin = charts_rs::Box { left: dx, top: dy, right: dx, bottom: dy };
        // Bottom and left in charts-rs, as `xAxis` and `yAxis` (horizontal bars too).
        base.x_axis_hidden = !model.axes_show.x;
        base.y_axis_hidden = !model.axes_show.y;
        base.font_family.clone_from(&t.font_family);
        base.is_light = true;
        base.background_color = t.background.as_deref().map_or_else(transparent, color);

        // Hauteur que charts-rs réserve à l'axe X : son défaut (30) vaut pour
        // un texte de 12 ; elle suit la taille du thème avec la même marge.
        base.x_axis_height = t.axis_size + 18.0;

        base.x_axis_font_size = t.axis_size;
        base.x_axis_font_color = color(&t.text_muted);
        base.x_axis_stroke_color = color(&t.axis);
        base.grid_stroke_color = if model.grid_show { color(&t.grid) } else { transparent() };
        base.series_colors = self.palette(model).iter().map(|c| color(c)).collect();
        base.series_label_font_size = t.label_size;
        base.series_label_font_color = color(&t.text);
        base.series_stroke_width = t.stroke_width;
        // Le symbole des points reprend le fond : transparent par défaut.
        base.series_symbol = Some(charts_rs::Symbol::Circle(t.stroke_width, Some(base.background_color)));
        for a in axes.iter_mut() {
            self.axis_style(a);
        }
    }

    fn axis_style(&self, a: &mut YAxisConfig) {
        a.axis_formatter = Some(AXIS_FORMATTER.to_owned());
        a.axis_font_size = self.theme.axis_size;
        a.axis_font_color = color(&self.theme.text_muted);
        a.axis_stroke_color = color(&self.theme.axis);
    }
}

/// A chart drawn by charts-rs, before its numbers are localized.
struct Drawn {
    /// The charts-rs SVG, its bars sized and painted.
    svg: String,
    /// What is added over it: the header.
    header: String,
    /// Top of the band under the header that the annotations take; meaningful for a cartesian chart.
    band_top: f32,
}

/// What a pass gives.
enum Pass {
    /// A finished SVG (a waterfall, which takes no annotations).
    Done(String),
    /// A chart still to finish.
    Open(Drawn),
}

impl ChartRenderer for ChartsRsRenderer {
    fn render(&self, option: &ChartOption, size: Size) -> Result<String> {
        self.draw(&normalize(option, &self.labels)?, size, &numeric_texts(option))
    }
}

fn cartesian_series(s: &CartesianSeries) -> Series {
    let mut out = Series::new_nullable(s.name.clone(), s.values.iter().map(|v| v.map(engine_f32)).collect());
    out.label_show = s.label;
    out.stack.clone_from(&s.stack);
    if s.mark == CartesianMark::Line {
        out.category = Some(SeriesCategory::Line);
    }
    out
}

fn set_bounds(axes: &mut [YAxisConfig], min: Option<f64>, max: Option<f64>, splits: Option<usize>) {
    if let Some(a) = axes.first_mut() {
        a.axis_min = min.map(engine_f32);
        a.axis_max = max.map(engine_f32);
        if let Some(splits) = splits {
            a.axis_split_number = splits;
        }
    }
}

/// Registers fonts (TTF/OTF) with charts-rs. To call at
/// startup with the same files as those loaded by the Typst World.
///
/// # Errors
///
/// Fails if charts-rs rejects one of the fonts.
pub fn register_fonts(fonts: &[&[u8]]) -> Result<()> {
    Ok(charts_rs::add_fonts(fonts).context(RenderSnafu)?)
}
