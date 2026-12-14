# Visual data: sparklines, gauges, chart annotations (t-2189)

Epic t-2185, follow-up of t-1948 and t-1952. The agent can show figures (`base/stat`) and
emphasize a bar (`rowColors`); it cannot show a trend next to a figure, a value within a range, or
say "look here" on a chart. Three additions, all exposed to the agent through the existing
channels (widget schema, chart option schema, prompts).

## 1. Sparkline in `base/stat`

Each figure takes an optional `trend`: a plain text of numbers, oldest first, `trend: "12 14 9 15"`
(`p.plain()`; words split by blanks or `;`, decimal point or comma, up to the widget's regex).

- Why a text and not a nested list of numbers: the core refuses a key-figure column beside a list
  column (`check_list`, "a figure column belongs to a flat list"); a nested list was the first
  design and failed that check when rendered. Relaxing a core invariant for a sparkline was not
  justified. A word that is not a number is skipped, and lint reports a trend of fewer than two
  numbers, so a malformed series is never silent.
- Drawn between the value row and the label, centered, as a polyline of the accent (on a painted
  slide, in `page-ink()`), with a filled dot on the last point; the width is 60 % of the column,
  the height one `title` size. The min and max of the series span the box (a flat series is a
  centered line). Fewer than two points draws nothing, but keeps the line's height when any
  figure has a trend, so the labels stay aligned across figures.
- Lint: a trend of fewer than two numbers is reported by the render lint rule of params, as the bar's
  fallbacks are.

## 2. Gauge: a new `base/gauge` widget

A gauge is a value within a range: it needs a minimum and a maximum, which a `stat` figure (a
free text such as "72 %") cannot carry honestly. Folding it into `stat` as a variant would make
the figure's `value` both a text and a number, and the fraction would have to be computed by the
agent. A widget of its own keeps one meaning per param.

- `gauges: p.list(min: 1, max: 4, item: (value: p.number(), min: p.number(), max: p.number(),
  label: p.plain(), unit: p.plain()))`, `form: p.choice("ring", "half", default: "ring")`.
- A gauge draws a track (theme `surface`, none on a painted slide) and an arc of the accent from
  the minimum to the value, with the value and unit centered inside (`format-number`, deck
  language) and the label under it. `min` defaults to 0, `max` to 100. A value outside the range is
  clamped for the arc and the text keeps the real number; `max <= min` draws the track only
  (reported by the lint rule, like bar).
- Grows (`grow: true`), draws on the page in `page-ink()` on painted slides, like stat.
- One to four gauges side by side, so it also serves as a KPI row of ratios.

## 3. Chart annotations

`series[].annotations`: a map from a dataset row id to a short comment (`rowColors` shape, so it
survives sorting and is checked the same way).

```json
"series": [{"type": "bar", "annotations": {"r3": "Launch of v2"}}]
```

- Bar and line series of a vertical chart only (waterfall has its own row colors, horizontal
  bars would need another layout); anything else is refused with a localized error. At most 4 per
  chart, each text 1 to 60 characters. Unknown ids are refused as `rowColors` ids are
  (`check_row_ids`, the core's op check for stored views, and a validate issue for a row removed
  later, `issue-chart-annotation-stale`).
- Drawing: a band above the plot, under the header, holds the comments, reserved only when the
  chart has annotations (rows of it as many as the comments need after packing left to right).
  Each comment is centered over its point, clamped to the chart; an arrow (a line with a head) runs
  from the comment to the point (the top of a bar, the dot of a line). Text in the theme's text
  color, arrow in the same text color.
  The point's position is read from the charts-rs SVG (bar `<rect>`s, line symbol positions); the
  band's rows are known from the text widths, and the x positions do not depend on the band, so a
  first render fixes the rows and a second draws the plot below the band.

## Agent exposure and docs

- Typst `base` widgets: `stat.typ` (trend), `gauge.typ`, `widgets.json` (use/edit, examples),
  `versions.txt`, example texts in 20 locales; UI `builtinKinds.ts`; docs.
- Chart: ECharts schema (schemars) lists `annotations`, so MCP schemas carry it.
- Prompts: `widgets.md`/`design.md` teach data visuals (t-1949): sparkline, gauge, annotation.
- No A2UI catalog change: a2ui components do not wrap these (the catalog's chart pane is
  waterfall rowColors only).

## Known limits

- When the comments do not fit on one row of the band, they fall back to one row per comment; an
  arrow may then cross a comment of a lower row. At most four annotations per chart keeps this rare.
- When the series shows value labels, the arrow stops 1.3 label sizes above the point so it does not
  cover the label.
