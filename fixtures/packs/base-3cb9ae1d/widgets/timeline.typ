// Timeline: dated steps along an accent rule, one column per step.

#import "/oku-slides/lib.typ": widget, field, fields-stack, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, stroke-of, weight-of

#let widget = widget("timeline",
  params: (steps: p.list(max: 8, item: (date: p.plain(), title: p.plain(), detail: p.plain()))),
  (args, ctx) => context {
    let t = ctx.tokens
    let accent = color-of(t, "accent")
    let gap = space-of(t, "sm")
    let date-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"), fill: accent)
    let title-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"))
    let detail-style = (size: size-of(t, "small"), fill: color-of(t, "ink-muted"))
    let r = 0.4 * size-of(t, "body")
    let steps = args.steps
    layout(size => {
      // The date row takes the tallest date at its column's width (one line at least), so
      // every dot sits on the rule and a date that wraps stays above its dot.
      let w = (size.width - (calc.max(1, steps.len()) - 1) * gap) / calc.max(1, steps.len())
      let date-h = calc.max(measure(text(..date-style, "0")).height, ..steps.map(e => {
        let v = e.at("date", default: none)
        if v == none or v == "" { 0pt } else { measure(text(..date-style, v), width: w).height }
      }))
      // An empty date keeps a measured box marked empty: the app puts its placeholder there.
      let date(c, v) = box(height: date-h, align(bottom, if v == none or v == "" {
        field(c, "date", box(width: 3em, hide(text(..date-style, "0"))), empty: true, style: date-style)
      } else { field(c, "date", text(..date-style, v), style: date-style) }))
      let line-of(c, name, v, style) = field(c, name, if v != none and v != "" { text(..style, v) }, style: style)
      let step(c, e) = align(center, stack(spacing: gap,
        date(c, e.at("date", default: none)),
        circle(radius: r, fill: accent),
        fields-stack(spacing: space-of(t, "xs"),
          line-of(c, "title", e.at("title", default: none), title-style),
          line-of(c, "detail", e.at("detail", default: none), detail-style))))
      block(width: 100%, {
        // The rule runs through the dots' centers: under the date row and the gap.
        place(top + left, dy: date-h + gap + r - stroke-of(t, "rule") / 2,
          line(length: 100%, stroke: stroke-of(t, "rule") + accent))
        if steps.len() == 0 {
          // Without a step the timeline keeps one row's height: it stays selectable.
          hide(step(ctx + (id: none), (date: "0", title: "0")))
        } else {
          grid(columns: (1fr,) * steps.len(), column-gutter: gap,
            ..steps.map(e => list-item(ctx, "steps", e, c => step(c, e))))
        }
      })
    })
  })
