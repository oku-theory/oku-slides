// Before/after: two panels side by side, an arrow from the first to the second.

#import "/oku-slides/lib.typ": widget, field, fields-stack, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, radius-of, stroke-of, weight-of, body-fill, sit
#import "_commun.typ": panel-edge, page-mark

// Grows (`grow: true`): in a stretched region the panels take its height when they fit in it;
// elsewhere both take the taller one's height.
#let widget = widget("before-after", grow: true,
  params: (before-label: p.plain(), before: p.rich(), after-label: p.plain(), after: p.rich()),
  (args, ctx) => context {
    let t = ctx.tokens
    let accent = color-of(t, "accent")
    let gap = space-of(t, "md")
    let label-of(name, fill) = {
      let style = (size: size-of(t, "small"), weight: weight-of(t, "strong"), fill: fill)
      let v = args.at(name)
      field(ctx, name, if v != none and v != "" { text(..style, upper(v)) }, style: style)
    }
    let body-of(name, fill) = {
      let v = args.at(name)
      let style = (size: size-of(t, "lead"), fill: fill)
      field(ctx, name, text(..style, v), style: style, empty: v == [])
    }
    // The before panel is muted; the after one carries the accent rule along its left. A
    // stretched panel centers its text, so no empty band sits under it.
    let panel(h, edge, label, body) = block(width: 100%, height: h, inset: space-of(t, "md"),
      fill: color-of(t, "surface"), radius: radius-of(t, "md"),
      stroke: if edge { (left: stroke-of(t, "rule") + accent, rest: panel-edge(t)) } else { panel-edge(t) },
      align(horizon, fields-stack(spacing: space-of(t, "sm"), label, body)))
    let before(h) = panel(h, false, label-of("before-label", color-of(t, "ink-muted")),
      body-of("before", color-of(t, "ink-muted")))
    let after(h) = panel(h, true, label-of("after-label", accent), body-of("after", color-of(t, "ink")))
    let d = 1.2 * size-of(t, "body")
    // The arrow sits on the page: on a painted slide it takes its ink.
    let arrow = polygon(fill: page-mark(t), (0pt, 0pt), (0.6 * d, 0.5 * d), (0pt, d))
    let row(h) = grid(columns: (1fr, auto, 1fr), column-gutter: gap,
      align: (x, _) => if x == 1 { horizon } else { top + start }, before(h), arrow, after(h))
    let al = body-fill()
    layout(size => {
      let w = (size.width - 2 * gap - 0.6 * d) / 2
      let h = calc.max(measure(before(auto), width: w).height, measure(after(auto), width: w).height)
      if al != none and size.height < float.inf * 1pt and h <= size.height { row(size.height) }
      else { sit(al, row(h)) }
    })
  })
