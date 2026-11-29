# Waterfall colors (t-1840)

Choose the color of a waterfall's rises, falls and totals, and of each bar.

## Decisions

- Colors live in the chart option, keyed by row id, never in the deck data: a table over the
  same data shows no color column. (User choice, 2026-11-29.)
- Shape: a top-level option field, sibling of `series`, so a merge patch (RFC 7396) merges it
  key by key and `null` deletes one key; a `series` patch never touches it:
  `waterfall: Option<WaterfallStyle { colors: Option<WaterfallColors { increase?, decrease?,
  total? }>, row_colors: BTreeMap<row id, String> }>` (camelCase `rowColors`; both structs
  `deny_unknown_fields`, every `Option` `skip_serializing_if = "Option::is_none"`, the map
  `default` + `skip_serializing_if = "BTreeMap::is_empty"`; an empty `colors {}` or `waterfall
  {}` round-trips as given, pinned by a test). Map values are `String`: a `null` entry inside a
  whole-option write is a deserialization error; inside a patch it deletes the key.
  Doc comments feed the MCP JSON schema. Present on any other chart kind → error
  `chart-waterfall-colors-only` (checked in `check_colors`, before `waterfall()`); its Fluent
  text tells the caller to send `"waterfall": null` with a series type change (a `series`
  patch replaces the array, only `convert` drops the field), pinned by a test.
- `colors` overrides the palette defaults: total = palette 0, decrease = palette 1,
  increase = palette 2, as today. "Category" in this plan means rise, fall or total.
- `rowColors` colors one bar and wins over its category, total rows included; flipping a row's
  Total box keeps its color. Keys pass `oku_slides_data::valid_id` (1 to `MAX_ID_CHARS` = 64
  chars of `[A-Za-z0-9_-]`); at most `oku_slides_data::limits::MAX_ROWS` entries (the dataset
  bound, not the table renderer's `MAX_TABLE_ROWS`), checked before the per-key scan. The map
  is deserialized before that check, so step 1 finds the option byte bound on each entry path
  (agent write, MCP patch, session option write), writes its number here, and adds one test per
  path refusing an over-bound write; a path without one gets the cap there. As found: the
  agent's writes go through the tool server, now bounded by `oku_slides_mcp::MAX_TOOL_REQUEST_BYTES`
  = 4 MiB (the SDK default, made explicit; regression `issue_1841_tool_request_body_cap`);
  the session's option writes over HTTP and in the app go through `MAX_APPLY_BYTES` = 8 MiB
  (`serve.rs` `APPLY_ROUTES`, `commands.rs` `read_capped`), already tested at and over the cap
  in `request_cap_tests` and `commands_tests`.
- A bar is classified as charts-rs does: total, else `engine_f32(value) >= 0.0` rises, else
  falls (NaN falls, the cast saturates to ±inf). `render.rs`'s `engine_f32` and `bar_gap.rs`'s
  identical `as_f32_lossy` merge into one `pub(crate) engine_f32` (one `#[expect]`) in a new
  `num.rs`, as `crates/AGENTS.md` asks of crates below core; `bar_gap` calls it,
  `as_f32_lossy` is deleted. `bar_gap.rs:181` `as_f32` and `header.rs:171` (count casts) keep
  theirs. The total role never depends on the value (a negative, NaN or unparsable total is
  still total, tested in fills and canary).
- Data row `i` is `dataset.ids.get(i + 1)` (`ids[0]` is the header). As built, `model.rs`'s
  `waterfall()` reads the ids from `option.dataset` (no `Table.ids` field), so
  `normalize` resolves row colors; empty or short `ids` color the uncovered rows nothing,
  tested in `normalize`. Inline data is re-minted by `canonicalize` (`canonical.rs:111`), so a
  whole-option write with inline data and `rowColors` colors nothing and does not error
  (tested); `widgets.json` tells the agent to take the row ids from `data_read`.
- Deviation found by the id audit: the render's `views.rs` cleared `dataset.ids` before
  drawing, so no row color could resolve. It now keeps them for an option whose
  `waterfall.rowColors` is a non-empty object, and still drops them for every other view;
  the resolved header id is empty, so `ids.rs` `validate_ids` accepts an empty header id
  (row ids stay non-empty, aligned and unique).
- The `widgets.json` text change ships a new base version: `versions.txt` gains a line, the
  manifest `parent` moves to `9e65a580…`, and `fixtures/packs/base-9e65a580/` (HEAD's base)
  replaces `base-55c2f60c/` as the previous-base fixture of the session tests. The model keeps one bar
  per data row (empty step = 0); `waterfall_colors.rs` documents and tests it (ragged dataset,
  empty category, empty or unparsable value: as many fills as bar rects). Palette lookups use
  `.get(n)`, never indexing.
- As built, step 1's API differs from the sketch: per-kind colors are a `KindColors<T>`
  (`increase`, `decrease`, `total`) rather than role arrays; `waterfall_fills(option, dataset,
  theme) -> Result<Option<WaterfallFills>>` (`None` off waterfall) and
  `effective_palette(option, theme)` are exported with `Fill`, `KindColors`, `WaterfallFills`
  and `colors_rows` (the predicate `views.rs` uses to keep row ids); `WaterfallStyle` and
  `WaterfallColors` stay reachable through `ChartOption`. `check_style` checks the first
  series only, as `normalize` picks the chart kind from it. `check_hex` lives in `color.rs`.
  The AGENTS.md `bar_gap` pitfall stays where it is.
- Colors are `#rgb` or `#rrggbb` ASCII hex: the `is_hex` closure inside `check_colors`
  (`model.rs:276`) is removed for one strict `pub fn hex_color(&str) -> Option<String>` (byte
  length 4 or 7 via `as_bytes`, no slicing, no trim; lowercase `#rrggbb`; idempotent). It
  replaces the session's `pub(crate) hex_color(&Value)` in the same step-1 commit, so every
  commit builds: the `data_edit.rs:15` import goes, `data_edit.rs:151` and `data_panel.rs:491`
  call `as_str().map(str::trim).and_then(hex_color)`, `data_panel.rs:438`'s
  `.and_then(hex_color)` gets the same adapter; `hex_color_normalizes_or_refuses` and its
  import (`data_panel_tests.rs:7`, table at :21-35) are deleted, the bad forms being covered by
  the chart's tests, and the session edit tests gain a trimmed `" #1F4E79 "` and a non-string
  (`3`) case. `oku_slides_core::is_hex_color`
  is not reused (it accepts alpha; core depends on chart, not the reverse); each function's doc
  names the other and the difference.
- Only colors the user set reach the SVG pass, normalized by `hex_color` where they are read.
  Category defaults go to charts-rs's own `increase_color`/`decrease_color`/`total_color` as
  today (the theme palette already holds no alpha form: `chart_palette` filters it), so a theme
  can't break a deck. `#ABC` renders as `#aabbcc`.
- Errors (`Inconsistent`, Fluent, 20 locales): `chart-bad-color` (exists, reused; its
  `$color` arg becomes a bounded echo: `s.chars().take(16)`, never a byte slice, control and
  bidi chars replaced by `?`, `…` when cut), new `chart-waterfall-colors-only`,
  `chart-bad-row-id`, `chart-too-many-row-colors`, session `session-row-color-unknown-row`
  (none carries attacker text). The SVG pass's own failure is a new
  `ChartInner::SvgShape { what: &'static str }` → the existing `ChartErrorKind::Render`,
  localized `chart-render`; `BarLayout` (in `error.rs`) stays for count mismatches;
  `svg_rects.rs` says why two errors.
- Stale ids, the one exception to "no silent fallback", written as a chart `AGENTS.md` Settled
  decision in step 1 (t-1840): an id the dataset lacks colors nothing at render, because a
  deleted row has no bar and refusing would break `table_convert::restored_chart` (it would
  silently fall back to bars). The same line records which operations keep dataset ids
  (audited in step 1: sort, undo, table round trip, element/slide duplicate, copy-paste,
  re-import, and charts bound to a derived/query dataset) and accepts the loss for those that
  re-mint them; if a derived dataset re-mints ids on each evaluation, the session offers no
  color column for charts bound to it (tested). Stale keys are kept (a delete then undo gets its
  color back) and pruned only when a pick would push the map past `MAX_ROWS`: that pick then
  deletes the keys absent from the full `dataset.ids` in the same patch (tested; the race with
  a peer's fresh row is accepted at that size). An empty `ids` list colors no row and the pane
  offers no color column then.
- Converting to another chart kind drops `waterfall` (`convert.rs` builds a fresh option and
  copies only title/data/columns/legend; tested). The chart → table → chart round trip keeps it
  (tested).
- Model / render split. `normalize` has no theme, so `ChartKind::Waterfall` carries only the
  set colors: `set: WaterfallColorsSet { roles: [Option<String>; 3], rows: Vec<Option<String>>
  }` (normalized, resolved from row ids, `pub(crate)`). One pure function
  `waterfall_fills(option, dataset, palette) -> Result<WaterfallFills>` in
  `waterfall_colors.rs` adds the defaults (`roles: [Fill; 3]`, `rows: Vec<Fill>`, `Fill {
  auto: Option<String>, set: Option<String> }`; `auto` is `None` when the palette has no color
  for that role and the engine keeps its default; it errs only on a bad option, never on a
  short palette). The effective palette (non-empty option palette, else theme palette, as
  `render.rs::palette` does today; `palette: []` falls back, tested) is one `pub fn
  effective_palette`, which `render.rs::palette` becomes. `render.rs::waterfall` sets
  `total_color`/`decrease_color`/`increase_color` from `roles[i].set.or(auto)` (role colors go
  to the engine, never through `bar_fill`; a role-only render test checks the fills). Public: only
  `WaterfallStyle`, `WaterfallColors`, `hex_color`, `effective_palette`, `waterfall_fills`,
  `WaterfallFills`, `Fill` (explicit re-exports + doc TOC); `svg_rects`, `bar_fill` stay private.
- Rendering. Only when a present row has a set color does `bar_fill.rs` run, on the raw
  `chart.svg()` output, before `localize_svg` and the header `append`. charts-rs 1.1 tags each
  waterfall bar `<rect>` with `data-total="true|false"` and attribute-escapes the
  `data-category`/`data-value` text; the role comes from the model, not the attribute. The rect
  scanner of `bar_gap.rs` moves to private `svg_rects.rs` (marker parameter, matches only inside
  a `<rect ` tag, one forward pass building one output `String`, a missing attribute →
  `SvgShape`). `bar_fill` `ensure!`s the count (`BarLayout`), then sets `fill` and `stroke`
  (stroke = the same fill, as charts-rs draws it) of each colored bar. Bar rects carry
  `data-series`, waterfall rects don't, so `bar_gap` and `bar_fill` never touch one rect.
  Every SVG comes from `ChartsRsRenderer` (export embeds it), so editor and export agree.
- Session reads: `waterfall_edit.rs` parses `target.value` into `ChartOption` and computes the
  swatches and `row_colors` from the pane's dataset and `appearance.chart_palette` through
  `effective_palette`; `chart_grid` receives them precomputed (no reparse inside); on a parse
  error the session omits them and logs at debug (the deck's issues report the bad option).
- Session edits: `data_edit.rs` still computes each `DataEdit`'s ops, one undo step, behind
  `self.ensure_editable()`; `waterfall_edit.rs` only supplies helpers (swatches, mapping,
  pruning). A pick patches only `waterfall` keys; concurrent picks on different rows merge. An
  edit that changes nothing (clearing an uncolored row or role) emits no op and no undo step,
  and never creates a `waterfall` field; clearing the last key patches `"waterfall": null`, so
  no empty `waterfall`/`colors` is left (tested).
- Swatch names Positives/Negatives/Totals: session Fluent keys
  (`session-chart-waterfall-increase/decrease/total`); no `ChartLabels` change.
- The pane's `row_colors` has one entry per shown row (`PANE_ROWS` cap). A query view (the
  pane's `query` is `Some`) shows no grid, so the session omits `row_colors` there. A series
  `itemStyle.color` on a waterfall stays ignored, as today.
- UI popover: reuse `ContextMenu` (portal, kept in the window, focus in, Escape/Tab/pointer
  outside close, focus back, keys stopped before the app's Escape action), opened with
  `x = rect.left`, `y = rect.bottom`, `above = false` from the trigger and `label` =
  `ui-chart-row-color-of`. `ColorPalette` has `variant: "inline" | "menu"`: inline buttons
  carry `aria-pressed`; menu entries are `role="menuitem"` with `aria-current="true"` on the
  current color. `ColorPalette` never closes anything; `RowColorCell` wraps `onPick` as pick →
  `onRowColor` → close (`ContextMenu` gives the focus back). The trigger's `onPointerDown`
  stops propagation so a second click closes the menu. The menu closes on a scroll of the grid
  container and on window `resize` (it is placed once). Focus lands on the first entry.
- Wire colors: a new strict zod `HexColor` (`^#[0-9a-f]{6}$`, no `/i`: Rust sends lowercase
  `#rrggbb`) for both `color` and `auto` (the session normalizes palette entries through
  `hex_color`, `data_panel.rs:491`); `#ABC` refused (tested). `row_colors` `.max(99)`
  (`PANE_ROWS`), as `row_ids` (bound it too if not already).
- Catalog v8: the catalog rule versions every shape change, additive included (step 2 cites
  the rule it follows); a versioned wire change, not an architectural decision: no ADR.

## Steps

1. **Chart (t-1841)** — three commits, each passing `just check`: (a) `hex_color` and the
   session caller migration; (b) `svg_rects.rs` extracted from `bar_gap.rs` and `num.rs`
   (`bar_gap_tests` green here); (c) the feature. `SvgShape` gets arms in both
   `ChartErrorKind` matches (`error.rs:51`, `:66`). `option.rs` `waterfall` field and structs;
   `Table.ids`; `effective_palette`; validation, the
   bounded `chart-bad-color` echo and the 3 new keys in 20 `chart.ftl`; `SvgShape`;
   `waterfall_colors.rs`; `svg_rects.rs`, `bar_fill.rs`; id-preservation audit; ARCHITECTURE.md
   (45/50: one "SVG post-passes" line for `svg_rects`/`bar_gap`/`bar_fill`, one for
   `waterfall_colors`); AGENTS.md: the stale-id and id-preservation Settled decision, the
   `bar_gap` MARGIN/SLOT_GAP pitfall moved to `svg_rects`, a pitfall "recheck `data-total`,
   stroke = fill, no `fill-opacity` and the classification when bumping charts-rs (the canary
   test fails first)"; `typst/oku-slides/packs/base/widgets.json` `base/chart` "use" text names
   `waterfall.colors`/`rowColors` and says to take row ids from a read of the chart (read
   `typst/oku-slides/AGENTS.md` first; update any test pinning it). `just agents-lint` passes.
   Tests (speculoos, sibling `_tests.rs`, rstest tables):
   - colors: `#abc`, `#AABBCC` ok and normalized, `hex_color` idempotent; `#rrggbbaa`,
     `rgb()`, no `#`, empty, `#ggg`, `#é1`, `#ééé`, `#🎨`, `" #abc "` refused on key + fr; a
     1 MB value, one with U+202E, and 15 ASCII chars then `é🎨` (char boundary at byte 16):
     bounded echo, no panic, no control/bidi char; bad row id; `MAX_ROWS`
     entries pass and `MAX_ROWS + 1` fails before the key scan; 101 colors on a 200-row
     dataset pass; `waterfall` on a bar chart refused; `{"colors":{"incr":…}}` refused; a
     `null` map value refused in a whole option.
   - fills: own vs auto per role, total row, zero step, `-1e-50`, `1e39`, NaN, ±inf, negative
     step, row color over total, partial `colors`, palette of 0/1/2 colors (`auto: None`),
     sorted/inserted row keeps its color, unknown id and empty `ids` color nothing, ragged
     dataset and unparsable cell (fills count = bar count).
   - render: canary — distinct role colors, no row colors, values `[5, 0, -1e-50, 1e39, -3,
     total, negative total]`: read straight from the raw SVG (not via `svg_rects`), every
     rect's literal `data-total="true|false"` and `fill` equal what `waterfall_fills` predicts,
     its `stroke` equals its `fill`, and no rect has `fill-opacity`/`stroke-opacity`; the same
     fixture with a color on every row, through `bar_fill`; role colors only (no row colors)
     reach the engine; no post-pass without row colors; with row colors and a
     title/header, exact fill and stroke of every bar; `#ABC` → `#aabbcc`; a hostile color
     (`#fff" onload="x`) fed straight to `bar_fill` errors; count mismatch → `BarLayout`;
     missing `fill` → `SvgShape`; zero and one row; categories `"><rect data-total="1"
     fill="#000"` and one with `"` untouched and escaped; `bar_gap_tests` still green.
   - schema lists `waterfall`; patch `{waterfall:{rowColors:{r1:null}}}` deletes one key and
     keeps the others; a `series` patch keeps `waterfall`; canonical form of an existing chart
     unchanged; empty `{}` forms pinned; convert drops `waterfall`; `table_convert` round trip
     keeps it; locale completeness (`every_locale_has_exactly_the_reference_keys`).
   - regressions, each declared in `crates/oku-slides-chart/tests/regressions/main.rs`:
     `issue_1840_waterfall_colors.rs` (a color follows its id across a sort; a deleted id
     colors nothing) and `issue_1840_hostile_waterfall_color.rs` (end to end, after
     `issue_1203_non_ascii_color.rs`, including the rendered fr error for the 1 MB and U+202E
     inputs).
2. **A2UI + catalog (t-1842)** — `SeriesSwatch.auto: Option<String>` and the
   `ComponentKind::ChartData` variant field (`component.rs:339`) `row_colors:
   Option<Vec<RowColor { row, color: Option<String>, auto: Option<String> }>>` (all
   `skip_serializing_if`, `Debug`, doc comments); catalog v8 in `message.rs`, `catalog.tsx` and
   the zod schemas of `dataComponents.tsx` (`.strict()` objects, `color`/`auto` `.optional()`,
   `HexColor` for both, `row_colors` `.max(99)`, row id `z.string().min(1).max(64)
   .regex(/^[A-Za-z0-9_-]+$/)`, a `superRefine` with `Set`s: ids unique and each in
   `row_ids`), same commit; update every hit of `git grep -l
   'SeriesSwatch\|ChartData\|catalog:v7'` (including `message_tests.rs`,
   `ui/e2e/150-data-panel.cjs`, `playbook/host_entries.rs` plus a waterfall example); regenerate `playbook.json` and `agent-surfaces.json` with
   `OKU_UPDATE_FIXTURES=1`, and the session snapshots: run the tests without update first,
   then `INSTA_UPDATE=always cargo nextest run -p oku-slides-a2ui -p oku-slides-session`, and
   `git diff` on the `.snap`/fixture files must show no removed line besides `catalog:v7`;
   `git grep catalog:v7` outside docs is empty; CATALOG_ID equality test;
   `catalog.schemas.render.test.tsx` cases (duplicate row, bad hex, alpha `color`, `#ABC`
   `color`/`auto`, row outside `row_ids`, `__proto__` row, 65-char id, 100 entries); a2ui
   ARCHITECTURE.md (50/50: fold; `just agents-lint`). TS consumers checked:
   `ui/src/chart/DataPick.tsx`, `ui/src/table/TablePanel.tsx`, `ui/src/DataSheet.tsx`.
   Commit `feat(ui)!`.
   *As built:* the TS side has no `HexColor`; both fields use the existing `Hex` of
   `a2ui/schemas.ts`, which accepts `#abc`, `#abcd` and alpha forms (the Rust session only emits
   `#rrggbb`), so those cases are tested as accepted. `ChartDataView` does not take `row_colors`
   yet (step 4); `ui/e2e/150-data-panel.cjs` needed no change (it reads `source` only). `row_ids` stays the shared
   unbounded `Ids`: the session sends at most `PANE_ROWS` (99), `MAX_ROW_COLORS` in TS. Rust does
   not check `row_colors`; step 3 must send unique rows drawn from `row_ids`, and test it.
3. **Session (t-1843)** — new module `waterfall_edit.rs` (`data_panel.rs` must not grow):
   swatches Positives/Negatives/Totals from `waterfall_fills`; `chart_grid` takes the
   precomputed swatches and `row_colors` (every `git grep 'chart_grid('` hit: `data_panel.rs:157`,
   `data_panel_tests.rs:41/53/64/73/97`, `agent/forms_tests.rs:706`); the `color` edit on a
   waterfall patches `waterfall.colors`, never `itemStyle.color`;
   new `DataEdit::RowColor { row, color: Option<String> }` patching `waterfall.rowColors`,
   refusing an unknown row (`session-row-color-unknown-row`, no row arg), pruning only past
   the cap; any JSON schema or fixture generated from `DataEdit` (`git grep DataEdit --
   '*.json' src-tauri`) updated; undo label
   `session-undo-chart-row-color`; swatch name keys; all in 20 locales; a
   `request_class_tests.rs` case for `row_color`; session ARCHITECTURE.md (50/50: fold
   `waterfall_edit.rs` into the data pane line; `just agents-lint`) in the same commit.
   Tests (errors on key + fr): mapping per swatch, other chart kinds unchanged, `itemStyle`
   untouched, row color set/clear/unknown/bad color/non-waterfall, whitespace-trimmed color,
   undo/redo, `row_colors` absent off waterfall, on a query view and on a chart bound to a
   re-minting derived dataset, `auto` vs set, clearing an uncolored row or role is no op and no
   undo step, an unrelated edit leaves a chart without `waterfall` byte-identical, clearing the
   last key leaves no `waterfall`, a color on row 150 of a 200-row chart survives a pick on row
   1, a pick at the cap (map seeded directly with `MAX_ROWS` keys, stale ones included) prunes
   the stale keys and the key count is asserted, empty `ids` never prunes, flipping Total
   keeps the color in the option and `row_colors`, a hostile unknown row id (U+202E, 64 chars)
   error carries no id (key + fr).
   Regression `crates/oku-slides-session/tests/regressions/issue_1840_row_color_survives_sort.rs`
   (declared in its `main.rs`): sort keeps the color; delete then undo: `row_colors` holds the
   original id with its color; delete then redo of the color shows the stale key kept.
   *As built:* `swatches` and `cell_text` moved from `data_panel.rs` into `waterfall_edit.rs`, and
   `chart_grid` takes one `PaneColors { series, row_colors, palette }` (clippy allows 6
   arguments), built by `PaneColors::new(option, dataset, palette, names, over_query)`. `color` on
   a waterfall with an index past 2 is refused (`WaterfallKindUnknown`, key `session-waterfall-kind-unknown`
   in the 20 locales, no id or index in the text); only an edit that changes nothing is a no-op (no undo
   step; `kind_patch` returns `Result<Option<_>>`). `row_color` also refuses an id that fails `valid_id`
   (`RowColorUnknownRow`). `row_colors` is also `None` when the dataset's ids are missing, repeated, refused by
   the UI or do not cover the fills (logged at `warn!`; an empty `ids` stays silent). A waterfall
   option that fails to parse or normalize logs its error at `warn!` and leaves the pane without
   swatches or row colors; the chart refuses such an option at apply, so that branch is tested
   on `PaneColors::new` directly, and the fill-count mismatch cannot be reached (both come from
   the same dataset) so it has no test. A query view is `over_query`: its
   swatches stay, its `row_colors` is `None`; the only derived data is a query (its ids are re-minted per run), so the
   query-view test is the re-minting case; no other derived dataset can be bound to a chart.
   The cap test seeds `MAX_ROWS` keys through `add_element` (about 2 s) and picks through
   `DataEdit::RowColor`. The regression's "sort" is a move (`remove_row` then `insert_row`): the data
   model has no sort operation. `waterfall` on a non-waterfall chart is refused by core's check, so `row_color` there
   fails with its error and the deck is unchanged. No JSON schema or fixture is generated from
   `DataEdit` (`git grep DataEdit -- '*.json' src-tauri` is empty), and `json-patch` became a
   dev-dependency of the session for the tests.
4. **UI (t-1844)** — `ui/src/chart/dataEdit.ts` gains `| { edit: "row_color"; row: string;
   color: string | null }`. Extract `ColorPalette({own, auto, colors, onPick, label, variant})`
   from `SeriesColors` into `ui/src/chart/ColorPalette.tsx` (`RowColorCell.tsx` beside it;
   buttons from `primitives.tsx`, whose `Button` already forwards `role`; swatch `key` by index; `style={{ background }}` objects only); the chip shows
   `own ?? auto`, a neutral "automatic" chip when both are absent; the Automatic swatch is
   solid with a ring and border when `auto` is known, current when `own == null` (undefined or
   null). Grid `ui/src/chart/ChartDataGrid.tsx`: optional `rowColors`/`onRowColor` props; a
   `useMemo` `Map` row id → `RowColor`; the cell is `RowColorCell.tsx`, a `td` outside
   TanStack between the `cdg-gutter`-side data cells and the `cdg-remove` (×) cell, testid
   `cdg-color-<row>`; header `th scope="col"` with a visually hidden `t()` label; no button for
   a row missing from the map; button with `aria-haspopup`/`aria-expanded` and
   `ui-chart-row-color-of` naming the row number like `ui-chart-cell`; popover per the
   Decisions, open state keyed by row id, closed when the id disappears. The popover sends its
   own `row_color` `DataEdit`; `GridEdit`'s `Extract` literal is unchanged. New `ui.ftl` keys
   (swatch names, header, menu label) in 20 locales; update `ui-chart-waterfall-hint`.
   Translate French comments touched. Read `docs/agents/ui-e2e.md` first. Tests:
   `ColorPalette.render.test.tsx` (own undefined and null both current, pick sends `null` not
   `""`, inline `aria-pressed` vs menu `aria-current`), `SeriesColors.render.test.tsx`,
   `ChartDataGrid.render.test.tsx`/`ChartDataGrid.test.ts` (column position with 3 data
   columns, paste at the last column, no column off waterfall, edit sends row id, Escape closes
   and refocuses, a pick closes and refocuses, second trigger click closes, popover closes when
   its row goes, on grid scroll and on window resize), `ChartPanel.render.test.tsx` (the three labelled role swatches, a pick sends
   the role `color` edit); `bun test` (`tsc -b` skips tests). happy-dom has no layout, so
   placement is checked in the e2e: extend `151-derived-data.cjs` (French labels) to pick a
   role color and a color on the last row, read that bar rect's `fill` before, after (equals
   the pick) and after undo (equals the original), check the popover box lies in the
   viewport, and end with no `waterfall` left on the chart, the state later specs expect.

   *As built:* `ChartDataGrid` also takes a `palette` prop (the menu's swatches; the plan listed
   only `rowColors`/`onRowColor`). `SeriesColors` keeps the palette-in-turn chip fallback for
   series with no `auto` (non-waterfall series; the session sends none). The swatches are the
   primitives `Button` with CSS overrides (it is 44px high). The "paste at the last column" case
   is a render test on a 3-column grid with no checkbox column, not in `ChartDataGrid.test.ts`.
   The row-color button is rendered only when a `RowColor` entry exists (the `td` is always there). The e2e must first rebind
   the query-bound chart to the manual data (a query view has no `row_colors` and its kind
   buttons are disabled), reopening the data pane, then click "Cascade"; it reads fills from the
   base64 chart SVG embedded in the stage SVG, undoes twice (row, then role) and converts back
   to "Barres".
5. **Docs (t-1845)** — no hand edit: git-cliff builds CHANGELOG.md from the `feat(...)`
   subjects (`release-plz.toml`, `changelog_update = false`). The agent-facing widget text is
   updated in step 1; no help slide documents waterfall (`git grep -i waterfall docs/`
   outside plans).

## Deferred

- Contrast of labels on a user-picked bar color.
- Refusing `itemStyle.color` on a waterfall series.
- An issue warning when `rowColors` holds ids the dataset lacks (today accepted silently, per
  the Settled decision), including the inline-data write that re-mints its ids.
- Unifying `oku_slides_core::is_hex_color` and the chart's strict `hex_color`.
