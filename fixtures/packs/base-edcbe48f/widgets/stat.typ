// Stat: one to four key figures side by side, each value large in the accent with its label.

#import "/oku-slides/lib.typ": widget, field, fields-stack, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, font-of, weight-of, body-fill, sit
#import "_commun.typ": page-ink

// Grows (`grow: true`): in a stretched region the figures center vertically in its height.
#let widget = widget("stat", grow: true,
  params: (figures: p.list(min: 1, max: 4, item: (value: p.plain(figure: true), unit: p.plain(),
    label: p.plain(), delta: p.plain(), "context": p.plain()))),
  (args, ctx) => context {
    let t = ctx.tokens
    // On a painted slide every text and arrow takes the page's ink.
    let ink = page-ink()
    let on(name) = if ink != none { ink } else { color-of(t, name) }
    let accent = on("accent")
    let muted = on("ink-muted")
    let (xs, md) = (space-of(t, "xs"), space-of(t, "md"))
    let gap = space-of(t, "lg")
    let value-style = (size: size-of(t, "display"), font: font-of(t, "display"),
      weight: weight-of(t, "display"), fill: accent)
    let unit-style = (size: size-of(t, "title"), font: font-of(t, "display"),
      weight: weight-of(t, "display"), fill: accent)
    let label-style = (size: size-of(t, "body"), fill: on("ink"))
    let delta-style = (size: size-of(t, "small"), weight: weight-of(t, "strong"), fill: muted)
    let context-style = (size: size-of(t, "small"), fill: muted)
    let blank(v) = v == none or v == ""
    let at(e, name) = e.at(name, default: none)
    // The value and its unit share a bottom edge: both texts end at their baseline. An empty
    // value keeps a measured box of one digit, so the row keeps its height; an empty unit
    // takes no width, so the value stays centered.
    let value-row(c, e) = {
      let v = at(e, "value")
      let value = if blank(v) {
        field(c, "value", box(width: 1em, hide(text(..value-style, "0"))), empty: true, style: value-style)
      } else { field(c, "value", text(..value-style, v), style: value-style) }
      let u = at(e, "unit")
      let unit = if blank(u) {
        box(width: 0pt, field(c, "unit", box(width: 1em, hide(text(..unit-style, "0"))), empty: true,
          style: unit-style))
      } else { field(c, "unit", text(..unit-style, u), style: unit-style) }
      grid(columns: 2, align: bottom, column-gutter: if blank(u) { 0pt } else { xs }, value, unit)
    }
    // A change whose first character is a plus sign points up, a minus sign down; any other
    // change has no arrow. The arrow is a triangle in the change's muted ink.
    let arrow-of(v) = {
      let first = v.trim().clusters().at(0, default: "")
      let d = 0.6 * size-of(t, "small")
      if first == "+" { polygon(fill: muted, (0pt, d), (d / 2, 0pt), (d, d)) }
      else if first in ("-", "−") { polygon(fill: muted, (0pt, 0pt), (d, 0pt), (d / 2, d)) }
    }
    let delta-line(c, v) = if blank(v) { field(c, "delta", none, style: delta-style) } else {
      let shown = field(c, "delta", text(..delta-style, v), style: delta-style)
      let arrow = arrow-of(v)
      if arrow == none { shown } else { grid(columns: 2, align: horizon, column-gutter: xs, arrow, shown) }
    }
    let line-of(c, name, v, style) = field(c, name, if not blank(v) { text(..style, v) }, style: style)
    let rest(c, e) = fields-stack(spacing: xs,
      line-of(c, "label", at(e, "label"), label-style),
      delta-line(c, at(e, "delta")),
      line-of(c, "context", at(e, "context"), context-style))
    let figures = args.figures
    let n = calc.max(1, figures.len())
    layout(size => {
      // Every value row takes the tallest one at its column's width, so the labels line up.
      let w = (size.width - (n - 1) * gap) / n
      let none-ctx = ctx + (id: none)
      let row-h = calc.max(measure(value-row(none-ctx, (value: "0")), width: w).height,
        ..figures.map(e => measure(value-row(none-ctx, e), width: w).height))
      let one(c, e) = align(center, stack(spacing: md,
        box(height: row-h, align(bottom, value-row(c, e))), rest(c, e)))
      let body = if figures.len() == 0 {
        // Without a figure the widget keeps one figure's height: it stays selectable.
        hide(one(none-ctx, (value: "0", label: "0")))
      } else {
        grid(columns: (1fr,) * n, column-gutter: gap,
          ..figures.map(e => list-item(ctx, "figures", e, c => one(c, e))))
      }
      sit(body-fill(), block(width: 100%, body))
    })
  })
