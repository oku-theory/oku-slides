// Compare: options side by side (columns) against criteria (rows); one option can be recommended.

#import "/oku-slides/lib.typ": widget, field, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, radius-of, stroke-of, weight-of
#import "_commun.typ": _icons, page-ink

// Fit (`grow: "fit"`): the grid keeps its own height when it fits a share of the region.
// A cell holding exactly `✓` or `✗` (once trimmed) is drawn as the check or cross icon; any other
// text, `✓ yes` included, is drawn as plain text, never as markup. A criterion holds one cell per
// option, in order: a missing cell is drawn empty, an extra one is not drawn. When several options
// are `recommended`, only the first is highlighted. The render lint rule (`lint/params.rs`)
// reports all three.
#let widget = widget("compare", grow: "fit",
  params: (
    options: p.list(min: 2, max: 4, item: (name: p.plain(), recommended: p.flag())),
    criteria: p.list(min: 1, max: 8, item: (label: p.plain(), cells: p.list(item: (value: p.plain())))),
  ),
  (args, ctx) => context {
    let t = ctx.tokens
    // On a painted slide texts, marks and the edge take the page's ink, and the recommended
    // column loses its light tint, which that ink would not read on.
    let ink = page-ink()
    let on(name) = if ink != none { ink } else { color-of(t, name) }
    let accent = on("accent")
    let (xs, sm) = (space-of(t, "xs"), space-of(t, "sm"))
    let name-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"), fill: on("ink"))
    let label-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"), fill: on("ink-muted"))
    let cell-style = (size: size-of(t, "body"), fill: on("ink"))
    let line = measure(text(..cell-style, "0")).height
    let edge = stroke-of(t, "accent")
    let options = args.options
    let n = calc.max(1, options.len())
    let recommended = options.position(o => o.at("recommended", default: false) == true)
    let blank(v) = v == none or v == ""

    // A text field; an empty one keeps a measured box, so the line keeps its height.
    let text-field(c, name, v, style) = if blank(v) {
      field(c, name, box(width: 1em, hide(text(..style, "0"))), empty: true, style: style)
    } else { field(c, name, text(..style, v), style: style) }

    // The first column holds the labels, the others one option each.
    let columns = (1.2fr,) + (1fr,) * n
    let tint(i) = if ink == none and recommended != none and i == recommended + 1 { color-of(t, "surface") } else { none }
    let row(cells) = grid(columns: columns, fill: (x, _) => tint(x),
      stroke: (x, _) => (bottom: stroke-of(t, "rule") + color-of(t, "rule")), ..cells)
    let pad(body) = block(width: 100%, inset: (x: sm, y: xs), body)

    let icon(v) = {
      let name = if v.trim() == "✓" { "check" } else { "x" }
      let mark = if name == "check" { accent } else { on("ink-muted") }
      let svg = _icons.at(name).replace("currentColor", mark.to-hex())
      box(width: line, height: line, image(bytes(svg), format: "svg", width: line, height: line))
    }
    let value-of(c, cell) = {
      let v = cell.at("value", default: none)
      if v != none and v.trim() in ("✓", "✗") { field(c, "value", icon(v), style: cell-style) }
      else { text-field(c, "value", v, cell-style) }
    }

    let header-cell(i) = {
      let o = options.at(i, default: none)
      let body(c, name) = {
        // The accent edge tops the recommended column; the others keep its height.
        let top = rect(width: 100%, height: edge, fill: if i == recommended { accent }, stroke: none)
        stack(top, pad(align(center, text-field(c, "name", name, name-style))))
      }
      if o == none { hide(body(ctx + (id: none), "0")) }
      else { list-item(ctx, "options", o, c => body(c, o.at("name", default: none))) }
    }
    let header = row((stack(rect(width: 100%, height: edge, fill: none, stroke: none), pad(hide(text(..label-style, "0")))),
      ..range(n).map(header-cell)))

    let criterion(c, crit) = {
      let cells = crit.at("cells", default: ())
      let slot(i) = {
        let cell = cells.at(i, default: none)
        let body = if cell == none { hide(text(..cell-style, "0")) }
          else { list-item(c, "cells", cell, k => value-of(k, cell)) }
        pad(align(center + horizon, body))
      }
      row((pad(align(start + horizon, text-field(c, "label", crit.at("label", default: none), label-style))),
        ..range(n).map(slot)))
    }
    let rows = if args.criteria.len() == 0 {
      // Without a criterion the grid keeps one row's height: it stays selectable.
      (hide(criterion(ctx + (id: none), (label: "0", cells: ((value: "0"),) * n))),)
    } else {
      args.criteria.map(crit => list-item(ctx, "criteria", crit, c => criterion(c, crit)))
    }
    block(width: 100%, radius: radius-of(t, "md"), clip: true, stack(header, ..rows))
  })
