// Code partagé des layouts du pack `essentiel` : les fonctions de slide.
//
// Elles lisent les jetons de composant du pack dans `ctx.component`
// (`title`, `title-slide`, `chapter`, `toc`, `end-slide`, `quote`,
// `columns`), et les familles globales (`kicker`) dans les jetons du deck.

#import "/oku-slides/lib.typ": field, config, interp, format-date, fill-template, template-fields
#import "/oku-slides/lib.typ": chapter-number, chapter-counter, fields-stack, _is-empty, _heading, _mark
#import "/oku-slides/lib.typ": styled, text-style, color-of, size-of, space-of, font-of, weight-of
#import "/oku-slides/lib.typ": leading-of, radius-of, stroke-of, case-of, list-marker, chrome-with, set-page-tone, filled, stretched-grid, sit
#import "/oku-slides/lib.typ": with-page-tokens

// Palette of a page painted `tone` ("dark" or "accent"), from the pack's
// `tone.<tone>` tokens; none for "default": the page keeps its usual look. A
// dictionary: `bg` (page fill), `ink` (text and title), `muted` (header and
// footer), `accent` (kicker, title rule, list markers, links, chapter number),
// `on-accent` (text on that accent), `rule`, and `tokens`: `t` whose colors
// `bg`, `ink`, `ink-muted`, `accent`, `on-accent` and `rule` take the palette.
// Every key resolves against `t` before the copy is built: the defaults swap
// `bg` and `ink` (dark), `bg` and `accent` (accent).
#let _tone(ctx, t, tone) = {
  if tone == "default" { return none }
  let k = ctx.component.tone.at(tone)
  let p = ("bg", "ink", "muted", "accent", "on-accent", "rule").map(key => (key, color-of(t, k.at(key)))).to-dict()
  let page = (bg: p.bg, ink: p.ink, ink-muted: p.muted, accent: p.accent, on-accent: p.on-accent, rule: p.rule)
  p + (tokens: t + (color: t.color + page))
}

// A page's `body`, carrying the palette `tn`'s tokens when painted (`_tone`).
#let _painted(tn, body) = if tn != none { with-page-tokens(tn.tokens, body) } else { body }

// Champs d'une slide : `wrap` des fonctions de slide, posé par le layout.
#let fields(ctx) = (name, body, style) => field(ctx, name, body, style: style)

// Titre de slide (heading de niveau 2) précédé d'un surtitre et d'un filet optionnels.
// wrap : (nom, contenu, style) => contenu ; le widget y pose ses champs.
#let _slide-title(ctx, t, title, kicker-body, wrap, tone: none) = {
  let c = ctx.component.title
  let items = ()
  // On a painted page, the title is in the tone's ink, the kicker and the rule in its accent.
  let title-over = if tone != none { (fill: tone.ink) } else { (:) }
  let kicker-style = text-style(t, t.kicker) + if tone != none { (fill: tone.accent) } else { (:) }
  items.push(wrap("kicker", if not _is-empty(kicker-body) { text(..kicker-style, case-of(t.kicker, kicker-body)) },
    kicker-style + (case: t.kicker.at("case", default: none))))
  let r = c.at("rule", default: none)
  if r != none {
    // On a painted page the rule takes the tone's accent: the theme's rule color can be the page's.
    items.push(rect(width: r.width * 1pt, height: r.height * 1pt,
      fill: if tone != none { tone.accent } else { color-of(t, r.color) }))
  }
  items.push(wrap("title", {
    set par(leading: leading-of(t, c.at("leading", default: "tight")))
    _heading(2, title, ..text-style(t, c) + title-over)
  }, text-style(t, c) + title-over + (leading: leading-of(t, c.at("leading", default: "tight")))))
  fields-stack(spacing: space-of(t, "sm"), ..items)
}

// Alignment of a body shorter than its zone, from the `body.align` token.
#let _body-align(ctx) = if ctx.component.body.align == "top" { top } else { horizon }

// Mise en page du corps : "default", "columns", "split", "center", "quote".
// grow : une valeur par corps, dans la mise en page par défaut. `true`
// (graphiques, piles) : le corps prend une part de la hauteur qui reste, une
// région de hauteur fixe (`filled`). `"fit"` (tableaux) : il garde sa hauteur
// s'il tient dans une part, sinon il en prend une (et s'y réduit). `false` : sa
// hauteur. Un corps plus court que la zone s'y place selon le jeton `body.align`.
#let _layout(ctx, t, layout, bodies, ratio: none, grow: ()) = {
  let gap = space-of(t, ctx.component.columns.gap)
  let al = _body-align(ctx)
  if layout == "columns" {
    stretched-grid((1fr,) * calc.max(bodies.len(), 1), gap, al, bodies)
  } else if layout == "split" {
    stretched-grid(if ratio != none { ratio } else { (1fr, 1fr) }, gap, al, bodies)
  } else if layout == "center" {
    align(center + horizon, stack(spacing: space-of(t, "md"), ..bodies))
  } else if layout == "quote" {
    let q = ctx.component.quote
    align(horizon, block(
      inset: (left: space-of(t, "lg")),
      stroke: (left: stroke-of(t, "accent") + color-of(t, q.bar-color)),
      text(size: size-of(t, q.size), fill: color-of(t, q.color), font: font-of(t, "display"),
        stack(spacing: space-of(t, "md"), ..bodies)),
    ))
  } else if grow.any(g => g == "fit") {
    // Part : la hauteur laissée par les corps fixes, divisée entre ceux qui
    // peuvent grandir. Un tableau plus haut qu'une part en prend une, au lieu
    // de prendre toute la hauteur restante aux corps qui le suivent.
    std.layout(size => {
      let gap = space-of(t, "md")
      let natural(b) = measure(b, width: size.width).height
      let fixed = bodies.zip(grow).filter(((b, g)) => g == false).map(((b, g)) => natural(b))
      let growing = grow.filter(g => g != false).len()
      let share = (size.height - fixed.sum(default: 0pt) - gap * (bodies.len() - 1)) / growing
      let rows = bodies.zip(grow).map(((b, g)) => if g == true { 1fr }
        else if g == "fit" and natural(b) > share { 1fr } else { auto })
      sit(al, grid(columns: (1fr,), rows: rows, row-gutter: gap,
        ..bodies.zip(grow).map(((b, g)) => if g == true { filled(al, b) } else { b })))
    })
  } else if grow.any(g => g == true) {
    grid(columns: (1fr,), rows: grow.map(g => if g == true { 1fr } else { auto }),
      row-gutter: space-of(t, "md"), ..bodies.zip(grow).map(((b, g)) => if g == true { filled(al, b) } else { b }))
  } else {
    sit(al, stack(spacing: space-of(t, "md"), ..bodies))
  }
}


/// Slide de contenu, avec en-tête, pied, titre et corps.
/// layout : "default" | "columns" | "split" | "center" | "quote".
/// zone : contenu posé en haut à gauche de la zone de corps (repère pour l'app).
/// grow : corps qui prennent la hauteur restante (voir `_layout`).
/// tone : "default" | "dark" | "accent" ; la page est peinte en conséquence (fond, textes, en-tête et pied).
/// variant : "default" | "centered" (titre centré) | "sidebar" (titre dans une colonne à gauche, corps à droite).
/// wrap : (nom, contenu, style) => contenu ; le widget y pose ses champs.
#let slide(ctx, title: none, kicker: none, layout: "default", ratio: none, id: none, zone: none, grow: (),
  tone: "default", variant: "default", wrap: (name, body, style) => body, ..bodies) = context {
  let c = config()
  let t = c.tokens
  let tn = _tone(ctx, t, tone)
  // Titre vide comme absent : pas de ligne de titre.
  let title = if _is-empty(title) { none } else { interp(title, c.vars) }
  page(..if tn != none { (fill: tn.bg, foreground: chrome-with(muted: tn.muted)) }, _painted(tn, {
    _mark(id)
    if tn != none { set-page-tone(tn.bg) }
    // A painted page: its text, bullets and links take the tone; widgets read its
    // tokens with `page-tokens` for what they draw on the page, and keep their own surfaces.
    set text(fill: tn.ink) if tn != none
    set list(marker: list-marker(t, t.list.marker, tn.accent)) if tn != none
    show link: set text(fill: tn.accent) if tn != none
    show link: it => if tn != none { underline(it) } else { it }
    let side = variant == "sidebar" and title != none
    let head = if title != none {
      let h = _slide-title(ctx, t, title, kicker, wrap, tone: tn)
      if variant == "centered" { align(center, h) } else { h }
    }
    grid(
      rows: if title != none and not side { (auto, 1fr) } else { (1fr,) },
      columns: if side { (2fr, 3fr) } else { (1fr,) },
      row-gutter: space-of(t, ctx.component.title.gap),
      column-gutter: space-of(t, "xl"),
      ..if title != none { (head,) },
      block(width: 100%, height: 100%, {
        if zone != none { place(top + left, zone) }
        // Sans titre, surtitre et titre restent atteignables : marqueurs hors flux.
        // `place(top + left, …)` impose `left` à son contenu : l'alignement du
        // flux (`start`, à droite en RTL) est passé dans le style des champs.
        if title == none {
          let here-align = (align: align.alignment)
          let marks = fields-stack(
            wrap("kicker", none, here-align + text-style(t, t.kicker)
              + (case: t.kicker.at("case", default: none))),
            wrap("title", none, here-align + text-style(t, ctx.component.title)
              + (leading: leading-of(t, ctx.component.title.at("leading", default: "tight")))))
          if marks != none { place(top + left, marks) }
        }
        _layout(ctx, t, layout, bodies.pos(), ratio: ratio, grow: grow)
      }),
    )
  }))
}

/// Slide de titre du deck. Les valeurs par défaut viennent des paramètres du deck.
/// Deux mises en page, choisies par le jeton title-slide.layout du pack.
/// variant : "default" | "centered" (tout centré) | "top" (titre en haut, bloc de texte en bas).
#let title-slide(ctx, title: auto, subtitle: auto, author: auto, date: auto, kicker: auto, body: none, id: none,
  variant: "default", wrap: (name, body, style) => body) = context {
  let c = config()
  let t = c.tokens
  let p = c.params
  let k = ctx.component.title-slide
  let pick(v, key) = if v == auto { p.at(key) } else { v }
  let title = interp(pick(title, "title"), c.vars)
  let subtitle = interp(pick(subtitle, "subtitle"), c.vars)
  let meta = (pick(author, "author"), format-date(pick(date, "date"), lang: p.lang)).filter(x => x != none)
  let kick = if kicker == auto { p.organization } else { kicker }
  let band = k.at("layout", default: "plain") == "band"
  let col(key, band-key) = color-of(t, if band { k.at(band-key) } else { k.at(key) })
  // Fond réel sous le titre (le bandeau n'est pas le fond de page) : pour l'éditeur.
  let under = if band { (bg: color-of(t, k.band-bg)) } else { (:) }

  let bar = if k.bar {
    rect(width: k.bar-width * 1pt, height: k.bar-height * 1pt, fill: color-of(t, k.bar-color))
  }
  let title-block = wrap("title", if not _is-empty(title) {
    set par(leading: leading-of(t, "tight"))
    // The box ends at the baseline: a quarter of the size under it keeps the last line's descenders (p, g)
    // off the subtitle.
    block(inset: (bottom: 0.25 * size-of(t, k.title-size)), text(size: size-of(t, k.title-size),
      fill: col("title-color", "band-title-color"), font: font-of(t, "display"), weight: weight-of(t, "display"),
      tracking: k.title-tracking * 1pt, title))
  }, (size: size-of(t, k.title-size), fill: col("title-color", "band-title-color"),
      font: font-of(t, "display"), weight: weight-of(t, "display"),
      tracking: k.title-tracking * 1pt, leading: leading-of(t, "tight")) + under)
  let sub = wrap("subtitle", if not _is-empty(subtitle) {
      text(size: size-of(t, k.subtitle-size), fill: col("subtitle-color", "band-subtitle-color"), subtitle)
    }, (size: size-of(t, k.subtitle-size), fill: col("subtitle-color", "band-subtitle-color")) + under)
  let meta-line = if meta.len() > 0 {
    text(size: size-of(t, k.meta-size), fill: col("meta-color", "band-meta-color"), meta.join[ · ])
  }

  if not band {
    page(fill: color-of(t, k.bg), foreground: none, {
      _mark(id)
      set align(center) if variant == "centered"
      // Colonne pleine largeur (et non `auto`, taillée sur le plus large) : la
      // zone des champs (`aw`) est celle où le titre peut s'étendre en tapant.
      grid(
        columns: (100%,),
        rows: (1fr, auto),
        row-gutter: space-of(t, "xl"),
        align(if variant == "top" { top + start } else if variant == "centered" { horizon + center } else { bottom + start }, fields-stack(
          spacing: space-of(t, "md"),
          bar,
          wrap("kicker", if not _is-empty(kick) { styled(t, t.kicker, kick) },
            text-style(t, t.kicker) + (case: t.kicker.at("case", default: none)) + under),
          title-block, sub, body,
        )),
        meta-line,
      )
    })
  } else {
    let pg = t.page
    let mx = pg.margin-x * 1pt
    let fields = template-fields((params: p, vars: c.vars))
    let badge = if k.badge != none {
      box(fill: color-of(t, k.badge-bg), inset: (x: space-of(t, "sm"), y: space-of(t, "xs")),
        radius: radius-of(t, "sm"),
        styled(t, t.kicker + (color: k.badge-color), k.badge))
    }
    let top-h = pg.height * (1 - k.band-ratio) * 1pt
    page(fill: color-of(t, k.bg), foreground: none, margin: 0pt, {
      _mark(id)
      // Bandeau haut.
      block(width: 100%, height: top-h, inset: (x: mx), {
        align(horizon, grid(
          columns: (1fr, auto),
          align: (start + horizon, end + horizon),
          text(size: size-of(t, "subtitle"), weight: weight-of(t, "title"), fill: color-of(t, ctx.component.title.color),
            fill-template(k.top-left, fields)),
          stack(dir: ltr, spacing: space-of(t, "md"),
            ..(fill-template(k.top-right, fields), badge).filter(x => x != none)
              .map(x => align(horizon, text(size: size-of(t, "small"), fill: color-of(t, "ink-muted"), x)))),
        ))
      })
      // Filet.
      place(top + left, dy: top-h - k.top-rule-width * 1pt,
        rect(width: 100%, height: k.top-rule-width * 1pt, fill: color-of(t, k.top-rule-color)))
      // Bande basse.
      block(width: 100%, height: 1fr, fill: color-of(t, k.band-bg), inset: (x: mx, y: space-of(t, "xl")),
        align(horizon, fields-stack(spacing: space-of(t, "md"),
          bar, title-block, sub, meta-line, body)))
    })
  }
}

/// Slide de chapitre : ouvre une section, alimente le sommaire et l'en-tête.
/// variant : "default" | "centered" (centré) | "side" (numéro dans une colonne à gauche, titre à droite).
#let chapter(ctx, title, subtitle: none, id: none, tone: "default", variant: "default", wrap: (name, body, style) => body) = context {
  let c = config()
  let t = c.tokens
  let k = ctx.component.chapter
  // A painted tone replaces the chapter's own background, ink and number color.
  let tn = _tone(ctx, t, tone)
  let ink = if tn != none { tn.ink } else { color-of(t, k.ink) }
  let bg = if tn != none { tn.bg } else { color-of(t, k.bg) }
  let number-color = if tn != none { tn.accent } else { color-of(t, k.at("number-color", default: k.ink)) }
  let pattern = c.params.chapter-numbering
  let title = interp(title, c.vars)

  page(fill: bg, foreground: none, _painted(tn, {
    _mark(id)
    set text(fill: ink)
    let num = if pattern != none {
      text(size: size-of(t, k.number-size), font: font-of(t, "display"),
        weight: weight-of(t, "display"),
        fill: number-color.transparentize(100% - k.number-opacity * 100%), numbering(pattern, chapter-counter.get().first() + 1))
    }
    let head = (
      wrap("title", {
        set par(leading: leading-of(t, "tight"))
        _heading(1, title, size: size-of(t, k.title-size), font: font-of(t, "display"),
          weight: weight-of(t, "display"), fill: ink, tracking: k.at("title-tracking", default: 0) * 1pt)
      }, (size: size-of(t, k.title-size), font: font-of(t, "display"), weight: weight-of(t, "display"),
        fill: ink, tracking: k.at("title-tracking", default: 0) * 1pt, leading: leading-of(t, "tight"))),
      wrap("subtitle", if not _is-empty(subtitle) { text(size: size-of(t, k.subtitle-size), interp(subtitle, c.vars)) },
        (size: size-of(t, k.subtitle-size))),
    )
    if variant == "side" {
      // The number sits alone in a left column, the title and subtitle to its right.
      align(horizon, grid(columns: (auto, 1fr), column-gutter: space-of(t, "xl"), align: (start + horizon, start + horizon),
        {
          chapter-counter.step()
          num
        },
        fields-stack(spacing: space-of(t, "lg"), ..head)))
    } else {
      align(if variant == "centered" { center + horizon } else { start + horizon }, fields-stack(
        spacing: space-of(t, "lg"),
        chapter-counter.step(),
        ..if num != none { (num,) },
        ..head,
      ))
    }
  }))
}

/// Sommaire : la liste des chapitres, avec leur numéro et leur page.
#let toc(ctx, title: auto, pages: true, id: none, wrap: (name, body, style) => body) = context {
  let c = config()
  let t = c.tokens
  let k = ctx.component.toc
  let chapters = query(heading.where(level: 1))
  let rows = chapters.map(h => {
    let loc = h.location()
    (
      text(fill: color-of(t, k.number-color), chapter-number(h, c.params.chapter-numbering)),
      link(loc, text(fill: color-of(t, "ink"), h.body)),
      if pages { text(fill: color-of(t, k.page-color), str(counter(page).at(loc).first())) },
    )
  })
  slide(ctx, title: if title == auto { c.params.toc-title } else { title }, id: id, wrap: wrap, {
    set text(size: size-of(t, k.size))
    grid(
      columns: (auto, 1fr, auto),
      column-gutter: space-of(t, "lg"),
      row-gutter: space-of(t, k.gap),
      ..rows.flatten(),
    )
  })
}

/// Slide de fin, sans chrome.
#let end-slide(ctx, body, id: none, wrap: (name, body, style) => body) = context {
  let t = config().tokens
  let k = ctx.component.end-slide
  page(fill: color-of(t, k.bg), foreground: none, {
    _mark(id)
    align(center + horizon, wrap("text", text(
      size: size-of(t, k.size), fill: color-of(t, k.color), font: font-of(t, "display"),
      weight: weight-of(t, "display"), body,
    ), (size: size-of(t, k.size), fill: color-of(t, k.color), font: font-of(t, "display"),
      weight: weight-of(t, "display"))))
  })
}
