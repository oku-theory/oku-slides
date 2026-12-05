// Pile d'éléments du flux, en lignes, en colonnes ou en grille.

#import "/oku-slides/lib.typ": widget, space-of, body-fill, clear-body-fill, stretched-grid, sit, params as p

// Grows (`grow: true`): in a slide's body it takes a share of the height left. Its
// columns or grid then stretch their rows to that height when every row fits an
// equal share, each cell a stretched region (a card fills it); otherwise, and in
// rows mode, the blocks keep their height and sit as the body's short content.
#let widget = widget("stack", grow: true,
  params: (
    layout: p.choice("rows", "columns", "grid"),
    count: p.number(min: 1),
    gap: p.choice("xs", "sm", "md", "lg", "xl", "xxl", default: "lg"),
    children: p.slot(mode: "flow"),
  ),
  (args, ctx) => context {
    let t = ctx.tokens
    let gap = space-of(t, args.gap)
    let bodies = args.children.map(c => c.body)
    let al = body-fill()
    // Children keep their own height, and `measure` below sees them at it.
    clear-body-fill()
    let n = if args.count == none { bodies.len() } else { args.count }
    if args.layout == "rows" {
      let body = stack(spacing: gap, ..bodies)
      sit(al, body)
    } else if al == none {
      grid(columns: (1fr,) * n, column-gutter: gap, row-gutter: gap, ..bodies)
    } else {
      stretched-grid((1fr,) * n, gap, al, bodies)
    }
  })
