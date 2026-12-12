// Bar: one horizontal bar, split by the share of each part of a whole, or filled toward a target.

#import "/oku-slides/lib.typ": widget, field, fields-stack, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, radius-of, stroke-of, weight-of, highlight-of, format-number, deck-lang
#import "_commun.typ": page-ink

// Fixed: the bar and its legend (or its label line) keep their height.
// The widget draws an empty bar, never an error, when the data cannot be shown honestly: in `parts`
// mode a negative value or a total of zero; in `progress` mode (which reads the first segment only)
// a negative value, or a `target` that is unset or not above zero. The render lint rule
// (`lint/params.rs`) applies the same tests and reports each one.
#let widget = widget("bar",
  params: (
    mode: p.choice("parts", "progress", default: "parts"),
    segments: p.list(min: 1, max: 8, item: (label: p.plain(), value: p.number())),
    target: p.number(),
    unit: p.plain(),
  ),
  (args, ctx) => context {
    let t = ctx.tokens
    let lang = deck-lang()
    let progress = args.mode == "progress"
    let (xs, sm) = (space-of(t, "xs"), space-of(t, "sm"))
    let bar-h = size-of(t, "body")
    // On a painted slide the texts take the page's ink, and the bar and swatches an outline in it:
    // a segment's color can be the page's own.
    let ink = page-ink()
    let on(name) = if ink != none { ink } else { color-of(t, name) }
    let outline = if ink != none { stroke-of(t, "hairline") + ink }
    let label-style = (size: size-of(t, "small"), weight: weight-of(t, "strong"), fill: on("ink"))
    let share-style = (size: size-of(t, "small"), fill: on("ink-muted"))
    let head-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"), fill: on("ink"))
    let figure-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"), fill: on("accent"))
    let blank(v) = v == none or v == ""
    let value-of(e) = { let v = e.at("value", default: none); if v == none { 0 } else { v } }
    let segs = args.segments
    let target = args.target

    // The values the bar reads, and whether it can be drawn.
    let values = (if progress { segs.slice(0, calc.min(1, segs.len())) } else { segs }).map(value-of)
    let total = values.sum(default: 0)
    let negative = values.any(v => v < 0)
    let target-ok = target != none and target > 0
    let ok = if progress { not negative and target-ok } else { not negative and total > 0 }

    // The text of a label: an empty one keeps a measured box, so the line keeps its height.
    let label-of(c, e, style) = {
      let v = e.at("label", default: none)
      if blank(v) { field(c, "label", box(width: 1em, hide(text(..style, "0"))), empty: true, style: style) }
      else { field(c, "label", text(..style, v), style: style) }
    }

    let frame(body) = block(width: 100%, height: bar-h, radius: radius-of(t, "md"), clip: true,
      fill: color-of(t, "surface"), stroke: outline, body)

    let parts() = {
      let n = calc.max(1, segs.len())
      let fills = ok and total > 0
      let bar = frame(if fills {
        grid(columns: values.map(v => v * 1fr), rows: (bar-h,),
          ..values.enumerate().map(((i, v)) => rect(width: 100%, height: bar-h, fill: highlight-of(t, i + 1),
            stroke: none)))
      })
      let swatch(i) = box(width: 0.7 * size-of(t, "small"), height: 0.7 * size-of(t, "small"),
        radius: radius-of(t, "sm"), fill: highlight-of(t, i + 1), stroke: outline)
      let item(c, e, i) = {
        let share = if ok { text(..share-style, format-number(calc.round(100 * value-of(e) / total), lang) + "%") }
          else { hide(text(..share-style, "0%")) }
        fields-stack(spacing: xs,
          grid(columns: (auto, 1fr), column-gutter: xs, align: horizon, swatch(i), label-of(c, e, label-style)),
          share)
      }
      let legend = if segs.len() == 0 {
        // Without a segment the legend keeps one item's height: it stays selectable.
        hide(item(ctx + (id: none), (label: "0"), 0))
      } else {
        grid(columns: (1fr,) * n, column-gutter: sm,
          ..segs.enumerate().map(((i, e)) => list-item(ctx, "segments", e, c => item(c, e, i))))
      }
      block(width: 100%, stack(spacing: sm, bar, legend))
    }

    let progress-view() = {
      let first = segs.at(0, default: none)
      let value = if first == none { 0 } else { value-of(first) }
      let ratio = if ok { calc.min(1, calc.max(0, value / target)) } else { 0 }
      let unit = {
        let u = args.unit
        if blank(u) {
          box(width: 0pt, field(ctx, "unit", box(width: 1em, hide(text(..figure-style, "0"))), empty: true,
            style: figure-style))
        } else { field(ctx, "unit", text(..figure-style, u), style: figure-style) }
      }
      let figure = if negative { hide(text(..figure-style, "0")) }
        else if target-ok {
          text(..figure-style, format-number(value, lang) + " / " + format-number(target, lang) + " ")
        } else { text(..figure-style, format-number(value, lang) + " ") }
      let head(c, e) = grid(columns: (1fr, auto), column-gutter: sm, align: bottom,
        label-of(c, e, head-style), { figure; unit })
      let header = if first == none { hide(head(ctx + (id: none), (label: "0"))) }
        else { list-item(ctx, "segments", first, c => head(c, first)) }
      let bar = frame(if ok { rect(width: ratio * 100%, height: bar-h, fill: color-of(t, "accent"), stroke: none) })
      block(width: 100%, stack(spacing: sm, header, bar))
    }

    if progress { progress-view() } else { parts() }
  })
