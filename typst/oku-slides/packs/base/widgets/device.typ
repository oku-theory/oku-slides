// Device: an image in a phone, laptop or browser frame drawn with shapes, a caption under it.

#import "/oku-slides/lib.typ": widget, field, params as p
#import "/oku-slides/lib.typ": color-of, size-of, space-of, radius-of
#import "_commun.typ": placeholder, page-ink, _image-icon

// Grows (`grow: true`): the device takes the largest size whose frame and caption fit the
// width and the height left, centered. The screen keeps the device's aspect ratio (phone
// 9:19.5, laptop and browser 16:10). The image is loaded by the host as `base/image` loads it
// (`ctx.load`, `flow: false`, sized to the screen box), so a missing file draws the host's
// missing-image frame in the screen. An empty asset draws a muted image pictogram in the
// screen, a third of its shorter side, same layout: the add grid's example has no asset.
#let widget = widget("device", grow: true,
  params: (frame: p.choice("phone", "laptop", "browser"), asset: p.asset(), fit: p.choice("cover", "contain"),
    caption: p.plain()),
  (args, ctx) => context {
    let t = ctx.tokens
    // On a painted slide the frame and caption take the page's ink: the theme's ink can be the page's.
    let page = page-ink()
    let on(name) = if page != none { page } else { color-of(t, name) }
    let (ink, surface) = (on("ink"), color-of(t, "surface"))
    let bezel = space-of(t, "sm")
    let gap = space-of(t, "sm")
    let style = (size: size-of(t, "small"), fill: on("ink-muted"))
    let frame = args.frame
    // Screen height over width.
    let aspect = if frame == "phone" { 19.5 / 9 } else { 10 / 16 }
    // Browser top bar, laptop base: their heights and the base's overhang on each side.
    let bar = space-of(t, "lg")
    let (foot, overhang) = (bezel, space-of(t, "lg"))
    // The frame around a screen of width `w`: extra width and height.
    let (extra-w, extra-h) = if frame == "laptop" { (2 * bezel + 2 * overhang, 2 * bezel + foot) }
      else if frame == "browser" { (2 * bezel, bar + bezel) } else { (2 * bezel, 2 * bezel) }

    let caption = {
      let v = args.caption
      // An empty caption keeps one line's editable box: the layout does not change.
      if v == none or v == "" { field(ctx, "caption", box(width: 3em, hide(text(..style, "0"))), empty: true, style: style) }
      else { field(ctx, "caption", text(..style, v), style: style) }
    }
    let shot(w, h) = box(width: w, height: h, clip: true, radius: radius-of(t, "sm"), fill: surface,
      if args.asset == none {
        let s = calc.min(w, h) / 3
        let svg = _image-icon.replace("currentColor", color-of(t, "ink-muted").to-hex())
        align(center + horizon, image(bytes(svg), format: "svg", width: s, height: s))
      }
      else if ctx.load != none { (ctx.load)(asset: args.asset, fit: args.fit, flow: false) }
      else { placeholder(t, "image : " + args.asset) })
    let device(w) = {
      let h = w * aspect
      if frame == "laptop" {
        stack(
          align(center, box(fill: ink, inset: bezel, radius: (top: radius-of(t, "md")), shot(w, h))),
          box(width: w + extra-w, height: foot, fill: ink, radius: (bottom: radius-of(t, "md"))))
      } else if frame == "browser" {
        let d = bar / 3
        box(fill: ink, radius: radius-of(t, "md"), inset: (x: bezel, bottom: bezel), stack(
          box(width: w, height: bar, align(start + horizon,
            stack(dir: ltr, spacing: d / 2, ..range(3).map(_ => circle(radius: d / 2, fill: surface))))),
          shot(w, h)))
      } else {
        box(fill: ink, inset: bezel, radius: radius-of(t, "lg"), shot(w, h))
      }
    }
    layout(size => {
      let ch = measure(block(width: size.width, align(center, caption))).height + gap
      // The widest screen that fits the width, and the height left when it is bounded.
      let w = size.width - extra-w
      if size.height < float.inf * 1pt { w = calc.min(w, (size.height - ch - extra-h) / aspect) }
      w = calc.max(0pt, w)
      stack(spacing: gap, align(center, device(w)), block(width: 100%, align(center, caption)))
    })
  })
