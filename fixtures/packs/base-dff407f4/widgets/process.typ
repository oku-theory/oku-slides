// Process: numbered steps in boxes of one height, joined by chevrons.

#import "/oku-slides/lib.typ": widget, field, fields-stack, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, radius-of, weight-of
#import "_commun.typ": panel-edge, page-mark

#let widget = widget("process",
  params: (steps: p.list(max: 6, item: (title: p.plain(), detail: p.plain()))),
  (args, ctx) => context {
    let t = ctx.tokens
    let accent = color-of(t, "accent")
    let gap = space-of(t, "sm")
    // The panel keeps its surface on a painted slide: the title takes the theme's ink, not the page's.
    let title-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"), fill: color-of(t, "ink"))
    let detail-style = (size: size-of(t, "small"), fill: color-of(t, "ink-muted"))
    let d = 1.6 * size-of(t, "body")
    let line-of(c, name, v, style) = field(c, name, if v != none and v != "" { text(..style, v) }, style: style)
    // The step number on the accent, then its title and detail.
    let content(c, i, e) = stack(spacing: gap,
      circle(radius: d / 2, fill: accent, align(center + horizon,
        text(size: size-of(t, "small"), weight: weight-of(t, "strong"), fill: color-of(t, "on-accent"), str(i + 1)))),
      fields-stack(spacing: space-of(t, "xs"),
        line-of(c, "title", e.at("title", default: none), title-style),
        line-of(c, "detail", e.at("detail", default: none), detail-style)))
    let panel(h, body) = block(width: 100%, height: h, inset: space-of(t, "md"), fill: color-of(t, "surface"),
      radius: radius-of(t, "md"), stroke: panel-edge(t), body)
    // The chevrons sit on the page: on a painted slide they take its ink.
    let chevron = polygon(fill: page-mark(t), (0pt, 0pt), (0.5 * d, 0.5 * d), (0pt, d))
    let steps = args.steps
    if steps.len() == 0 {
      // Without a step the process keeps one box's height: it stays selectable.
      return hide(panel(auto, content(ctx + (id: none), 0, (title: "0"))))
    }
    let n = steps.len()
    layout(size => {
      // Every box takes the tallest one's height, measured at its column's width.
      let w = (size.width - (n - 1) * (0.5 * d + 2 * gap)) / n
      let h = calc.max(..steps.enumerate().map(((i, e)) =>
        measure(panel(auto, content(ctx + (id: none), i, e)), width: w).height))
      let cells = ()
      for (i, e) in steps.enumerate() {
        if i > 0 { cells.push(chevron) }
        cells.push(list-item(ctx, "steps", e, c => panel(h, content(c, i, e))))
      }
      grid(columns: range(n).map(_ => 1fr).intersperse(auto), column-gutter: gap,
        align: (x, _) => if calc.odd(x) { horizon } else { top + start }, ..cells)
    })
  })
