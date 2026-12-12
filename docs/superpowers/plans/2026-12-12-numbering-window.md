# Slide numbering window Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `lint::numbering` lists the slides nearest a focus instead of the first 60 (t-2097).

**Architecture:** One function in `crates/oku-slides-session/src/lint.rs` gains a focus; its two
callers (`write_check`, `agent/context.rs`) pass theirs.

**Tech Stack:** Rust, nextest, speculoos.

**Spec:** `docs/superpowers/specs/2026-12-12-numbering-window-design.md`

## Global Constraints

- Caps unchanged: `MAX_NUMBERED` = 60, `MAX_NUMBERING_BYTES` = 4096.
- Gap and tail markers are the literal `… +k` (data, no Fluent key).
- A deck of 60 slides or fewer within the byte cap is listed whole, unchanged.

## Review Focus

- Focus past the deck end (removal of the last slides): clamp, no panic — test in Task 1.
- Two foci far apart (move 5 → 140): both windows listed — test in Task 2.
- `ui.slide` naming a missing id: no focus, today's output — test in Task 3.
- Byte cap with hostile ids and a focus: still within 4096, markers count the rest — Task 1.
- Empty deck: empty list, no marker — Task 1.

---

### Task 1: `numbering(deck, focus)`

**Files:** Modify `crates/oku-slides-session/src/lint.rs` (`numbering`); Test
`crates/oku-slides-session/src/lint_tests.rs`.

**Interfaces:** Produces `pub(crate) fn numbering(deck: &Deck, focus: &[usize]) -> Vec<String>`
(0-based positions; out-of-range ones clamped to the last slide).

- [ ] Tests (150-slide deck `s0..s149`): `numbering_focus_lists_slides_around_it` (focus 119:
  `1 "s0"`, `… +89`, `91 "s90"` … `149 "s148"`, `… +1`; 60 numbered);
  `numbering_two_foci_list_both_windows`; `numbering_focus_past_the_end_is_clamped`;
  `numbering_empty_deck_is_empty`; existing tests pass `&[]` and keep their expectations;
  byte-cap test with focus 100 sums ≤ 4096 and markers add up to 150.
- [ ] Run, see them fail; implement (priority = distance to nearest focus, slide 1 at 0, ties
  by position; take up to the caps; emit in deck order with `… +k` per skipped run); run green.

### Task 2: `write_check` focus

**Files:** Modify `lint.rs` (`write_check`); Test `lint_tests.rs`.

- [ ] Test `write_check_move_far_on_long_deck_lists_both_ends`: 150-slide session, move slide
  5 to the end; reply lists `5 …` and `150 "s4"`.
- [ ] Focus = positions of ids absent from `mark.order`, plus first and last differing positions.

### Task 3: context focus, docs

**Files:** Modify `agent/context.rs:294`, `crates/oku-slides-mcp/src/tools.rs` (`WRITE_CHECKS`),
`crates/oku-slides-session/ARCHITECTURE.md`.

- [ ] Focus = `ui.slide`'s position. Test in the context tests: long deck, `ui.slide` = slide 120,
  the `slides:` line holds `120 "…"`.
- [ ] `just check`, nextest for session and mcp; review; commit.
