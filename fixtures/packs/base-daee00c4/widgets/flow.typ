// Flow: nodes in columns by depth, joined by arrows (branches and merges).

#import "/oku-slides/lib.typ": widget, field, fields-stack, list-item, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, radius-of, stroke-of, weight-of, body-fill, sit
#import "_commun.typ": page-ink

// Grows (`grow: true`): in a stretched region the flow centers vertically in its height.
// A node's `key` names it in `links`. The widget never fails on the graph: a link with an
// unknown or empty endpoint, a self-link, a copy of an earlier link, or one closing a cycle is
// not drawn, and a repeated key keeps the first node (later ones are not drawn, links reach
// the first). The render lint rule (`lint/params.rs`) applies the same rule, in the same
// order, and reports each one.
#let widget = widget("flow", grow: true,
  params: (
    nodes: p.list(min: 1, max: 10, item: (key: p.plain(), title: p.plain(), detail: p.plain())),
    links: p.list(max: 16, item: (from: p.plain(), to: p.plain())),
  ),
  (args, ctx) => context {
    let t = ctx.tokens
    // The arrows run on the page: on a painted slide they take its ink. Nodes keep their surface.
    let ink = page-ink()
    let accent = if ink != none { ink } else { color-of(t, "accent") }
    let (gx, gy) = (space-of(t, "lg"), space-of(t, "md"))
    let title-style = (size: size-of(t, "body"), weight: weight-of(t, "strong"), fill: color-of(t, "ink"))
    let detail-style = (size: size-of(t, "small"), fill: color-of(t, "ink-muted"))
    let head = 0.6 * size-of(t, "small")
    let thick = stroke-of(t, "rule")
    // A key, or none when unset, empty or not a text.
    let key-of(e, name) = {
      let k = e.at(name, default: none)
      if type(k) == str and k != "" { k } else { none }
    }
    // A text line; empty, it keeps a measured one-line box, so every node has the same height.
    let line-of(c, e, name, style) = {
      let v = e.at(name, default: none)
      if v == none or v == "" { field(c, name, box(width: 1em, hide(text(..style, "0"))), empty: true, style: style) }
      else { field(c, name, text(..style, v), style: style) }
    }
    let content(c, e) = fields-stack(spacing: space-of(t, "xs"),
      line-of(c, e, "title", title-style), line-of(c, e, "detail", detail-style))
    let panel(w, h, body) = block(width: w, height: h, inset: space-of(t, "md"), fill: color-of(t, "surface"),
      radius: radius-of(t, "md"), body)

    // The drawn nodes: those without a key, and the first node of each key.
    let index = (:)
    let shown = ()
    for e in args.nodes {
      let k = key-of(e, "key")
      if k == none { shown.push(e) } else if k not in index { index.insert(k, shown.len()); shown.push(e) }
    }
    let n = shown.len()
    if n == 0 {
      // Without a node the flow keeps one box's height: it stays selectable.
      return hide(panel(100%, auto, content(ctx + (id: none), (title: "0"))))
    }

    // First pass, in declaration order: links between two known, distinct nodes, each pair once.
    let pairs = ()
    let seen = (:)
    for l in args.links {
      let (f, to) = (key-of(l, "from"), key-of(l, "to"))
      if f == none or to == none or f not in index or to not in index { continue }
      let (a, b) = (index.at(f), index.at(to))
      let id = str(a) + ">" + str(b)
      if a == b or id in seen { continue }
      seen.insert(id, true)
      pairs.push((a, b))
    }
    // Second pass: a link is kept unless its target already reaches its source over the links
    // kept so far (a breadth-first walk of at most `n` steps).
    let out = range(n).map(_ => ())
    let kept = ()
    for (a, b) in pairs {
      let reached = range(n).map(_ => false)
      reached.at(b) = true
      let frontier = (b,)
      for _ in range(n) {
        let next = ()
        for u in frontier {
          for v in out.at(u) {
            if not reached.at(v) { reached.at(v) = true; next.push(v) }
          }
        }
        frontier = next
        if frontier.len() == 0 { break }
      }
      if not reached.at(a) { out.at(a).push(b); kept.push((a, b)) }
    }
    // Depth: the longest path from a source (Kahn's algorithm, each node taken once).
    let indegree = range(n).map(_ => 0)
    for (_, b) in kept { indegree.at(b) += 1 }
    let depth = range(n).map(_ => 0)
    let queue = range(n).filter(i => indegree.at(i) == 0)
    let taken = 0
    for _ in range(n) {
      if taken >= queue.len() { break }
      let u = queue.at(taken)
      taken += 1
      for v in out.at(u) {
        depth.at(v) = calc.max(depth.at(v), depth.at(u) + 1)
        indegree.at(v) -= 1
        if indegree.at(v) == 0 { queue.push(v) }
      }
    }
    // Columns by depth; within a column, nodes in declaration order.
    let cols = calc.max(..depth) + 1
    let filled = range(cols).map(_ => 0)
    let row = ()
    for i in range(n) {
      row.push(filled.at(depth.at(i)))
      filled.at(depth.at(i)) += 1
    }
    let rows = calc.max(..filled)

    // A link spanning more than one column whose straight line would cross a box is routed
    // around it: up from its source's top edge into the lane above the higher of its two rows,
    // across, and down onto its target's top edge. An end in a lower row climbs the column gap
    // beside its box instead (entering the target by its left edge), so no stem runs behind a
    // box. Routed links whose spans overlap or touch in one lane take separate slots. Without
    // a routed link the lanes are the plain row gaps.
    let (step, stem) = (gy / 4, gy / 2)
    let lane((a, b)) = calc.min(row.at(a), row.at(b))

    let al = body-fill()
    layout(size => {
      // Every box takes the tallest one's height, measured at the column width.
      let w = calc.max(0pt, (size.width - (cols - 1) * gx) / cols)
      let h = calc.max(..shown.map(e => measure(panel(w, auto, content(ctx + (id: none), e))).height))
      let x(i) = depth.at(i) * (w + gx)
      // The middle of the gap before column `c`: one expression for both ends, so a climb and a
      // drop in the same gap get the same length and the slot clash sees them touch.
      let gap(c) = c * (w + gx) - gx / 2
      // Where a routed link leaves its source and reaches its target, across: at two thirds of
      // the source and a third of the target in the lane's row, else in the column gap beside.
      let out-x((a, b)) = if row.at(a) == lane((a, b)) { x(a) + 2 * w / 3 } else { gap(depth.at(a) + 1) }
      let in-x((a, b)) = if row.at(b) == lane((a, b)) { x(b) + w / 3 } else { gap(depth.at(b)) }
      // The slot of each routed link, the band above each row, and each row's top.
      let geometry(routed) = {
        let slot = kept.map(_ => 0)
        let used = range(rows).map(_ => 0)
        for (j, l) in kept.enumerate() {
          if not routed.at(j) { continue }
          let (lo, hi) = (out-x(l), in-x(l))
          let k = 0
          for _ in range(kept.len()) {
            let clash = range(j).any(i => routed.at(i) and lane(kept.at(i)) == lane(l) and slot.at(i) == k
              and out-x(kept.at(i)) <= hi and lo <= in-x(kept.at(i)))
            if not clash { break }
            k += 1
          }
          slot.at(j) = k
          used.at(lane(l)) = calc.max(used.at(lane(l)), k + 1)
        }
        let gap(r) = if r == 0 { 0pt } else { gy }
        let band = range(rows).map(r => if used.at(r) == 0 { gap(r) }
          else { calc.max(gap(r), used.at(r) * step + stem + head) })
        let tops = ()
        let extra = 0pt
        for r in range(rows) {
          extra += band.at(r) - gap(r)
          tops.push(r * (h + gy) + extra)
        }
        (slot, used, band, tops, extra)
      }
      // Whether the straight line of a link spanning more than one column crosses a box.
      let crosses((a, b), tops) = {
        if depth.at(b) - depth.at(a) < 2 { return false }
        let (x0, y0) = (x(a) + w, tops.at(row.at(a)) + h / 2)
        let (x1, y1) = (x(b), tops.at(row.at(b)) + h / 2)
        let at(px) = y0 + (y1 - y0) * ((px - x0) / (x1 - x0))
        range(n).any(i => depth.at(i) > depth.at(a) and depth.at(i) < depth.at(b) and {
          let (ys, ye, t) = (at(x(i)), at(x(i) + w), tops.at(row.at(i)))
          calc.max(ys, ye) > t and calc.min(ys, ye) < t + h
        })
      }
      // Routing a link only moves rows down, so the set grows until no straight line crosses.
      let routed = kept.map(_ => false)
      let (slot, used, band, tops, extra) = geometry(routed)
      for _ in range(kept.len() + 1) {
        let more = range(kept.len()).filter(j => not routed.at(j) and crosses(kept.at(j), tops))
        if more.len() == 0 { break }
        for j in more { routed.at(j) = true }
        (slot, used, band, tops, extra) = geometry(routed)
      }
      let y(i) = tops.at(row.at(i))
      let arrow((a, b)) = {
        let (x0, y0) = (x(a) + w, y(a) + h / 2)
        let (x1, y1) = (x(b), y(b) + h / 2)
        let len = calc.sqrt(calc.pow((x1 - x0) / 1pt, 2) + calc.pow((y1 - y0) / 1pt, 2)) * 1pt
        let (ux, uy) = ((x1 - x0) / len, (y1 - y0) / len)
        let (bx, by) = (x1 - head * ux, y1 - head * uy)
        place(top + left, line(start: (x0, y0), end: (bx, by), stroke: thick + accent))
        place(top + left, polygon(fill: accent, stroke: none, (x1, y1),
          (bx - head / 2 * uy, by + head / 2 * ux), (bx + head / 2 * uy, by - head / 2 * ux)))
      }
      let route(j) = {
        let (a, b) = kept.at(j)
        let l = lane((a, b))
        let ly = tops.at(l) - band.at(l) + (slot.at(j) + 1) * step
        // An end in the column gap climbs or drops `slot × d` left of the gap's middle, with
        // d = min(step, gx / (2 × u)) for the u slots of its lane: slot 0 keeps the middle, ends
        // of different slots never share a line, and the last (u - 1 < u) stays inside the gap;
        // with many slots d shrinks toward a hairline.
        let shift = slot.at(j) * calc.min(step, gx / (2 * used.at(l)))
        let xs = if row.at(a) == l { out-x((a, b)) } else { out-x((a, b)) - shift }
        let xt = if row.at(b) == l { in-x((a, b)) } else { in-x((a, b)) - shift }
        let start = if row.at(a) == l { (curve.move((xs, y(a))),) }
          else { (curve.move((x(a) + w, y(a) + h / 2)), curve.line((xs, y(a) + h / 2))) }
        let (tip, end, wing) = if row.at(b) == l { ((xt, y(b)), (xt, y(b) - head), (head / 2, 0pt)) }
          else { ((x(b), y(b) + h / 2), (x(b) - head, y(b) + h / 2), (0pt, head / 2)) }
        let finish = if row.at(b) == l { () } else { (curve.line((xt, end.at(1))),) }
        place(top + left, curve(stroke: thick + accent, ..start, curve.line((xs, ly)), curve.line((xt, ly)),
          ..finish, curve.line(end)))
        place(top + left, polygon(fill: accent, stroke: none, tip,
          (end.at(0) - wing.at(0), end.at(1) - wing.at(1)), (end.at(0) + wing.at(0), end.at(1) + wing.at(1))))
      }
      // Arrows first, so a box drawn over one never hides its own text.
      let graph = block(width: 100%, height: rows * h + (rows - 1) * gy + extra, {
        for j in range(kept.len()) { if routed.at(j) { route(j) } else { arrow(kept.at(j)) } }
        for (i, e) in shown.enumerate() {
          place(top + left, dx: x(i), dy: y(i), list-item(ctx, "nodes", e, c => panel(w, h, content(c, e))))
        }
      })
      if al != none and size.height < float.inf * 1pt { sit(al, graph) } else { graph }
    })
  })
