# Data entities follow-up B: show warnings and absent cells Implementation Plan

> **Erratum:** the catalog is v10 (merge ruling), not v9; the entries reuse `ui-slide-alt` instead of adding `ui-warnings-slide-number`.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The user sees every deck warning (failed queries, view plan issues of lists, charts and
tables, pending lists, inline lists kept, refused cells, Typst, unknown colors), can jump to the
element it names, sees an element's issues in its panel, sees which ListTable cells the field
refused (and edits a refused rich cell from its raw text), and reads in help that undo on shared
data changes every view bound to it.

**Architecture:** `Snapshot.warnings` changes from localized strings to anchored
`{slide, element, text}` entries, anchored first and capped with a total count. The session's
`list_issues` becomes `deck_issues`: query failures, the view-plan issues of every view kind
(discarded today), the list read issues and the inline lists kept; `query_issues` goes, its
failure half moving into `deck_issues`. Refused cells raise one issue per list column, not per
cell. The header gains a warnings menu whose entries select their slide and element. The
element panel adds its own issues as notes. `read_lists` (now public) also returns the refused
cells per view (row and column only, capped); the element panel puts them in `ListData` (A2UI
catalog v9) and reads the raw text of refused rich cells of its own element only, within a byte
budget, so ListTable marks them and opens them on that text.

**Tech Stack:** Rust (session, render, core, a2ui crates; serde; Fluent), React/TS UI (Bun,
zod, happy-dom render tests, Playwright e2e).

**Spec:** `docs/superpowers/specs/2026-11-21-data-entities-design.md` (phase 1b "Plan calls":
list issues, cut rows, missing columns). Phase 1b plan: `2026-11-28-data-entities-phase1b.md`.
Out of scope: plan A (t-1850, t-1851, t-1852, t-1853, t-1854, t-1856, t-1858), which makes
fewer lists end up inline and read-only.

**Oku:** parent t-1855; Task N is t-(1867 + N): Task 1 t-1868 … Task 6 t-1873. Task 4 delivers
t-1857 and Task 5 t-1859; t-1855, t-1857 and t-1859 close in Task 6 only. Each sub-task is
marked done (`oku cli task done --project slider --id t-N --result "…"`) when its commit lands.

## Decisions (user, 2026-11-29)

1. Warnings are anchored and shown in two places: a header menu (every warning, clickable when
   anchored) and the element panel (that element's issues, as notes).
2. A refused cell is marked in ListTable through a new `ListData.invalid`, bumping the A2UI
   catalog to v9.
3. Refused cells raise one issue per (list, column) with a count, never one per cell; the cell
   marks carry the per-cell detail.
4. The refused cells travel as row and column only. The raw text is read for the panel's own
   element, rich columns only, whole and never cut; a refused number, choice or asset cell is
   only marked.
5. Refused cells past `INVALID_MAX = 256` per list are counted (`ListData.invalid_count`), and
   the UI says how many more there are.
6. (Second review) The view-plan issues of every view kind are shown, not only lists'.
7. (Second review) Query failures reach the warnings; `Session::query_issues` is removed.
8. (Second review) The snapshot keeps at most `WARNINGS_MAX = 500` warnings, anchored first,
   plus `warnings_count`; the raw texts of one panel stop at `INVALID_TEXT_BYTES = 256 * 1024`,
   later refused cells being marked without text.
9. (Second review) The menu lists anchored warnings first (the snapshot's order), so the
   `WARNINGS_SHOWN = 50` cut never hides a clickable one behind unanchored ones.

## Global Constraints

- `CATALOG_ID` is defined once in Rust (`crates/oku-slides-a2ui/src/message.rs:9`) and once in
  TS (`ui/src/a2ui/catalog.tsx:32`), equal, `urn:oku-slides:a2ui:catalog:v9`; no older version
  kept. If `2026-11-28-data-entities-phase3.md` lands first, bump from what `main` carries.
- The Rust `ComponentKind`/`ListData` and `ui/src/a2ui/catalog.tsx` change in the same commit.
- Wire JSON (snapshot, A2UI data) is snake_case: `invalid_count`, `warnings_count`, as
  `view_count` and `read_only` today; zod schemas stay `.strict()`.
- Every new or changed Fluent key goes to all 20 locales (`crates/oku-slides-i18n/src/locales/*`),
  same key order, translated (never English copied); English first; plurals use `{ $count }`
  in a selector, never a literal 1; French puts a no-break space (U+00A0) before `:`; ja, ko,
  zh-Hans and zh-Hant put no space between a number and its counter.
- Every visible UI string goes through `t()`; deck text passed to `t()` goes through its args,
  never concatenated. `t()` strips bidi controls and zero-width characters, turns newlines into
  spaces and isolates each arg (FSI/PDI); tests assert that cleaned output. Rust bundles strip
  the same hidden controls. Buttons and menus come from `primitives.tsx` and `ActionMenu`.
- Deck text shown in the UI (cell text, element names, slide titles, warning texts) is
  untrusted: rendered as text, never HTML. A clamped text carries its full text in `title`.
- Rust tests in sibling `x_tests.rs` with speculoos; localized output tested on the key (or
  `Message` id and args) plus fr ≠ en, never on English text (as `list_read_tests.rs:170-175`).
- Counts convert with `u32::try_from(n).unwrap_or(u32::MAX)`, never `as`.
- No new dependencies. No dead code: delete what a change leaves unused. No silent drop: every
  cap shows a count.
- Each touched directory's `ARCHITECTURE.md` is updated in the commit that changes what it
  describes and stays at most 50 lines: session, render, a2ui are at 50 and core at 49, so every
  line added condenses another; check with `wc -l`.
- Commits: message in a git-ignored file under `.superpowers/sdd/`, `git commit -F`, trailer
  `Reviewed-by: /review` after the task's review, no Co-Authored-By line. Conventional type
  without `!`: the snapshot JSON and the A2UI catalog are internal to the app.
- nextest filters name exact tests (`test(=name)`, joined by `|`) with `--no-tests=fail`.

## Review Focus

1. A deck with hundreds of warnings, mostly Typst: the snapshot keeps 500 (anchored first) and
   counts the rest; the menu shows the first 50 visible ones, anchored first, then one "N more"
   line counting the rest. Tests in Tasks 1 and 2.
2. A warning whose element or slide was removed by the time the user clicks: an entry whose slide
   is absent from the current `slides` is not shown nor counted; an element no longer on the slide
   leaves the slide shown and nothing selected. Tests in Task 2 (`showWarning`) and Task 3.
3. A list both pending and listed as pending: the panel shows one note. Test in Task 3.
4. A refused rich cell holding hostile text (`<img onerror>`, `[x](javascript:alert(1))`): the
   popover shows it as plain editable text, byte for byte. Tests in Task 4.
5. A list over a query (read-only) with refused cells: cells are marked, the message says the
   query decides the value, no popover opens. Test in Task 4.

---

### Task 1: Anchored, capped snapshot warnings; every deck issue kept; refused cells aggregated

**Files:**
- Modify: `crates/oku-slides-session/src/views.rs:90-91` (new `Warning`, `warnings_count`)
- Modify: `crates/oku-slides-session/src/session_view.rs:38-46`; add
  `#[cfg(test)] #[path = "session_view_tests.rs"] mod session_view_tests;`
- Create: `crates/oku-slides-session/src/session_view_tests.rs`
- Modify: `crates/oku-slides-session/src/list_read.rs:55-85` (keep plan issues; `list_issues` →
  `deck_issues`, doc)
- Modify: `crates/oku-slides-session/src/derived.rs:1-20,614-627` (delete `query_issues`, module
  doc); its tests in `derived_tests.rs:166-326`, `derived_lost_tests.rs:29,47`,
  `tag_bases_tests.rs:239` call `deck_issues` instead (the issues they expect stay among it)
- Modify: `crates/oku-slides-render/src/list_views.rs:1-8,91-156` (aggregate refused cells)
- Modify: `crates/oku-slides-i18n/src/locales/*/core.ftl` (`issue-list-cell-invalid`, 20 locales)
- Modify tests: `list_read_tests.rs:125,135,176`, `charts_tests.rs:99,130,133`,
  `workspace_paste_list_tests.rs:112,114,134`, `render/src/list_views_tests.rs:126,426`,
  `crates/oku-slides-session/tests/regressions/issue_1293_unknown_theme_color_warns.rs:26-27`
  (its helper reads `w["text"]`; its positive "accent-soft is flagged" assertion stays); doc at
  `agent/attachments.rs:349`
- Modify: `ui/src/api.ts:93` (`warnings: SnapshotWarning[]; warnings_count: number`) and
  `ui/src/ThemeTab.render.test.tsx:23`, plus any other hit of `grep -rn "warnings" ui/src`, so
  `tsc` stays green at this commit
- Modify: `crates/oku-slides-session/ARCHITECTURE.md`, `crates/oku-slides-render/ARCHITECTURE.md`
  where they describe snapshot warnings, list issues or query issues

**Interfaces:**
- Produces: `pub struct Warning { pub slide: Option<String>, pub element: Option<String>, pub text: String }`
  (`Debug, Clone, PartialEq, Serialize`); `Snapshot.warnings: Vec<Warning>`,
  `Snapshot.warnings_count: u32` (all warnings, the kept ones included);
  `pub(crate) const WARNINGS_MAX: usize = 500` in `session_view.rs`. JSON:
  `{"slide": "s1" | null, "element": "e2" | null, "text": "…"}`; TS
  `export interface SnapshotWarning { slide: string | null; element: string | null; text: string }`.
- Order: anchored warnings (slide set) first, then unanchored, a stable partition of: Typst
  warnings, unknown colors (`color_warnings` keeps returning strings, wrapped in
  `session_view`), then `deck_issues()` in its order. Then the first `WARNINGS_MAX` are kept.
- `text` is `issue.message.localize(l)`, without the `[slide/element]` prefix. `Issue`'s
  `Localize` impl stays: the CLI (`cli/src/main.rs:276`), `session/src/files.rs:91` and
  `Display` (`core/src/validate.rs:41`) use it.
- `list_read()` keeps `plan_views(&over, …).1` (every view kind: `issue-list-cut`,
  `issue-view-truncated`, `issue-data-missing`, `issue-view-unreadable`,
  `issue-view-column-missing`, `issue-render-budget`) before the read issues in `ListRead.issues`.
  `deck_issues()` = `self.derived.failed_issues(deck, sources)` (`issue-data-query-failed`,
  unanchored), then `list_read().issues`, then `charts::inline_lists`. Because `over` holds the
  ready query results, it covers what `query_issues`' second half added; `query_issues` is
  deleted.
- `issue-list-cell-invalid` is raised once per (view, list column) after the row loop, with args
  `element`, `column`, `count` (refused cells in that column, `u32`) and `row` (the first refused
  row id, whole: row ids are at most `MAX_ID_CHARS = 64` ASCII, `oku-slides-data/src/limits.rs:20`;
  `ROW_CITED_MAX` and its cut are deleted). The per-column tally lives in a map declared before the
  row loop and the issues are pushed after it, on every path that returns items. English:
  `issue-list-cell-invalid = { $element } leaves out the field “{ $column }” in { $count -> [one] { $count } row *[other] { $count } rows } (first: { $row }): its cells do not fit that field`.

- [ ] **Step 1: Failing tests** (`session_view_tests.rs` unless named)
  - `snapshot_cut_list_warning_carries_its_slide_and_element`: element `e` on slide `s` holds a
    list over data with more rows than the param's `max` → one warning has `slide == Some("s")`,
    `element == Some("e")`, and `text == Message::new("issue-list-cut")` with args `element`,
    `shown`, `rows` (as `core/src/views.rs:282`) `.localize(fr)`; it differs from en; no `text`
    starts with `[`.
  - `snapshot_slide_list_issue_warning_has_no_element`: slide-level list → `element == None`.
  - `snapshot_anchored_warnings_come_first`: an unknown color and a cut list → the list warning
    comes first; the color one has JSON `"slide": null, "element": null`.
  - `snapshot_truncated_chart_is_a_warning`: a chart over data past its bound → an
    `issue-view-truncated` warning anchored on the chart.
  - `snapshot_failed_query_is_a_warning`: a query whose SQL fails (`settle_queries`) → an
    unanchored `issue-data-query-failed` warning.
  - `snapshot_warnings_past_the_cap_are_counted_anchored_kept`: 600 unknown colors and one cut
    list → 500 warnings, the first anchored, `warnings_count == 601`.
  - `snapshot_warning_text_is_clean`: an element name holding U+202E and `\n` → no `text` holds
    either (the Rust bundle strips hidden controls).
  - render `list_views_tests.rs`: `resolve_lists_refused_cells_raise_one_issue_per_column` (three
    unparsable rich cells in column `t`, one in `u` → two issues, counts 3 and 1, `row` the first
    refused row).
  - Update the tests listed above to the new shapes; the three that expect no issue
    (`list_read_tests.rs:125`, `workspace_paste_list_tests.rs:134`, `charts_tests.rs:130`) are
    checked for kept plan issues and their expected lists updated if their fixtures raise one.
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-session -p oku-slides-render -E 'test(=session_view_tests::snapshot_cut_list_warning_carries_its_slide_and_element) | test(=session_view_tests::snapshot_slide_list_issue_warning_has_no_element) | test(=session_view_tests::snapshot_anchored_warnings_come_first) | test(=session_view_tests::snapshot_truncated_chart_is_a_warning) | test(=session_view_tests::snapshot_failed_query_is_a_warning) | test(=session_view_tests::snapshot_warnings_past_the_cap_are_counted_anchored_kept) | test(=session_view_tests::snapshot_warning_text_is_clean) | test(=list_views_tests::resolve_lists_refused_cells_raise_one_issue_per_column)'` → FAIL.
- [ ] **Step 3: Implement** the above; translate the changed key in all 20 `core.ftl`.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-session -p oku-slides-render -p oku-slides-i18n`,
  `cd ui && bunx tsc -b && bun test` → PASS.
- [ ] **Step 5: Commit** `feat(session): anchored deck warnings with every view and query issue (t-1868)`.

### Task 2: Warnings menu in the header (UI)

**Files:**
- Create: `ui/src/WarningsMenu.tsx`, `ui/src/WarningsMenu.render.test.tsx`,
  `ui/src/showWarning.ts`, `ui/src/showWarning.test.ts`, `ui/e2e/480-warnings-menu.cjs`
- Modify: `ui/src/ActionMenu.tsx` (+ `ActionMenu.render.test.tsx`), `ui/src/App.tsx:409-411`,
  `ui/src/styles.css:914-933`
- Modify: `crates/oku-slides-i18n/src/locales/*/ui.ftl` (20 locales)
- Modify: `ui/ARCHITECTURE.md` if it lists header components

**Interfaces:**
- `ActionMenu` gains `className?: string` (added to its root `div.action-menu`), `trigger?:
  ReactNode` (the trigger's content; default the burger) and `MenuEntry.disabled?: boolean`. A
  disabled entry renders `aria-disabled="true"`, stays focusable and reachable by arrow keys,
  and selecting it does nothing (no `onSelect`, menu stays open). The menu's `aria-label` is
  `label`. While open, when the focused entry unmounts (entries changed), focus goes to the
  first entry, or to the list (`tabIndex={-1}`) when there is none. Entries take a stable `key`
  (`MenuEntry.key?: string`, default the index).
- `showWarning(slides: SlideSummary[], warning: SnapshotWarning): { slide: string; element: string | null } | null`
  in `showWarning.ts`: `null` when unanchored or when its slide is not in `slides`; else the slide
  and the element (`null` for a slide-level warning).
- `WarningsMenu({ warnings, total, slides, onShow }: { warnings: SnapshotWarning[]; total: number; slides: SlideSummary[]; onShow: (slide: string, element: string | null) => void })`,
  `WARNINGS_SHOWN = 50`. `visible` = `warnings` minus anchored ones whose `showWarning` is
  `null` (slide gone). Trigger count = `visible.length + (total - warnings.length)`; renders
  nothing when it is 0. Entries: the first 50 of `visible`, in order (anchored first, from the
  snapshot); label `t("ui-warnings-entry", { slide, text })` when anchored (slide = its title,
  else `t("ui-warnings-slide-number", { page })`), else `t("ui-warnings-entry-deck", { text })`,
  with `title` the same string; unanchored entries are disabled. When the count exceeds the
  entries shown, one disabled `t("ui-warnings-more", { count: rest })` line. Key:
  `${slide}/${element}/${index}`.
- Trigger: `className="warnings-menu"`, visible text `t("ui-warnings-count", { count })`,
  `aria-label` the same string (label in name).
- App renders it in the deck `<header className="label">` after the status caption (only deck
  tabs reach that branch); `total` is `snap.warnings_count`. `onShow` does nothing while the
  agent turn locks the deck (as `App.tsx:471`); else it does what `deckData.select` does
  (`App.tsx:285-289`): `showSlide(slide)`, then `setSelected(element)` (a slide-level warning
  selects nothing: `setSelected(null)`), then focus moves to the stage. An element id unknown to
  the panel fetch shows the empty inspector (`element_panel` returns `None`), never an error.
- CSS: `.warnings-menu .action-menu-trigger { width: auto; height: auto; min-height: 20px;
  padding-inline: 8px; font-size: 11px }` inline with the caption, so the header does not grow;
  `.warnings-menu .action-menu-list { inset-inline-end: auto; inset-inline-start: 50%;
  transform: translateX(-50%); max-width: min(480px, calc(100vw - 32px)); max-height: min(60vh,
  480px); overflow-y: auto }`; entries clamped to two lines (`-webkit-line-clamp: 2`);
  `[role="menuitem"][aria-disabled="true"] { cursor: default; color: var(--muted) }` (the
  existing muted token); `.label:has(.action-menu-trigger[aria-expanded="true"]) { z-index: 10 }`
  as for `.tray` (`styles.css:917`).
- Fluent keys (English):
  `ui-warnings-count = { $count -> [one] { $count } warning *[other] { $count } warnings }`,
  `ui-warnings-more = { $count -> [one] { $count } more warning *[other] { $count } more warnings }`,
  `ui-warnings-entry = { $slide }: { $text }`, `ui-warnings-entry-deck = Deck: { $text }`,
  `ui-warnings-slide-number = Slide { $page }`.

- [ ] **Step 1: Failing tests**
  - `showWarning.test.ts`: `showWarning unanchored warning returns null`;
    `showWarning slide gone returns null`; `showWarning element warning returns slide and element`;
    `showWarning slide warning returns null element`.
  - `WarningsMenu.render.test.tsx`: `WarningsMenu no warnings renders nothing`;
    `WarningsMenu all slides gone renders nothing`;
    `WarningsMenu two warnings shows the count and lists their texts`;
    `WarningsMenu anchored entry click calls onShow with slide and element`;
    `WarningsMenu slide warning click calls onShow with null element`;
    `WarningsMenu unanchored entry is aria-disabled and focusable`;
    `WarningsMenu entry whose slide is gone is neither listed nor counted` (3 warnings, 1 on a
    removed slide → trigger says 2);
    `WarningsMenu 50 warnings shows them all and no more line`;
    `WarningsMenu 51 warnings shows 50 and a 1 more line`;
    `WarningsMenu warnings past the snapshot cap are counted in more` (`total` 600, 500 given);
    `WarningsMenu gone entries before the cut do not shift the count` (60 warnings, 5 gone among
    the first 50 → 50 entries, "5 more");
    `WarningsMenu hostile text renders as cleaned text` (`text` written
    `"<img src=x onerror=alert(1)>‮evil\nline"` and a slide title holding `‮` → no
    `img` element; entry `textContent` contains `<img src=x onerror=alert(1)>`, `evil line`, and
    no U+202E).
  - `ActionMenu.render.test.tsx`: `ActionMenu disabled entry does not call onSelect`;
    `ActionMenu arrow keys reach disabled entries`; `ActionMenu no entries focuses the list`;
    `ActionMenu entries replaced while open keep focus in the menu`;
    `ActionMenu custom trigger replaces the burger`; `ActionMenu className goes on the root`.
  - `ui/e2e/480-warnings-menu.cjs` (read `docs/agents/ui-e2e.md` first and use its deck-setup
    helpers; French labels): a deck whose list on slide 2 is past its `max` → the menu lists the
    warning; clicking it while slide 1 shows → slide 2 shows with that element selected.
- [ ] **Step 2: Run** `cd ui && bun test showWarning WarningsMenu ActionMenu` → FAIL.
- [ ] **Step 3: Implement**; add the keys to all 20 `ui.ftl`.
- [ ] **Step 4: Run** `cd ui && bun test && bunx tsc -b`, `just check`, `just e2e 4999` (fresh
  `OKU_SLIDES_PATHS__DATA`/`__DECKS` temp dirs) → PASS.
- [ ] **Step 5: Commit** `feat(ui): deck warnings menu in the header (t-1869)`.

### Task 3: An element's issues as notes in its panel (Rust)

**Files:**
- Modify: `crates/oku-slides-session/src/element_panel.rs:32-101`
- Test: `crates/oku-slides-session/src/element_panel_tests.rs`
- Modify: `crates/oku-slides-i18n/src/locales/*/session.ftl` (20 locales)

**Interfaces:**
- Consumes: the `read` the panel already holds (`element_panel.rs:34`) plus
  `crate::charts::inline_lists(deck, &self.registry)` filtered to this slide and element;
  never `deck_issues()` (a second read).
- Produces: `p.notes` gains, after the existing notes, one line per issue whose
  `slide == Some(slide)` and `element == Some(element)` (any view kind), as
  `issue.message.localize(l)`, except `issue-list-pending` (the panel already says
  `session-element-param-pending`) and `issue-list-cell-invalid` (the cell marks of Task 4 say
  it). `fn issue_notes(issues: impl Iterator<Item = &Issue>, l: &Localizer) -> Vec<String>`
  keeps at most `NOTES_MAX = 16`, then one `session-element-notes-more { $count }` note (new key
  after `session-element-param-pending`). English:
  `session-element-notes-more = { $count -> [one] { $count } more issue *[other] { $count } more issues }`.

- [ ] **Step 1: Failing tests**
  - `element_panel_cut_list_shows_the_cut_issue_as_a_note` (fr; equals the localized issue;
    differs from en).
  - `element_panel_truncated_chart_shows_a_note`.
  - `element_panel_pending_list_shows_one_note`.
  - `element_panel_issue_of_another_element_is_ignored`.
  - `element_panel_slide_level_issue_is_ignored`.
  - `element_panel_refused_cells_are_not_notes`.
  - `element_panel_two_issues_show_two_notes` (list cut and a missing column).
  - `element_panel_unknown_element_is_none`.
  - `issue_notes_past_notes_max_end_with_a_count` (20 issues built in memory → 16 notes and
    "4 more").
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-session -E` with each
  name above as `test(=element_panel_tests::<name>)` → FAIL.
- [ ] **Step 3: Implement**; add the key to all 20 `session.ftl`.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-session` → PASS.
- [ ] **Step 5: Commit** `feat(session): element issues as notes in its panel (t-1870)`;
  update `crates/oku-slides-session/ARCHITECTURE.md` if it describes the panel's notes.

### Task 4: Mark refused cells in ListTable, catalog v9 (Rust + UI)

**Files:**
- Modify: `crates/oku-slides-core/src/list_view.rs` (near `ResolvedList` `:43`; export from `lib.rs`)
- Modify: `crates/oku-slides-render/src/list_views.rs:35-156`, `lib.rs:58`, `views.rs:103`,
  `list_views_tests.rs:104,401`
- Modify: `crates/oku-slides-session/src/list_read.rs` (`ListRead.refused`, `read_lists`),
  `list_cache.rs` (cell lookup), `element_panel.rs:52-99`, `agent/forms.rs:392-470`
- Modify: `crates/oku-slides-a2ui/src/list.rs:12-32`, `message.rs:9`, `message_tests.rs:76`,
  `ARCHITECTURE.md:4,17`, `playbook/entries.rs:412`, `component_tests.rs:463-464,506`
- Modify: `crates/oku-slides-session/src/agent/forms_tests.rs:653`; review and accept the five
  insta snapshots under `crates/oku-slides-session/src/agent/snapshots/` that pin the catalog id
  (`receipt_full_matches_snapshot`, `turn_surface_done_matches_snapshot`,
  `frozen_choice_with_answer_shows_it`, `confirm_is_a_modal_with_two_buttons`,
  `choice_with_anchor_goes_to_sheet`): only the id line may change
- Regenerate: `ui/src/a2ui/fixtures/agent-surfaces.json` and `playbook.json`
  (`OKU_UPDATE_FIXTURES=1 cargo nextest run -p oku-slides-session -p oku-slides-a2ui`; the diff
  holds only `invalid`, `invalid_count` and the catalog id)
- Modify: `ui/src/a2ui/catalog.tsx:32,180,208-217,633-640`, `ui/src/a2ui/ListDataHeader.tsx:11-22`,
  `ui/src/a2ui/ListTable.tsx:110,170,187-216,397,448-460,488-505,635-660`, `ListTable.css:11`,
  `ListTable.render.test.tsx`, `ListTableNested.render.test.tsx`,
  `catalog.schemas.render.test.tsx`; if `ListTable.tsx` passes 700 lines, move the refused-cell
  pieces into `ui/src/a2ui/listRefused.tsx`
- Modify: `crates/oku-slides-i18n/src/locales/*/ui.ftl` (20 locales)
- Modify: spec `docs/superpowers/specs/2026-11-21-data-entities-design.md`: new section
  `## Plan calls (follow-up B plan, 2026-11-29)` with decisions 3-9 and "catalog v9"
- Modify: `ARCHITECTURE.md` of core, render, session and a2ui where they list these types

**Interfaces:**
- Core: `pub const LIST_INVALID_MAX: usize = 256;`
  `pub struct RefusedCell { pub row: String, pub column: String }` (`row` the row id; `column`
  the list field name), `pub struct RefusedCells { pub cells: Vec<RefusedCell>, pub count: u32 }`
  (cells pushed while `cells.len() < LIST_INVALID_MAX`, in row order; `count` incremented for
  every one), `pub type RefusedByView = BTreeMap<ViewKey, RefusedCells>`.
- Render: `read_lists` becomes `pub` and is exported from `lib.rs:58` with `ReadLists`, in place
  of `resolve_lists`, which is deleted. `ReadLists` gains `pub refused: RefusedByView`; `lists`
  and `issues` become `pub`, `base_cells` stays `pub(crate)`. `list()` takes `&mut RefusedCells`
  for its view; the `ListCell::Invalid` arm pushes the cell and the Task 1 per-column tally keeps
  counting for the issue (the issue's `count` per column, `RefusedCells.count` per view). Callers:
  `session/src/list_read.rs:63`, `render/src/views.rs:103` (ignores `refused`),
  `list_views_tests.rs:104,401`.
- Session: `ListRead.refused: RefusedByView`; `ListCache::cell(&self, base: &str, row: &str, data_column: &str) -> Option<&DataCell>`
  (`data_column` the data column id, as `CellKey` holds). `ListHeader` gains
  `invalid: Vec<CellRef>`, `invalid_count: u32`, `invalid_text: BTreeMap<String, BTreeMap<String, String>>`
  (row → list field → raw text). For each bound list, `element_panel` reads
  `read.refused.get(&ViewKey { slide, element, param })`, copies `cells` to `invalid` (as
  `CellRef { row, column }`) and `count` to `invalid_count`. For non-read-only lists only, and
  rich columns only, it maps the field to its data column through the binding's `fields`, reads
  the raw cell (overlay `Table::cell` → `CellRead::Overlay`, else `ListCache::cell`), and keeps
  it when it is `DataCell::Text`, whole, while the panel's total stays within
  `INVALID_TEXT_BYTES = 256 * 1024`; later cells get no text. `forms.rs` merges `invalid_text`
  into the field's `{key}-markdown` map as is (the markdown the parser refused; never escaped,
  never cut).
- A2UI: `pub struct CellRef { pub row: String, pub column: String }` (`Debug, Clone, PartialEq,
  Serialize, Deserialize, schemars::JsonSchema`, `#[serde(deny_unknown_fields)]`);
  `ListData.invalid: Vec<CellRef>` and `ListData.invalid_count: u32`, both required;
  `ListData::INVALID_MAX = 256`, `CellRef::ID_MAX = 256`. Bounded where the host builds them, as
  `VIEWS_MAX` and `CHOICES_MAX`: `element_panel` leaves out of `invalid` a cell whose `column`
  exceeds `ID_MAX` chars (still counted); row ids are at most 64 ASCII, so UTF-16 and char counts
  agree. zod: `invalid: z.array(z.object({ row: z.string().max(256), column: z.string().max(256) }).strict()).max(256)`,
  `invalid_count: z.number().int().nonnegative()`, refined `invalid_count >= invalid.length`;
  `ListColumn.key` (`catalog.tsx:180`) gains `.max(256)`. The `data={…}` mapping at
  `catalog.tsx:633-640` adds `invalid: data.invalid, invalidCount: data.invalid_count`; TS
  `ListData` props gain `invalid: CellRef[]`, `invalidCount: number`. A session test asserts
  `ListData::INVALID_MAX == LIST_INVALID_MAX`.
- UI: ListTable keeps one marker, `data-invalid` on the `td` (`ListTable.tsx:397`), set when the
  cell is flagged by `useInvalid` or listed in `data.invalid`; listed cells are looked up in a
  `Set` keyed `JSON.stringify([row, column])` (row ids may hold `/`). A listed cell carries its
  message (`t("ui-list-cell-refused")`, or `t("ui-list-cell-refused-query")` when `readOnly`) in
  a visually hidden `<span id>` inside the `td`; the cell's control (rich button, input, select)
  gets `aria-invalid="true"` and `aria-describedby` that id; a read-only cell's `lt-read` span
  (`ListTable.tsx:170`) gets `tabIndex={0}` and the same `aria-describedby`. The rich button's
  `aria-label` names the column and the refusal. A listed rich cell with text in `markdown` shows
  it as plain text (empty: a visible `t("ui-list-cell-refused-empty")` placeholder) and its
  `RichPopover` shows `message` above the editor, referenced by the editor through
  `RichTextField`'s `help` (`describedBy`). A listed rich cell without text (budget spent) opens
  no popover; its message is `t("ui-list-cell-refused-unread")`. When
  `invalidCount > invalid.length`, a hint under the table shows
  `t("ui-list-cells-refused-more", { count: invalidCount - invalid.length })`. The mark follows
  `data.invalid`: it goes when the next `ListData` no longer lists the cell, and stays after an
  edit the field still refuses.
- Fluent keys (English): `ui-list-cell-refused = This value does not fit this field, so the slide
  shows nothing here. Edit it to fix it.`; `ui-list-cell-refused-query = This value does not fit
  this field, so the slide shows nothing here. The query decides it.`;
  `ui-list-cell-refused-unread = This value does not fit this field and is too long to show here.`;
  `ui-list-cell-refused-empty = (refused value)`;
  `ui-list-cells-refused-more = { $count -> [one] { $count } more cell does not fit *[other] { $count } more cells do not fit }`.

- [ ] **Step 1: Failing tests**
  - render: `read_lists_refused_rich_cell_is_listed`; `read_lists_out_of_range_number_is_listed_refused`;
    `read_lists_refused_choice_and_asset_cells_are_listed`; `read_lists_empty_cell_is_not_refused`;
    `read_lists_refused_cells_past_the_cap_are_counted` (300 refused → 256 cells, count 300).
  - a2ui: rename `catalog_id_is_v8_in_rust_and_ts` to `catalog_id_is_v9_in_rust_and_ts`;
    `list_data_with_invalid_round_trips` (JSON holds `invalid_count`);
    `cell_ref_with_unknown_field_is_rejected`.
  - session: `element_panel_refused_rich_cell_reaches_list_data_and_markdown` (hostile raw text
    `<img src=x onerror=alert(1)> [x](javascript:alert(1))` equal byte for byte in
    `{key}-markdown`); `element_panel_refused_overlay_cell_text_comes_from_the_overlay`;
    `element_panel_refused_base_cell_text_comes_from_the_cache`;
    `element_panel_other_element_refused_text_is_absent` (A's panel holds no text of B's cells);
    `element_panel_refused_number_cell_is_listed_without_text`;
    `element_panel_query_list_refused_cell_has_no_text`;
    `element_panel_refused_text_past_the_budget_is_left_out` (cells of 100 KiB: the third has no
    text, still listed); `element_panel_edited_refused_cell_is_no_longer_listed`;
    `element_panel_edit_still_refused_stays_listed`; `list_data_invalid_max_equals_core_cap`.
  - UI `catalog.schemas.render.test.tsx`: `ListData schema rejects 257 invalid cells`;
    `ListData schema rejects a 257-char row`; `ListData schema rejects count below cells`;
    `ListData schema rejects invalidCount`; `catalog id is v9`.
  - UI `ListTable.render.test.tsx` (CodeMirror pattern at `:445`):
    `ListTable refused cell is marked and its popover explains`;
    `ListTable refused cell message is reachable without title` (`aria-describedby` target text);
    `ListTable refused number cell is marked without a popover`;
    `ListTable refused cell of a query list says the query decides and opens no popover`;
    `ListTable refused cell hostile text shows as plain text` (no `img` and no
    `a[href^="javascript"]` in the cell or popover; the editor's `textContent` equals the raw
    text); `ListTable refused rich cell without text opens no popover`;
    `ListTable cell both flagged and listed has one marker`;
    `ListTable row id with a slash is marked alone`;
    `ListTable shorter invalid list unmarks the cell`;
    `ListTable refused cells past the cap show the more hint`.
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-render -p oku-slides-a2ui -p oku-slides-session -E` with each Rust name above as `test(=<module>::<name>)`,
  and `cd ui && bun test ListTable catalog.schemas` → FAIL.
- [ ] **Step 3: Implement** core types, render collection, `read_lists` export, `ListCache::cell`,
  session `ListRead.refused`, `ListHeader`, `forms.rs`, `ListData` and catalog v9 both sides,
  every consumer listed above, `ListTable` marking, keys in 20 `ui.ftl`, the spec section, the
  `ARCHITECTURE.md` files; regenerate both fixtures.
- [ ] **Step 4: Run** `just test` (background, it is long) and `just check` → PASS;
  `cargo insta review` shows only id-line changes.
- [ ] **Step 5: Commit** `feat: mark list cells their field refuses, A2UI catalog v9 (t-1871)`.

### Task 5: Help: undo on shared data

**Files:**
- Modify: `docs/aide/en.json` and `docs/aide/fr.json`, slide `s-editer`, block `b-editer`, a new
  bullet right after "One gesture, one undo" (around `en.json:176-184`, `fr.json:176-182`)
- Test: `crates/oku-slides-session/src/help_tests.rs`

**Interfaces:** same run shape as the bullet above it: a bold run, then a plain run. Exact copy
of each run (the code spans below are delimiters, not part of the text):
- en: bold `Shared data`, plain `: undoing an edit to data that several lists, tables or charts show changes all of them.`
- fr: bold `Données partagées`, plain ` : annuler une modification de données que montrent plusieurs listes, tableaux ou graphiques les change toutes.`
  whose first character is U+00A0 (as `fr.json:182`).

- [ ] **Step 1: Failing test** `help_search_finds_undo_on_shared_data` in both languages (search
  "shared data" in en, "données partagées" in fr → hit on slide `s-editer`), modeled on
  `help_tests.rs:296-338`.
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-session -E 'test(=help_tests::help_search_finds_undo_on_shared_data)'` → FAIL.
- [ ] **Step 3: Add** the two bullets.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-session -E 'test(/^help_tests::/)'` → PASS.
- [ ] **Step 5: Commit** `docs(help): undo on shared data changes every view (t-1872)`, trailer
  `Reviewed-by: /review` (the commit holds a Rust test).

### Task 6: Gate

- [ ] `just ci` → PASS.
- [ ] Run the app (`run-oku-slides` skill, fresh `OKU_SLIDES_PATHS__DATA`/`__DECKS` temp dirs) on
  a deck built for it (a list past its `max` on slide 2, two views on one data, an unparsable rich
  cell, a number out of range, a query list with a refused cell, a failing query; saved under the
  temp decks dir, not committed): screenshot the header menu, the click selecting the element,
  the panel note and the marked cells with the popover, at default and narrow window width.
- [ ] `/review` the branch, then land per the root `AGENTS.md` workflow; mark t-1873 done and
  close t-1855, t-1857, t-1859.

## Deferred

- Typst warnings stay unanchored: their spans would need mapping back to slides through the
  render worker; a later task can add it.
- `Warning` and `Issue` stay two types: `Issue` carries a `Message` the CLI localizes later,
  `Warning` is the localized view of it.
- `issue-list-cut` has no param arg: two cut lists in one element give two alike notes.
- The panel's marks and the header's counts come from two reads and can differ for a moment
  after an edit from another view.
