//! Canonical form of chart options: all their data in `dataset`, which the core's
//! `prepare_ops` then lifts into deck data (ADR-0015).
//!
//! The LLM may write inline data (`xAxis.data`, `series.data`), very common in ECharts
//! examples; they move into `dataset` first. In canonical form a cartesian series has neither
//! `encode` nor `name`: series i reads column i + 1 and takes its name from the header, so
//! renaming a column in the grid renames the series.

use std::collections::BTreeMap;

use crate::error::Result;
use crate::labels::ChartLabels;
use crate::model::{ChartKind, normalize};
use oku_slides_data::{DataCell, Dataset};

use crate::option::{Axis, AxisType, ChartOption, ColumnRef, Encode, Series, SeriesType};

/// Moves inline data into `dataset`. No effect if the options
/// already use `dataset`. Missing headers come from `labels`.
///
/// # Errors
///
/// Fails if the options are inconsistent (see [`crate::normalize`]).
pub fn canonicalize(option: &ChartOption, labels: &ChartLabels) -> Result<ChartOption> {
    let model = normalize(option, labels)?;
    let inline = option.series.iter().any(|s| s.data.is_some());
    if option.dataset.is_some() && !inline {
        return Ok(option.clone());
    }
    let mut out = option.clone();
    let text = |s: &str| DataCell::Text(s.to_owned());
    let num = |v: Option<f64>| v.map_or(DataCell::Null, DataCell::Number);
    let or = |s: &str, d: &str| {
        if s.is_empty() { d.to_owned() } else { s.to_owned() }
    };

    let source: Vec<Vec<DataCell>> = match &model.kind {
        ChartKind::Cartesian(c) => {
            let mut header = vec![text(&or(&c.category_label, labels.category()))];
            header.extend(c.series.iter().map(|s| text(&s.name)));
            let rows = c.categories.iter().enumerate().map(|(i, cat)| {
                let mut row = vec![text(cat)];
                row.extend(c.series.iter().map(|s| num(s.values.get(i).copied().flatten())));
                row
            });
            for axis in [&mut out.x_axis, &mut out.y_axis].into_iter().flatten() {
                axis.data = None;
                if axis.kind.is_none() {
                    axis.kind = Some(AxisType::Value);
                }
            }
            let cat_axis = if c.horizontal { &mut out.y_axis } else { &mut out.x_axis };
            cat_axis.get_or_insert_with(empty_axis).kind = Some(AxisType::Category);
            for s in &mut out.series {
                s.data = None;
                s.encode = None;
                s.name = None;
            }
            std::iter::once(header).chain(rows).collect()
        }
        ChartKind::Pie(p) => {
            let s = &mut out.series[0];
            s.data = None;
            s.encode = None;
            let value_header = s.name.take().unwrap_or_else(|| or(&p.name, labels.value()));
            let header = vec![text(&or(&p.name_label, labels.name())), text(&value_header)];
            let rows = p.slices.iter().map(|(n, v)| vec![text(n), num(*v)]);
            std::iter::once(header).chain(rows).collect()
        }
        ChartKind::Scatter(sc) => {
            // Une paire de colonnes (x, y) par série.
            let height = sc.series.iter().map(|s| s.points.len()).max().unwrap_or(0);
            let mut header = Vec::new();
            for s in &sc.series {
                header.push(text(&labels.x_of(&s.name)));
                header.push(text(&s.name));
            }
            let rows = (0..height).map(|i| {
                sc.series
                    .iter()
                    .flat_map(|s| match s.points.get(i) {
                        Some((x, y)) => [DataCell::Number(*x), DataCell::Number(*y)],
                        None => [DataCell::Null, DataCell::Null],
                    })
                    .collect()
            });
            for (i, s) in out.series.iter_mut().enumerate() {
                s.data = None;
                s.name = None;
                s.encode = Some(Encode {
                    x: Some(ColumnRef::Index(2 * i)),
                    y: Some(ColumnRef::Index(2 * i + 1)),
                    item_name: None,
                    value: None,
                });
            }
            std::iter::once(header).chain(rows).collect()
        }
        ChartKind::Radar(r) => {
            let mut header = vec![text(&or(&r.indicator_label, labels.axis()))];
            header.extend(r.series.iter().map(|s| text(&s.name)));
            let rows = r.indicators.iter().enumerate().map(|(i, (name, _))| {
                let mut row = vec![text(name)];
                row.extend(r.series.iter().map(|s| num(s.values[i])));
                row
            });
            out.series[0].data = None;
            std::iter::once(header).chain(rows).collect()
        }
        // La cascade lit toujours `dataset` : `normalize` a déjà refusé le reste.
        ChartKind::Waterfall(_) => return Ok(out),
    };
    // Un `source` reconstruit perd ses identifiants : le cœur en tirera de neufs.
    out.dataset = Some(Dataset { source, ..Dataset::default() });
    normalize(&out, labels)?;
    Ok(out)
}

fn empty_axis() -> Axis {
    Axis { kind: None, data: None, min: None, max: None, show: None, name: None, interval: None, split_line: None }
}

/// Vrai si toutes les séries sont des barres ou lignes en forme canonique.
pub(crate) fn is_canonical_cartesian(option: &ChartOption) -> bool {
    !option.series.is_empty()
        && option
            .series
            .iter()
            .all(|s| matches!(s.kind, SeriesType::Bar | SeriesType::Line) && s.encode.is_none() && s.data.is_none())
}

/// Après ajout ou retrait de colonnes dans la grille : ajuste le nombre de
/// séries cartésiennes (forme canonique) au nombre de colonnes de valeurs.
/// Une série ajoutée prend modèle sur la dernière ([`fresh_series`]).
pub fn sync_series_with_columns(option: &mut ChartOption) {
    let Some(width) = option.dataset.as_ref().and_then(|d| d.source.first()).map(Vec::len) else {
        return;
    };
    if !is_canonical_cartesian(option) {
        return;
    }
    let wanted = width.saturating_sub(1).max(1);
    // `series` n'est pas vide (vérifié plus haut).
    if let Some(template) = option.series.last().map(fresh_series) {
        option.series.resize(wanted, template);
    }
}

/// A new series modelled on its neighbour `template`.
///
/// It keeps the type and the look (`stack`, `smooth`, `area_style`, `radius`,
/// `rose_type`); not the identity (`name`, `encode`, `data`), nor `label`, nor
/// `item_style`: its color comes from the palette.
pub(crate) fn fresh_series(template: &Series) -> Series {
    Series {
        name: None,
        encode: None,
        data: None,
        label: None,
        item_style: None,
        row_colors: BTreeMap::new(),
        annotations: BTreeMap::new(),
        ..template.clone()
    }
}

/// Before column `at` is removed: removes the series that reads it.
///
/// No effect on the category column (`at == 0`) or outside canonical form.
pub fn remove_column_series(option: &mut ChartOption, at: usize) {
    if at >= 1 && at <= option.series.len() && option.series.len() > 1 && is_canonical_cartesian(option) {
        option.series.remove(at - 1);
    }
}

/// Before a column is inserted at `at`: inserts its series, typed like its neighbour.
///
/// The neighbour is the series before, otherwise the one after. No effect on the
/// category column (`at == 0`) or outside canonical form.
pub fn insert_column_series(option: &mut ChartOption, at: usize) {
    if at == 0 || at > option.series.len() + 1 || !is_canonical_cartesian(option) {
        return;
    }
    let neighbour = at.checked_sub(2).and_then(|i| option.series.get(i)).or_else(|| option.series.get(at - 1));
    if let Some(series) = neighbour.map(fresh_series) {
        option.series.insert(at - 1, series);
    }
}

#[cfg(test)]
#[path = "canonical_tests.rs"]
mod canonical_tests;
