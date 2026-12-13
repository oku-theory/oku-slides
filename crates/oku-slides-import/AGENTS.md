# crates/oku-slides-import — agent rules

Read `ARCHITECTURE.md` first for what this code is. This file is how to work on it.

## Invariants

- Keep the retrofit projector deterministic (no randomness, no clock, ids s plus slide number and slide-rank) and bounded: at most MAX_SLIDE_ITEMS items per slide, the rest reported as ItemsDropped. (plan:2026-10-10-import-pptx-lot2, t-817)
- Emit a text color token only if it reaches WCAG contrast 3:1 on its actual background, otherwise emit none. (plan:2026-10-10-import-pptx-lot2)
- Never project an imported color onto `accent-on-dark`, neither as the nearest token nor as an accent slot. (t-2142)
- Use Decor::skips as the single predicate for omitting decor items in both projection and coverage. (plan:2026-10-10-import-pptx-lot2)
- Never put a shape without text into a flow slot; place it as a free element. (plan:2026-10-10-import-pptx-lot2)
- Never copy a layout's example text into imported slides; reuse only the profile's layout and params. (plan:2026-10-10-import-pptx-lot2, plan:2026-10-19-packs-lot3-essentiel)
- Keep imported links only when they start with http, https or mailto, ignoring case. (plan:2026-10-10-import-pptx-lot2)
- Cut groups and AlternateContent at MAX_NESTING, SmartArt node trees at MAX_NODES and MAX_NODE_DEPTH, and never follow a SmartArt inside a SmartArt drawing. (plan:2026-10-09-import-pptx-lot1, t-722)
- Use attr_r only for relationship-namespace attributes; the other attr_ helpers read only attributes without namespace. (plan:2026-10-09-import-pptx-lot1)
- Propagate TooLarge from any part, linked parts included, as fatal via cx.fail, never as a warning; count decompressed bytes even when a read fails, and after a first TooLarge fail every read without decompressing. (spec:2026-10-09-import-pptx-design, plan:2026-10-09-import-pptx-lot1)
- Choose the AlternateContent branch before reading and never parse the discarded one, so it consumes no id or asset. (plan:2026-10-09-import-pptx-lot1)
- Pass every string taken from the file through collect::clip before putting it in a warning or error. (plan:2026-10-09-import-pptx-lot1)
- Lift inline data with the target's ChartLabels, the user's language at import: default column names are stored data; report what lifting changed as DataAdjusted with its Fluent key, never as English text. (t-1690)
- Store Frame in absolute source points with group transforms applied, always finite and bounded. (plan:2026-10-09-import-pptx-lot1)
- Keep fs_type and subset on embedded fonts so later lots never embed preview-only or partial fonts. (plan:2026-10-09-import-pptx-lot1)
- Resolve PPTX text style inheritance only in the single cascade function, and hi-fi line metrics only in GenCtx::line_metrics, never ad hoc. (spec:2026-10-09-import-pptx-design, t-863)
- Clamp numeric text and fill values to their OOXML schema range and custGeom values to MAX_PATH_SPAN, listed with dropped color modifiers in bounds::clamped to warn Approximated; parse a shared theme once. (t-755, t-892, t-757)
- Type every asset with media::sniff, refuse a raster whose header is unreadable or above max_image_pixels, and pass every SVG through svg::sanitize (literal internal entities only). (t-752, t-892, t-730)
- Mark regions suspect only for a measured limit of the witness that rendered the reference, rank them last and never let one flag a slide. (t-692, t-905)

## Pitfalls

- Emit only color names that exist in the target theme, since Typst panics on an unknown one, and no color in chart options, where the theme palette decides. (plan:2026-10-10-import-pptx-lot2)
- Emit chart options already in canonical form, because the core checks host params but does not canonicalize, and cut dataset rows to what one data holds (row_budget: MAX_ROWS, MAX_OVERLAY cells), then to the deck bounds left (DeckBudget; none left or past MAX_DATA: no view param), each with ChartTruncated. (plan:2026-10-10-import-pptx-lot2, t-817, plan:2026-11-21-data-entities-phase1)
- Give every emitted frame sides of at least 1 pt (the core rejects zero) and emit images only in formats Typst draws (png, jpeg, gif, webp, svg), reporting UnsupportedImage for others. (plan:2026-10-10-import-pptx-lot2)
- Keep retrofit snap in sync with snapRect in ui/src/grid.ts; the Rust tests are its only oracle. (plan:2026-10-10-import-pptx-lot2)
- Reject XML deeper than MAX_XML_DEPTH or above MAX_XML_ATTRIBUTES per element as Unreadable before roxmltree. (spec:2026-10-09-import-pptx-design, t-754)
- Identify SmartArt shapes by their modelId, because PowerPoint writes cNvPr id 0 on all of them. (plan:2026-10-09-import-pptx-lot1)
- Apply a table part's outer borders at its own region edges; read merged cells' right, bottom, lastCol and lastRow at the merge end. (plan:2026-10-09-import-pptx-lot1, t-725)
- Bound the sum of per-face font copies by max_total_bytes, since many faces can share one large part. (plan:2026-10-09-import-pptx-lot1)
- Read the alignment before a generated place(top + left, …), which imposes left on what it places. (t-909)

## Testing

- In end-to-end import tests, apply plan ops with apply_all and assert validate reports no Issue. (plan:2026-10-10-import-pptx-lot2)
- Never change expected values of color_modifiers_match_powerpoint; a gap above 1 means a conversion bug. (plan:2026-10-09-import-pptx-lot1)
- When a reviewed import snapshot is wrong, fix the code, never the snapshot. (plan:2026-10-09-import-pptx-lot1)

## Settled decisions

- Map source colors to target theme tokens or drop them; the retrofit never emits raw hex colors or token overrides; the hi-fi import writes its generated tokens into deck.tokens on the Neutre theme. (spec:2026-10-09-import-pptx-design, plan:2026-10-22-packs-lot4-themes)
- Fit an overflowing flow by the grid, else a smaller theme size, else report Overflow, never splitting; the import_retrofit render test checks retrofit/measure. (t-816)
- Fail only on unreadable package, non-presentation, protection, no master, limit or a hi-fi plan the core refuses (a bug); report every other loss. (spec:2026-10-09-import-pptx-design, t-1117)
- Do not flat re-export retrofit or hifi from the import lib.rs. (plan:2026-10-10-import-pptx-lot2)
- Read a profile's fit from its declared hints and its slot from the layout schema, never from names. (plan:2026-10-10-import-pptx-lot2, plan:2026-10-19-packs-lot3-essentiel)
- Break profile score ties by target pack order, then manifest order, so the choice stays deterministic. (plan:2026-10-10-import-pptx-lot2, plan:2026-10-19-packs-lot3-essentiel)
- Only the first source title slide fills deck title and subtitle, keeping a title profile when its other content is text (moved to notes); later ones become chapters. (plan:2026-10-10-import-pptx-lot2, t-817)
- Report a group fallback, and thus a WidgetRequest, only when the fallback actually loses something. (plan:2026-10-10-import-pptx-lot2)
- Read colors, fills and lines unresolved and bounded; resolve them with the color context of the displaying part. (plan:2026-10-09-import-pptx-lot1)
- Read multi-level chart categories from their leaf level and warn Approximated for the outer levels. (t-755)
- Keep a conservative Default on ReadLimits so adding a limit later does not break callers. (plan:2026-10-09-import-pptx-lot1)
- In retrofit, never modify the target layout packs; agent-created widgets follow the deck-mode rule. (spec:2026-10-09-import-pptx-design, plan:2026-10-19-packs-lot3-essentiel)
- Always apply a deterministic retrofit fallback that never blocks and leaves the deck complete and renderable. (spec:2026-10-09-import-pptx-design)
