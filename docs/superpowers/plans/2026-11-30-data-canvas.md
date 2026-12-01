# Data canvas Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A tab, linked to its deck tab and opened in a window of its own, that draws every data
of the deck as a lineage graph (data nodes holding their grid, query reads as edges, slides at
the right end), lets the user derive data by SQL and edit data in place, and an insert picker
that binds a new table or chart to an existing data.

**Architecture:** The canvas is a second kind of "view of a deck tab" beside the knowledge tab:
`TabDocument::DataCanvas { deck_tab }`, `Slot::View`, the link code shared with knowledge through
one `DeckView` kind. The canvas follows its owner through a `DataRevision` (content hashes, not
the replica's change count) carried in the owner's `TabInfo`, reads one new session read
`data_graph`, and draws it with React Flow laid out by dagre; each node renders its own
`data-sheet` surface. Every call goes to the owner tab. A slide-node click focuses the owner's
window and leaves a pending slide request the owner's view takes when it mounts.

**Tech Stack:** Rust (session, Tauri host, agent, MCP crates; serde; Fluent), React/TS UI (Bun,
`@xyflow/react` 12.12.1, `@dagrejs/dagre` 3.1.3, zod, happy-dom render tests, Playwright e2e).

**Spec:** `docs/superpowers/specs/2026-11-30-data-canvas-design.md`. Precedents: the knowledge tab
(`crates/oku-slides-session/src/workspace_knowledge.rs`, `ui/src/knowledge/`) and the deck data
panel (`crates/oku-slides-session/src/data_list.rs`, `ui/src/useDeckData.ts`).

**Oku:** parent t-1899; Task N is t-(1899 + N): Task 1 t-1900 … Task 9 t-1908. Each sub-task is
marked done (`oku cli task done --project slider --id t-N --result "…"`) when its commit lands;
t-1899 closes with Task 9.

**Spec changes this plan makes** (each edited in the spec in the commit of the task named):
derive is one undo step, `add-query` taking the SQL (Task 7); the insert binds by the seed ref,
no `BindData` op, and the picker is skipped when the deck has no data (Task 8); the canvas
selection reaches the agent through its own session request, not the page context (Task 4).

## Global Constraints

- English for docs, comments and commit messages; every user-facing string through Fluent
  (`oku-slides-i18n`, English reference plus every shipped locale's file; key parity checked by
  `just check`).
- Every commit cites its Oku task; message in a git-ignored file, `git commit -F`, trailer
  `Reviewed-by:` after a review. No `Co-Authored-By` line.
- Lock mutexes with `lock().unwrap_or_else(PoisonError::into_inner)`; never hold a std mutex guard
  across an await; never nest a slot lock inside the workspace lock.
- No silent fallback hiding a bug; no `dead_code` allow; no dead code left (the knowledge-only
  helpers Task 1 generalizes are removed, never kept as wrappers).
- Rust unit tests in a sibling `x_tests.rs` (`#[cfg(test)] #[path]`), speculoos assertions, names
  `<unit>_<scenario>_<expected>`; new errors are Snafu variants with Fluent keys, tested on the
  key plus `fr`. Casts through `u32::try_from` / `oku_slides_core::num`, never `as`.
- Each touched directory's `ARCHITECTURE.md` stays at most 50 lines (the session one is at 50:
  merge into existing bullets) and current, in the same commit; a changed rule updates the
  nearest `AGENTS.md` in the same commit.
- Deck strings (data names, slide titles, SQL, errors) are untrusted: rendered as React text only,
  never in `style`, `className`, `href` or HTML; escaped and bounded before they reach the agent.
- Dependencies exactly `@xyflow/react@12.12.1` and `@dagrejs/dagre@3.1.3` (MIT; the latest
  13.0.3 / 3.1.4 are under two weeks old). If `just audit` or `just ui-security` refuses either,
  **stop and ask the user** (spec, "Dependencies").
- A deck holds at most `MAX_DATA` = 256 data: no other cap on the graph.
- Runs outside `just e2e` use fresh temp `OKU_SLIDES_PATHS__DATA` and `OKU_SLIDES_PATHS__DECKS`.
- `just check` and `just test` green at each commit; `just ci` before landing.

## Review Focus

1. **The owner closes while the canvas window is the only one left.** The canvas closes with it
   and its window goes. Task 1 test
   `close_owner_alone_in_other_window_removes_canvas_and_window`.
2. **A query result lands with no edit (recompute after open, a peer import).** The canvas
   refreshes that node without a user action, and a slide-text edit refetches nothing. Task 2
   tests `results_landing_changes_data_revision`, `slide_text_edit_keeps_data_revision`.
3. **A data renamed.** `rename_data` rewrites its readers' SQL, so every edge and the layout stay;
   a query edit that drops a read removes that edge and relays out (a real lineage change, spec
   "Relayout key"). Task 3 test `graph_rename_keeps_edges`, Task 6 test
   `layoutKey_rename_is_stable`.
4. **The owner switches to history mode, or becomes read-only, while the canvas is open.** The
   canvas shows the notice or read-only grids at once and comes back when history closes. Task 2
   tests `history_mode_sets_in_history`, `history_exit_clears_in_history`; Task 5 render test
   `DataCanvasTab_in_history_shows_notice`.
5. **A table inserted from the picker bound to a query data, then undone.** One undo removes the
   element and keeps the data (no copied data). Task 8 test
   `insert_bound_table_undo_keeps_data`.

---

### Task 1: The canvas tab in the workspace (t-1900)

**Files:**
- Create: `crates/oku-slides-session/src/workspace_deck_views.rs` (git mv of
  `workspace_knowledge.rs`), `workspace_deck_views_tests.rs` (git mv of
  `workspace_knowledge_tests.rs`, extended)
- Modify (session): `tab_document.rs` (owns `deck_view`), `document_kind.rs` (:88, :119),
  `views.rs`, `workspace.rs` (:244, :472 mod path), `workspace_request.rs`, `request_class.rs`
  (the four exhaustive matches), `workspace_layout.rs` (`insert_tab_with`), `workspace_tabs.rs`
  (:525 `remove_knowledge_of`, :660 `ensure_closable`), `workspace_deck_packs_close.rs`
  (:186-281, `window_closing` :278), `workspace_resume.rs` (:55 `SavedTabInfo::new`,
  ~:310 `restore_entries` pre-pass), `workspace_session.rs`, `workspace_usage.rs` (:39, :73),
  `workspace_slot.rs` (:111), `workspace_agent.rs` (:76), `agent/workspace_port.rs` (~:265),
  `agent_window_allow.rs`, `lib.rs`, `ARCHITECTURE.md`, `AGENTS.md` (the knowledge-tab rule
  covers both views); every `TabInfo` literal (`knowledge_info`, pack, theme, help, test helpers)
- Modify (host, other crates): `src-tauri/src/{commands.rs (classify :43, broadcast :88),
  commands_tests.rs (:145 rstest table), app_workspace.rs}`,
  `crates/oku-slides-agent/src/{usage_board.rs,instructions.rs}`,
  `crates/oku-slides-mcp/src/tool_kinds.rs`
- Modify (UI, the kind mirror): `ui/src/workspaceApi.ts` (`TabDocument` union, :59 `sessionTab`,
  :84 closing/linked tabs, `openDataCanvas`, `focusTab`), `ui/src/tabKind.ts`, `ui/src/tabs.ts`
  (:36-38, :56, :75 close others), `ui/src/closeFlow.ts` (:341), `ui/src/TabBar.tsx` (:60, :186,
  :221, :265), `ui/src/test/closeFlowFake.ts`, `ui/src/Workspace.tsx` (:282, :327), the `tabPath`
  exhaustive switch, `documentKind`

**Interfaces:**
- Produces:
  - `TabDocument::DataCanvas { deck_tab: String }` (serde tag `"data_canvas"`),
    `DocumentKind::DataCanvas` (`as_str` `"data_canvas"`; refuses every session request and agent
    with `WrongDocument`, as `Knowledge`).
  - `pub(crate) enum DeckView { Knowledge, DataCanvas }` with
    `fn placement(self) -> Placement` (`Knowledge`: after its owner in the owner's window;
    `DataCanvas`: a new window); `pub(crate) fn TabDocument::deck_view(&self) -> Option<(DeckView, &str)>`.
    Every "is this a view of a deck tab" check uses `deck_view().is_some()`, never `== Knowledge`.
  - `pub(crate)` on `Workspace::view_tab_of(&self, owner, kind) -> Option<String>`,
    `open_view(&mut self, owner, kind, activate) -> Result<(String, bool)>` (a new window goes
    through `insert_tab_with(None, …)`, which saves the layout),
    `remove_views_of(&mut self, owner) -> Vec<(String, Tab)>`, `mirror_title` (both kinds),
    `restore_views(entries: Vec<(String, DeckView, String)>, restored: &mut HashSet<String>)`
    (a dropped view leaves no empty window). `open_knowledge` and `knowledge_tab_of` are removed,
    their callers call the generic forms; only `agent_open_knowledge` stays (public agent API),
    as a caller of `open_view`.
  - `WorkspaceRequest::OpenDataCanvas { tab: String }` → `view_json`; classified `(true, true)`.
  - `WorkspaceRequest::FocusTab { tab: String }`: activates `tab` in its window and focuses that
    window → `view_json` (its `focused` names the window); refused (`UnknownTab`) for an unknown
    or closing tab.
  - The agent window is refused `OpenDataCanvas` and `FocusTab` (false arm of
    `check_agent_workspace`).
  - TS: `TabDocument` member `{kind:"data_canvas"; deck_tab: string}`, `sessionTab` maps it to its
    owner, `dataCanvasTabOf(view, owner)`, `workspace.openDataCanvas(tab)`,
    `workspace.focusTab(tab)`.

- [ ] **Step 1: Generalize, no new kind.** git mv the files, introduce `DeckView` with only
  `Knowledge`, replace the knowledge helpers and every `== Knowledge` check listed above. Run
  `cargo nextest run -p oku-slides-session` → the moved knowledge tests PASS unchanged.
- [ ] **Step 2: Write the failing tests** in `workspace_deck_views_tests.rs`:
  - `open_data_canvas_opens_in_new_window_and_focuses_it`: deck tab `t-1` in `main`;
    `OpenDataCanvas { tab: "t-1" }` → two windows, the new one holds exactly one tab
    `DataCanvas { deck_tab: "t-1" }`, title equal to `t-1`'s, `focused` is the new window.
  - `open_data_canvas_twice_focuses_existing` (no tab, no window added; also after the canvas was
    moved into `main`).
  - `data_canvas_refused_on_non_deck_tabs` (rstest: help, preview, pack, theme →
    `WrongDocument`), `data_canvas_refused_on_unknown_tab` (`UnknownTab`).
  - `deck_has_both_knowledge_and_canvas`: `remove_views_of(owner)` returns both.
  - `close_owner_alone_in_other_window_removes_canvas_and_window`,
    `close_owner_with_canvas_beside_other_tabs_keeps_window`,
    `canvas_window_closed_alone_removes_only_canvas`.
  - `canvas_title_mirrors_owner_rename`, `canvas_refuses_session_requests` (`WrongDocument`),
    `agent_session_refused_on_canvas_tab`.
  - `canvas_restored_after_owner_in_its_saved_window`,
    `canvas_dropped_at_resume_without_owner_leaves_no_empty_window`,
    `tab_document_data_canvas_serde_round_trip`.
  - `focus_tab_activates_and_focuses_owner_window`, `focus_tab_refused_on_unknown_tab`.
  - `agent_window_refused_open_data_canvas_and_focus_tab` (in `agent_window_allow` tests).
  - `commands_tests.rs` rstest rows for both requests' classification.
- [ ] **Step 3: Run** `cargo nextest run -p oku-slides-session workspace_deck_views` → FAIL.
- [ ] **Step 4: Implement** the new kind as in Interfaces, then the TS mirror (union, close flow,
  tab bar, close others: a canvas behaves as a knowledge tab everywhere).
- [ ] **Step 5: Run** `cargo nextest run -p oku-slides-session`, `cd ui && bun test`,
  `just check` → PASS.
- [ ] **Step 6: Commit** `feat(session,tauri,ui): data canvas tab, a second view of a deck tab (t-1900)`.

### Task 2: The owner's data revision in `TabInfo` (t-1901)

**Files:**
- Create: `crates/oku-slides-session/src/data_revision.rs`, `data_revision_tests.rs`
- Modify: `crates/oku-slides-session/src/{views.rs,tab_info.rs,workspace_derived.rs,workspace_session.rs,lib.rs,AGENTS.md}`,
  `workspace_derived_tests.rs`, `ui/src/workspaceApi.ts`

**Interfaces:**
- Produces:
  - `#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)] pub struct DataRevision { pub graph: u64, pub in_history: bool, pub read_only: bool }`,
    exported from `lib.rs`.
  - `graph` hashes what the canvas draws: each data's id, name, kind, content (columns, cells,
    SQL) and query status (pending / ready row count / failed error), plus `data_users`
    (slide, element, data) and the showing slides' titles. A slide-text or layout edit leaves it
    unchanged; it is a content hash, so a dormant rebuild yields the same value. Memoized in
    `Session` on (`replica().len_changes()`, status generation) so `tab_info` does not rehash.
    It reads the deck the session edits (the stashed one while history is open, as `knowledge`).
  - `pub(crate) fn data_version(…) -> u64`: the same hash for one data, reused by Task 3's
    `DataNode.version`.
  - `TabInfo.data: Option<DataRevision>`, with `knowledge`'s serde attributes (never in
    `workspace.json`, never deserialized); `Some` on a deck tab (any mode but help), `None`
    elsewhere; `SavedTabInfo::new` sets `None`. `same_layout` nulls `data` in its `live` closure.
  - `pub(crate) fn Workspace::refresh_info(ws: &Mutex<Self>, tab: &str) -> bool`: lock `ws`,
    clone the slot `Arc`, drop `ws`; `try_lock` the slot (busy: `false`, its own request
    refreshes it), read `tab_info()`, drop it; then `Workspace::refresh` (`workspace_session.rs:75`)
    notes it. `false` for `Dormant`, `Closed`, `View` slots or an unchanged info. Called inside
    `schedule_recomputes` (`workspace_derived.rs`) before the sink, so every host gets it.
  - TS `interface DataRevision { graph: string; in_history: boolean; read_only: boolean }`
    (`graph` serialized as a decimal string: u64 exceeds JS integers), `TabInfo.data?: DataRevision`.

- [ ] **Step 1: Write the failing tests:** `edit_data_changes_data_revision`,
  `slide_text_edit_keeps_data_revision`, `undo_changes_data_revision`,
  `results_landing_changes_data_revision` (a query job landed: `refresh_info` → `true`),
  `results_not_finished_keeps_revision` (`finish_query` → `false`: no change),
  `refresh_info_unchanged_returns_false`, `refresh_info_busy_slot_returns_false`,
  `refresh_info_view_slot_returns_false`, `history_mode_sets_in_history`,
  `history_exit_clears_in_history`, `read_only_tab_sets_read_only`, `peer_import_changes_data_revision`,
  `help_tab_has_no_data_revision`, `same_layout_ignores_data_revision`,
  `saved_layout_has_no_data_revision`.
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-session data_revision workspace_derived` → FAIL.
- [ ] **Step 3: Implement** as in Interfaces; extend the session `AGENTS.md` rule "keep
  TabInfo.knowledge out of workspace.json" to `TabInfo.data`.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-session` and `just check` → PASS.
- [ ] **Step 5: Commit** `feat(session): data revision in a deck tab's info (t-1901)`.

### Task 3: The `data_graph` read (t-1902)

**Files:**
- Create: `crates/oku-slides-session/src/data_graph.rs`, `data_graph_tests.rs`,
  `ui/src/dataGraph.ts` (types, zod schema), `ui/src/dataGraph.test.ts`
- Modify: `crates/oku-slides-session/src/{request.rs,request_class.rs,agent_window_allow.rs,lib.rs,ARCHITECTURE.md}`,
  `ui/src/api.ts`

**Interfaces:**
- Consumes: `data_list` rows (`oku_slides_a2ui::data::DataRow`), `data_users`, the query inputs
  the session resolves for a run (the same resolver and cached plans `derived.rs` uses, not a
  second parse; `versioned_inputs` → `VersionRef::{Tag, Previous}` for reads at a version), Task 2
  `data_version`.
- Produces (`Serialize` only, snake_case):
  ```rust
  pub struct DataGraph { pub data: Vec<DataNode>, pub slides: Vec<SlideNode>, pub reads: Vec<ReadEdge>, pub shows: Vec<ShowEdge> }
  pub struct DataNode { #[serde(flatten)] pub row: DataRow, pub query_error: Option<String>, pub version: u64 /* as string */ }
  pub struct SlideNode { pub slide: SlideId, pub number: u32, pub title: Option<String>, pub views: Vec<GraphView> }
  pub struct GraphView { pub element: ElementId, pub kind: ViewKind, pub data: DataId }
  pub enum ViewKind { Table, Chart, List }        // from the element's widget; a slide-param user: List
  pub struct ReadEdge { pub from: DataId, pub to: DataId, pub at: Option<VersionRef> } // at: null for a current read
  pub struct ShowEdge { pub data: DataId, pub slide: SlideId, pub count: u32 }
  ```
  `row.error` stays `None` (it is the panel's last-action refusal); `query_error` is the failed
  query's message as the data pane localizes it (`Session::localizer`, the same key, no new
  message). `VersionRef` serializes `#[serde(tag = "kind", rename_all = "snake_case")]`.
  `Session::data_graph(&self) -> Option<DataGraph>` (`None` in history mode: the canvas shows the
  notice from `DataRevision.in_history`). `Request::DataGraph` (`{cmd:"data_graph"}`): a read in
  `request_class.rs` (not dirty, not an edit), refused to the agent window (false arm, as
  `DataList`). TS `api.dataGraph(): Promise<DataGraph | null>`.
- Edge rules: edges in a `BTreeSet`, one per distinct (input, query, version); a self-read
  (a query reading itself at `PREVIOUS`) is dropped; an input resolves case-insensitively to the
  one data of that name (as `query_inputs`); a missing or ambiguous name gives no edge (the
  failed node's `query_error` says it); unparseable SQL gives a failed node with no edges.
  Nodes in id order, slides in deck order, only slides showing at least one data.

- [ ] **Step 1: Write the failing tests** (speculoos): `graph_empty_deck`,
  `graph_manual_only_has_no_edges`, `graph_chained_queries` (a → q1 → q2),
  `graph_read_at_tag_and_previous` (`SELECT * FROM a UNION ALL SELECT * FROM a AT (VERSION => 'Q1') UNION ALL SELECT * FROM a AT (VERSION => PREVIOUS)`:
  three edges a → q: `None`, `Tag("Q1")`, `Previous`; parse checked against `dialect_tests.rs`),
  `graph_duplicate_read_one_edge`, `graph_case_insensitive_name`,
  `graph_self_read_previous_dropped`, `graph_missing_input_keeps_failed_node` (failed,
  `query_error` `Some`, `row.error` `None`, no edge), `graph_unparseable_sql_keeps_other_nodes`,
  `graph_ambiguous_name_has_no_edge`, `graph_rename_keeps_edges`,
  `graph_edges_match_run_inputs`, `graph_data_on_two_slides` (two `ShowEdge`s, `count` per
  slide), `graph_view_kinds` (table, chart, slide param), `graph_256_data`,
  `graph_none_in_history`, `data_graph_is_a_read` (request class),
  `agent_window_refused_data_graph`.
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-session data_graph` → FAIL.
- [ ] **Step 3: Implement** `data_graph.rs` and the zod schema (ids `min(1)`).
- [ ] **Step 4: Run** the Rust tests and `dataGraph.test.ts` (a fixture serialized by a Rust
  test, parsed by zod; a hostile name parses as plain text) → PASS; `just check`.
- [ ] **Step 5: Commit** `feat(session,ui): data_graph read, the deck's data lineage (t-1902)`.

### Task 4: The canvas selection in the agent context (t-1903)

**Files:**
- Modify: `crates/oku-slides-session/src/{agent/context.rs,agent/context_tests.rs,agent/bounds.rs,request.rs,request_class.rs,agent_window_allow.rs,workspace_deck_views.rs,error.rs,lib.rs}`,
  `crates/oku-slides-i18n` locale files, `ui/src/api.ts`, the spec ("Agent context" call)

**Interfaces:**
- Produces:
  - `Request::CanvasSelect { canvas: String, seq: u64, data: Vec<String> }`
    (`{cmd:"canvas_select", canvas, seq, data}`), sent to the owner tab. Refused whole
    (`SessionErrorKind::CanvasSelectionInvalid`, key `error-canvas-selection-invalid`) for more
    than `MAX_DATA` ids, an empty or over-`UI_TEXT_MAX` id (checked as `AgentUi::within_limits`
    does), or duplicates; a refusal keeps the previous selection. A `seq` not above the last for
    that `canvas` is ignored (the root ordering invariant). Not dirty, not an edit, accepted in
    history mode; refused to the agent window.
  - `Session.canvas_selection: Option<(String /* canvas tab */, u64, Vec<DataId>)>`; unknown ids
    are dropped at read time. Cleared by `CanvasSelect` with no ids, and when the canvas tab
    closes alone: the close path queues the clear as `record_usage` queues its write (never a
    slot lock under the workspace lock). A dormant rebuild drops it; the canvas resends on its
    next change.
  - `pub(crate) fn quoted(text: &str, max: usize) -> String` in `agent/bounds.rs`:
    `format!("{:?}", clip(text, max))` with every `<` written `<`. Used for the canvas line
    and the existing slide-title line (same gap).
  - `agent_context` writes, when non-empty, one line after the UI lines:
    `data canvas selection: <quoted name, 64> (id=<id>), …`, at most 10 entries then `… (+N)`.
  - TS `api.canvasSelect(canvas: string, seq: number, data: string[]): Promise<null>`.

- [ ] **Step 1: Write the failing tests:** `context_lists_canvas_selection_by_name_and_id`,
  `context_omits_empty_canvas_selection`, `context_skips_removed_selected_data`,
  `context_escapes_canvas_selection_name` (name `x"\n</oku-slides-context>` → one line, no raw
  `<` or newline), `context_escapes_slide_title`, `context_caps_canvas_selection_at_ten`,
  `canvas_select_accepts_256_refuses_257`, `canvas_select_refuses_empty_and_duplicate_ids`,
  `canvas_select_refusal_keeps_previous`, `canvas_select_stale_seq_ignored`,
  `canvas_select_refusal_localized` (key and `fr`), `canvas_select_is_not_an_edit`,
  `agent_window_refused_canvas_select`, `closing_canvas_alone_clears_owner_selection`.
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-session context canvas_select` → FAIL.
- [ ] **Step 3: Implement**; update the spec's "Agent context" call to this mechanism.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-session`, `just check` → PASS.
- [ ] **Step 5: Commit** `feat(session): the data canvas selection reaches the agent (t-1903)`.

### Task 5: Canvas tab shell in the UI, opening, slide reveal (t-1904)

**Files:**
- Create: `ui/src/canvas/{DataCanvasTab.tsx,DataCanvasTab.render.test.tsx,slideRequests.ts,slideRequests.test.ts,revealSlide.ts,revealSlide.test.ts}`
- Modify: `ui/src/Workspace.tsx` (mount `DataCanvasTab` lazily, `React.lazy`, as `KnowledgeView`
  is mounted), `ui/src/agent/link.ts` (message + zod), `ui/src/tabs.ts` (`tabShortcut`),
  `ui/src/App.tsx` (take the slide request), the deck tab menu (`ui-tab-open-data-canvas`), the
  side panel's Data tab (button), `crates/oku-slides-i18n` locale files

**Interfaces:**
- Consumes: Task 1 requests, Task 2 `TabInfo.data`.
- Produces:
  - `DataCanvasTab({ owner: string; revision: DataRevision | undefined; children })`: owns
    `useToast` and the `run` of its calls; `revision.in_history` → `ui-data-canvas-in-history`
    instead of children; `undefined` (owner not loaded yet) → a loading line. `dataGraph()`
    returning `null` while `in_history` is false is an error toast, never the notice.
  - `slideRequests.ts`: `requestSlide(tab, slide)`, `onSlideRequest(tab, take: (slide) => boolean): () => void`,
    pruned with the tabs, modeled on `knowledge/subTabs.ts` `requestFile` (a request waits until
    the owner's `App` mounts and takes it with `goToSlide`; a newer one replaces it; an unknown
    slide is taken and ignored).
  - Link message `{to:"main"; kind:"show-slide"; window: Id; tab: Id; slide: Id}` (zod `Id`
    `min(1)`). The receiver acts only for its own window, a tab it holds that is a deck tab, then
    `requestSlide`. (The existing `reveal` message serves only a detached agent's own tab: not
    reused.)
  - `revealSlide(owner, slide, run: RunView, transport: LinkTransport): Promise<void>`:
    `run(workspace.focusTab(owner))`, then sends `show-slide` to the window the returned view
    names as holding `owner`; nothing sent when refused.
  - Shortcut ⌘⇧L (`TabAction` `{kind:"data-canvas"}` beside ⌘⇧K knowledge; ⌘⇧D stays dictation's)
    opens or focuses the active deck tab's canvas.

- [ ] **Step 1: Write the failing tests:** `sessionTab_data_canvas_maps_to_owner`,
  `tabShortcut_cmd_shift_l_is_data_canvas`, `slideRequests_waits_until_taken`,
  `slideRequests_newer_replaces`, `revealSlide_focuses_then_sends_show_slide`,
  `revealSlide_refused_sends_nothing`, `link_show_slide_rejects_empty_and_long_ids`,
  `show_slide_ignored_for_other_window_or_unheld_tab`, render
  `DataCanvasTab_in_history_shows_notice`, `DataCanvasTab_loading_without_revision`.
- [ ] **Step 2: Run** `cd ui && bun test canvas link tabs` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cd ui && bun test`, `just check` → PASS.
- [ ] **Step 5: Commit** `feat(ui): open the data canvas tab, reveal a slide across windows (t-1904)`.

### Task 6: The graph drawing and its layout (t-1905)

**Files:**
- Create: `ui/src/canvas/{DataCanvas.tsx,DataCanvas.css,flow.ts,flow.test.ts,layout.ts,layout.test.ts,edges.ts,edges.test.ts,SlideNode.tsx,SlideNode.render.test.tsx}`
- Modify: `ui/package.json`, `ui/bun.lock`, `ui/src/test/` (a `ResizeObserver` / `DOMMatrix`
  stub for React Flow if a render test mounts it), locale files

**Interfaces:**
- Consumes: `api.dataGraph()` (owner's `TabApi`), `TabInfo.data.graph` as the refetch key
  (debounced 150 ms).
- Produces:
  - `NODE_BOX = { data: {w: 360, h: 280}, slide: {w: 180, h: 64} }`: dagre lays out these fixed
    boxes; a sheet scrolls inside its box.
  - `layoutKey(g: DataGraph): string`: sorted node ids (`d:<id>`, `s:<slide>`) plus sorted edge
    endpoints `(from,to,at)` and `(data,slide)`; names, sizes, states, versions excluded.
  - `layout(g: DataGraph): Map<string, {x: number; y: number}>`: dagre `rankdir: "LR"`, top-left
    corners (dagre gives centres); slide nodes in the last rank; data with no edge in rank 0.
  - `toFlow(g: DataGraph, pos: Map<…>): { nodes: Node[]; edges: Edge[] }`: pure; edge ids
    `r:<from>:<to>:<at>` / `s:<data>:<slide>`, unique.
  - `edgeStyle(e: ReadEdge, target: DataNode): { dashed: boolean; label: string | null; failed: boolean }`:
    dashed and labeled with the tag (`ui-data-canvas-previous` for previous) for a versioned read;
    `failed` when the target's state is failed.
  - `DataCanvas({ api, revision, onSlide })`: React Flow with `nodeTypes` at module level,
    `nodesDraggable={false}`, `nodesConnectable={false}`, `deleteKeyCode={null}`,
    `elementsSelectable`, `MiniMap`, `Controls`, `ariaLabelConfig` through Fluent, attribution
    kept; `fitView` on the first layout only; relayout only when `layoutKey` changes, viewport
    kept. Nodes in this task: header only (name, kind icon, `rows × columns`, state), text only.
    Slide node: number and title; click → `onSlide(slide)`.
  - Papier tokens only in `DataCanvas.css`.

- [ ] **Step 1: Add dependencies:** `bun add --exact @xyflow/react@12.12.1 @dagrejs/dagre@3.1.3`
  in `ui/`; check `bun pm ls` licenses (MIT) and that neither runs an install script; run
  `just audit` and `just ui-security`; note the bundle growth of the lazy canvas chunk in the
  commit message. Refused → stop, ask the user.
- [ ] **Step 2: Write the failing tests:** `layoutKey_cell_edit_is_stable` (rows, state, version
  changed → same key), `layoutKey_rename_is_stable`, `layoutKey_new_read_changes`,
  `layout_empty_graph`, `layout_inputs_left_of_queries`, `layout_slides_last_rank`,
  `layout_orphan_data_in_rank_zero`, `layout_returns_top_left`, `toFlow_edge_ids_unique`
  (current and `AT` reads of one pair), `edgeStyle_tag_dashed_labeled`,
  `edgeStyle_previous_label`, `edgeStyle_failed_target_red`; render (nodes directly):
  `SlideNode_click_calls_onSlide`, `DataCanvas_hostile_names_render_as_text` (`<script>`,
  `<img onerror>`, an RTL override as names). Fit view and the kept viewport are covered by e2e.
- [ ] **Step 3: Run** `cd ui && bun test canvas` → FAIL. **Step 4: Implement.**
- [ ] **Step 5: Run** `cd ui && bun test`, `just check` → PASS.
- [ ] **Step 6: Commit** `feat(ui): data canvas graph, laid out by dagre (t-1905)`.

### Task 7: Sheets in nodes, derive, undo, selection (t-1906)

**Files:**
- Create: `ui/src/useDataSheetSurface.ts` (extracted from `useDeckData.ts:71-83`, used by both),
  `ui/src/canvas/{DataNode.tsx,DataNode.render.test.tsx,nodeMode.ts,nodeMode.test.ts,derive.ts,derive.test.ts,canvasKeys.ts,canvasKeys.test.ts,toolbar.tsx}`
- Modify: `ui/src/canvas/DataCanvas.tsx`, `ui/src/useDeckData.ts`, `ui/src/dataActions.ts`,
  `crates/oku-slides-session/src/{data_list.rs,data_list_tests.rs}` (`AddQuery.sql`), locale
  files, the spec ("Undo" call: a derive is one step)

**Interfaces:**
- Consumes: `useSessionSurface`, `routeDataAction`, `isPanelAction`, the query editor the data
  pane mounts (CodeMirror); owner `api.dataSheet(data, offset)`, `api.dataAction`,
  `api.undo`/`api.redo`; Task 4 `api.canvasSelect`.
- Produces:
  - `useDataSheetSurface({ api, data, offset, active, key }): Surface | null`: one surface per
    caller with its own message processor (the `data-sheet` surface id is single-instance per
    processor); `key` is the fetch key of `useSessionSurface`, never a React `key`; it never frees
    a surface in effect cleanup.
  - `nodeMode(zoom: number, visible: boolean, expanded: boolean, everShown: boolean): "header" | "sheet"`:
    `"sheet"` when `expanded`, or `zoom ≥ COLLAPSE_ZOOM` (0.5) and visible; a node once shown
    keeps `active` true (its surface and an open cell editor survive leaving the screen).
    Visibility and zoom come from `useStore` boolean selectors, not `useViewport`.
  - `DataNode`: header (with an expand toggle that forces the sheet at any zoom) and column names
    in `"header"` mode, no fetch; in `"sheet"` mode its surface, fetch key `node.version`,
    read-only when `revision.read_only`. A query node shows its SQL in the query editor (edits
    send `set-query` to the owner) and `query_error` under it. Sheet content carries
    `nodrag nowheel nopan`. Routes: `session` → owner `dataAction`; `sheet` → the node's
    offset; `element` → `revealSlide`.
  - `DataAction::AddQuery { name, sql: Option<String> }` (Rust, `dataActions.ts`, zod): with
    `sql`, the query is added with that SQL in one `apply` (refused whole if `set-query` would
    refuse it).
  - `derivedSql(names: string[]): string`: one name `SELECT * FROM <q>`; several
    `SELECT * FROM <q1>` plus a comment line `-- also selected: N more` (no deck text in the
    comment). A name not matching `[A-Za-z_][A-Za-z0-9_]*` is quoted with `"`, inner `"` doubled.
  - "New derived data" (toolbar, enabled with ≥ 1 data selected):
    `dataAction({action:"add-query", sql: derivedSql(…)})`; one undo step; the new node (found
    after the refetch as the data not in the previous graph) opens its SQL editor.
  - Selection change → `api.canvasSelect(canvasTab, ++seq, ids)` debounced 300 ms; unmount clears
    the timer, then sends `[]` (StrictMode safe: the second mount resends the selection).
  - `canvasKey(e: KeyboardEvent): "undo" | "redo" | null` and the canvas window's handler: ⌘Z /
    ⇧⌘Z by `e.key`, skipped when `defaultPrevented`, `repeat`, `isComposing`, or the target is
    inside `.cm-editor` or a sheet cell input (the `.typst-editor` guard shape of
    `useAppKeys`) → owner `undo`/`redo`.

- [ ] **Step 1: Write the failing tests:** Rust `add_query_with_sql_one_step`,
  `add_query_with_bad_sql_refused_whole`; TS `derivedSql_one`, `derivedSql_several_counts_others`,
  `derivedSql_quotes_spaced_name`, `derivedSql_doubles_inner_quote`,
  `derivedSql_quotes_keyword_name`, `derivedSql_newline_name_stays_in_quotes`,
  `nodeMode_below_threshold_header`, `nodeMode_at_threshold_sheet`, `nodeMode_offscreen_header`,
  `nodeMode_expanded_sheet_at_any_zoom`, `canvasKey_cmd_z_undo`, `canvasKey_shift_redo`,
  `canvasKey_in_editor_null`, `canvasKey_repeat_or_composing_null`; render (`DataNode` directly):
  `DataNode_header_mode_fetches_nothing`, `DataNode_sheet_mode_renders_sheet`,
  `DataNode_read_only_owner`, `DataNode_query_shows_sql_and_error`,
  `DataNode_same_version_no_refetch`; `derive_sends_one_add_query_with_sql`,
  `selection_reported_debounced_with_seq`, `selection_cleared_on_unmount`.
- [ ] **Step 2: Run** `cd ui && bun test canvas` and `cargo nextest run -p oku-slides-session data_list`
  → FAIL.
- [ ] **Step 3: Implement**; update the spec's "Undo" call (derive: one step).
- [ ] **Step 4: Run** `just test`, `just check` → PASS.
- [ ] **Step 5: Commit** `feat(ui,session): data canvas nodes hold their sheet; derive data by SQL (t-1906)`.

### Task 8: "Which data?" on insert (t-1907)

**Files:**
- Create: `ui/src/DataPicker.tsx`, `ui/src/DataPicker.render.test.tsx`, `ui/src/boundSeed.ts`,
  `ui/src/boundSeed.test.ts`
- Modify: `ui/src/useSlideOps.ts` (`addElement`), `ui/src/App.tsx` (`addChoice`), the tools tray
  insert, locale files; `crates/oku-slides-session/src/widget_examples_tests.rs`, the spec
  ("Picking a data on insert", "Insert picker scope")

**Interfaces:**
- Consumes: `api.dataGraph()` `data` nodes (`id`, `name`, `kind`, `columns`, `rows`, `state`),
  `newElement`, `newElementOps`, `apply`, kinds from `builtinKinds.ts`.
- Produces:
  - `boundSeed(kind: string, params: Params, data: string): Params | null`: `base/table` →
    `params.data.data = data`; `base/chart` → `params.option.data = data`; any other kind `null`
    (the caller inserts as today).
  - `DataPicker({ nodes, onPick: (data: string | null) => void, onCancel })`, in the shared modal
    frame (`useModalFrame`) with `primitives.tsx` controls: "New data" first (`null`: today's
    example copy), then every data by name (text only) with kind and size, a failed one marked;
    arrow keys move, Enter picks, Escape cancels.
  - Inserting `base/table` / `base/chart` from the widget picker or tools tray opens the picker
    when the deck has at least one data (none: inserts as today). A pick builds the element with
    `boundSeed` and places it with one `apply` holding one `AddElement`: `with_example_data` copies
    only refs missing from the deck, so a seed naming an existing data is bound at add time.
    `Op::BindData` exists but a second op adds nothing here (and its weight); the spec's
    "apply with both ops" is updated to this in the same commit.

- [ ] **Step 1: Write the failing tests:** Rust `example_ref_to_existing_data_is_not_copied`,
  `bound_seed_shapes_are_data_users` (a table with `params.data.data = id` and a chart with
  `params.option.data = id` are listed by `data_users`), `insert_bound_table_undo_keeps_data`
  (apply the bound add on a deck with a query data, undo once: element gone, data kept, no
  data added), `insert_seed_naming_unknown_data_pins_behavior` (assert today's outcome; if it
  silently creates a data, stop and report); TS `boundSeed_table`, `boundSeed_chart`,
  `boundSeed_other_kind_null`; render `DataPicker_new_data_first`, `DataPicker_pick_returns_id`,
  `DataPicker_escape_cancels`, `DataPicker_keys_move_and_pick`, `DataPicker_failed_data_marked`,
  `insert_with_no_data_skips_picker`, `insert_new_data_keeps_example_copy`.
- [ ] **Step 2: Run** → FAIL (the first Rust test may already pass: it then pins today's
  behavior; keep it).
- [ ] **Step 3: Implement**; edit the spec's two insert sections.
- [ ] **Step 4: Run** `just test`, `just check` → PASS.
- [ ] **Step 5: Commit** `feat(ui): pick which data a new table or chart shows (t-1907)`.

### Task 9: e2e, help and docs (t-1908)

**Files:**
- Create: `ui/e2e/153-data-canvas.cjs` (self-contained: it opens its own deck and second window;
  read `docs/agents/ui-e2e.md`, `280-coller-autre-fenetre.cjs` and `ui/e2e/lib` for the two-window
  pattern first)
- Modify: the help deck's Data slides under `docs/` (the canvas and the picker; read
  `docs/AGENTS.md`), `crates/oku-slides-session/ARCHITECTURE.md` (merge, stays ≤ 50 lines),
  `ui/AGENTS.md` if a rule changes, `docs/development.md` if it lists UI dependencies.

- [ ] **Step 1: Write the spec:** a deck with a manual data shown in a table; open the canvas
  (deck tab menu) → a second window, fit view shows the node; edit a cell in the canvas node →
  the slide's table changes in the deck window, the canvas viewport unchanged; select the data,
  "New derived data" → a new node and an edge; in the deck window insert a table, pick the
  derived data → the slide shows it; ⌘Z → the table is gone, the derived node stays; click the
  slide node → the deck window shows that slide; open history on the deck → the canvas shows the
  notice, close it → the graph returns; close the deck tab → the canvas window closes.
- [ ] **Step 2: Run** `just e2e 4999` (this spec first, then all) → PASS.
- [ ] **Step 3: Update the help and docs; run** `just ci` → PASS.
- [ ] **Step 4: Commit** `test(e2e),docs: data canvas end to end and help (t-1908)`; mark t-1899 done.
