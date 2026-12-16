# oku-slides-render

Deck rendering with embedded Typst: the deck is exposed as JSON to the `typst/oku-slides`
library (no deck text is Typst code); one compiled document gives SVG, PNG and PDF.

## Key types

- `Renderer` (`lib.rs`): keeps a live Typst world between renders (incremental compilation).
  `render`/`set_deck` compile; `set_widgets` loads a `PackSet` (an assembly per pack, `ns/name`;
  the core has none: `new` draws "unknown slide"); `with_builtins`: `base` + `essentiel`.
  `set_language`: fallback frames' language. `set_theme`: the caller's layer (`/theme.json`: packs' `component.<ns>` defaults,
  then the theme chain), never `deck.theme`; packs fail without it. Charts are redrawn when the compiled palette changes.
- `Compiled` (`lib.rs`): `svg`/`png`/`pdf`, `page_hash(es)` (cache key), `page_looks` (`look.rs`: what pages draw, links too, no spans or tags), `layout()` (read once; page and position from each marker's location).
- `Layout` (`lib.rs`): by page, `SlidePage`, `ElementBox` (real box), `FieldBox` (editable
  field), `ItemBox` (`list-item`), `ZoneBox`/`GridBox` (free zone, grid), `TextStyle` (measured).
  `field()` emits a box per field, even empty; `fields-stack` sticks an empty field's marker to
  the next item, taking no room (`FieldBox.empty`, `side`).
- `PackWidgets` (`from_files`: id = version hash, the only trusted build): namespace, `PackKind`, `<dir>/<name>.typ` files (`widgets` or `layouts`,
  `_commun` shared) under `/packs/<id>/` and a generated `/packs/<id>/<dir>.typ` naming them
  `ns/name`; `PackSet`: packs by namespace, unique namespaces and ids (`DuplicatePack`).
  `probe_file` (`widget_probe.rs`): one file alone, by kind, gives a `FileProbe` (schema, read as a
  `WidgetSchema`, or diagnostics); `assemble_set`: a fixed probe's packs + valid files
  (category contrary to the kind dropped). `Registries` memoizes by fingerprint and `probe_key` (empty set: empty
  registry); `base_probe` (`base`), `builtin_registry` (`base` + `essentiel`) are memoized.
- `builtin_packs.rs`: `BuiltinPack` (`Base`, `Essentiel`) embeds `typst/oku-slides/packs/*`;
  `is_trusted_pack`: built-in namespace, shipped version (`versions.txt`); `is_never_blamed`: trusted
  or any `base`; `builtin_component_defaults`: each manifest's token defaults.
- Bounded errors (`error.rs`): `RenderErrorKind` has `Timeout`, `OutOfMemory`, `WorkerLost`,
  `Frame`, `Stale`, `PackDisabled`, `Protocol`; `is_bounded` (not `Frame`, `Stale`, `Protocol`): the session disables the pack.
- `wire` (`wire.rs`): `WireError`, serializable `RenderError`/`RegistryError` (no backtrace) for
  the worker pipe; `Layout` too; `Fonts::files` exposes font bytes for fingerprints and replay.
- `OkuSlidesWorld` (`world.rs`, private): virtual file system (embedded library with its JSON
  data; deck, theme, assets, packs), fonts (`Fonts`), no system font; `load-image(…, flow:)`.
- `views` (private): `resolve_views`, run by `set_deck`, clones the deck, `data` emptied, chart and
  table params given the dataset `plan_views` cut (plain values; row ids only for a waterfall `rowColors`), bound lists their items (`list_views`:
  `read_lists`, `BaseCells` read and the lists (`Renderer::lists`), kept by `set_deck`; a base read failing is pending; refused cells: one `issue-list-cell-invalid` per column in schema order, listed per resolved view in `ReadLists.refused`); a query data reads its ready result
  (`Results`, `set_results`; `with_results`), else draws a failure frame. `charts` (private): a `host("chart")`
  becomes an SVG drawn by `oku-slides-chart`, `/charts/<fingerprint>.svg` (option, resolved dataset, size, font, palette, ink, labels), at its box size (measured at compilation), never scaled, numbers grouped with a separator its font draws; `undrawn_charts` lists those that fail, with a localized reason.
- `lint` (`lint/`): `lint(deck, lists, layout, registry, thresholds, lang)`, `Finding`s in deck order, a slide's in the rule order below, each rule's own order within (the cap keeps that prefix; equal findings are kept): `underfilled`, `empty_body` (a slide whose layout declares a flow slot, whose leaf elements, read through their schema, show no text, picture or item, or heading lines only, never in a sparse layout: its `layout` choice or the schema default; skips its `underfilled`; advisory), `overflow`, `overlap`, `placeholder`,
  `title_count`: words from Fluent `lint-count-*` (number words, measures, labels, ranks such as top; digits of any script, also glued to a counter: 5つ) in the deck's language, else `lang`; `param`: a widget param drawn as a fallback, a `ParamFault` per element kind, `lint-param-*`; `placeholder` and `param` read bound lists as the render's `lists` filled them, a pending one skipped); thresholds in `LintThresholds::DEFAULT`.
- `tables` (private): guard pass before Typst (canonical form, or `null` if invalid); Typst draws the table, no Rust pass. `tints` (private): an `image` element asking a `recolor` (duotone, soft) gets a PNG recolored in Rust with the theme colors (decode limits, asset bytes untrusted), `/tints/<sha256 of asset, mode, colors>.png`, cached, dropped when unasked; piggybacks on `fit_charts` and recompiles if the palette moved. `diagnostic`: localized Typst messages; `palette`: colors.

## Extension points

- A new page output format: a method on `Compiled`. New document metadata: a Typst label (`oku-slides-*`), a `Layout` field and an entry in `Layout::layout()`.
- A new lint rule: a `FindingKind` variant, its key in `KEYS` (and its `FindingKind::severity` arm: `LintSeverity`), a module under `lint/`, its threshold in `LintThresholds`; a widget's fallback: a `ParamFault` case in `lint/params.rs`.

## Dependencies

`oku-slides-core`, `oku-slides-i18n`, `oku-slides-chart`, `typst` and its family (`typst-pdf`, `typst-svg`, `typst-render`, `typst-layout`, `typst-assets`), `image`; dev: `oku-slides-data`, `oku-slides-pdf`, `speculoos`, `insta`.
