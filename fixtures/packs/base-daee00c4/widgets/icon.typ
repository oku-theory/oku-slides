// Icon: a pictogram of a curated Lucide subset, in a theme color, with an optional label under it.
// The SVG sources live in `_commun.typ`, shared with `callout` (the only shared file a pack serves
// besides the widget files); the Lucide notices ship with them. See `_commun.typ` to add an icon.

#import "/oku-slides/lib.typ": widget, field, fields-stack, color-of, size-of, space-of, params as p
#import "_commun.typ": _icons

#let _colors = ("accent", "ink", "ink-muted", "on-accent", "surface", "rule")

#let widget = widget("icon",
  params: (
    name: p.choice(.._icons.keys(), default: "star"),
    color: p.choice(.._colors, default: "accent"),
    label: p.plain(),
  ),
  (args, ctx) => {
    let t = ctx.tokens
    // A name outside the list never gets here: the host reports it and the choice falls back to
    // its default; a missing key would stop the compilation.
    let svg = _icons.at(args.name).replace("currentColor", color-of(t, args.color).to-hex())
    let label-style = (size: size-of(t, "small"), fill: color-of(t, "ink-muted"))
    let gap = space-of(t, "sm")
    let empty = args.label == none or args.label == ""
    let label = field(ctx, "label", if not empty { align(center, text(..label-style, args.label)) }, style: label-style)
    // Square icon of side `s`, centered.
    let picture(s) = align(center, box(width: s, height: s, image(bytes(svg), format: "svg", width: s, height: s)))
    if not ctx.framed {
      fields-stack(spacing: gap, picture(size-of(t, "title")), label)
    } else if empty {
      fields-stack(block(width: 100%, height: 100%, layout(sz => align(center + horizon, picture(calc.min(sz.width, sz.height))))), label)
    } else {
      grid(columns: 1fr, rows: (1fr, auto), row-gutter: gap,
        layout(sz => align(center + horizon, picture(calc.min(sz.width, sz.height)))), label)
    }
  })
