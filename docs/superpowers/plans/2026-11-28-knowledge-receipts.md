# Knowledge receipts and sent documents — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A turn's receipt shows a chip per knowledge file the agent touched (a click opens it in
the knowledge tab), and a sent turn shows the documents the user attached.

**Architecture:** Knowledge touches are recorded beside element touches (`turn_touches`), by
diffing the deck's knowledge map around an agent `apply_ops`, keyed by file id. `Trace` becomes
an enum with an `Element` and a `Knowledge` variant, so the receipt row, the hub's fallback
traces and `without_actions` handle both. A knowledge chip is a button with a new action
`knowledge-trace {file}`. The UI resolves it through the workspace: open the deck's knowledge tab,
then ask that tab to open the file. The prompt component gains `documents`.

**Tech Stack:** Rust (snafu, speculoos), Fluent (20 locales), React 19/TS, zod, Bun tests,
Playwright e2e. No new dependency.

**Spec:** `docs/superpowers/specs/2026-11-24-deck-knowledge-okf-design.md`, section « Receipts and
sent documents (t-1792) ». Parent t-1792; sub-tasks: Task 1 t-1831, Task 2 t-1832, Task 3 t-1833,
Task 4 t-1834.

## Global Constraints

- Root `AGENTS.md` invariants hold: no silent fallback, Fluent for every user string (English
  reference + 19 locales), no dead code, mutex `lock().unwrap_or_else(PoisonError::into_inner)`.
- Change the Rust `ComponentKind` catalog and `ui/src/a2ui/catalog.tsx` in the same commit; every
  `ComponentKind` change keeps its playbook examples (`crates/oku-slides-a2ui/AGENTS.md`).
- Rust unit tests in sibling `x_tests.rs`, speculoos; localized output tested on keys or with a
  non-English locale, not English text.
- Chips share `TRACES_SHOWN` (6): elements first, then knowledge files, then one "+N" caption.
- A knowledge chip's name is the file's frontmatter `title`, else its bundle path; text only.
- Every manual run: fresh temp `OKU_SLIDES_PATHS__DATA` and `OKU_SLIDES_PATHS__DECKS`.

## Review Focus

- A file created then deleted in the same turn: one chip, "deleted", a caption (Task 1 test
  `knowledge_touches_created_then_deleted_is_deleted`).
- A file moved twice in a turn: one chip at its last path, "moved" (Task 1 test
  `knowledge_touches_moved_twice_is_one_chip`).
- A refused batch records nothing (Task 1 test `knowledge_touches_refused_batch_records_nothing`).
- A user write (not the agent) is never a chip (Task 1 test
  `knowledge_touches_user_write_is_not_traced`).
- A chip clicked after the file was deleted later: the knowledge tab opens and says the file is
  gone (`ui-trace-gone`), no crash (Task 3 test `openKnowledgeFile unknown file says gone`).

---

### Task 1: Knowledge chips in the turn receipt (t-1831)

**Files:**
- Modify: `crates/oku-slides-session/src/agent/turn_touches.rs` (knowledge touches per turn)
- Modify: `crates/oku-slides-session/src/agent/traces.rs` (`Trace` enum, resolution)
- Modify: `crates/oku-slides-session/src/agent/receipt.rs` (chips row), `surface_ops.rs` (restore)
- Modify: `crates/oku-slides-session/src/deck_widgets.rs:374-379` (record around `apply_ops`)
- Modify: `crates/oku-slides-session/src/knowledge_import.rs:320` (mark import writes)
- Modify: `crates/oku-slides-mcp/src/hub_turns.rs` and any `Trace` user the compiler names
- Modify: `crates/oku-slides-i18n/src/locales/*/agent.ftl` (20 files)
- Test: `turn_touches_tests.rs`, `traces_tests.rs`, `receipt_tests.rs`, `surface_ops_tests.rs`
  (create the sibling file where missing), `crates/oku-slides-mcp/tests/receipts.rs`

**Interfaces:**
- Produces (session, re-exported from `agent`):
  - `pub const KNOWLEDGE_TRACE_EVENT: &str = "knowledge-trace";` context `{ "file": <id> }`.
  - `pub enum KnowledgeChange { Created, Edited, Moved, Imported, Deleted }`.
  - `pub struct KnowledgeTrace { pub file: String, pub name: String, pub change: KnowledgeChange }`
    (`name`: title else path, through `bounds::clip` to 40 characters).
  - Today's `Trace` struct renamed `ElementTrace`; `pub enum Trace { Element(ElementTrace),
    Knowledge(KnowledgeTrace) }`. `Session::traces`, `open_traces`, `fallback`, `receipt`,
    `note_turn_traces` keep their signatures over the new `Trace`.
- Merge rule (one record per file id, first-touch order): a later `Deleted` wins; `Created` or
  `Imported` stays through later edits and moves; `Moved` then `Edited` stays `Moved`;
  `Edited` then `Moved` becomes `Moved`.

- [ ] **Step 1: Write the failing tests** in `turn_touches_tests.rs` / `traces_tests.rs`, each
  through `Session::apply_by_agent` on a deck with a knowledge file `/a.md` titled "Market":
  - `knowledge_touches_write_new_file_is_created`: one `Trace::Knowledge` with
    `change == Created`, `name == "Market"`.
  - `knowledge_touches_edit_is_edited`, `knowledge_touches_move_is_moved` (name is the title,
    not the path), `knowledge_touches_untitled_file_named_by_path` (`"/notes/b.md"`).
  - `knowledge_touches_created_then_deleted_is_deleted`, `knowledge_touches_moved_twice_is_one_chip`.
  - `knowledge_touches_refused_batch_records_nothing` (an edit with an `old` text not found).
  - `knowledge_touches_user_write_is_not_traced` (`Session::apply`).
  - `knowledge_touches_import_is_imported` (through `knowledge_import_apply` as in
    `knowledge_import_tests.rs`).
  - `traces_elements_then_knowledge`: a batch touching an element and a file lists the element
    trace first.
- [ ] **Step 2: Run** `cargo nextest run -p oku-slides-session knowledge_touches traces_elements`
  — expected FAIL (types missing).
- [ ] **Step 3: Implement.** In `apply_ops`, when `recording` and the batch has a knowledge op,
  snapshot `deck.knowledge` as `id → (path, text)` before `apply_ops_inner` and diff after it
  succeeds (new id: Created; gone: Deleted; path changed: Moved; else text changed: Edited);
  record the changes into the open turn after element touches. `import_staged_apply` sets a
  one-call flag on `TurnTouches` (`set_importing`) so its Created/Edited become `Imported`;
  reset on every return path (a guard, as `AgentWrites`). Resolve the name at trace time from
  the deck now (`knowledge_header(text).title`), else the path the touch recorded for a deleted
  file.
- [ ] **Step 4: Chips.** In `receipt::traces_row`, a knowledge trace is a button with
  `Action::event(KNOWLEDGE_TRACE_EVENT, [("file", id)])`, label key
  `agent-trace-knowledge` with `$name` and `$change` (`created|edited|moved|imported`), and a
  `Deleted` one a caption `agent-trace-knowledge-deleted`. `fallback`: with neither narration
  nor guide writes, a title `agent-trace-title` stays (traces now include files).
  `without_actions` keeps a `KNOWLEDGE_TRACE_EVENT` button's label as a caption, like
  `TRACE_EVENT`. English:
  ```ftl
  agent-trace-knowledge = { $name }: { $change ->
      [created] created
      [edited] edited
      [moved] moved
     *[imported] imported
  }
  agent-trace-knowledge-deleted = { $name }: deleted
  ```
  Translate in the 19 other locales.
- [ ] **Step 5: Tests** in `receipt_tests.rs`: `receipt_knowledge_chip_is_button_with_file`,
  `receipt_deleted_file_is_caption`, `receipt_chips_capped_across_kinds` (5 elements + 3 files:
  6 chips, "+2" caption), `fallback_knowledge_writes_alone_make_a_receipt`; in
  `surface_ops_tests.rs`: `without_actions_keeps_knowledge_chip_as_caption`; one assertion in
  `fr` locale. Extend `crates/oku-slides-mcp/tests/receipts.rs` with
  `knowledge_write_tool_lists_file_in_receipt` (a `knowledge_write` call then `report`).
- [ ] **Step 6: Run** `cargo nextest run -p oku-slides-session -p oku-slides-mcp` — PASS;
  `cargo clippy --workspace --all-targets -- -D warnings` — clean.
- [ ] **Step 7:** Update `crates/oku-slides-session/ARCHITECTURE.md` (traces line) within 50
  lines. Stage; the controller commits `feat(session): knowledge chips in the turn receipt (t-1831)`.

### Task 2: Documents in the sent turn (t-1832)

**Files:**
- Modify: `crates/oku-slides-a2ui/src/props.rs` (`PromptDocument`), `component.rs`
  (`ComponentKind::Prompt { documents }`), `playbook/host_entries.rs` (example)
- Modify: `crates/oku-slides-session/src/agent/attachments.rs:78`, `turn_view.rs:56,151`
- Modify: `crates/oku-slides-agent/src/events.rs:50` and its producers the compiler names
- Modify: `ui/src/a2ui/catalog.tsx`, `ui/src/a2ui/turnComponents.tsx:34-140`, its CSS
- Test: `crates/oku-slides-a2ui/src/message_tests.rs`, `turn_view_tests.rs`,
  `ui/src/a2ui/turnComponents.render.test.tsx` (or the existing Prompt render test)

**Interfaces:**
- Produces: `pub struct PromptDocument { pub name: String, pub kind: DocumentType, pub bytes: u64 }`
  (serde: `{ "name", "kind": "pdf"|"docx"|…, "bytes" }`, `deny_unknown_fields`);
  `ComponentKind::Prompt { text, images, documents: Vec<PromptDocument> }`, `documents` skipped
  when empty. TS zod `PromptDocument = z.object({ name: z.string(), kind: z.enum([...]), bytes:
  z.number().int().nonnegative() }).strict()`, `documents` optional.
- Consumes: `AttachmentRef::Document { name, kind, bytes }`, `documentSize(bytes)` (ui).

- [ ] **Step 1: Failing tests:** `prompt_documents_round_trip` (a2ui serde),
  `turn_view_prompt_lists_documents` (a sent turn with one PDF attachment carries it, images
  unchanged), UI `Prompt shows one chip per document` (text `rapport.pdf`, `PDF`, size from
  `documentSize`, no button inside the chip) and `Prompt name is isolated text` (a name with
  `<b>` renders as text).
- [ ] **Step 2: Run** them — FAIL.
- [ ] **Step 3: Implement.** Map documents where images are mapped (`attachments.rs`), carry
  them through `events.rs` and `turn_view.rs`. UI chip: `<li className="a2ui-prompt-document">`
  with the isolated name (`isolate`, as `DictationDraft.tsx:161`), the kind's short label
  (uppercase extension: `PDF`, `DOCX`, `PPTX`, `XLSX`, `ODS`, `MD`, `TXT`) and `documentSize`;
  one list `aria-label={t("ui-draft-attachments")}` for images and documents. Remove the
  "Images only" comment. Add the playbook example with one document.
- [ ] **Step 4: Run** `cargo nextest run -p oku-slides-a2ui -p oku-slides-session -p oku-slides-agent`
  and `cd ui && bun test src/a2ui` — PASS; `bun run typecheck` clean.
- [ ] **Step 5:** Stage; the controller commits `feat(agent): documents shown in the sent turn (t-1832)`.

### Task 3: A knowledge chip opens its file (t-1833)

**Files:**
- Create: `ui/src/knowledge/openKnowledgeFile.ts` (+ `.test.ts`)
- Modify: `ui/src/agent/trace.ts` (`knowledgeTraceFile`), `ui/src/useTrace.ts` or the App
  receipt-action path, `ui/src/AgentWindow.tsx:279-285`, `ui/src/agent/link.ts:42,71`,
  `ui/src/agent/useAgentLink.ts` (main side), `ui/src/knowledge/subTabs.ts`,
  `ui/src/knowledge/KnowledgeTab.tsx`, `ui/src/workspaceApi.ts:70` (export `knowledgeTabOf`)
- Test: `ui/src/agent/trace.test.ts`, `ui/src/knowledge/KnowledgeTab.render.test.tsx`

**Interfaces:**
- Consumes: `KNOWLEDGE_TRACE_EVENT = "knowledge-trace"`, context `{ file }` (Task 1).
- Produces: `export const KNOWLEDGE_TRACE_EVENT = "knowledge-trace"` and
  `knowledgeTraceFile(a: QuickAction): string | null` in `trace.ts` (32-hex id, else `null`);
  `requestFile(tab: string, file: string): void` and `useRequestedFile(tab, onFile)` in
  `subTabs.ts` (a pending request survives the tab's first mount);
  `openKnowledgeFile(deckTab: string, file: string): Promise<void>` (calls
  `workspace.openKnowledge(deckTab)`, finds the tab with `knowledgeTabOf`, `requestFile`);
  link message `{ to: "main"; kind: "open-knowledge"; tab: string; file: string }`.

- [ ] **Step 1: Failing tests:** `knowledgeTraceFile` accepts a 32-hex id and refuses anything
  else; `openKnowledgeFile requests the file in the deck's knowledge tab` (fake workspace);
  KnowledgeTab render: `a requested file opens in a sub-tab once the tree has it`;
  `openKnowledgeFile unknown file says gone` (the tree lacks it: `ui-trace-gone` is said, no
  sub-tab).
- [ ] **Step 2: Run** `cd ui && bun test src/agent/trace src/knowledge` — FAIL.
- [ ] **Step 3: Implement.** Main window: the receipt action handler that runs `useTrace`
  also handles `knowledgeTraceFile` (returns `true`) by `openKnowledgeFile(tab, file)`, errors
  through `say(errorText(e), true)`. Agent window: send `open-knowledge` over the link; the
  main window's `useAgentLink` calls `openKnowledgeFile`. KnowledgeTab consumes a request once
  its tree is read: `openFile(node)` when found, else `say(t("ui-trace-gone"), true)`.
- [ ] **Step 4: Run** the UI tests — PASS; `bun run typecheck` clean.
- [ ] **Step 5:** Update `ui/ARCHITECTURE.md` if it lists trace handling. Stage; the controller
  commits `feat(ui): a knowledge chip opens its file in the knowledge tab (t-1833)`.

### Task 4: e2e, gate, review, land (t-1834)

**Files:**
- Modify: `ui/e2e/460-knowledge-tab.cjs`

- [ ] **Step 1:** Read `docs/agents/ui-e2e.md`. Extend `460-knowledge-tab.cjs`: after the
  fake agent imports the PDF, the sent turn shows the PDF chip; the receipt shows the imported
  file's chip; clicking it shows the knowledge tab with that file's sub-tab active.
- [ ] **Step 2: Run** `just e2e 4999` (nohup, log under `.superpowers/sdd/knowledge-receipts/`)
  — `knowledge-tab: ok`.
- [ ] **Step 3:** `just ci` (nohup) — exit 0.
- [ ] **Step 4:** `/review` of the whole branch; fix; re-review until clean.
- [ ] **Step 5:** Record plan deviations in the spec section; land per root `AGENTS.md`; close
  t-1831 to t-1834 and t-1792 with `oku cli task done`.
