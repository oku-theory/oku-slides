// Team: people with a photo or initials, name and role; leads on top of an org chart.

#import "/oku-slides/lib.typ": widget, field, fields-stack, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, stroke-of, weight-of

// The initials of `name`: the first letter of its first two words, upper case; empty if blank.
#let _initials(name) = {
  let words = name.split(" ").filter(w => w != "")
  if words.len() == 0 { return "" }
  upper(words.slice(0, calc.min(2, words.len())).map(w => w.clusters().first()).join())
}

#let widget = widget("team",
  params: (members: p.list(max: 12,
    item: (name: p.plain(), role: p.plain(), photo: p.asset(), lead: p.flag()))),
  (args, ctx) => context {
    let t = ctx.tokens
    let accent = color-of(t, "accent")
    let gap = space-of(t, "sm")
    let name-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"))
    let role-style = (size: size-of(t, "small"), fill: color-of(t, "ink-muted"))
    let d = 3 * size-of(t, "body")
    let line-of(c, name, v, style) = field(c, name, if v != none and v != "" { text(..style, v) }, style: style)
    // A photo in a circle; without one, the initials on the accent.
    let avatar(e) = {
      let name = e.at("name", default: none)
      let photo = e.at("photo", default: none)
      if photo != none and ctx.load != none {
        box(width: d, height: d, radius: d / 2, clip: true, (ctx.load)(asset: photo, fit: "cover", flow: false))
      } else {
        circle(radius: d / 2, fill: accent, align(center + horizon, text(size: size-of(t, "lead"),
          weight: weight-of(t, "strong"), fill: color-of(t, "on-accent"),
          if name != none and name != "" { _initials(name) } else { "" })))
      }
    }
    let person(c, e) = align(center, stack(spacing: gap, avatar(e),
      fields-stack(spacing: space-of(t, "xs"),
        line-of(c, "name", e.at("name", default: none), name-style),
        line-of(c, "role", e.at("role", default: none), role-style))))
    let members = args.members
    if members.len() == 0 {
      // Without a member the team keeps one person's height: it stays selectable.
      return hide(person(ctx + (id: none), (name: "0", role: "0")))
    }
    let leads = members.filter(e => e.at("lead", default: false) == true)
    let others = members.filter(e => e.at("lead", default: false) != true)
    // At most six people a row, each in a column of the same width.
    let k = calc.min(6, calc.max(leads.len(), others.len()))
    let people(list) = grid(columns: (1fr,) * calc.min(6, list.len()), column-gutter: gap, row-gutter: gap,
      ..list.map(e => list-item(ctx, "members", e, c => person(c, e))))
    if leads.len() == 0 or others.len() == 0 {
      return people(members)
    }
    // Leads above, joined to the first row of the others by a rail through the middle.
    layout(size => {
      let col = (size.width - (k - 1) * gap) / k
      // Centers of a row of `m` people, centered under the full width.
      let centers(m) = {
        let row = calc.min(6, m)
        let start = (size.width - row * col - (row - 1) * gap) / 2
        range(row).map(i => start + i * (col + gap) + col / 2)
      }
      let row(list) = align(center, block(width: calc.min(6, list.len()) * col + (calc.min(6, list.len()) - 1) * gap,
        people(list)))
      let up = centers(leads.len())
      let down = centers(others.len())
      let xs = up + down
      let h = space-of(t, "lg")
      let s = stroke-of(t, "hairline") + color-of(t, "rule")
      let rail = block(width: 100%, height: 2 * h, {
        for x in up { place(top + left, dx: x, line(start: (0pt, 0pt), end: (0pt, h), stroke: s)) }
        place(top + left, dx: calc.min(..xs), dy: h,
          line(start: (0pt, 0pt), end: (calc.max(..xs) - calc.min(..xs), 0pt), stroke: s))
        for x in down { place(top + left, dx: x, dy: h, line(start: (0pt, 0pt), end: (0pt, h), stroke: s)) }
      })
      // A gap above the rail keeps it off the leads' roles.
      stack(spacing: gap, row(leads), rail, row(others))
    })
  })
