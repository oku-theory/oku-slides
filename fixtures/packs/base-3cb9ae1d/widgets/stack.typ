// Pile d'éléments du flux, en lignes, en colonnes ou en grille.

#import "/oku-slides/lib.typ": widget, space-of, body-fill, clear-body-fill, stretched-grid, spanned-cells, sit, params as p

// Grows (`grow: true`): in a slide's body it takes a share of the height left. Its
// columns or grid then stretch their rows to that height when every row fits an
// equal share, each cell a stretched region (a card fills it); otherwise, and in
// rows mode, the blocks keep their height and sit as the body's short content.
// `weights` sizes the columns by a ratio whose parts match their count (else they
// stay equal, a lint finding); `align` sets how a shorter child sits in its row
// (`stretched-grid`'s `row-align`). Both are ignored in rows mode. In grid mode, `hero`
// makes the first child span 2 columns (`wide`), 2 rows (`tall`) or both (`big`), the
// others flowing around it; `wide` and `big` on one column leave it one cell (a lint
// finding). It is ignored in the other modes.
#let widget = widget("stack", grow: true,
  params: (
    layout: p.choice("rows", "columns", "grid"),
    count: p.number(min: 1),
    gap: p.choice("xs", "sm", "md", "lg", "xl", "xxl", default: "lg"),
    weights: p.choice("equal", "2:1", "1:2", "3:1", "1:3", "1:2:1", "2:1:1", "1:1:2", default: "equal"),
    align: p.choice("auto", "stretch", "start", "center", default: "auto"),
    hero: p.choice("none", "wide", "tall", "big", default: "none"),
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
    // The ratio's parts, when there is one per column; the lint rule reports the others.
    let parts = if args.weights == "equal" { () } else { args.weights.split(":").map(int) }
    let cols = if parts.len() == n { parts.map(w => w * 1fr) } else { (1fr,) * n }
    // The first child's (columns, rows) in grid mode; the lint rule reports a span wider than the grid.
    let (w, h) = ("none": (1, 1), wide: (2, 1), tall: (1, 2), big: (2, 2)).at(args.hero)
    let span = if args.layout != "grid" or bodies.len() == 0 or w > cols.len() { (1, 1) } else { (w, h) }
    if args.layout == "rows" {
      let body = stack(spacing: gap, ..bodies)
      sit(al, body)
    } else if al == none and args.align == "auto" {
      grid(columns: cols, column-gutter: gap, row-gutter: gap, ..spanned-cells(cols.len(), bodies, span))
    } else {
      stretched-grid(cols, gap, al, bodies, row-align: args.align, span: span)
    }
  })
