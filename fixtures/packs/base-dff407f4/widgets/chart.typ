// Graphique rendu en SVG par l'hôte, chargé comme une image.

#import "/oku-slides/lib.typ": widget, page-tone, color-of, radius-of, params as p
#import "_commun.typ": placeholder, panel-edge

// A chart is drawn in the deck's dark ink: on a slide painted dark or on the
// accent it sits on a `chart.panel-bg` surface; elsewhere it is drawn as is.
#let _on-page(ctx, body) = context {
  if page-tone() == none { return body }
  block(width: 100%, height: if ctx.framed { 100% } else { auto },
    fill: color-of(ctx.tokens, ctx.component.chart.panel-bg), radius: radius-of(ctx.tokens, "md"), stroke: panel-edge(ctx.tokens), clip: true, body)
}

#let widget = widget("chart", grow: true, params: (option: p.host("chart")),
  (args, ctx) => _on-page(ctx, if ctx.load != none { (ctx.load)(chart: true) } else { placeholder(ctx.tokens, "chart") }))
