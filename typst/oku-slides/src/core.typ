// État partagé, variables et en-tête / pied de page.

#import "tokens.typ": *

#let _cfg = state("oku-slides-config", none)
#let chapter-counter = counter("oku-slides-chapter")

#let _months-fr = (
  "janvier", "février", "mars", "avril", "mai", "juin",
  "juillet", "août", "septembre", "octobre", "novembre", "décembre",
)

// Configuration courante : (tokens, params, vars). À appeler dans un context.
#let config() = {
  let c = _cfg.get()
  if c == none { panic("oku-slides : utilisez `#show: deck.with(..)` avant les slides") }
  c
}

// ---- Boîtes pour l'app --------------------------------------------------------

// Typographie effective d'une boîte (contexte + surcharges), pour que l'éditeur
// de l'app reprenne exactement la taille, la police et l'interlignage du rendu.
// À appeler dans un `context`.
#let text-probe(over) = {
  let size = over.at("size", default: text.size).to-absolute()
  let lead = over.at("leading", default: par.leading)
  let lead = if type(lead) == length { lead.em * size + lead.abs } else { lead }
  let track = over.at("tracking", default: text.tracking)
  let track = if type(track) == length { track.em * size + track.abs } else { 0pt }
  let fill = over.at("fill", default: text.fill)
  let font = over.at("font", default: text.font)
  let font = if type(font) == array { font.map(f => if type(f) == str { f } else { f.name }) } else if type(font) == str { (font,) } else { (font.name,) }
  let weight = over.at("weight", default: text.weight)
  let a = repr(over.at("align", default: align.alignment))
  (
    size: size / 1pt,
    leading: lead / 1pt,
    tracking: track / 1pt,
    font: font,
    weight: if type(weight) == int { weight } else { repr(weight).trim("\"") },
    fill: if type(fill) == color { fill.to-hex() } else { none },
    align: {
      // Début et fin de ligne dépendent de la direction du texte.
      let rtl = text.dir == rtl or (text.dir == auto and text.lang in ("ar", "he", "fa", "ur"))
      if a.contains("center") { "center" }
      else if a.contains("right") { "right" }
      else if a.contains("left") { "left" }
      else if a.contains("end") { if rtl { "left" } else { "right" } }
      else if rtl { "right" } else { "left" }
    },
    case: over.at("case", default: none),
    bg: {
      let b = over.at("bg", default: page.fill)
      if type(b) == color { b.to-hex() } else { none }
    },
  )
}

// Emits a content's real box (size, offset `dx` of the text in its zone) and
// its typography under the label `label-name`, with the keys of `meta`. The
// host reads the page and position from the metadata's location: written into
// the value, they would feed the layout back into itself (t-2090).
#let _measured(meta, label-name, body, style) = layout(sz => {
  let m = measure(body, width: sz.width)
  context {
    let st = text-probe(style)
    let free = sz.width - m.width
    let dx = if st.align == "center" { free / 2 } else if st.align == "right" { free } else { 0pt }
    [#metadata(meta + (dx: dx / 1pt, w: m.width / 1pt, h: m.height / 1pt,
      aw: sz.width / 1pt, style: st))#label(label-name)]
  }
  body
})

// ---- Variables ---------------------------------------------------------------

// Valeur d'une variable du deck.  #var("client")
#let var(name, default: none) = context {
  let c = config()
  let val = c.vars.at(name, default: default)
  if val == none { text(fill: red)[\[#name\]] } else { [#val] }
}

// Remplace {{nom}} par la variable correspondante dans une chaîne.
#let interp(s, vars) = {
  if type(s) != str { return s }
  s.replace(regex("\{\{\s*([\w-]+)\s*\}\}"), m => {
    let key = m.captures.first()
    if key in vars { str(vars.at(key)) } else { m.text }
  })
}

#let format-date(d, lang: "fr") = {
  if d == none { return none }
  if type(d) == datetime {
    if lang == "fr" {
      let day = if d.day() == 1 { "1er" } else { str(d.day()) }
      return day + " " + _months-fr.at(d.month() - 1) + " " + str(d.year())
    }
    return d.display("[month repr:long] [day], [year]")
  }
  d
}

// ---- Contexte de page --------------------------------------------------------

// Chapitre (heading de niveau 1) en vigueur à la page courante.
#let current-chapter() = {
  let pg = here().page()
  let hs = query(heading.where(level: 1)).filter(h => h.location().page() <= pg)
  if hs.len() == 0 { none } else { hs.last() }
}

#let chapter-number(h, pattern) = {
  if pattern == none or h == none { return none }
  numbering(pattern, chapter-counter.at(h.location()).first())
}

// Contexte passé aux fonctions d'en-tête et de pied personnalisées.
#let page-context() = {
  let c = config()
  let ch = current-chapter()
  (
    tokens: c.tokens,
    params: c.params,
    vars: c.vars,
    title: c.params.title,
    chapter: if ch != none { ch.body } else { none },
    chapter-number: chapter-number(ch, c.params.chapter-numbering),
    page: counter(page).get().first(),
    total: counter(page).final().first(),
  )
}

#let _page-label(ctx) = {
  let pattern = ctx.params.numbering
  if pattern == none { return none }
  pattern.replace("{n}", str(ctx.page)).replace("{total}", str(ctx.total))
}

// Valeurs disponibles dans les gabarits d'en-tête, de pied et de couverture.
#let template-fields(ctx) = {
  let p = ctx.params
  let chapter-label = if ctx.at("chapter", default: none) != none {
    if ctx.chapter-number != none [#ctx.chapter-number · #ctx.chapter] else { ctx.chapter }
  } else { p.title }
  let f = ctx.vars
  f += (
    title: p.title, subtitle: p.subtitle, author: p.author, organization: p.organization,
    date: format-date(p.date, lang: p.lang),
    chapter: ctx.at("chapter", default: none),
    chapter-number: ctx.at("chapter-number", default: none),
    chapter-label: chapter-label,
    n: if "page" in ctx { str(ctx.page) },
    total: if "total" in ctx { str(ctx.total) },
    page-label: if "page" in ctx { _page-label(ctx) },
  )
  f
}

// "{n} · {title}" → contenu ; un segment dont un champ vaut none disparaît.
#let fill-template(tpl, fields) = {
  if tpl == none { return none }
  if type(tpl) != str { return tpl }
  let segments = tpl.split(" · ").map(seg => {
    let parts = ()
    let last = 0
    for m in seg.matches(regex("\{([\w-]+)\}")) {
      let val = fields.at(m.captures.first(), default: none)
      if val == none { return none }
      parts.push(seg.slice(last, m.start))
      parts.push(if type(val) in (str, int, float) { str(val) } else { val })
      last = m.end
    }
    parts.push(seg.slice(last))
    parts.map(x => [#x]).join()
  }).filter(x => x != none)
  if segments.len() == 0 { none } else { segments.join[ · ] }
}

#let _slots(ctx, comp) = {
  let f = template-fields(ctx)
  grid(
    columns: (1fr, auto),
    align: (start + horizon, end + horizon),
    fill-template(comp.at("left", default: none), f),
    fill-template(comp.at("right", default: none), f),
  )
}

#let default-header(ctx) = {
  let comp = ctx.tokens.header
  if ctx.params.logo != none {
    let f = template-fields(ctx)
    grid(columns: (1fr, auto), align: (start + horizon, end + horizon),
      fill-template(comp.left, f), ctx.params.logo)
  } else { _slots(ctx, comp) }
}

#let default-footer(ctx) = _slots(ctx, ctx.tokens.footer)

// Page that a layout paints dark or on accent: the page number and its fill,
// set where the layout starts the page. A widget reads it with `page-tone`
// to stay readable (a chart then sits on a light panel). A light page sets nothing.
#let _page-tone = state("oku-slides-page-tone", none)
#let set-page-tone(fill) = context _page-tone.update((page: here().page(), fill: fill))
// Fill of the current page when painted by `set-page-tone`, else none. Call in a context.
#let page-tone() = {
  let s = _page-tone.get()
  if s != none and s.page == here().page() { s.fill }
}

// Region whose height a layout fixed for the content in it (a stretched column,
// a growing block's share): none, or how to align content shorter than it (`top`,
// `horizon`). A widget reads it with `body-fill` to fill that height (a card) or
// stretch its own rows (a stack); outside such a region it keeps its own height.
//
// The region travels in the style chain, never in a `state`: a state read makes
// each layout that reads it depend on introspection, so Typst lays those slides
// out again on every pass, and a region set inside a `layout` callback reaches
// its readers one pass later; together they overran Typst's five passes and the
// render worker's memory (t-2090). `ref.supplement` carries it (a deck renders
// no reference): `fill` the alignment, `at` the element depth it was set at,
// `depth` the current element depth (`element-scope`), `page-tokens` the tokens
// of a painted page (`with-page-tokens`). Only the element directly in the
// region sees it: the elements it lays out keep their own height, and `measure`
// sees them at it.
#let _no-fill = (fill: none, at: -1, depth: 0, page-tokens: none)
#let _fill-state() = {
  let f = ref.supplement
  if type(f) == function { f(none) } else { _no-fill }
}
#let _with-fill(s, body) = { set ref(supplement: _ => s); body }
// `body` in a region of fixed height, its short content aligned by `al`.
#let filled(al, body) = context {
  let s = _fill-state()
  _with-fill((..s, fill: al, at: s.depth), body)
}
// `body`, an element's widget, one element deeper than the element it renders.
#let element-scope(body) = context {
  let s = _fill-state()
  _with-fill((..s, depth: s.depth + 1), body)
}
// Alignment of the fixed-height region the element being rendered sits in, else
// none; for its wrapper, outside its `element-scope`. Call in a context.
#let element-fill() = {
  let s = _fill-state()
  if s.at == s.depth { s.fill }
}
// Alignment of the fixed-height region the widget sits in, else none. Call in a context.
#let body-fill() = {
  let s = _fill-state()
  if s.at == s.depth - 1 { s.fill }
}
// `body` on a page a layout painted (an Essentiel tone): `tokens` are the deck's
// tokens whose page colors (`bg`, `ink`, `ink-muted`, `accent`, `on-accent`,
// `rule`) take the page's palette. They ride the style chain with the region but,
// unlike `fill`, with no depth gate: they reach every descendant on the page. A
// future container that draws its own light panel around child widgets must reset
// them for its children, with `with-page-tokens(none, ..)` or equivalent.
#let with-page-tokens(tokens, body) = context {
  let s = _fill-state()
  _with-fill((..s, page-tokens: tokens), body)
}
// Tokens for what a widget draws straight on the page: those of a painted page
// (`with-page-tokens`), else `t`, the deck's own: a light page draws with them.
// A widget's own panel keeps `t`. Call in a context.
#let page-tokens(t) = {
  let p = _fill-state().page-tokens
  if p != none { p } else { t }
}
// Nothing to clear: a region reaches only the element directly in it. Kept for
// the pack versions that call it before laying out their children.
#let clear-body-fill() = none

// `body` placed in a region of fixed height by `al`: `horizon` centers it with
// fractional space around it, which, unlike `align`, leaves its content's own
// alignment alone (a text in a frame stays at the frame's top).
#let sit(al, body) = if al == horizon { stack(1fr, body, 1fr) } else { body }

// Where the blocks of a grid of `n` columns go when the first spans `span`, a (columns,
// rows) pair of at most `n` columns: each block's (x, y), the others flowing around the
// first in reading order (as a grid places them), and the number of rows.
#let _span-places(n, count, span) = {
  let (w, h) = span
  let at = ()
  let slot = 0
  for i in range(count) {
    while i > 0 and calc.rem(slot, n) < w and calc.quo(slot, n) < h { slot += 1 }
    at.push((calc.rem(slot, n), calc.quo(slot, n)))
    slot += 1
  }
  let rows = if count == 0 { 0 } else { calc.max(h, at.last().at(1) + 1) }
  (at, rows)
}

// `bodies` as the cells of a grid of `n` columns whose first spans `span` (`_span-places`),
// each at its place; unchanged when it spans one cell. `row`: every cell on that row instead
// (a row measured alone), the first one row high.
#let spanned-cells(n, bodies, span, row: none) = if span == (1, 1) { bodies } else {
  let (at, _) = _span-places(n, bodies.len(), span)
  bodies.enumerate().map(((i, b)) => {
    let (x, y) = at.at(i)
    let (w, h) = if i == 0 { span } else { (1, 1) }
    if row != none { grid.cell(x: x, y: 0, colspan: w, b) } else { grid.cell(x: x, y: y, colspan: w, rowspan: h, b) }
  })
}

// Blocks in a grid of `cols` columns (their widths: `(2fr, 1fr)`), in a region of
// fixed height. `row-align` says how a block shorter than its row sits in it:
// - `"auto"`: when each row fits an equal share of that height, the rows take those
//   shares and each cell is a stretched region (`filled`, its content aligned by
//   `al`); otherwise the blocks keep their height and the grid sits in the region
//   by `al` (so does a region of no definite height).
// - `"stretch"`: as `"auto"`, and rows that do not fit keep the height of their
//   tallest block, each cell still a stretched region.
// - `"start"`, `"center"`: rows as `"auto"` sizes them (equal shares, else their
//   tallest block), each block keeping its own height at the top or middle of its row.
// Outside a region (`al` none), rows take their tallest block's height. `span`: the
// first block's (columns, rows), at most `cols.len()` columns (`spanned-cells`); one
// spanning rows fits when it fits their shares and gaps, else the last of them grows
// to hold it. Measure sees the blocks at their own height: call it where `body-fill`
// is none. A measured block reads the `body-fill` of its drawn cell, so a filling
// widget measured with no height must keep its own (the card does).
#let stretched-grid(cols, gap, al, bodies, row-align: "auto", span: (1, 1)) = layout(size => {
  let n = cols.len()
  let (at, count) = _span-places(n, bodies.len(), span)
  let tall = span.at(1) > 1
  // Each row's blocks by index; a first block spanning rows is checked on its own.
  let rows = range(count).map(y => range(bodies.len()).filter(i => at.at(i).at(1) == y and not (tall and i == 0)))
  let share = (size.height - gap * (rows.len() - 1)) / calc.max(rows.len(), 1)
  let alone = spanned-cells(n, bodies, span, row: true)
  let height(r) = measure(grid(columns: cols, column-gutter: gap, ..r.map(i => alone.at(i))), width: size.width).height
  let spanned = if tall { share * span.at(1) + gap * (span.at(1) - 1) }
  // A region without a definite height (a measure without one) has nothing to stretch to.
  let fits = (size.height < float.inf * 1pt and (al != none or row-align == "auto")
    and rows.all(r => height(r) <= share) and (not tall or height((0,)) <= spanned))
  if row-align == "auto" {
    if fits {
      grid(columns: cols, rows: (1fr,) * rows.len(), column-gutter: gap, row-gutter: gap,
        ..spanned-cells(n, bodies.map(b => filled(al, block(width: 100%, height: 100%, sit(al, b)))), span))
    } else {
      sit(al, grid(columns: cols, column-gutter: gap, row-gutter: gap, ..spanned-cells(n, bodies, span)))
    }
  } else {
    let region = if al == none { top } else { al }
    let cell = if row-align == "stretch" {
      b => filled(region, block(width: 100%, height: 100%, sit(region, b)))
    } else if row-align == "center" {
      b => block(width: 100%, height: 100%, sit(horizon, b))
    } else {
      b => block(width: 100%, height: 100%, b)
    }
    let heights = if fits { (1fr,) * rows.len() } else {
      let hs = rows.map(height)
      if tall {
        let h = span.at(1)
        let short = height((0,)) - hs.slice(0, h).sum() - gap * (h - 1)
        if short > 0pt { hs.at(h - 1) += short }
      }
      hs
    }
    let g = grid(columns: cols, rows: heights, column-gutter: gap, row-gutter: gap, ..spanned-cells(n, bodies.map(cell), span))
    if fits { g } else { sit(al, g) }
  }
})

// Premier plan de chaque slide à chrome : en-tête et pied positionnés par jetons.
// `muted` : couleur du texte et du filet quand la page est peinte (slide sombre ou sur l'accent).
#let chrome-with(muted: none) = context {
  let c = _cfg.get()
  if c == none { return }
  let t = c.tokens
  let p = c.params
  let ctx = page-context()
  let mx = t.page.margin-x * 1pt
  let w = page.width - 2 * mx

  let zone(kind, fn-default, dy, anchor) = {
    let spec = p.at(kind)
    if spec == none { return }
    let comp = t.at(kind)
    let body = if type(spec) == function { spec(ctx) } else { fn-default(ctx) }
    let rule = if comp.at("rule", default: false) {
      line(length: 100%, stroke: stroke-of(t, "hairline") + (if muted != none { muted } else { color-of(t, comp.rule-color) }))
    }
    place(anchor, dx: mx, dy: dy, block(width: w, {
      set text(..text-style(t, comp))
      // Forced on every run, so an explicit color in a slot (an accent page number) stays readable too.
      show text: set text(fill: muted) if muted != none
      if kind == "footer" { rule; v(space-of(t, "xs")) }
      case-of(comp, body)
      if kind == "header" { v(space-of(t, "xs")); rule }
    }))
  }
  zone("header", default-header, t.page.header-y * 1pt, top + left)
  zone("footer", default-footer, -t.page.footer-y * 1pt, bottom + left)
}
#let chrome = chrome-with()
