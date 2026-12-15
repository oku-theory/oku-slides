// Callout: a full-width band with one message, to end a slide with its takeaway or decision.

#import "/oku-slides/lib.typ": widget, field, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, radius-of, stroke-of, weight-of, page-tokens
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
    // The accent and dark bands sit straight on the page, so they take its palette (`page-tokens`,
    // the deck's own on a light page): accent is an accent band with on-accent text; dark an ink
    // band with surface text, or the page's bg text when the page tokens differ from the deck's
    // (a painted page). Soft is a light panel: surface fill, the deck's ink and an accent rule along
    // the left. The icon takes the text's color, soft's the accent.
    let pt = page-tokens(t)
    let (fill, ink, mark) = if args.tone == "dark" {
      let text-ink = if pt != t { color-of(pt, "bg") } else { color-of(t, "surface") }
      (color-of(pt, "ink"), text-ink, text-ink)
    } else if args.tone == "soft" {
      (color-of(t, "surface"), color-of(t, "ink"), color-of(t, "accent"))
    } else {
      (color-of(pt, "accent"), color-of(pt, "on-accent"), color-of(pt, "on-accent"))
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
      // On a painted slide the band is edged in the page's ink (none on a light page), so a soft
      // band's light surface stays outlined on the page.
      stroke: if args.tone == "soft" { (left: stroke-of(t, "accent") + color-of(t, "accent"), rest: panel-edge(t)) } else { panel-edge(t) },
      body)
  })
