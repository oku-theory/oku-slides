// Image: a deck asset (loaded by the host) or a bundled illustration drawn in the theme's colors,
// in the flow at its proportions or filling its frame. It can be cropped around a focal point
// and zoomed (`focus_x`, `focus_y`, `zoom`, for `fit: cover`), clipped to a shape (`mask`), and
// a photo recolored in the theme's colors (`recolor`: the host rewrites the pixels before the
// render, see `oku-slides-render`'s `tints`). `credit` is the attribution line a photo's license
// asks for, shown under the image.

#import "/oku-slides/lib.typ": widget, field, fields-stack, color-of, size-of, space-of, radius-of, crop-image, params as p
#import "_commun.typ": placeholder, illustration-svg, _illustrations

#let widget = widget("image", grow: true,
  params: (
    asset: p.asset(),
    fit: p.choice("cover", "contain", "stretch"),
    illustration: p.choice("none", .._illustrations.keys()),
    focus_x: p.number(default: 50, min: 0, max: 100),
    focus_y: p.number(default: 50, min: 0, max: 100),
    zoom: p.number(default: 100, min: 100, max: 400),
    mask: p.choice("none", "rounded", "pill", "circle", "arch"),
    recolor: p.choice("none", "duotone", "soft"),
    credit: p.plain(),
  ),
  (args, ctx) => {
    let t = ctx.tokens
    let given(v, default) = if v == none { default } else { v }
    let (fx, fy, zoom) = (given(args.focus_x, 50), given(args.focus_y, 50), given(args.zoom, 100))
    let mask = given(args.mask, "none")
    // A circle fills a square: the picture then fills it too, whatever the flow's proportions.
    let flow = not ctx.framed and mask != "circle"
    let drawn = if args.illustration != none and args.illustration in _illustrations {
      let svg = illustration-svg(t, args.illustration)
      let img(..a) = image(bytes(svg), format: "svg", ..a)
      layout(size => {
        // A flow draws the 4:3 canvas at its proportions, within the height left.
        let area = if flow { (width: size.width, height: calc.min(size.width * 3 / 4, size.height)) } else { size }
        if args.fit == "cover" { crop-image(img, area, focus-x: fx, focus-y: fy, zoom: zoom) }
        else { box(width: area.width, height: area.height, img(width: area.width, height: area.height, fit: args.fit)) }
      })
    } else if ctx.load != none {
      (ctx.load)(asset: args.asset, fit: args.fit, flow: flow, focus: (fx, fy), zoom: zoom)
    } else { placeholder(t, "image : " + if args.asset == none { "?" } else { args.asset }) }
    // The shape clips the picture; 999pt rounds a corner as far as the box allows.
    let clipped(radius) = block(width: 100%, height: if flow { auto } else { 100% }, clip: true, radius: radius, drawn)
    let picture = if mask == "rounded" { clipped(radius-of(t, "lg")) }
      else if mask == "pill" { clipped(999pt) }
      else if mask == "arch" { clipped((top-left: 999pt, top-right: 999pt)) }
      else if mask == "circle" {
        layout(size => {
          let side = calc.min(size.width, size.height)
          align(center + horizon, block(width: side, height: side, clip: true, radius: side / 2, drawn))
        })
      } else { drawn }
    let style = (size: size-of(t, "caption"), fill: color-of(t, "ink-muted"))
    let credit = field(ctx, "credit", if args.credit != none and args.credit != "" { align(right, text(..style, args.credit)) }, style: style)
    if args.credit == none or args.credit == "" { picture }
    else if flow { fields-stack(spacing: space-of(t, "sm"), picture, credit) }
    else { grid(columns: 1fr, rows: (1fr, auto), row-gutter: space-of(t, "sm"), picture, credit) }
  })
