// Callout: a full-width band with one message, to end a slide with its takeaway or decision.

#import "/oku-slides/lib.typ": widget, field, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, radius-of, stroke-of, weight-of
#import "_commun.typ": _icons, panel-edge

// Fixed: the band takes the height of its text (one line or two) and sits where it is placed.
#let widget = widget("callout",
  params: (
    text: p.rich(),
    tone: p.choice("accent", "dark", "soft", default: "accent"),
    icon: p.choice("none", "info", "check", "lightbulb", "target", "flag", "triangle-alert", "arrow-right", "star",
      default: "none"),
  ),
  (args, ctx) => context {
    let t = ctx.tokens
    // accent: accent fill, on-accent ink; dark: ink fill, surface text; soft: surface fill,
    // ink text and an accent rule along the left.
    let (fill, ink, mark) = if args.tone == "dark" {
      (color-of(t, "ink"), color-of(t, "surface"), color-of(t, "surface"))
    } else if args.tone == "soft" {
      (color-of(t, "surface"), color-of(t, "ink"), color-of(t, "accent"))
    } else {
      (color-of(t, "accent"), color-of(t, "on-accent"), color-of(t, "on-accent"))
    }
    let style = (size: size-of(t, "lead"), weight: weight-of(t, "strong"), fill: ink)
    // An empty text keeps one line's height, so the band stays selectable and editable.
    let empty = args.text == [] or args.text == none
    let message = if empty {
      field(ctx, "text", box(width: 1em, hide(text(..style, "0"))), style: style, empty: true)
    } else { field(ctx, "text", text(..style, args.text), style: style) }
    let body = if args.icon == "none" { message } else {
      let s = 1.4 * size-of(t, "lead")
      let svg = _icons.at(args.icon).replace("currentColor", mark.to-hex())
      grid(columns: (auto, 1fr), column-gutter: space-of(t, "md"), align: horizon,
        box(width: s, height: s, image(bytes(svg), format: "svg", width: s, height: s)), message)
    }
    block(width: 100%, inset: (x: space-of(t, "lg"), y: space-of(t, "md")), fill: fill,
      radius: radius-of(t, "md"),
      // On a painted slide the band is edged in the page's ink: its fill can be the page's own.
      stroke: if args.tone == "soft" { (left: stroke-of(t, "accent") + color-of(t, "accent"), rest: panel-edge(t)) } else { panel-edge(t) },
      body)
  })
