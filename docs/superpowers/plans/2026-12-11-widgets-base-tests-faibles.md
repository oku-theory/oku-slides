# Base widgets: weak and vacuous tests (t-2141)

Lot a of t-2131, the deferred review minors of epic t-2043 (landed 65f269d0d). No spec: the
source is the minors listed in t-2131 (`oku cli task info --project slider --id t-2131`) and the
epic plan `docs/superpowers/plans/2026-12-06-widgets-juge.md`, whose Global constraints still
bind. Only Task 6 changes production code.

## Global constraints

- Golden render test stays pixel-identical; never re-record it.
- Regression tests live in the existing `tests/regressions/issue_<N>_<topic>.rs` files they
  strengthen; Rust asserts with speculoos; localized messages tested on the key or variant plus
  the `fr` text, never on English text.
- A strengthened test must fail if the behavior it names breaks: no test comparing a render
  with itself, no `w > 1`-only assertion, no "pixels differ" as the only check when a position
  or color can be asserted. Prefer asserting element boxes, SVG paints or fill colors read
  from the theme tokens (as `issue_2043_new_widgets_on_painted_slides.rs` does), never
  hard-coded hex values.
- Widgets keep reading colors and sizes from theme tokens; no new token, font or package.
- Any change to a `packs/base` file appends ONE new line to
  `typst/oku-slides/packs/base/versions.txt` and follows exactly what da02dfdff (t-2091) did
  for the previous-base fixture, its consumers, `fixtures/widgets/builtin-registry.json` and
  `crates/oku-slides-render/tests/snapshots/widgets__pack_base.snap`; no test hard-codes the
  new hash.
- Implementers **stage only** (`git add`); the controller commits after the task review. No
  subagents. Gates per task: targeted `cargo nextest run -p <crate> --test regressions` (or the
  touched test binary) and `just check`. Run cargo and git outside the sandbox (the build dir
  is `/Volumes/narf-space/cargo-build`); bound long runs with `timeout 3600`. A `deadlock 10 s`
  timeout in `workspace::deck_packs*` tests is machine load, not a failure of this work.
- Any app run sets `OKU_SLIDES_PATHS__DATA` and `OKU_SLIDES_PATHS__DECKS` to a fresh temp dir.

## Task 1 — Core data guard tests (t-2060)

Files: `crates/oku-slides-core/tests/regressions/issue_2060_key_figure_list_cell.rs` and the
data guard's unit tests (find the guard that refuses a non-number in a key-figure cell for
`edit_data` and `set_column_type`).

- Add a test that `set_column_type` turning a key-figure column into a non-number type (or a
  column holding words) is refused by the data guard, deck unchanged.
- The lone-zero case asserts only that the message contains "0": assert the error kind or
  variant, and the `fr` message for that case, as the other cases of that file do.

## Task 2 — Stack hero and weighted grids (t-2050, t-2045)

Files: `crates/oku-slides-render/tests/regressions/issue_2050_stack_hero.rs`,
`issue_2045_stack_weights_align.rs`.

- `deck_without_hero_renders_as_before` is vacuous (absent hero == `"none"`, so it compares a
  render with itself). Replace it with a guard that fails if the hero code changes the
  no-hero grid: assert each child's box against the equal-cell geometry computed from the
  stack's width, gap and column count (row by row, column by column), for `hero` absent and
  `"none"`. If that is not exact enough, a committed pixel reference rendered from the
  pre-epic code (`65f269d0d^`) is the alternative; say in the report which one and why.
- Add a pixel or box test for weighted grids (`weights` in grid mode) under `align`
  `stretch`, `start` and `center`: column widths follow the weights, and per align the card
  heights are equal (stretch) or kept (start, center) with the expected vertical offset for
  center.
- `issue_2045` test "renders as before": add a doc line pointing at the golden render test
  that actually proves it.

## Task 3 — Key figures (t-2044)

File: `crates/oku-slides-render/tests/regressions/issue_2044_key_figures.rs`.

- "Empty laid out like absent" is a near-tautology: assert that a stat with empty `delta`
  and `context` keeps the same figure box as one with them absent AND as one with them
  filled where the layout must not move (whichever the widget's contract says; read
  `typst/oku-slides/packs/base/widgets/stat.typ`).
- A `value` without `unit` stays horizontally centered (box center vs cell center).
- `accent` value color: the figure is painted the theme accent read from the tokens.
- A 5-figure list is refused by the loader (schema cap), with its error.
- The special-chars test asserts only `w > 1`: assert the text field round-trips (emitted
  field text or box present with each of `#`, `]`, `$`, backtick visible), as the strongest
  existing special-chars test in that folder does.

## Task 4 — Callout (t-2046)

File: `crates/oku-slides-render/tests/regressions/issue_2046_callout.rs`.

- `icon_none_is_the_default_and_draws_nothing` asserts only the text x: also assert no icon
  paint is drawn (SVG has no icon path / no icon-colored fill) for absent and `"none"`.
- Soft tone: assert the left-only stroke on the rounded block (one stroke on the left edge,
  none on the others), from the SVG.
- Band icon color: assert the icon's paint equals the expected band ink from the tokens.
- Special-chars test: strengthen as in Task 3.

## Task 5 — Painted slides, bar and compare (t-2043, t-2047, t-2049)

Files: `issue_2043_new_widgets_on_painted_slides.rs`, `issue_2047_bar.rs`,
`issue_2049_compare.rs`, `issue_2051_device.rs` if needed.

- Page-ink fill assertion is vacuous for stat, compare and device because the slide title
  shares the page ink: render those cases without a title (or exclude the title's paints by
  position), so the assertion fails if the widget itself stops using the page ink.
- Chrome subtraction by colour hides theme-accent marks: subtract the chrome by what the
  chrome draws (a render of the same slide without the widget), not by colour, so a widget
  mark in the accent color is still checked.
- Bar fill check skips `accent`: cover the accent bar fill too.
- Compare row rules are unchecked: assert the rules between criteria rows are drawn (count and
  y between rows) and take the expected ink.
- Bar special-chars test: strengthen as in Task 3.

## Task 6 — Flow gap routing (t-2048), code change

Files: `typst/oku-slides/packs/base/widgets/flow.typ`,
`crates/oku-slides-render/tests/regressions/issue_2048_flow.rs`, plus the base-version
bookkeeping in Global constraints.

- RED first: a flow where two gap-routed links in one lane have touching intervals
  (`out-x` of one equals `in-x` of the other) currently share a slot; and two gap-routed ends
  in the same column gap use the same x for their vertical segment whatever their slot, so
  the routes merge. Write tests that assert the vertical segments are apart (from the SVG
  path coordinates or element geometry), and see them fail.
- Fix: the clash test uses `<=` on both bounds so touching intervals take different slots;
  the gap x of a routed end (`x(a) + w + gx / 2`, `x(b) - gx / 2`) is offset by its slot so
  ends of different slots never share a vertical line, staying inside the column gap. A flow
  without routed links, or with one routed link per lane, must render exactly as today
  (golden test unchanged).
- Add the missing lower-row target case: a routed link whose target is in a lower row,
  asserting the route's geometry (it leaves and enters where `out-x`/`in-x` say), not only that
  pixels differ.
- New base version line and fixtures as in Global constraints.
