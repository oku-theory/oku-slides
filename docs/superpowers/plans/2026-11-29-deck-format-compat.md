# Deck Format Compatibility Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A deck written by app v12.0.0 or later opens in the current app, is upgraded to the latest format (inline chart, table and list data become deck data), and keeps a whole, viewable and restorable history.

**Architecture:** The core read stops refusing formats 8 to 11 and stops dropping inline `dataset`s (shape-driven, registry-free). The session's existing lift (`charts.rs::lift_inline_data`) turns inline data into deck data at open, after a merge, and on a History preview or restore; at open of an older replica it runs as one silent `oku-migrate` commit that also sets `meta.format`.

**Tech Stack:** Rust (oku-slides-core, oku-slides-session, oku-slides-cli), Loro 1.17.1, Fluent, nextest, speculoos, insta, rstest.

**Spec:** `docs/superpowers/specs/2026-11-29-deck-format-compat-design.md`

**Oku tasks:** parent t-1875; sub-tasks t-1876 to t-1880, one per task below.

## Global Constraints

- Supported floor: replica `meta.format` 8, sources manifest `version` 14, `deck.version` 9 (app v12.0.0). Below: refused as today (`NotSources`, `ReplicaErrorKind::UnsupportedVersion`).
- Above current (`REPLICA_FORMAT` 12, `SOURCES_VERSION` 18, `DECK_VERSION` 13): refused with a localized "update Oku Slides" message.
- Never lose text or data of any version; never rewrite or drop history; never a silent fallback (each unliftable shape keeps its data read-only or is reported by an `Issue`).
- Two copies upgraded on their own may hold duplicate data after a merge (user decision); no id is made deterministic.
- Every commit cites its Oku task; English comments and docs; new user-facing strings in all 20 locales under `crates/oku-slides-i18n/src/locales/`; errors keep a stable kind and a Fluent key, tested on the kind plus one non-English locale.
- Tests: Rust unit tests in sibling `x_tests.rs`, speculoos; regressions in `tests/regressions/issue_1875_<topic>.rs` declared in that crate's `main.rs`; temp dirs via `tempfile`.
- Each `ARCHITECTURE.md` touched stays ≤ 50 lines and is updated in the same commit as its code; a rule change updates the nearest `AGENTS.md` in the same commit.

## Review Focus

1. Opening a v12 deck then pressing Undo: nothing to undo; the deck must never go back to inline data (the upgrade sits below the undo floor). Test in Task 4.
2. Closing an upgraded deck without saving: the app asks to save (the deck is dirty). Test in Task 4.
3. A History version from before the upgrade: its charts render with their data, not the empty-data placeholder. Test in Task 5.
4. `oku-slides render` / `check` on a v12 `.oku-slides.pdf`: same charts and data as the app shows after opening. Test in Task 4.
5. Merging a v12 file into its own already-upgraded copy: no change, no duplicate data, no `issue-data-edits-lost`. Test in Task 5.

---

### Task 1: Frozen compatibility fixtures (t-1876)

**Files:**
- Create: `fixtures/compat/v12.3.0.zip`, `fixtures/compat/v13.0.1.zip`, `fixtures/compat/README.md`, `fixtures/compat/generators/v12.3.0.rs`, `fixtures/compat/generators/v13.0.1.rs`
- Modify: `.gitattributes` (add `fixtures/compat/*.zip binary`), `fixtures/AGENTS.md`
- Test: `crates/oku-slides-core/tests/compat.rs`

**Interfaces:**
- Produces: the two zips (sources zips, as `SourceBundle::to_zip` of that release writes them) and, in `tests/compat.rs`, `fn fixture(name: &str) -> Vec<u8>` reading `fixtures/compat/<name>.zip`.

- [ ] **Step 1: Build each generator at its tag.** For each tag `v12.3.0`, `v13.0.1`: `git worktree add --detach "$TMPDIR/oku-<tag>" <tag>` (outside the sandbox), copy the generator to `crates/oku-slides-core/examples/make_compat_fixture.rs` there, run `cargo run -p oku-slides-core --example make_compat_fixture -- <out.zip>` (cold build, run in the background), copy the zip into `fixtures/compat/`, remove the temp worktree. The generator uses only that tag's public core API (`SourceBundle`, `Op`, the test registry the tag's tests use).
- [ ] **Step 2: Fixture content (both generators).** Two authors (`Alice`, `Bob`), at least 5 History versions; slide 1: a title and a paragraph with bold, italic, a link and `==highlight==`; slide 2: a `base/chart` with data (columns `Month`, `Sales`, `Cost`; 4 rows, one number with 15 significant digits, one empty cell), a `base/table` with data (3 columns, 3 rows, one cell with Markdown); slide 3: a pack widget with a flat list param of 3 items (pick a builtin list widget the tag ships); one knowledge entry. v12.3.0 stores the data inline (its native shape). v13.0.1 additionally: an edited data cell, a tag `v1` between two versions, and one inline flat list that could not be lifted if one can be produced; otherwise note it in the README.
- [ ] **Step 3: README.** Per fixture: tag, generator path, exact command, sha256 of the zip, the formats it holds (replica / sources / deck version), and the rule "never regenerated; a new format adds a fixture".
- [ ] **Step 4: Write the guard test** `compat_v13_0_1_opens_unchanged`: `SourceBundle::from_zip(&fixture("v13.0.1"), limits, registry)` is `Ok`, `history().versions().len() >= 5`, and the deck has one chart bound to data whose cells equal the generator's. Run `cargo nextest run -p oku-slides-core --test compat`; expected PASS (v13.0.1 is the current format).
- [ ] **Step 5: Add the rule to `fixtures/AGENTS.md`:** "Never regenerate fixtures/compat; a replica or sources format bump adds a fixture made by the release that writes it. (plan:2026-11-29-deck-format-compat, t-1875)". Commit `test(core): frozen deck format fixtures v12.3.0 and v13.0.1 (t-1876)`.

### Task 2: Core reads every supported format (t-1877)

**Files:**
- Modify: `crates/oku-slides-core/src/sources.rs` (`OLDEST_SOURCES_VERSION`), `src/sources_zip.rs:391-394`, `src/replica/mod.rs:94,165-175,554` (`OLDEST_REPLICA_FORMAT`, `check_format`, merge check), `src/replica/read.rs:199,258-264,421-428,503-509`, `src/error/mod.rs` (newer-format variant and kind), `crates/oku-slides-i18n/src/locales/*/core.ftl`
- Modify: `crates/oku-slides-core/AGENTS.md:51`, `src/replica/AGENTS.md:43,55`, `src/replica/ARCHITECTURE.md` (Format, Host), `docs/superpowers/specs/2026-11-21-data-entities-design.md` § "Old decks and inline data"
- Create: `docs/adr/0016-deck-format-compatibility.md`; rename `tests/regressions/issue_1690_v12_deck_refused.rs` → `issue_1875_v12_deck_opens.rs` (cases inverted)
- Test: `crates/oku-slides-core/tests/compat.rs`, `src/replica/read_tests.rs`

**Interfaces:**
- Produces: `pub(crate) const OLDEST_SOURCES_VERSION: u32 = 14;` `const OLDEST_REPLICA_FORMAT: i64 = 8;` `const OLDEST_DECK_VERSION: u32 = 9;` `SourceBundle::needs_upgrade(&self) -> bool` (replica `meta.format < REPLICA_FORMAT`) and `DeckReplica::needs_upgrade(&self) -> bool`; `ReplicaErrorKind::NewerVersion` with Fluent key `replica-newer-version`. A read deck may now hold a `dataset` in a `host(chart|table)` option.

- [ ] **Step 1: Failing tests.** In `tests/compat.rs`: `compat_v12_3_0_opens_with_inline_data` (`from_zip` is `Ok`; `needs_upgrade()` true; the chart and table options hold a `dataset` equal to the generator's columns and rows; `history().versions().len() >= 5`; no issue of key `issue-data-inline-dropped`). In `issue_1875_v12_deck_opens.rs`: rstest cases `(14, Ok)`, `(18, Ok)` for the format-8 snapshot; `(13, Err(NotSources))`; `(19, Err(UnsupportedVersion))`. Replica: format 7 → `Err(UnsupportedVersion)`, format 13 → `Err(NewerVersion)`; `deck.version` 8 → refused, 9 → read with `version == DECK_VERSION`. Localized: `replica-newer-version` resolves in `en` and `fr`.
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-core --test compat --test regressions`; expected FAIL (`UnsupportedVersion` / `NotSources`).
- [ ] **Step 3: Implement.** Accept `OLDEST..=CURRENT` in the zip, `check_format` (also used by merge and by History replay), `check_version` and `replica/mod.rs:554`; above current → `NewerReplicaFormat` (kind `NewerVersion`). In `read.rs`, stop skipping `DATASET` under `Ctx::Host`: read it as JSON (`Kind` of an `Atom`/nested map, as stored by format 8: map of `columns` list and `rows` list of maps), and delete `inline_dropped` and `report_inline` (the session lift reports what it strips). The read deck always carries `version: DECK_VERSION`. Fluent `replica-newer-version = This presentation was made with a newer version of Oku Slides: update the app to open it.` in all locales; `sources-unsupported-version` gets the same "update the app" wording.
- [ ] **Step 4: Check the zip 14→18 differences:** read `git diff v12.3.0 v13.0.1 -- crates/oku-slides-core/src/sources_zip.rs crates/oku-slides-core/src/sources_*.rs`; every entry v13 reads (`bases/`, `data/`, manifest fields) must be optional. Add a conversion only for one that is not, with a test on the v12 fixture.
- [ ] **Step 5: Run** the Step 2 command and `cargo nextest run -p oku-slides-core`; expected PASS.
- [ ] **Step 6: Rules and docs.** Core `AGENTS.md:51` becomes: "Open every deck written by app v12 or later and upgrade it; a format bump adds its read branch and a frozen fixture in fixtures/compat. (ADR-0016, spec:2026-11-29-deck-format-compat-design)". `replica/AGENTS.md:43` keeps the order deck_uid → format → check_trees, with "unsupported" meaning below format 8 or above current; `:55` becomes "Store data only as deck data entities; the read keeps an inline `dataset` of an older shape for the session lift, never writes one. (ADR-0015, ADR-0016)". ADR-0016 (use `common:adr-writer` style of existing ADRs): context (refusal policy until v13), decision (floor app v12, tolerant shape-driven read + lift + `oku-migrate`), consequences (read branches accumulate, fixtures frozen, duplicates on independent upgrades). Data-entities spec § "Old decks": one line pointing to ADR-0016. Commit `feat(core)!: read decks from app v12 on (t-1877)`.

### Task 3: Silent `oku-migrate` commit (t-1878)

**Files:**
- Modify: `crates/oku-slides-core/src/replica/compact.rs:20-29` (rename `is_compaction` → `is_maintenance`, add `MIGRATE`), every caller of `is_compaction`, `src/replica/mod.rs` (`apply_marked` caller), `src/sources.rs`
- Test: `src/replica/compact_tests.rs` or `src/replica/mod_tests.rs` (wherever `apply_silent` is tested), `tests/compat.rs`

**Interfaces:**
- Consumes: `needs_upgrade` (Task 2).
- Produces: `pub(super) const MIGRATE: &str = "oku-migrate";` `pub(super) fn is_maintenance(message: &str) -> bool` (COMPACT, COMPACT_DATA, MIGRATE); `SourceBundle::migrate(&mut self, deck: Deck) -> Result<(), SourcesError>`: applies `deck` like `apply_silent` (no undo step), every commit with message `MIGRATE`, and sets `meta.format = REPLICA_FORMAT` in the last commit; a no-op when `!needs_upgrade()` and `deck == *self.deck()`.

- [ ] **Step 1: Failing tests.** `migrate_sets_current_format_without_history_step`: open the v12 fixture, take `versions().len()` = n, `migrate(deck_with_ref_instead_of_dataset)`, then `needs_upgrade()` false, `versions().len() == n`, authors unchanged, `changed_outside_tags_since` of a v13-fixture tag unchanged by a migrate, undo stack empty. `migrate_then_save_reopens_current_format`: `to_zip` then `from_zip` gives `needs_upgrade() == false` and the same deck.
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-core migrate`; expected FAIL (no `migrate`).
- [ ] **Step 3: Implement** with `apply_marked(deck, KnowledgeSync::Changed, Some(MIGRATE))`, writing `meta.format` before the final commit; replace each `is_compaction` call by `is_maintenance`.
- [ ] **Step 4: Run** the Step 2 command, then `cargo nextest run -p oku-slides-core`; expected PASS.
- [ ] **Step 5:** Update `replica/ARCHITECTURE.md` (`compact`/`history` lines: `oku-migrate` skipped like compaction). Commit `feat(core): silent oku-migrate commit (t-1878)`.

### Task 4: Upgrade at open, resume and CLI (t-1879)

**Files:**
- Modify: `crates/oku-slides-session/src/charts.rs:25-41`, `src/deck_file.rs:71-94,105-118`, `src/resume.rs:100-112`, `crates/oku-slides-cli/src/main.rs` (deck loader near line 215), `crates/oku-slides-i18n/src/locales/*/session.ftl`, `crates/oku-slides-session/ARCHITECTURE.md`
- Test: `crates/oku-slides-session/tests/compat.rs` (new, declared like the other test binaries), `src/resume_tests.rs`, `crates/oku-slides-cli/tests/` (existing CLI test binary)

**Interfaces:**
- Consumes: `SourceBundle::needs_upgrade`, `SourceBundle::migrate`.
- Produces: `pub fn lift_opened(sources: &mut SourceBundle, labels: &ChartLabels) -> Result<Lifted>` in `charts.rs`, re-exported from the session crate root; `pub struct Lifted { pub dropped: Vec<Issue>, pub upgraded: bool }`. It runs `lift_inline_data` + `canonicalize`, then `migrate` when `needs_upgrade()`, else `apply_silent` when the deck changed. `Session::lift_inline_sources` delegates to it. Fluent `notice-deck-upgraded = This presentation was made with an older version of Oku Slides and has been upgraded. Save it to keep the new format.`

- [ ] **Step 1: Failing tests** (session `tests/compat.rs`, temp data dirs per test): `open_v12_deck_lifts_inline_data_into_deck_data` (load the fixture via the same path as opening a file: chart and table each bound by `data` to a deck data whose cells equal the generator's, 15-digit number and empty cell kept; the flat list is a view on data; no `dataset` left in any option); `open_v12_deck_is_dirty_with_upgraded_notice` (`doc.dirty`, notice text = `notice-deck-upgraded` in `en`, and resolves in `de`); `open_v12_deck_has_nothing_to_undo` (Review Focus 1); `close_upgraded_deck_asks_to_save` (Review Focus 2, via the existing close-with-unsaved path); `open_v13_deck_is_not_dirty`. Resume: `resume_v12_state_upgrades_instead_of_outdated` (a resume dir holding the v12 replica: `Resumed::Restored`, upgraded). CLI: `render_v12_pdf_renders_chart_data` (embed the fixture zip in a PDF the CLI tests already build; `render` succeeds and reports no `issue-data-inline-dropped`) (Review Focus 4).
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-session --test compat` and the CLI test; expected FAIL.
- [ ] **Step 3: Implement** `lift_opened` / `Lifted`; in `load_document` and `install_document`, when `upgraded`: set `doc.dirty = true` and append `notice-deck-upgraded` to the notice. `is_outdated` keeps `UnsupportedVersion` only (now below format 8). The CLI loader calls `lift_opened` after reading sources (it does not save, so no file changes). Fluent key in all 20 `session.ftl`.
- [ ] **Step 4: Run** the Step 2 command, then `cargo nextest run -p oku-slides-session -p oku-slides-cli`; expected PASS.
- [ ] **Step 5:** Update `session/ARCHITECTURE.md` (file line: upgrade at open). Commit `feat(session): upgrade older decks at open (t-1879)`.

### Task 5: History and merge of older versions (t-1880)

**Files:**
- Modify: `crates/oku-slides-session/src/history.rs:95-125,263-291`, `src/merge.rs:105-130`, `crates/oku-slides-core/src/sources.rs:569-582`
- Test: `crates/oku-slides-session/tests/compat.rs`, `tests/history.rs`

**Interfaces:**
- Consumes: `lift_opened`'s inner `lift_inline_data(deck: &mut Deck, labels: &ChartLabels, registry: &WidgetRegistry) -> Vec<Issue>` (Task 4).
- Produces: `SourceBundle::restore(&mut self, read: DeckRead, label: &str) -> Result<Vec<Issue>, SourcesError>` (takes a deck the caller read and prepared, instead of `(preview, index)`); the session reads `preview.deck_at(index)`, lifts, then restores.

- [ ] **Step 1: Failing tests.** `history_lists_pre_upgrade_versions` (after opening the v12 fixture, `history_versions().len()` equals the fixture's count; no `oku-migrate` entry); `history_preview_of_pre_upgrade_version_renders_chart_data` (Review Focus 3: seek the oldest version with the chart; its rendered chart has the data, not the placeholder issue); `history_restore_of_pre_upgrade_version_writes_current_format` (restore, save, reopen: `needs_upgrade()` false, chart bound to data with the generator's cells, one undo step); `merge_v12_copy_into_its_upgraded_copy_changes_nothing` (Review Focus 5: `report.changes == 0`, data count unchanged, no `issue-data-edits-lost`); `merge_two_independent_upgrades_keeps_every_cell` (two sessions open the fixture, each edits a different text, merge one into the other: both edits present, every generator cell present in the data the chart names, the extra data shows as unused); `merge_old_peer_dataset_keeps_existing_ref` (hand-built format-8 op adding a `dataset` to an element that has a `data` ref: ref kept, data unchanged, `issue-data-inline-dropped` reported).
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-session --test compat --test history --test merge`; expected FAIL.
- [ ] **Step 3: Implement.** `version_document` lifts the preview deck before `render_version`; `history_restore` reads, lifts, calls the new `restore`; `absorb` calls `lift_inline_sources` right after `merge` and before `repair_theme_closure` (dirty if it changed anything). Update the other callers of `SourceBundle::restore` (grep the workspace).
- [ ] **Step 4: Run** the Step 2 command, then `just test` (background; cold build can exceed 10 min) and `just check`; expected PASS.
- [ ] **Step 5:** Update `session/ARCHITECTURE.md` (history line). Commit `feat(session): view, restore and merge pre-upgrade versions (t-1880)`.
