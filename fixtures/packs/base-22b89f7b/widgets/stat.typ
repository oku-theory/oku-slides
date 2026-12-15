// Stat: one to four key figures side by side, each value large in the accent with its label.

#import "/oku-slides/lib.typ": widget, field, fields-stack, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, font-of, weight-of, stroke-of, body-fill, sit
#import "/oku-slides/lib.typ": page-tokens
#import "_commun.typ": blank, text-line, unit-line

// The most a value grows past the display size in a tall region, and the share of the region's
// height its figure (value, label, change, context) may take.
#let max-scale = 2.0
#let figure-share = 0.6

// Grows (`grow: true`): in a stretched region the figures center vertically in its height, their
// values grown to fill it. A figure's `trend` (numbers, oldest first, in a text split by blanks or
// `;`, the decimal point or comma allowed, other words skipped) draws a sparkline under its value,
// in the accent with a dot on the last point. It needs two numbers: fewer draw nothing, but the
// line keeps its height when any figure has a trend, so the labels stay aligned. The lint rule
// (`lint/params.rs`) reports a one-number trend.
#let widget = widget("stat", grow: true,
  params: (figures: p.list(min: 1, max: 4, item: (value: p.plain(figure: true), unit: p.plain(),
    label: p.plain(), delta: p.plain(), "context": p.plain(),
    trend: p.plain()))),
  (args, ctx) => context {
    let t = ctx.tokens
    // The figures sit straight on the page: on a painted slide they take its palette, the value
    // and the change its accent, the label its ink (`page-tokens`); on a light page the deck's
    // own, the value and the change in `accent-text`, the accent that reads as text there.
    let pt = page-tokens(t)
    let on(name) = color-of(pt, name)
    let accent = if pt != t { on("accent") } else { color-of(t, "accent-text") }
    let muted = on("ink-muted")
    let (xs, md) = (space-of(t, "xs"), space-of(t, "md"))
    // Between the columns and under the value: the figure reads apart from its lines.
    let gap = space-of(t, "lg")
    // The value and unit styles at `k` times their base sizes.
    let value-style(k) = (size: k * size-of(t, "display"), font: font-of(t, "display"),
      weight: weight-of(t, "display"), fill: accent)
    let unit-style(k) = (size: k * size-of(t, "title"), font: font-of(t, "display"),
      weight: weight-of(t, "display"), fill: accent)
    let label-style = (size: size-of(t, "body"), fill: on("ink"))
    let delta-style = (size: size-of(t, "small"), weight: weight-of(t, "strong"), fill: accent)
    let context-style = (size: size-of(t, "small"), fill: muted)
    let at(e, name) = e.at(name, default: none)
    // The value and its unit share a bottom edge: both texts end at their baseline. An empty
    // value keeps a measured box of one digit, so the row keeps its height; an empty unit
    // takes no width, so the value stays centered.
    let value-row(c, e, k) = {
      let value = text-line(c, "value", at(e, "value"), value-style(k))
      let u = at(e, "unit")
      let unit = unit-line(c, u, unit-style(k))
      grid(columns: 2, align: bottom, column-gutter: if blank(u) { 0pt } else { k * xs }, value, unit)
    }
    // A change whose first character is a plus sign points up, a minus sign down; any other
    // change has no arrow. The arrow is a triangle in the change's color.
    let arrow-of(v) = {
      let first = v.trim().clusters().at(0, default: "")
      let d = 0.6 * size-of(t, "small")
      if first == "+" { polygon(fill: accent, (0pt, d), (d / 2, 0pt), (d, d)) }
      else if first in ("-", "−") { polygon(fill: accent, (0pt, 0pt), (d, 0pt), (d / 2, d)) }
    }
    // A text line that takes no room when empty.
    let line-of(c, name, v, style) = field(c, name, if not blank(v) { text(..style, v) }, style: style)
    let delta-line(c, v) = {
      let shown = line-of(c, "delta", v, delta-style)
      let arrow = if not blank(v) { arrow-of(v) }
      if arrow == none { shown } else { grid(columns: 2, align: horizon, column-gutter: xs, arrow, shown) }
    }
    // The numbers of a figure's trend text.
    let trend-of(e) = {
      let raw = at(e, "trend")
      if blank(raw) { return () }
      let words = raw.split(regex("[\\s;]+")).map(w => w.trim(",").replace(",", "."))
      words.filter(w => w.match(regex("^-?\\d+(\\.\\d+)?$")) != none).map(float)
    }
    let spark-h = size-of(t, "title")
    // The sparkline in a box of `w` by `spark-h`: the series spans the box from its least to its
    // greatest value (a flat series runs through the middle), the last point wears a dot.
    let spark(values, w) = {
      let dot = size-of(t, "small") / 3
      let (lo, hi) = (calc.min(..values), calc.max(..values))
      let inner = (w - 2 * dot, spark-h - 2 * dot)
      let at-x(i) = dot + inner.at(0) * i / (values.len() - 1)
      let at-y(v) = if hi == lo { spark-h / 2 } else { dot + inner.at(1) * (1 - (v - lo) / (hi - lo)) }
      let points = values.enumerate().map(((i, v)) => (at-x(i), at-y(v)))
      box(width: w, height: spark-h, {
        place(top + left, curve(stroke: (paint: accent, thickness: stroke-of(t, "rule"), cap: "round", join: "round"),
          curve.move(points.first()), ..points.slice(1).map(curve.line)))
        let (x, y) = points.last()
        place(top + left, dx: x - dot, dy: y - dot, circle(radius: dot, fill: accent, stroke: none))
      })
    }
    let trend-line(e, w) = {
      let values = trend-of(e)
      box(width: 100%, height: spark-h, align(center + horizon, if values.len() >= 2 { spark(values, w) }))
    }
    let rest(c, e) = fields-stack(spacing: md,
      line-of(c, "label", at(e, "label"), label-style),
      delta-line(c, at(e, "delta")),
      line-of(c, "context", at(e, "context"), context-style))
    let figures = args.figures
    let n = calc.max(1, figures.len())
    // Whether a layout fixed the region's height: only then do the values grow to fill it.
    let region = body-fill()
    layout(size => {
      let w = (size.width - (n - 1) * gap) / n
      let none-ctx = ctx + (id: none)
      // The tallest value row at `k`, at its column's width: every row takes it, so the labels
      // line up.
      let row-h(k) = calc.max(measure(value-row(none-ctx, (value: "0"), k), width: w).height,
        ..figures.map(e => measure(value-row(none-ctx, e, k), width: w).height))
      // In a region of fixed height the values grow, as far as the widest still fits its column
      // and the tallest figure keeps to its share of the height, never past `max-scale`.
      // A sparkline takes 60 % of its column; every figure keeps its height when one has a trend.
      let trended = figures.any(e => trend-of(e).len() >= 2)
      let trend-h = if trended { spark-h + gap } else { 0pt }
      let h1 = row-h(1.0)
      let k = if region == none or figures.len() == 0 { 1.0 } else {
        let widest = calc.max(..figures.map(e => measure(value-row(none-ctx, e, 1.0)).width))
        let rest-h = trend-h + calc.max(..figures.map(e => measure(rest(none-ctx, e), width: w).height))
        let by-width = w / widest
        // The row's height is affine in `k` (its line edges do not all scale): solve from two
        // measures rather than scale one.
        let slope = row-h(max-scale) - h1
        let by-height = 1.0 + (max-scale - 1.0) * (figure-share * size.height - gap - rest-h - h1) / slope
        calc.max(1.0, calc.min(max-scale, by-width, by-height))
      }
      let h = if k == 1.0 { h1 } else { row-h(k) }
      let one(c, e) = align(center, stack(spacing: gap,
        box(height: h, align(bottom, value-row(c, e, k))),
        ..if trended { (trend-line(e, 0.6 * w),) },
        rest(c, e)))
      let body = if figures.len() == 0 {
        // Without a figure the widget keeps one figure's height: it stays selectable.
        hide(one(none-ctx, (value: "0", label: "0")))
      } else {
        grid(columns: (1fr,) * n, column-gutter: gap,
          ..figures.map(e => list-item(ctx, "figures", e, c => one(c, e))))
      }
      sit(region, block(width: 100%, body))
    })
  })
