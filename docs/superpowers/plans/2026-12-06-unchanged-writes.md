# Unchanged Writes and Slide Numbers Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Write replies say when a write left the render identical, and give the current slide numbers when the slide order changed; the turn context lists the slide order.

**Architecture:** A drawn-content page hash (`page_look`) in the render crate, sent by the render worker; extend the session's write lint (`LintMark`, `lint.rs`) with per-slide page looks, the slide order, the deck's look and a render count; `Session::write_check` returns a `WriteCheck` that replaces the `Vec<String>` the MCP write tools put in replies through `lint_reply::with_warnings`. The context block gains one `slides:` line.

**Tech Stack:** Rust (render, render-worker, session, mcp crates), Typst frames, Fluent (`oku-slides-i18n`, 20 locales), speculoos, nextest.

**Spec:** `docs/superpowers/specs/2026-12-06-unchanged-writes-design.md`

## Global Constraints

- Every prose line through Fluent, in `document.ftl` of all 20 locales (ar bn de en es fr hi it ja ko nl pl pt ru th tr uk vi zh-Hans zh-Hant); English is the reference. The numbering's `… +N` is a literal.
- Ids in reply prose go through `agent::bounds::label`; ids in `numbering` through `bounds::quoted(id, ID_QUOTE_MAX)` with `ID_QUOTE_MAX = 200` (escaped, `<` encoded, not clipped short). A reply carrying any new field is `untrusted`.
- Unchanged is reported only when ALL hold since the mark: render count advanced; no query `Pending`; same slide ids in the same order; every slide's page look (`page_look`, not `page_hash`) known (`Some`) and equal. Otherwise nothing.
- Unit tests in sibling `x_tests.rs`, speculoos; localized tests assert the key resolved and one non-English locale.
- `MAX_NUMBERED = 60`; `MAX_UNCHANGED_NAMED = 8` slides named in the unchanged line, the rest counted.
- `Unchanged` and `unchanged_since` are `pub(crate)`; `WriteCheck` and `numbering` are `pub` in `oku_slides_session::lint` (not re-exported at the root).
- Page index: `page.checked_sub(1)`; a page 0 or a missing look makes that slide unknown.
- `PROTOCOL_VERSION` 13 → 14 with the new `CompiledHeader::page_looks`.
- Both `crates/oku-slides-session/ARCHITECTURE.md` and `crates/oku-slides-mcp/ARCHITECTURE.md` are at 50 lines: rewrite their sentences, add no line.
- Each commit cites its sub-task (t-2070, t-2061..t-2064) and t-2041; gate `just ci`.
- The render and render-worker ARCHITECTURE.md files: rewrite a sentence, add no line.

## Review Focus

- A failed or deferred re-render after a write: never reported unchanged (render count).
- A chart whose query is pending: never reported unchanged.
- A write adding, removing or moving slides with a token change: no `Deck` line.
- An invisible edit plus a visible edit on another slide: nothing reported.
- A first write before any render that moves a slide: `slides` present, no `unchanged`.

---

### Task 0 (t-2070): Drawn-content page hash

**Files:**
- Create: `crates/oku-slides-render/src/look.rs`, `look_tests.rs`
- Modify: `crates/oku-slides-render/src/lib.rs` (`mod look;`, `Compiled::page_look`)
- Modify: `crates/oku-slides-render-worker/src/{protocol,serve,compiled,client_tests}.rs`
- Modify: render and render-worker `ARCHITECTURE.md`

**Interfaces:**
- Produces: `Compiled::page_look(&self, index: usize) -> Option<u128>`; `RemoteCompiled::page_look(&self, index: usize) -> Option<u128>`; `CompiledHeader::page_looks: Vec<String>` (32-hex).

- [ ] **Step 1: Failing tests** (`look_tests.rs`): `page_look_unused_token_keeps_every_page` (tokens `{}` vs `{"unused_key": 1}`: every page equal and `Some`), `page_look_title_change_changes_its_page_only`, `page_look_past_the_last_page_is_none`; worker: `compiled_header_with_a_malformed_page_look_is_a_frame_error_and_releases_its_generation`.
- [ ] **Step 2: Implement** `look::page_look(&Page) -> u128`: `hash128` of the page fill and a `Drawn(&Frame)` whose `Hash` walks items with their position: group (transform, clip, nested frame), text (font, size, fill, stroke, each glyph's id, advances, offsets), shape (geometry, fill, fill rule, stroke), image (image, size); link and tag skipped. Worker: `serve.rs` fills `page_looks`, `compiled.rs` parses both hash lists through one `hex_hashes` helper.
- [ ] **Step 3: Probe** the fixture with `page_look` to pin `INVISIBLE` for Task 1; remove the probe.
- [ ] **Step 4:** Tests and clippy pass for both crates; commit.

### Task 1 (t-2061): Session `WriteCheck`

**Files:**
- Modify: `crates/oku-slides-session/src/lib.rs` (`renders: u64` field, `+1` in `install`)
- Modify: `crates/oku-slides-session/src/lint.rs`, `lint_tests.rs`
- Modify: `crates/oku-slides-i18n/src/locales/*/document.ftl` (20 files, next to `lint-title-count`)
- Modify: `crates/oku-slides-session/ARCHITECTURE.md` (the `lint.rs` sentence)

**Interfaces:**
- Produces:
  - `LintMark` (still `Default`) gains private `looks: HashMap<String, Option<u128>>`, `order: Vec<String>`, `look: Look` (private, `Debug, Clone, Default, PartialEq`: `theme`, `themes`, `tokens`, `widgets`, `layouts` cloned from `Deck`; pins and a small `Value`), `render: Option<u64>` (`None` before any render).
  - `pub struct WriteCheck { pub unchanged: Option<String>, pub warnings: Vec<String>, pub slides: Option<Vec<String>> }` (`Debug, Clone, Default, PartialEq`), `WriteCheck::is_empty(&self) -> bool`.
  - `pub(crate) enum Unchanged { Slides(Vec<String>), Deck }` (`Debug, Clone, PartialEq, Eq`).
  - `pub(crate) fn unchanged_since(&self, mark: &LintMark) -> Option<Unchanged>` on `Session`.
  - `pub fn write_check(&self, mark: &LintMark, l: &Localizer) -> WriteCheck` on `Session`; `lint_lines_since` removed.
  - `pub fn numbering(deck: &Deck) -> Vec<String>`.
- Fluent: `lint-unchanged-slides` (`$slides`: the `lint-at-slide` labels joined by `, `, then `+N` when over 8), `lint-unchanged-deck`.

- [ ] **Step 1: Failing tests** in `lint_tests.rs` (fixture `session_with_fixture`, `ensure_rendered` before the mark unless stated). `INVISIBLE` is the op pinned by the probe (see Step 0 note below); `VISIBLE` = `SetParam title "Other"` on `s-ch1`.
  - `unchanged_since_invisible_edit_names_the_slide`: `INVISIBLE` → `Some(Unchanged::Slides(vec![<its slide>]))`.
  - `unchanged_since_visible_edit_reports_nothing`: `VISIBLE` → `None`.
  - `unchanged_since_invisible_and_visible_reports_nothing`: both ops in one apply → `None`.
  - `unchanged_since_notes_only_reports_nothing`: `set_notes` on `s-ch1` → `None`.
  - `unchanged_since_unrendered_mark_reports_nothing`: mark before `ensure_rendered`, `INVISIBLE` → `None`.
  - `unchanged_since_without_new_render_reports_nothing`: mark; `INVISIBLE` via `s.doc` mutation path that skips the render is not available, so: mark, apply `INVISIBLE`, then build a second mark-like check by taking `lint_mark()` after and calling `unchanged_since` on it without any write → `None` (render count equal).
  - `unchanged_since_unused_token_is_deck`: `Op::SetToken { path: ["unused_key"], value: 1 }` (pinned by probe) → `Some(Unchanged::Deck)`.
  - `unchanged_since_token_with_added_slide_reports_nothing`: the token op plus `add_slide` of an `essentiel/blank` → `None`.
  - `unchanged_since_moved_slide_reports_nothing`: `move_slide` `s-toc` to the end → `None`.
  - `write_check_moved_slide_lists_numbering`: same move → `slides == Some(numbering(s.deck()))` and equals the full expected vector of the fixture's 9 ids; then a `VISIBLE` write → `slides == None`.
  - `write_check_unrendered_move_lists_numbering`: mark before any render, move → `slides` is `Some`, `unchanged` `None`.
  - `numbering_sixty_slides_are_all_listed`: `deck` of 60 ids → 60 entries, last `60 "s59"`.
  - `numbering_past_the_cap_counts_the_rest`: 61 ids → 61 entries, last `"… +1"`.
  - `numbering_hostile_id_is_escaped`: id `"a<b\nc"` → entry contains `\\u003c` and no `\n`, no `<`.
  - `write_check_unchanged_line_is_localized_in_french`: `Localizer::new(Some("fr"))`, `INVISIBLE` → line starts with `"diapositive "`, not `"lint-"`; the token write → deck line not starting with `"lint-"`.
  - `unchanged_line_names_at_most_eight`: call the private line builder on 10 slide ids → contains `+2`, names the first 8.
- [ ] **Step 2: Run, expect compile failures:** `cargo nextest run -p oku-slides-session lint_tests`.
- [ ] **Step 3: Implement.** `Session.renders += 1` in `install`. `lint_mark` reads `layout().slides` → `page.checked_sub(1).and_then(|i| page_look(i))`. `unchanged_since` applies the Global Constraints' conditions (pending: any `QueryStatus::Pending` in `self.query_statuses()`), then compares `kind` and `params` (not clones) against `mark.slides`; changed slides in deck order → `Slides`; none and `look` differs → `Deck`; else `None`. `write_check` builds the one localized line, the warnings (`lines(&self.lint_since(mark), …)`), and `slides` when `order` differs.
- [ ] **Step 4: Fluent keys in all 20 `document.ftl`.** English:
  - `lint-unchanged-slides = { $slides }: this change left the render identical, so the user sees nothing new. Do not report it as done; check that the layout or widget reads what you set (a frame in a flow slot, a param its mode ignores).`
  - `lint-unchanged-deck = The deck's render is identical after this change, so the user sees nothing new. Do not report it as done; check that some slide uses what you set (a token or pack no slide reads).`
- [ ] **Step 5: Run tests and `cargo clippy -p oku-slides-session --all-targets -- -D warnings`; pass.** Check nothing is left dead by removing `lint_lines_since`.
- [ ] **Step 6:** Rewrite the session ARCHITECTURE.md `lint.rs` sentence (no new line). Commit.

### Task 2 (t-2062): MCP replies carry `WriteCheck`

**Files:**
- Modify: `crates/oku-slides-mcp/src/lint_reply.rs`, `lint_reply_tests.rs`
- Modify: `crates/oku-slides-mcp/src/edit_tools.rs:103-240`, `undo_tools.rs:141-162`, `host_tools.rs:150-160`
- Modify: `crates/oku-slides-mcp/ARCHITECTURE.md` (the `with_warnings` sentence, no new line)

**Interfaces:**
- Consumes: `Session::write_check`, `lint::WriteCheck`.
- Produces: `with_checks(reply: Value, check: WriteCheck) -> Value` (renamed from `with_warnings`); `packs_changed(&self, check: WriteCheck)`.

- [ ] **Step 1: Tests** in `lint_reply_tests.rs`:
  - `with_checks_empty_leaves_the_reply`: `WriteCheck::default()` → `{ok:true}`.
  - `with_checks_unchanged_is_kept_beside_cut_warnings`: unchanged `Some`, `MAX_WARNINGS + 3` warnings → `unchanged` present, 8 warnings, `more_warnings == 3`, `untrusted`.
  - `with_checks_only_slides_is_untrusted`: `slides: Some(vec!["1 \"a\""])` → `{ok, untrusted: true, slides}`.
  - The two existing warning tests, on `WriteCheck { warnings, .. }`.
  - One end-to-end test per path through the tools' existing test harness: an `apply` with the pinned invisible op returns `unchanged`; an `undo` of a slide move returns `slides`; `pack_update` path compiles against the new signature (covered by its existing test).
- [ ] **Step 2: Run, expect failure:** `cargo nextest run -p oku-slides-mcp`.
- [ ] **Step 3: Implement**, doc comment noting `unchanged` is exempt from `MAX_WARNINGS`; switch the four call sites to `write_check`.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-mcp` and clippy `-D warnings`; pass. Rewrite the mcp ARCHITECTURE.md sentence. Commit.

### Task 3 (t-2063): Slide order in the context block

**Files:**
- Modify: `crates/oku-slides-session/src/agent/context.rs:290-302`
- Test: `crates/oku-slides-session/src/agent/context_tests.rs`

- [ ] **Step 1: Failing tests:** `agent_context_lists_slide_order` (fixture, `AgentUi::default()`): a line equal to `format!("slides: {}", numbering(deck).join(" · "))`; `agent_context_pack_mode_has_no_slide_order`; `agent_context_history_mode_lists_the_shown_deck` (if the test support has a history-mode session; otherwise Help mode).
- [ ] **Step 2: Run, fail.**
- [ ] **Step 3: Implement** in `Mode::Deck | Mode::Help | Mode::History`, before the `slide:` line.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-session agent` and clippy; pass. Commit.

### Task 4 (t-2064): Gates, replay, land

- [ ] `just ci` (nohup, log in `.superpowers/sdd/t-2041/ci.log`).
- [ ] After-replay from this worktree, fresh `OKU_SLIDES_PATHS__DATA`/`__DECKS` (`mktemp -d`): `just oku-slides replay run data/phygital/scenario.toml --from 121 --base data/phygital/runs/20261205-213256/claude-claude-sonnet-5-5 --steps 121..140 --agent claude:claude-sonnet-5-5`; then `just oku-slides replay compare <before run dir> <after run dir>`. Report instruction fidelity on 124, 125, 136, 137, 139 and the count of replies with `unchanged`/`slides`. Never copy run content into the repo.
- [ ] `/code-review`, commit with `Reviewed-by:`, land per AGENTS.md, mark t-2061..t-2064 and t-2041 done.
