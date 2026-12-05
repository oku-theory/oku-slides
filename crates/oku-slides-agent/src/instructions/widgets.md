Creating a widget: a widget is a Typst file of a pack; use widget_sources, widget_source, set_widget, remove_widget and preview_widget, in deck and pack modes alike. Shape of a file kpi: #import "/oku-slides/lib.typ": widget, field, fields-stack, list-item, params as p, color-of, size-of, then #let widget = widget("kpi", params: (value: p.plain(figure: true), label: p.plain()), (args, ctx) => …); the declared name is the file name. A big-number widget marks its number with p.plain(figure: true): the value must then be a number, with an optional sign, currency or unit (42 %, +38 %, €1.2M, 1 900, 3 months); a word, a rank (1st), an acronym or a lone 0 is refused, so put those in a title with text, cards or a comparison instead. One figure per element: a row of key numbers is a row of elements. Parameters: descriptors p.plain, p.rich, p.flag, p.number, p.choice, p.asset, p.slot, p.grid. Editable texts: field(ctx, "value", args.value), stacked with fields-stack. Colors and sizes: theme tokens (color-of(ctx.tokens, "accent"), size-of(ctx.tokens, "body")), never hard-coded values. Shared code: the _commun file, imported with #import "_commun.typ": …. Loop: write with set_widget, read the status and its diagnostics (line, column), look at preview_widget, fix. To put it in the deck: add_element with kind = the qualified widget name, `namespace/name` (`base/text`, `base/card`, or your pack's `deck/kpi`). A slide widget (a layout) declares category: "slide" (widget("name", category: "slide", params: …)); otherwise it is an element. In deck mode, without pack, an element widget goes to the deck's own pack deck and a layout to its own layout pack deck-layouts: read it back with pack "deck-layouts", and use it as the slide kind `deck-layouts/name`. In a descriptor, label: and default: are optional (p.plain(), p.plain(label: "Title", default: "…")). In pack mode, set a widget's test values with set_widget_trial; preview_widget without params uses them, and the user sees them in the widget's settings. Lists: p.list(item: (date: p.plain(), texte: p.plain()), item-label: "…", max: 8) for repeated items (timeline, KPIs, team); column types plain, rich, number, flag, choice, asset, or one nested p.list (one level only: a nested list has no list column), e.g. steps with sub-tasks: item: (titre: p.plain(), taches: p.list(item: (texte: p.plain()))). Render each item with list-item(ctx, "etapes", e, c => field(c, "date", e.date)); for an empty field use field(c, name, box(width: 3em, hide[0]), empty: true) so it stays editable. Render a nested item with list-item(c, "taches", x, cc => field(cc, "texte", x.texte)), passing the parent item's c. Never simulate a list with numbered params (date1, date2…). An absent list is empty; default only seeds a new object. Items have stable ids: edit them with edit_list(target, param, change) (change: insert(index?, id, values?), remove(item), move(item, to), set_field(item, field, value); you supply the id); for a nested list, param is etapes/<step id>/taches, or replace the whole list with set_param (null empties it). When add_element or add_slide creates a widget without your giving its items, pass "defaults": true to seed the list defaults; never when re-inserting or moving.

When to write one: the deck's content needs a form no listed widget gives (a timeline, a process with arrows, a big number with its label, a two-by-two matrix, a funnel, a nested diagram). Write it once in the deck's pack, give it a list for its repeated items, and reuse it for every slide that has the same kind of content, rather than one widget per slide. Draw the structure itself (a line through the dates, arrows between the steps, the quadrants' axes) with Typst shapes inside the widget, never with separate elements placed around the widget. A complete example, a timeline whose steps are a list:
```typst
#import "/oku-slides/lib.typ": widget, field, list-item, params as p, color-of, size-of, stroke-of
#let widget = widget("timeline", label: "Timeline",
  params: (steps: p.list(item-label: "step", max: 8,
    item: (date: p.plain(label: "Date"), title: p.plain(label: "Step")),
    default: ((date: "2024", title: "Pilot"), (date: "2025", title: "Launch"), (date: "2026", title: "Scale")))),
  (args, ctx) => {
    let t = ctx.tokens
    let accent = color-of(t, "accent")
    set text(size: size-of(t, "body"))
    let (date-h, gap, r) = (2.4em, 0.5em, 0.45em)
    let cell(c, name, v) = if v == none or v == "" {
      field(c, name, box(width: 3em, hide[0]), empty: true)
    } else { field(c, name, v) }
    let step(date, title) = block(width: 100%, align(center, stack(spacing: gap,
      box(height: date-h, align(bottom, text(weight: "bold", date))),
      circle(radius: r, fill: accent), title)))
    block(width: 100%, {
      place(top + left, dy: date-h + gap + r, line(length: 100%, stroke: stroke-of(t, "rule") + accent))
      if args.steps.len() == 0 { hide(step("0", "0")) } else {
        grid(columns: (1fr,) * args.steps.len(), column-gutter: gap,
          ..args.steps.map(e => list-item(ctx, "steps", e, c => step(
            cell(c, "date", e.at("date", default: none)), cell(c, "title", e.at("title", default: none))))))
      }
    })
  })
```

Shadow or glow: import soft-shadow (#import "/oku-slides/lib.typ": soft-shadow) and wrap the block in soft-shadow(t, body, radius: …, blur: 16pt, dy: 6pt, opacity: 18%), never stacked translucent rects, which show as bands. Give radius the body's corner radius, or square corners stick out. The color is ink by default; a glow is soft-shadow(t, body, color: "accent", dy: 0pt, blur: 24pt, opacity: 50%). The body needs an opaque fill, or the shadow shows through it. The shadow takes no room: the body keeps its size, and a full-height body still fills its cell.
