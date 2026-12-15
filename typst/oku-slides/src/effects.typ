// Effects drawn around a block: a smooth shadow or glow.
//
// Typst has no blur: the shadow is translucent copies of the body's shape, each
// grown by a smaller outset, so their opacity adds up toward the body's edge.
// Squared spacing packs the layers near the edge, a soft falloff with no
// visible band.

#import "tokens.typ": color-of

// At most this many layers; a short blur takes one per point.
#let _shadow-max-steps = 24

// `body` with a soft shadow under it. The body keeps its own size in the flow:
// the shadow overflows it, like a drawn element, and shows through a
// translucent body. `color` is a color or a color token name (`ink` by
// default); `blur` is how far it fades out, `spread` how far it grows before
// fading (negative shrinks it), `dx`/`dy` its offset, `radius` the body's
// corner radius, `opacity` the shadow's opacity at the body's edge. A glow is
// a shadow with no offset in the accent color.
#let soft-shadow(
  t,
  body,
  color: "ink",
  blur: 16pt,
  spread: 0pt,
  dx: 0pt,
  dy: 6pt,
  radius: 0pt,
  opacity: 18%,
) = layout(size => {
  let s = measure(body, width: size.width, height: size.height)
  let c = color-of(t, color)
  let steps = calc.clamp(int(calc.round(blur / 1pt)), 1, _shadow-max-steps)
  // Each layer's alpha, so that `steps` stacked layers reach `opacity`.
  let alpha = 100% - 100% * calc.pow(1 - opacity / 100%, 1 / steps)
  block(width: s.width, height: s.height, breakable: false, {
    for i in range(steps) {
      let o = spread + blur * calc.pow(1 - (i + 0.5) / steps, 2)
      place(top + left, dx: dx, dy: dy, rect(
        width: s.width,
        height: s.height,
        radius: radius + o,
        outset: o,
        fill: c.transparentize(100% - alpha),
        stroke: none,
      ))
    }
    place(top + left, body)
  })
})

// An image drawn to fill `size` (a dictionary with `width` and `height`), cropped around a focal
// point and zoomed. `img` is a function `(..args) => image(…, ..args)`. The image first covers
// the size (as `fit: "cover"` does), then grows by `zoom` percent (100 to 400), then is placed so
// that the focal point (`focus-x`, `focus-y`, percent of its width and height, 0 to 100) lies as
// near the middle of the size as the edges allow: the crop never shows past the image. Call in a
// context (a `layout` callback).
#let crop-image(img, size, focus-x: 50, focus-y: 50, zoom: 100) = {
  let nat = measure(img())
  let k = calc.max(size.width / nat.width, size.height / nat.height) * calc.clamp(zoom, 100, 400) / 100
  let (w, h) = (nat.width * k, nat.height * k)
  let dx = calc.min(calc.max(size.width / 2 - w * calc.clamp(focus-x, 0, 100) / 100, size.width - w), 0pt)
  let dy = calc.min(calc.max(size.height / 2 - h * calc.clamp(focus-y, 0, 100) / 100, size.height - h), 0pt)
  box(width: size.width, height: size.height, clip: true, place(top + left, dx: dx, dy: dy, img(width: w, height: h)))
}
