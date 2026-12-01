# Data entities plan A: lifts that converge and tolerate Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Fewer flat lists end up inline and read-only.
- A stored deck's inline flat list lifts into deck data even when it has a stale column, bad ids, too many rows or mistyped values, and nothing is lost.
- A pack that makes a list flat mid-session lifts it at once.
- Two peers opening the same file lift into the same data.
- The CLI lifts as the app does.
- Links in rich data cells are checked like links in rich params.

**Architecture:**
- **New origin.** `prepare_ops` gains `Origin::Stored`, under which `list_site` tolerates faults and records warnings instead of refusing.
- **One lift path.** The session's open-time lift becomes one public function, `lift_stored`. It prepares each view with a seeded `IdGen` (`oku_slides_data::seeded_ids`) and commits with the replica message `oku-lift`.
  - `data_lost`, authors, history and `PREVIOUS` skip that message, as they skip compactions.
  - The CLI calls the same function.
  - `apply_ops_inner` runs it on `next` when a batch changes the pins.
- **Links.** `validate` walks the manual cells of rich list fields with the link and highlight checks of rich params.

**Tech Stack:** Rust (data, core, replica on Loro 1.17.1, session, cli crates; Fluent; speculoos; nextest).

**Spec:** `docs/superpowers/specs/2026-11-21-data-entities-design.md`. The relevant parts are the phase 1b "Plan calls" (every flat list is a view, rows past the schema `max` are cut at render, and the merged state is kept and reported) and the invariant "Markdown round trips must never lose text". Phase 1b plan: `2026-11-28-data-entities-phase1b.md`. Follow-up B: `2026-11-29-data-entities-warnings.md`.

**Oku:**
- Sub-tasks under t-1850: Task 1 t-1889, Task 2 t-1890, Task 3 t-1891, Task 4 t-1892, Task 5 t-1893, Task 6 t-1894; each commit cites its sub-task and tickets.
- Task 1 delivers t-1852 and t-1858.
- Task 2 delivers t-1850 and t-1854.
- Task 3 delivers t-1851, Task 4 t-1853 and Task 5 t-1856.
- Each ticket is marked done (`oku cli task done --project slider --id t-N --result "…"`) when its commit lands.

## Decision: data id for lifts (t-1852)

**Findings.**
1. `move_element` keeps the id of the element and its descendants, even when the element moves to another slide (`crates/oku-slides-core/src/ops/moving.rs:3-6`). The replica pairs the moved node through `Moved`, not by id (`crates/oku-slides-core/src/replica/AGENTS.md:24`).
2. Element ids are unique per slide, not per deck:
   - `add_slide` checks duplicates only inside the new slide (`ops/edit.rs:133-141`);
   - `add_element` checks against its own slide's `element_ids()` (`ops/edit.rs:113,288`; doc "ids free in the slide", `ops/mod.rs:225`);
   - `validate` resets `seen` per slide (`validate.rs:323,346`).

   So `(element, param)` does not name a view; `(slide, element, param)` does.
3. A move before the lift is part of the state both peers read, so both see the same slide. A move after the lift carries the binding and its data id along.
4. The lift draws the data, generation, column and row ids through one `IdGen` (`prepare_view.rs:175-195`: `fill_ids`, then the data id). The binding's `fields` map schema columns to column ids (`prepare_list.rs:219-224`). A deterministic data id with random column ids would leave the two peers' bindings pointing at different columns after the last-writer-wins merge of `data/<id>`, so every id must be deterministic.
5. The name comes from `default_name` over the deck's names (`prepare_view.rs:196-200`), which is already deterministic for one deck state.
6. A `data/<id>` key is last-writer-wins on its container (`replica/data.rs`). `data_lost::touched` (`replica/data_lost.rs:100-123`) counts every change the winner never saw. A concurrent identical lift would therefore report `issue-data-edits-lost`.
7. The chart and table lift at open goes through the same loop (`session/src/charts.rs:60-69`, `inline_view_ops`), so one helper serves both, including t-1690's chart lift.

**Decision.**
- **Seeded ids.** Lifts of stored decks (open, CLI, pack change) draw ids from `seeded_ids(&[slide, element or "", param])`: the first 8 hex characters of `sha256(len-prefixed parts ‖ n)` for n = 0, 1, …, skipping taken ids. That gives one sequence per view op. User batches keep `new_id`.
- **Lift commit.** The open lift commits with message `oku-lift` (`LIFT`). `data_lost::touched`, `authors`, `history` and `tags::changed_in` skip it, as they skip `oku-compact*`.
- **Names (t-1858).** The name is deterministic, so concurrent open-time lifts converge on one data with one name. Concurrent user-op lifts keep today's reported `issue-data-name-taken` (spec: merged states kept and reported).

## Decisions

1. **Origin.** Tolerance applies only under the new `Origin::Stored`. External batches are refused exactly as today (`prepare_list_tests.rs:277` stays).
2. **Tolerant lift** (t-1850):
   - **Stale key:** it becomes an extra `Text` column after the schema columns, which the binding does not map. Its cell holds a string as is, rich text as markdown, a number or bool as JSON text, and a nested list as compact JSON text.
   - **Bad row id:** an invalid id is redrawn, as a repeated id already is.
   - **Row count:** every row up to `MAX_ROWS` is lifted. Rows past the schema `max` are cut at render (`issue-list-cut`). Fewer than `min` rows are lifted as they are.
   - **Out-of-bounds values:** a number out of bounds, a choice outside its values, or a text past its param's length is stored as is. The render refuses and marks the cell (follow-up B).
   - **Uncastable values:** a value its column type cannot hold makes a Plain, Rich or Choice column `Text` (still mapped). A Number or Flag column keeps its type and mapping: the value is Null there and its text goes to one unmapped `Text` column `<column>_text` (`_text_2`, … when taken), so valid values keep rendering (ruling at execution, Task 2 review).
   - **Still kept inline:** a cell over `MAX_TEXT_BYTES`, or a deck already at `MAX_DATA`, still fails the lift. That list stays inline with `issue-list-inline-kept`.
3. **Warnings.** Each tolerated fault gives one anchored warning per (view, kind):
   - `issue-list-lift-column-kept` (`param`, `column`);
   - `issue-list-lift-column-text` (`param`, `column`, `kept`);
   - `issue-list-lift-ids-redrawn` (`param`, `count`).

   They are logged at open, printed by the CLI, and become the batch notice at set_widget.
4. **Pack change** (t-1851): `apply_ops_inner` lifts on `next` with the new registry when the pins change, in the same commit and undo step.
5. **CLI** (t-1853): `load_bundle` (render, open) and `check`'s JSON branch lift through `oku_slides_session::lift_stored`, and `check` prints `inline_lists` issues.
6. **Links** (t-1856): bound rich cells get the rules of rich params (`validate.rs:483-491`). `is_safe_link` moves to `link.rs` next to `encode_link_url`. The allowed schemes are `http://`, `https://` and `mailto:` (`validate.rs:556-559`, `typst/oku-slides/src/content.typ:47-50`). TS is not changed: the editor only creates those (`ui/src/textEdits.ts:90`).

## Global Constraints

- **Fluent.** Every new key goes to all 20 locales (`crates/oku-slides-i18n/src/locales/*`), in the same key order and translated (never English copied), English first.
  - Plurals use `{ $count }` in a selector.
  - French puts a U+00A0 before `:`.
- **Tests.** Rust tests go in sibling `x_tests.rs` with speculoos. Localized output is tested on the `Message` id and args plus fr ≠ en, never on English text.
- **Id drawing.** Ids are drawn only inside `prepare_ops`, through the `IdGen` it is given. `seeded_ids` is an `IdGen` source, never called to build an id by hand.
- **Loro.** Loro stays at 1.17.1. A replica behavior this plan relies on is proven by a two-peer test in `replica/`.
- **Formats.** No format bump: a commit message is not layout (`REPLICA_FORMAT` 12, `replica/mod.rs:94`).
- **Dependencies and dead code.** No new dependencies: `sha2` is already a dependency of `oku-slides-data`. No dead code: delete what a change leaves unused.
- **Fallbacks.** No silent fallback: every tolerated fault is a warning.
- **ARCHITECTURE.md.** Each touched directory's `ARCHITECTURE.md` is updated in the commit that changes what it describes and stays at most 50 lines. Core is at 49; replica, session and cli are at 50. Check with `wc -l`.
- **AGENTS.md.** A changed rule updates the nearest `AGENTS.md` in the same commit (data `AGENTS.md:11`, replica `AGENTS.md`).
- **Commits.** The message goes in a git-ignored file under `.superpowers/sdd/` and is committed with `git commit -F`, with the trailer `Reviewed-by: /review` after the task's review and no Co-Authored-By line. Subagents stage; the controller commits.
- **nextest.** Filters name exact tests (`test(=mod::name)`, joined by `|`) and use `--no-tests=fail`.
- **App runs.** Any app run uses fresh `OKU_SLIDES_PATHS__DATA` and `OKU_SLIDES_PATHS__DECKS` temp dirs.

## Review Focus

1. **Two peers, one file.** Two peers open the same file holding an inline list, lift it concurrently, then merge. The result must be one data and one name, an empty `lost` list, and equal decks. A real edit made after the lift on one peer is still reported lost against a concurrent regeneration. Tests in Task 1.
2. **Duplicated slides.** Two slides, each with an element `fr` holding inline `etapes`, lift into two distinct data. Test in Task 1.
3. **Text is never lost.** Every inline text survives the tolerant lift: a stale nested column, an `étape-1` id, 300 rows under `max: 8`, and `"abc"` under a number column. Tests in Task 2.
4. **Undo.** A pack write that makes a list flat lifts it in the same undo step, and undo brings back both the inline list and the old pack. Test in Task 3.
5. **Hostile links.** A `javascript:` link in a bound rich cell raises `issue-unsupported-link` on its element, in the CLI and in the session. Test in Task 5.

---

### Task 1: Seeded lift ids and the `oku-lift` commit (t-1852, t-1858)

**Files:**
- Modify: `crates/oku-slides-data/src/ids.rs` (add `seeded_ids`), its tests in `ids_tests.rs`, `lib.rs` re-export
- Modify: `crates/oku-slides-data/AGENTS.md:11`. New wording: "Draw a new id only through new_id, or through seeded_ids for a lift of a stored deck, both passed to prepare_ops as its IdGen; check it with valid_id; never build an id by hand."
- Modify: `crates/oku-slides-core/src/replica/compact.rs:19-29`:
  - add `pub(super) const LIFT: &str = "oku-lift"`;
  - rename `is_compaction` to `is_housekeeping` (compactions or a lift);
  - update its callers `authors.rs:39`, `history.rs:96` and `tags.rs:199`.
- Modify: `crates/oku-slides-core/src/replica/data_lost.rs:100-123`. `touched` walks each change in the span, as `tags.rs:189-209` does, and skips `LIFT` changes. Add `#[cfg(test)] #[path = "data_lost_tests.rs"] mod data_lost_tests;`.
- Create: `crates/oku-slides-core/src/replica/data_lost_tests.rs`
- Modify: `crates/oku-slides-core/src/replica/mod.rs:500-505` (`pub fn apply_lifted`) and `crates/oku-slides-core/src/sources.rs:400-405` (`SourceBundle::apply_lifted`)
- Modify: `crates/oku-slides-session/src/charts.rs:31-69`. `lift_inline_data` builds a `PrepareCtx` per op with `seeded_ids(&[slide, element.unwrap_or(""), param])`, and `lift_inline_sources` calls `apply_lifted`.
- Modify: `crates/oku-slides-core/src/replica/AGENTS.md`. Add the rule: "Commit an open-time lift with LIFT through apply_lifted and nothing else; data_lost, authors, history and PREVIOUS skip it like a compaction. (plan:2026-11-30-data-entities-lifts, t-1852)"
- Modify: `crates/oku-slides-core/src/replica/ARCHITECTURE.md:48`. It names the skipped messages: add `oku-lift` while condensing elsewhere to stay at 50 lines.

**Interfaces:**
- Produces: `pub fn seeded_ids(parts: &[&str]) -> impl FnMut(&dyn Fn(&str) -> bool) -> String`. Each part is hashed as its byte length (u64 LE) then its bytes, followed by the counter `n` (u64 LE). It returns `hex(sha256)[..NEW_ID_CHARS]` for the first `n ≥ 0` whose id is not taken, and the counter persists across calls.
- Produces: `DeckReplica::apply_lifted(&mut self, deck: &Deck) -> Result<(), ReplicaError>`, which is `apply_marked(deck, KnowledgeSync::Unchanged, Some(LIFT))`. Also `SourceBundle::apply_lifted(&mut self, deck: Deck) -> Result<(), SourcesError>`, like `apply_silent` with the knowledge left unchanged.
- Consumes: `prepare_ops`, `PrepareCtx` (`core/src/prepare.rs:33-50`).

- [ ] **Step 1: Failing tests**
  - `ids_tests.rs`:
    - `seeded_ids_same_parts_give_the_same_sequence`: two generators over `["s","fr","etapes"]` yield the same 5 ids, all `valid_id` and 8 chars long.
    - `seeded_ids_other_slide_gives_other_ids`: `["s2","fr","etapes"]` differs from `["s","fr","etapes"]`.
    - `seeded_ids_parts_are_not_concatenated`: `["ab","c"]` and `["a","bc"]` differ.
    - `seeded_ids_skip_a_taken_id`: the first id marked taken yields the second id of a fresh generator.
  - `data_lost_tests.rs`, built on the `peers`/`merged` helpers of `replica/data_tests.rs:380-405`:
    - `concurrent_identical_lifts_report_nothing_lost`: peers `a` and `b` from one snapshot each `apply_lifted` the same lifted deck, which adds data `d9` with its table. Both merges give `lost` empty, `a.deck() == b.deck()`, and `d9` once.
    - `edit_after_a_lift_is_still_reported_lost`: `a` applies `apply_lifted` and then edits a cell of `d9` with `apply`. `b` applies `apply_lifted` and then replaces `d9`'s generation. `lost == [d9]` on both peers.
    - `lift_commit_is_no_history_step_nor_author`: after `apply_lifted`, `history` has no new version and `authors` adds nothing.
  - `charts_tests.rs`:
    - `open_lift_ids_are_the_same_on_two_reopens`: open the same saved file in two sessions; the data ids, column ids, row ids and names are equal.
    - `open_lift_of_same_element_id_on_two_slides_draws_two_data`: two slides each hold an element `fr` with inline `etapes`; the result is two data with distinct ids, named `etapes` and `etapes_2`.
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-data -p oku-slides-core -p oku-slides-session -E 'test(=ids_tests::seeded_ids_same_parts_give_the_same_sequence) | test(=ids_tests::seeded_ids_other_slide_gives_other_ids) | test(=ids_tests::seeded_ids_parts_are_not_concatenated) | test(=ids_tests::seeded_ids_skip_a_taken_id) | test(=replica::data_lost_tests::concurrent_identical_lifts_report_nothing_lost) | test(=replica::data_lost_tests::edit_after_a_lift_is_still_reported_lost) | test(=replica::data_lost_tests::lift_commit_is_no_history_step_nor_author) | test(=charts::charts_tests::open_lift_ids_are_the_same_on_two_reopens) | test(=charts::charts_tests::open_lift_of_same_element_id_on_two_slides_draws_two_data)'` → FAIL. Adjust the module paths to what `cargo nextest list` prints.
- [ ] **Step 3: Implement** the interfaces above. `lift_inline_data` still uses `Origin::Host` in this task; Task 2 switches it to `Stored`.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-data -p oku-slides-core -p oku-slides-session` → PASS. Run the Loro probe tests (`-E 'binary(/loro_.*probe/)'`) as well, and expect them unchanged.
- [ ] **Step 5: Commit** `feat(core,session): converging ids and lift commits for open-time lifts (t-1852, t-1858)`.

### Task 2: Tolerant lift of stored inline lists; clean open (t-1850, t-1854)

**Files:**
- Modify: `crates/oku-slides-core/src/prepare.rs:25-31`. Add `Origin::Stored`, documented as "a stored deck's own content, lifted at open, by the CLI or after a pack change: its inline flat lists lift tolerantly".
- Modify: `crates/oku-slides-core/src/prepare.rs:150-200`. `lifter` receives `tolerant: ctx.origin == Origin::Stored`.
- Modify: `crates/oku-slides-core/src/prepare_view.rs` (`Lifter` gains `tolerant: bool`) and `crates/oku-slides-core/src/prepare_list.rs:166-236` (`list_site`).
- Modify tests: `crates/oku-slides-core/src/prepare_list_tests.rs`
- Modify: `crates/oku-slides-session/src/charts.rs:60-69` (`Origin::Stored`). Tolerated warnings are logged with `log_issues(.., IssuesAt::Open)` in `lift_inline_sources`.
- Modify tests: `crates/oku-slides-session/src/charts_tests.rs:144-160`:
  - `open_keeps_and_reports_an_inline_flat_list_with_a_stale_nested_column` and `..._with_an_invalid_row_id` become lift assertions, renamed `open_lifts_…`;
  - `assert_kept_inline` stays for the over-`MAX_TEXT_BYTES` case.
- Modify: `crates/oku-slides-i18n/src/locales/*/core.ftl` (3 keys, 20 locales)
- Modify: `crates/oku-slides-core/ARCHITECTURE.md:8` and `crates/oku-slides-session/ARCHITECTURE.md:24`. Inline flat lists now lift tolerantly, and `issue-list-inline-kept` remains only for a cell or deck past the data caps. The core file must stay at 50 lines at most.

**Interfaces:**
- Under `tolerant`, `list_site` no longer refuses for `rows.len() > spec.max_items()` or `< spec.min`. It cuts nothing, and refuses only past `MAX_ROWS` (`DataFault::ListTooLarge { max: MAX_ROWS }`).
- **Ids:** an invalid or repeated id gives `None`, so the id is drawn; every redrawn id is counted.
- **Stale keys:** an unknown key becomes a column appended after the schema columns, in first-seen order: `NewColumn { id: None, name: key, ty: Some(ColumnType::Text) }`. Its cells come from `stale_text(&Value) -> DataCell`: string → `Text`, number/bool → `Text(json)`, array/object → `Text(compact json)`, null → `Null`.
- **Values that fail `param_value`:** a choice out of range, a number out of bounds, or a too-long text is stored by `raw_cell(&Value)`: string → `Text`, number → `Number`. A type mismatch marks the column for `Text`. After the row loop, each marked column is rewritten to `Text`, with every cell of it as text (`Number(x)` → its JSON text, `Bool` → `"true"`/`"false"`).
- **Hard limit:** a text over `MAX_TEXT_BYTES` still refuses the lift (`CellTooLong`).
- **Warnings:** pushed into `self.warnings` as `Issue { slide, element, message }` from `target`:
  - `issue-list-lift-column-kept` (`param`, `column`), one per stale column;
  - `issue-list-lift-column-text` (`param`, `column`, `kept`), one per column made Text or spilled into `kept`;
  - `issue-list-lift-ids-redrawn` (`param`, `count`), once when count > 0.
- **Binding:** `fields` maps only the schema columns. The stale columns are in the data and absent from `fields`.
- **English text:**
  - `issue-list-lift-column-kept = List “{ $param }” has a column “{ $column }” its widget no longer has: kept in its data`
  - `issue-list-lift-column-text = List “{ $param }”: values of “{ $column }” that do not fit the field were kept as text in “{ $kept }”`
  - `issue-list-lift-ids-redrawn = List “{ $param }”: { $count -> [one] { $count } item id was * [other] { $count } item ids were } replaced`

- [ ] **Step 1: Failing tests**
  - `prepare_list_tests.rs`, using a `prepare_stored` helper (Origin::Stored):
    - `stored_lift_invalid_item_id_is_redrawn_and_warned`: `étape-1` is redrawn, the text is kept, and the warning has `issue-list-lift-ids-redrawn` with count 1.
    - `stored_lift_stale_column_is_kept_unmapped`: `notes: [{id,n}]` becomes column `notes` holding JSON text that contains `"Une note"`, absent from `fields`, with the warning `column-kept`.
    - `stored_lift_past_max_keeps_every_row`: 300 rows under `max: 8` give 300 rows.
    - `stored_lift_below_min_is_lifted`
    - `stored_lift_string_in_number_column_is_kept_beside_it`: `valeur` stays Number and mapped with Null and `4`; `valeur_text` holds `"abc"`; warning `column-text` with `kept`.
    - `stored_lift_choice_outside_is_stored_as_text`: the column stays Text with the value kept, and there is no warning.
    - `stored_lift_cell_past_max_text_bytes_is_refused`.
    - `lift_invalid_item_id_is_refused` stays as it is (External).
  - `charts_tests.rs`:
    - `open_lifts_an_inline_flat_list_with_a_stale_nested_column` and `open_lifts_an_inline_flat_list_with_an_invalid_row_id`: a binding results, the rendered `texte` fields are unchanged, and `deck_issues()` holds no `issue-list-inline-kept`.
    - `open_keeps_and_reports_an_inline_flat_list_with_a_cell_past_the_data_cap`: uses `assert_kept_inline`.
    - t-1854 `open_that_lifts_leaves_the_tab_clean`: after reopen, `dirty_revision() == None`, `can_undo == false` and `notice == None`.
    - t-1854 `open_raises_no_inline_kept_for_nested_empty_or_slide_lists`: a nested list (the `nested()` widget of `issue_1811`), an empty `etapes: []`, and a slide-level flat list. `deck_issues()` holds no `issue-list-inline-kept`, and the slide-level list is a binding.
  - i18n: the three keys exist in all 20 locales, and the fr text differs from en (the existing locale-completeness test covers presence).
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-core -p oku-slides-session -E 'test(=prepare_list::prepare_list_tests::stored_lift_invalid_item_id_is_redrawn_and_warned) | test(=prepare_list::prepare_list_tests::stored_lift_stale_column_is_kept_unmapped) | test(=prepare_list::prepare_list_tests::stored_lift_past_max_keeps_every_row) | test(=prepare_list::prepare_list_tests::stored_lift_below_min_is_lifted) | test(=prepare_list::prepare_list_tests::stored_lift_string_in_number_column_is_kept_beside_it) | test(=prepare_list::prepare_list_tests::stored_lift_choice_outside_is_stored_as_text) | test(=prepare_list::prepare_list_tests::stored_lift_cell_past_max_text_bytes_is_refused) | test(=charts::charts_tests::open_lifts_an_inline_flat_list_with_a_stale_nested_column) | test(=charts::charts_tests::open_lifts_an_inline_flat_list_with_an_invalid_row_id) | test(=charts::charts_tests::open_keeps_and_reports_an_inline_flat_list_with_a_cell_past_the_data_cap) | test(=charts::charts_tests::open_that_lifts_leaves_the_tab_clean) | test(=charts::charts_tests::open_raises_no_inline_kept_for_nested_empty_or_slide_lists)'` → FAIL. `open_raises_no_inline_kept_…` may already pass; if it does, keep it as a guard and say so in the review.
- [ ] **Step 3: Implement**, and translate the three keys in all 20 `core.ftl`.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-core -p oku-slides-session -p oku-slides-i18n -p oku-slides-import` → PASS. Import still prepares with `Host`, and its behavior is unchanged.
- [ ] **Step 5: Commit** `feat(core,session): tolerant lift of stored inline lists (t-1850, t-1854)`.

### Task 3: Lift lists a pack makes flat, at the pack change (t-1851)

**Files:**
- Modify: `crates/oku-slides-session/src/charts.rs`. Add `pub(crate) fn lift_stored_deck(deck: &mut Deck, labels: &ChartLabels, registry: &WidgetRegistry) -> Lifted`, built from `lift_inline_data`. `Lifted { dropped: Vec<Issue>, warnings: Vec<Issue> }` derives `Debug` and `Default`.
- Modify: `crates/oku-slides-session/src/deck_widgets.rs:446-503` (`apply_ops_inner`). After `apply_all_moving`, if `widgets.is_some()`, call `lift_stored_deck(&mut next, &self.chart_labels, &registry)`; its warnings join `warnings`, and `dropped` is logged.
- Modify: `crates/oku-slides-session/tests/regressions/issue_1811_open_lifts_inline_lists.rs:40-60`. Right after `set_widget(FLAT)`, `etapes` is already a binding, while the render ids and texts are unchanged.
- Modify tests: `crates/oku-slides-session/src/widgets_edit_tests.rs` (or the nearest sibling test file of `set_widget`)
- Modify: `crates/oku-slides-session/ARCHITECTURE.md`. One clause: a pin change lifts newly flat lists in the same step. The file stays at 50 lines.

**Interfaces:**
- Consumes `seeded_ids` and `Origin::Stored` (Tasks 1 and 2).
- The lift runs only in deck mode and only when the pins change. In pack mode `commit_layout_examples` returns earlier, so pack mode is not covered (Deferred).

- [ ] **Step 1: Failing tests**
  - `set_widget_making_a_list_flat_lifts_it_in_the_same_step`: build the `issue_1811` setup, then `set_widget(FLAT)`. `etapes` is a `ListBinding`, the rendered texts are unchanged, and `can_undo` is true. A single `undo` brings back the inline `etapes` and the nested widget.
  - `set_widget_lift_warnings_become_the_notice`: the inline items carry a stale `notes` column, so after `set_widget(FLAT)` the notice holds `issue-list-lift-column-kept` localized in fr.
  - The regression `issue_1811_list_a_pack_made_flat_is_lifted_at_open` is updated as listed in Files.
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-session -E 'test(=widgets_edit::widgets_edit_tests::set_widget_making_a_list_flat_lifts_it_in_the_same_step) | test(=widgets_edit::widgets_edit_tests::set_widget_lift_warnings_become_the_notice) | test(=issue_1811_open_lifts_inline_lists::issue_1811_list_a_pack_made_flat_is_lifted_at_open)'` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-session` → PASS.
- [ ] **Step 5: Commit** `feat(session): lift lists a pack makes flat when its pins change (t-1851)`.

### Task 4: CLI check, render and open lift as the app does (t-1853)

**Files:**
- Modify: `crates/oku-slides-session/src/charts.rs` and `lib.rs`. Export `pub fn lift_stored(sources: &mut SourceBundle, labels: &ChartLabels) -> Result<Lifted, SourcesError>`, which canonicalizes, then calls `apply_lifted` when the deck changed. `Session::lift_inline_sources` calls it. Also export `pub fn inline_lists` and `Lifted`.
- Modify: `crates/oku-slides-cli/src/main.rs:230-264` (`load_bundle`). After the final `read`, call `lift_stored(&mut opened.sources, &ChartLabels::new(l))`, and add `dropped` and `warnings` to `issues` before `log_issues`.
- Modify: `crates/oku-slides-cli/src/main.rs:387-420` (`check`, JSON branch). The same call follows `sources_with_packs` and comes before `report_issues`. Both branches then log `inline_lists(bundle.deck(), &widgets.registry)` into `clean`.
- Create: `crates/oku-slides-cli/tests/regressions/issue_1853_cli_lifts_inline_lists.rs`, declared in its `main.rs`.
- Modify: `crates/oku-slides-cli/ARCHITECTURE.md:9-11`. `load_bundle` lifts inline lists as the app does, and the file stays at 50 lines.

**Interfaces:**
- Consumes `lift_stored` and `inline_lists`. The CLI never writes the input file: the lift stays in memory.

- [ ] **Step 1: Failing tests** (through `oku_slides()`, with a temp data dir):
  - `issue_1853_check_lifts_a_stale_inline_list_and_names_the_tolerated_column`: a JSON deck with an inline `etapes` holding a stale `notes` column. The stderr holds the code `issue-list-lift-column-kept`, does not hold `issue-list-inline-kept`, and the exit is success.
  - `issue_1853_render_draws_a_lifted_list_like_the_app`: `render` of the same deck writes the SVG pages, and `layout.json` lists the `texte` fields of each item.
  - `issue_1853_check_reports_a_list_kept_inline`: a cell over `MAX_TEXT_BYTES` puts `issue-list-inline-kept` in stderr.
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-cli -E 'test(=issue_1853_cli_lifts_inline_lists::issue_1853_check_lifts_a_stale_inline_list_and_names_the_tolerated_column) | test(=issue_1853_cli_lifts_inline_lists::issue_1853_render_draws_a_lifted_list_like_the_app) | test(=issue_1853_cli_lifts_inline_lists::issue_1853_check_reports_a_list_kept_inline)'` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-cli -p oku-slides-session` → PASS.
- [ ] **Step 5: Commit** `feat(cli): check, render and open lift inline lists as the app does (t-1853)`.

### Task 5: Link schemes in rich data cells (t-1856)

**Files:**
- Modify: `crates/oku-slides-core/src/link.rs`. `is_safe_link` moves here from `validate.rs:555-559` as `pub(crate) fn is_safe_link(link: &str) -> bool`, unchanged, with its doc naming `content.typ` as its Typst mirror. Its tests go in `link_tests.rs`.
- Modify: `crates/oku-slides-core/src/validate.rs:483-495`. `rich` also walks, for each element or slide param holding a `ListBinding` whose schema column is `ParamType::Rich`, the cells of the mapped column in `deck.data[binding.data].table()`. Text cells are read through `markdown_to_paragraphs`; an unparsable one is skipped, because follow-up B already reports it. The checks are the same as for params: `issue-unsupported-link` and `issue-highlight-zero`, on the element.
- Create: `crates/oku-slides-core/tests/regressions/issue_1856_rich_cell_links.rs`, declared in `main.rs`.
- Modify: `crates/oku-slides-core/AGENTS.md:10`. Append ", reported on bound manual cells too" and the source `t-1856`.

**Interfaces:**
- Consumes `ListBinding::from_value` or the existing binding reader, and `ListSpec::of`. Cells read from bases and query results are not in the deck and are not checked (Deferred).

- [ ] **Step 1: Failing tests**
  - `issue_1856_javascript_link_in_a_bound_rich_cell_is_reported_on_its_element`: a deck with data whose `note` cell is `[x](javascript:alert(1))` and a list bound to it. The result is `[(s, n, issue-unsupported-link)]`.
  - `issue_1856_web_and_mail_links_in_a_bound_rich_cell_pass`
  - `issue_1856_zero_highlight_in_a_bound_rich_cell_is_reported`
  - `link_tests.rs`: `is_safe_link_accepts_web_and_mail_only`, an rstest over `http://`, `HTTPS://`, `mailto:`, `javascript:`, `data:`, `java\tscript:` and `""`.
- [ ] **Step 2: Run** `cargo nextest run --no-tests=fail -p oku-slides-core -E 'test(=issue_1856_rich_cell_links::issue_1856_javascript_link_in_a_bound_rich_cell_is_reported_on_its_element) | test(=issue_1856_rich_cell_links::issue_1856_web_and_mail_links_in_a_bound_rich_cell_pass) | test(=issue_1856_rich_cell_links::issue_1856_zero_highlight_in_a_bound_rich_cell_is_reported) | test(/link_tests::is_safe_link_accepts_web_and_mail_only/)'` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-core -p oku-slides-session -p oku-slides-cli` → PASS. The session `deck_issues` and the CLI `check` both use `validate`.
- [ ] **Step 5: Commit** `feat(core): check links and highlights in bound rich cells (t-1856)`.

### Task 6: Gate

- [ ] `just ci` → PASS.
- [ ] Run the app (`run-oku-slides` skill) with fresh `OKU_SLIDES_PATHS__DATA` and `__DECKS` temp dirs. Use a deck written by the CLI from JSON, holding an inline `etapes` with a stale column, an `étape-1` id and 12 rows under `max: 8`. Open it and check that:
  - the list is editable;
  - the data panel shows the extra column;
  - the cut-list warning is shown;
  - the title shows no unsaved mark.
- [ ] `/review` the branch, then land it per the root `AGENTS.md` workflow. Mark t-1850 to t-1854, t-1856 and t-1858 done.

## Deferred

- **Pins changed outside an apply.** Pins changed by a merge, undo, redo or restore (`sync_widgets`, `deck_widgets.rs:560`) and pack mode's `adopt_session_version` do not lift. Those decks lift at their next open.
- **CLI `save`.** It writes a JSON deck's inline lists as they are, and the app lifts them at its next open. Lifting in `save` is a one-line follow-up.
- **Base and query cells.** Links in rich cells read from bases or query results are not validated: they are not in the deck. Typst already makes only web and mail links clickable.
- **Concurrent user-op lifts.** Two peers each adding a list still give `issue-data-name-taken`, reported as the spec keeps merged states.
- **No re-lift.** A list kept inline (a cell past `MAX_TEXT_BYTES`, a deck at `MAX_DATA`) is not lifted again in the session when it later fits; it lifts at the next open or the next pin change.
