# Structure widgets the judge keeps asking for (t-1975)

Epic t-1969. The replay judge keeps saying a lone paragraph should have been a timeline, a
process, a team or org figure, or a before/after comparison.

## Step 1 — audit (t-2015)

What exists on `main` at 4f5edb594:

- **Base pack** (`typst/oku-slides/packs/base`): text, card, image, shape, chart, table, stack,
  icon. No timeline, process, team/org or before/after widget.
- **Essentiel pack**: slide layouts only (title, toc, chapter, content, end, blank); a content
  slide's `columns`/`split` lay blocks side by side, nothing draws a sequence or a hierarchy.
- **`layouts` tool**: kind and label of each layout; no structure form.
- **`widgets` tool**: the deck's registry (schemas only); the base `use` guide (turn guides
  block) is where the agent learns which widget suits which content.
- **`widgets.md`** (sent on each session's first turn, outside theme tabs): tells the agent to
  *write* a widget in the deck pack for a timeline, a process with arrows, a matrix, a funnel,
  and carries a ~1.3 KB timeline source as the example. **`design.md`** says the same ("when
  `widgets` lists no widget for the form the content needs … create one").
- **`widget_request`**: import retrofit only (asks for a widget per imported pattern); not on
  the deck-building path.

So the forms are really missing, and each deck pays for them: the agent writes a widget
(`set_widget`, diagnostics, `preview_widget`, fixes) before it can use it, or falls back to
cards and a lone paragraph. Fix: add them to base, and point the instructions at them.

## Step 2 — base/timeline and base/process (t-2016)

- `base/timeline`: `steps` list (date, title, detail), at most 8; a rule through one dot per
  step, the date above in accent, title and muted detail under it. Keeps its height.
- `base/process`: `steps` list (title, detail), at most 6; numbered boxes of equal height on
  the `surface` color with chevrons between them. Keeps its height.
- Tokens only through `color-of`/`size-of`/`space-of`/`radius-of`/`stroke-of`; no new
  component token. Empty fields stay editable and never change the layout.
- Render tests in `crates/oku-slides-render/tests/regressions/issue_1975_structure_widgets.rs` (renders, fields, item boxes,
  empty list keeps a height), kinds, Fluent labels in 20 locales, examples as
  `ftl:session-example-` markers.

## Step 3 — base/team and base/before-after (t-2017)

- `base/team`: `members` list (name, role, photo asset, lead flag), at most 12; a photo in a
  circle or initials on the accent; leads on a top row joined to the others by connectors (a
  two-level org chart); without a lead, one row or grid of people.
- `base/before-after`: `before-label`, `before` (rich), `after-label`, `after` (rich); two
  panels with an arrow between, the after panel on the accent edge. Grows: in a stretched
  region the panels fill its height.

## Step 4 — discoverability and call cost (t-2018)

- Base `use` guide: one line per new widget (which content, which params).
- `widgets.md`: drop the timeline source; say base already has timeline, process, team and
  before/after; keep writing a widget for what base lacks (matrix, funnel…). `design.md`
  names the base widgets for these forms.
- New base version in `versions.txt`, previous-base fixture moved, registry fixture and
  snapshots, help docs, README, `kinds.rs` + `ui/src/builtinKinds.ts` together. No A2UI
  catalog change: slide widgets are not A2UI components.

## Step 5 — renders, gates, review, land (t-2019)

Synthetic before/after PNGs outside the repo; `just check`, targeted nextest and bun test;
`/code-review medium`; land per AGENTS.md.

## Choices made

- Base version `98f5fa83…` appended to `versions.txt`; the previous one (`d0387861…`) is the
  previous-base fixture.
- The base edit and use guides stay under the 4000-character sending limit: their entries were
  shortened instead of raising the limit.
- `widgets.md` keeps no Typst example, so the mcp test that compiled it is removed; writing a
  widget is still covered by the `set_widget` tests.
- Review: a timeline date that wraps grows the date row (measured at its column width) instead
  of overflowing onto its dot; a blank name gives no initials. The team rail joins the leads to
  the first row of the others only: past six people, rows wrap under it (follow-up if needed).
- `widgets.md` and `design.md` say a deck pinning an older base lacks these widgets until its
  packs are updated.
