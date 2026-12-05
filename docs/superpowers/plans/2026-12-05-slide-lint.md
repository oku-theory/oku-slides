# Deterministic slide lint — Plan

Task: t-1971 (epic t-1969). Goal: the agent learns, from every write and from `deck_outline`, which
slides are top-heavy, overflow, overlap or keep bracketed placeholders; replay runs count them per
step as a free, noise-free metric beside the judge.

## Decisions

- **Where**: `oku_slides_render::lint(deck, layout, &LintThresholds) -> Vec<Finding>` is pure. The
  render worker runs it after each render of the deck slot only (the controller brief and t-327 put
  it there; the deck it reads is the one the worker just rendered, so layout and text agree), and
  sends the findings in `CompiledHeader.lint` (no serde default); `RemoteCompiled::lint()` exposes
  them. `PROTOCOL_VERSION` 11 → 12; the worker AGENTS.md and ARCHITECTURE.md say so.
- **Freshness**: writes render synchronously before `install` (`deck_widgets.rs`), so the installed
  render is the post-write one. `Session::lint()` returns `Option<&[Finding]>`: `None` when no deck
  render is installed (not rendered yet, or a pack/theme/history tab), never a silent empty list.
- **Findings are data**: `Finding { slide: String, element: Option<String>, kind: FindingKind }`
  (`element` is `None` for a slide's own fields: title, kicker), `Debug, Clone, PartialEq, Eq, Ord,
  Serialize, Deserialize`; variants carry integers only (percent, points), so identity is
  `(slide, element, kind)`. `FindingKind::key() -> &'static str`: `underfilled`, `overflow`,
  `overlap`, `placeholder`. A placeholder carries its bracketed text, cut to 40 chars in the worker;
  the host passes it through `bounds::label`. Words come only from the host, through Fluent
  (`lint-<key>` in `document.ftl`, 20 locales, args `slide`, `element`, and the kind's numbers).
- **Thresholds in one place**: `LintThresholds::DEFAULT` in
  `crates/oku-slides-render/src/lint/thresholds.rs`, each field documented there; a const, never
  deserialized (a settled decision, not config). Also `max_findings` (200) and `max_boxes_per_page`
  (64, overlap pairs) bound the work and the header against hostile packs.
- **Geometry**: a slide owns pages `[its marker page, next marker page)`; boxes, fields and zones
  on those pages are its own. Non-finite or negative-size boxes are ignored by every rule.
- **Rules** (one file each under `lint/`, sibling `x_tests.rs`):
  - `underfilled`: slides with a body zone (`oku-slides-zone`, emitted by `content`) and at least
    one element box in it: the lowest bottom of its element boxes ends above `min_fill` (0.6) of
    the zone height. Zone-less slides (title, chapter, end, toc, user packs without a zone) are not
    checked, a documented blind spot; layouts in `sparse_layouts` (`center`, `quote`) are exempt.
  - `overflow`: the slide spans more than one page, or a box (element or non-empty field) ends
    beyond the zone bottom (or, without zone, the page bottom margin) or right edge by more than
    `tolerance_pt` (2 pt).
  - `overlap`: two text boxes (element boxes with a typography `style`, non-empty fields) on the
    same page intersect over more than `max_overlap` (10 %) of the smaller one, neither containing
    the other. Shapes, images and charts may sit behind text on purpose and are not checked.
  - `placeholder`: a slide or element text param (plain or rich runs) holds `[…]` whose inside is
    not empty, not a bare number (`[1]`), not `x`/space (checkbox), and not followed by `(`
    (Markdown link). Scanned with `char_indices`, no regex. Key figures are t-1972's.
- **Agent**: `Tools::change_told` (every write tool) takes the findings before and after inside
  its `with_folding` closure; the reply adds `warnings` (localized lines) for findings on slides the
  write touched or that are new, at most `MAX_REPLY_WARNINGS` (8) plus `"more_warnings": n`. The
  key is omitted when empty; a reply with warnings is marked `untrusted`. Undo/redo and pack writes
  go through the same helper. `deck_outline` gives each slide its `warnings`.
- **Session API (t-1974 / t-1977)** in `session/src/lint.rs`: `Session::lint()`,
  `lint::fresh(before, after, touched) -> Vec<&Finding>` (pure), `lint::lines(findings, deck, l)`,
  `lint::counts(findings) -> BTreeMap<String, u32>`. A new rule = a `FindingKind` variant, a rule
  file, a `lint-<key>` message in 20 locales. The deck-wide end-of-turn list is t-1974's.
- **Replay**: `StepRecord.lint: Option<BTreeMap<String, u32>>` with `#[serde(default)]` (persisted
  runs from before must load; `None` ≠ zero findings). The CLI driver fills it at capture from
  `lint::counts`; replay never sees render types. Report: a lint column per step. Compare: per-step
  lint totals per run, and the last step's delta; keys escaped in HTML.

## Steps

1. render `lint` module: thresholds, findings, four rules; speculoos tests on synthetic layouts
   (bounds, NaN, caps, each threshold edge) and one real-render test per rule plus a clean deck.
2. worker: lint the deck slot after render, `CompiledHeader.lint`, `RemoteCompiled::lint`,
   protocol 12; round-trip test through the worker.
3. session: `lint.rs` API; Fluent keys in 20 locales; tests on the key and `fr`, plus locale parity.
4. MCP: write replies and `deck_outline`; McpCaller tests incl. hostile placeholder text.
5. replay: `StepRecord.lint`, capture, report, compare; old run.json loads; HTML escaping.
6. docs: ARCHITECTURE.md (≤ 50 lines) of render, worker, session, mcp, replay; AGENTS.md rules;
   `docs/usage.md` metric.

## Deferred

- Severity split (firm vs advisory rules) and per-theme threshold hooks after t-1970: follow-up
  task under t-1969 once replay counts show the noise.
