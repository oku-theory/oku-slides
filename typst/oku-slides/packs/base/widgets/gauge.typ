// Gauge: one to four values within a range, each a ring or a half ring filled from the minimum to the
// value, the value (and its unit) inside and its label under it.

#import "/oku-slides/lib.typ": widget, fields-stack, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, font-of, weight-of, stroke-of, body-fill, sit, format-number, deck-lang
#import "_commun.typ": page-ink, blank, text-line

// Grows (`grow: true`) like stat. A gauge reads `min` (default 0), `max` (default 100) and `value`;
// a value outside the range fills the arc to its end but the text keeps the real number, and a
// `max` not above `min` draws the track alone, which the render lint rule (`lint/params.rs`) reports.
// An unset value is a gauge still being filled in: the track alone and no text, as an empty field.
#let widget = widget("gauge", grow: true,
  params: (
    form: p.choice("ring", "half", default: "ring"),
    gauges: p.list(min: 1, max: 4, item: (value: p.number(), min: p.number(), max: p.number(),
      label: p.plain(), unit: p.plain())),
  ),
  (args, ctx) => context {
    let t = ctx.tokens
    let lang = deck-lang()
    // On a painted slide the arc and the texts take the page's ink and the track a faint one.
    let ink = page-ink()
    let on(name) = if ink != none { ink } else { color-of(t, name) }
    let track = if ink != none { ink.transparentize(75%) } else { color-of(t, "ink").transparentize(78%) }
    let xs = space-of(t, "xs")
    let gap = space-of(t, "lg")
    let half = args.form == "half"
    let value-style = (size: 1.25 * size-of(t, "title"), font: font-of(t, "display"), weight: weight-of(t, "display"),
      fill: on("accent"))
    let label-style = (size: size-of(t, "body"), fill: on("ink"))
    let at(e, name) = e.at(name, default: none)
    let or-else(v, fallback) = if v == none { fallback } else { v }
    let bounds(e) = (or-else(at(e, "min"), 0), or-else(at(e, "max"), 100))

    // The share of the range the value covers, 0 to 1 (0 when it cannot be told).
    let share(e) = {
      let (lo, hi) = bounds(e)
      let v = at(e, "value")
      if v == none or hi <= lo { 0 } else { calc.min(1, calc.max(0, (v - lo) / (hi - lo))) }
    }
    // The arc of `f` of the full course, as a round-capped path in `paint` (the diameter `d`).
    // A ring starts at the top and goes clockwise; a half ring goes from the left to the right.
    let arc(d, f, paint) = {
      let th = 0.09 * d
      let r = (d - th) / 2
      let steps = calc.max(2, calc.ceil(96 * f))
      let point(i) = {
        let a = if half { 180deg - 180deg * f * i / steps } else { 90deg - 360deg * f * i / steps }
        (d / 2 + r * calc.cos(a), d / 2 - r * calc.sin(a))
      }
      if f > 0 {
        let pts = range(steps + 1).map(point)
        curve(stroke: (paint: paint, thickness: th, cap: "round", join: "round"),
          curve.move(pts.first()), ..pts.slice(1).map(curve.line))
      }
    }
    let ring(c, e, d) = {
      let h = if half { d / 2 + 0.045 * d } else { d }
      let value = at(e, "value")
      let text-of = if value == none { none } else { format-number(value, lang) }
      let u = at(e, "unit")
      let inside = grid(columns: 2, align: bottom, column-gutter: if blank(u) { 0pt } else { xs },
        if text-of != none { text(..value-style, text-of) } else { box(width: 1em, hide(text(..value-style, "0"))) },
        text-line(c, "unit", u, (..value-style, size: size-of(t, "body"))))
      box(width: d, height: h, {
        place(top + left, arc(d, 1, track))
        place(top + left, arc(d, share(e), on("accent")))
        place(if half { bottom + center } else { horizon + center }, inside)
      })
    }
    let one(c, e, w) = {
      let d = calc.min(w, 5 * size-of(t, "display"))
      align(center, stack(spacing: space-of(t, "lg"), ring(c, e, d), text-line(c, "label", at(e, "label"), label-style)))
    }
    let gauges = args.gauges
    let n = calc.max(1, gauges.len())
    layout(size => {
      let w = (size.width - (n - 1) * gap) / n
      let none-ctx = ctx + (id: none)
      let body = if gauges.len() == 0 {
        // Without a gauge the widget keeps one gauge's height: it stays selectable.
        hide(one(none-ctx, (value: 0, label: "0"), w))
      } else {
        grid(columns: (1fr,) * n, column-gutter: gap,
          ..gauges.map(e => list-item(ctx, "gauges", e, c => one(c, e, w))))
      }
      sit(body-fill(), block(width: 100%, body))
    })
  })
