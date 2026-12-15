# Images beyond icons (t-2188)

Part of epic t-2185. Today the `base/image` widget places an asset (`asset`, `fit`) and the only
bundled pictures are the icons. A deck that must look designed needs framed photos, shaped crops,
images in the theme's colors, and a source of pictures the agent can use without the user
supplying files.

## Decisions

### Framing, masks: pure Typst

`base/image` gains `focus_x`, `focus_y` (0 to 100, default 50), `zoom` (100 to 400, default 100)
and `mask` (`none`, `rounded`, `pill`, `circle`, `arch`).

- `crop-image(img, size, focus-x, focus-y, zoom)` in the core library (`src/effects.typ`):
  the image covers the box, grows by `zoom`, and is offset so the focal point sits as near the
  middle as the edges allow (never showing past the image), then is clipped.
- The host's `load-image` uses it only for `fit: cover` with a non-default focus or zoom. The
  default path is untouched, so existing renders stay byte-identical.
- A mask clips the picture in a block with `clip: true` and `radius`; `circle` clips the largest
  centered square. Masks need no pixel work.

### Illustrations: bundled SVG, recolored in Typst

Eleven original illustrations (growth, team, idea, launch, network, target, path, shield, cloud,
mountains, waves) ship as SVG strings in `base/widgets/_commun.typ` and are selected by a new
`illustration` choice of `base/image` (default `none`; `asset` is then ignored). Their colors are
theme color names (`@accent`, `@accent-soft`, `@ink`, `@ink-muted`, `@surface`, `@rule`) replaced
by the theme's hex values, so every illustration follows every theme. Framing and masks apply.

- Licensing: they are drawn for this project and dedicated to the public domain (CC0 1.0), so no
  third-party license is involved and no credit is owed. Open Doodles and similar CC0 sets were
  considered; they are not recolorable by token without redrawing, so none is bundled. More can
  be added the same way (follow-up task).
- Why a param and not a new widget: a widget would touch `widgets.json`, the 20 locales, the UI's
  built-in kinds and `kinds.rs`, for one more way to show a picture. The agent already knows
  `image`.
- `oku-slides-core` keeps a catalog (`illustrations.rs`: name, tags, description) that the MCP
  tool `illustrations` returns; a test checks its names equal the `image` schema's choices.

### Duotone: pixels rewritten in the render worker

Typst cannot filter an image. `recolor` (`none`, `duotone`, `soft`) is computed in Rust in
`oku-slides-render` (`tints.rs`), which runs in the bounded render worker, as charts do:

- Not in the host: the asset is untrusted bytes, and decoding is exactly the work the worker's
  limits exist for. Not in the UI: the deck must render the same from the CLI and the exports.
- The decoder runs under dimension and allocation limits (12 000 px, 512 MiB), the result is
  capped to 2400 px on its longest side and re-encoded as PNG. Vector assets and bytes that do not
  decode are drawn as they are, with a warning in the log. This is a deliberate degradation, not a
  hidden one: the slide still shows the author's image, a failed copy is remembered (one decode
  attempt per asset and mode, not one per render), and the render carries a localized warning (`Cause::RecolorFailed`, Fluent
  `diagnostic-recolor-failed`) naming the element, shown in the deck's warnings.
  A JPEG is turned upright by its EXIF orientation before the tones are mapped.
- Luminance is stretched between its 2nd and 98th percentiles, then mapped: `duotone` from `ink`
  to `accent`, `soft` from `accent` to `accent-soft`. The colors are the resolved tokens of the
  deck's theme; when they change, the copies are redone (same path as the chart palette).
- Cache: the copy is served to Typst as `/tints/<key>.png`, key = hash of the asset digest, the
  mode and the three colors. Copies no element asks for any more are dropped.
- The element gets a `tint-image` field in `/deck.json`, which `load-image` prefers to the asset.

### Photo bank: Openverse, keyless, per-call consent

Keyless photos are viable: `https://api.openverse.org/v1/images/` answers anonymous requests
(100 per minute, 1000 per day) with license, creator and landing page, and serves a fixed
thumbnail (about 600 px wide) at `/v1/images/<uuid>/thumb/` on the same host.

- MCP tools `photo_search(query, licenses)` and `photo_use(id)`. `licenses` is `free` (CC0 and
  public domain mark, the default) or `attribution` (adds CC BY). No share-alike: a duotone is an
  adaptation.
- Network access is explicit and visible: each call asks the user to confirm
  (`ConfirmAction::Download`) with a message that names `api.openverse.org` and the query. There
  is no config toggle; consent is per call.
- Guards: the only host is `api.openverse.org`; the id is validated as a UUID; redirects stay on
  https and the same host; 20 s timeout; 8 MiB cap; a generic User-Agent, nothing about the user
  or the deck. The bytes then go through `Upload::new` and `Session::attach`, so the existing
  `[paste]` bounds and type sniffing apply; the image enters the deck only when an op cites it.
- The reply carries the asset id, license, creator, a ready-made `credit` line and the landing
  URL. `base/image` has a `credit` plain param (editable) drawn as a small caption under the
  image; the prompts tell the agent to always pass it for a CC BY photo. License and author are
  thus recorded in the deck, next to the asset.
- Known limit: photos are the 600 px proxy thumbnails, fine for a card or a half slide, soft
  full-bleed. Follow-up: full-resolution download from allow-listed provider hosts.

### Agent, UI, docs

The widget inspector already edits choices, numbers and plain text, so the new params need no new
UI. There is no general settings screen to extend. The prompts (`widgets.md`, `design.md`) teach:
an icon for a small symbol, an illustration for an abstract idea, a photo only when the subject
is concrete and the license is known; `recolor` to make mixed photos match the theme.

## Testing

Typst: golden images for crop, masks, illustrations in two themes. Render: `tints` unit tests
(tones, bounds, cache key, stale copies). Core: catalog parity. MCP: tools against a fake source,
consent refusal, bad id, oversize body, wrong host redirect.
