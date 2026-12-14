# oku-slides-chart

## Role

Charts (ECharts options to SVG) and tables (model only: Typst renders them, in another crate).

## A chart's path

`parse_option` → `canonicalize` → `apply_option_patch` → `ChartRenderer`.

- `parse_option` checks ECharts options (v1 subset);
- `canonicalize` moves inline data into `dataset`, which the core's `prepare_ops` lifts into deck data;
- `apply_option_patch` (merge patch, outside `dataset`) edits and returns its inverse; data edits are deck `edit_data` ops, not this crate's;
- `ChartRenderer` (charts-rs) produces the SVG, its plot area inset by 2 % of the chart on each side as in LibreOffice, 5 pt at least (t-1514).
- `scale`: a value axis `interval` becomes exact bounds and a split count; without it, missing bounds follow PowerPoint's and
  LibreOffice's automatic scale (5 % margin, 1/2/5 step, at most 10 ticks, t-1493); `splitLine.show: false` hides the grid (transparent stroke);
  SVG post-passes on charts-rs's `<rect>`s (found by `svg_rects`): `bar_gap` resizes bars and their value labels to `barCategoryGap` (t-1384); `bar_fill` repaints waterfall bars with a row color (t-1840), both missing from charts-rs 1.1.
- `numbers`: the renderer writes every number of the SVG in the deck language, thousands grouped from 1 000 (`from_thousands`; the grid and Typst group from 10 000). Axes ask charts-rs for `{t}` (whole numbers, not "2k"), read back by `ungroup_engine`; numeric categories (years) are marked with U+2060 while numbers are written, then unmarked; `drawn_by` swaps U+202F for a no-break space when the chart font lacks it (the SVG shaper would draw an invisible half space). `emphasis.rs`: `series[].rowColors` (bar series, row id to hex; `bar_fill::paint_rows` repaints those bars, `itemStyle.color` mutes the others; `check_row_ids` refuses an id the dataset lacks, listing its first 20 row ids with the locale's separator, `chart-row-ids-next`, and the count left out, `chart-row-ids-more`; and core checks a stored view's keys against its bound data) and the value axis `name` (the unit, drawn by `header.rs` above the plot; a category axis `name` is refused). `annotations.rs` (t-2189): `series[].annotations` (row id to comment, same checks and ids as `rowColors`, at most 4) on a vertical bar or line series; `render.rs` draws twice, the first pass fixes where the points are (read back from the SVG by `anchors`, a count mismatch an error), the second reserves a band under the header (`header::reserve`) and draws the comments in rows and an arrow each (`layout`, `draw`).

## Identifiers

`Dataset.ids` (one per row, header included) and `Dataset.columns` (one per column), types of `oku-slides-data`; `ids.rs` checks them aligned, well formed (the header's may be empty, as a view's dataset leaves it) and unique (`chart-ids-*`). Series find their column by id (`canonical.rs`).

## Colors

`color.rs`: `hex_color` takes `#rgb` or `#rrggbb` to lowercase `#rrggbb`, refusing anything else (no trim, no alpha); `check_colors` and the session share it. `waterfall_colors.rs`: the `waterfall` option colors rises, falls and totals (else palette 2, 1, 0) and single bars by row id (`rowColors`, an unknown id colors nothing); `waterfall_fills` gives each kind's and bar's set and automatic color to the data pane.

## Data references

`refs.rs`: `data` (a deck data id) and `columns` (its projection) in chart and table options; refused: `data: null` (`chart-ref-null`), a ref beside inline data (`chart-ref-and-inline`), bad `columns` (`chart-columns-invalid`). A stored view always names deck data; `dataset` is only the render input the core resolves from it.

## Table

- `TableOption`: `dataset` (row 0 = column names; render input only), `header-row`, `header-column`, `striped`, `align`, `column-widths`, `row-heights`.
- `parse_table` reads, fits `align` and the weights to the data (a merge may leave them off), validates (`valid_weights`: one weight in (0, `MAX_TABLE_WEIGHT`] per column or row); `patch_table` merge-patches outside `dataset`.
- Limits: `MAX_TABLE_ROWS` (100, header included), `MAX_TABLE_COLUMNS` (20), `MAX_TABLE_CELL_CHARS` (1000).
- `chart_to_table` and `table_to_chart` switch widgets without losing the data.

## Errors

`ChartError` covers charts and tables, with the `chart-*` and `chart-table-*` keys (crate `oku-slides-i18n`). No `TableError`.

## Extension points

- A chart type: `SeriesType` and `model.rs`.
- A table option: `TableOption`, `validate_table`, and the Typst widget `_table`.

## Dependencies

`oku-slides-data` (`Dataset`, `DataCell`, ids, numbers), `oku-slides-i18n`, `charts-rs`, `json-patch`, `serde`, `schemars`, `snafu`. No dependency on Typst or Tauri.
