# Deck-wide review at the end of an agent turn (t-1974)

Epic t-1969. Builds on the slide lint of t-1971 (`oku_slides_session::lint`): no second lint.

## Goal

A turn that changed the deck ends with one look at the whole deck: the lint findings of the
installed render and the deck's validation issues, handed to the agent once, bounded, so it can
fix old slides in the same turn or say why not. One pass per turn, never a loop.

## Where it enters the turn, and why

- **Session builds it** (`agent/turn_review.rs`, `Session::turn_review(&Localizer)`): it owns the
  installed render's lint (`Session::lint`, `lint::lines`), the deck issues the snapshot shows
  (`deck_issues`: failed queries, list read issues, inline lists) plus `oku_slides_core::validate`
  on the deck with its assets, the turn's undo steps (`turn_steps`: did this turn change the
  deck?) and the text bounds (`bounds::label`). The agent stack never reads the deck.
- **Agent stack sends it** (`turn::run`): only it knows when the agent's reply ends the turn
  (`session/prompt` answered with `EndTurn`). MCP cannot: a tool call never sees the turn's end.
  After that reply, before `end_turn` (so fixes join the turn's undo group and receipt), when the
  turn was not cut and the tab is a deck tab, it asks the session for the block and, if any, sends
  it as one more `session/prompt` in the same ACP session and hub turn. The follow-up's reply ends
  the turn whatever it says: the review is computed outside the reply loop, once, by construction.
  Usage of both replies is summed.

## Rules

- Only a deck tab (`DocumentKind::Deck`), in deck mode, whose turn added an undo step to the deck.
  A read-only turn (a question) gets no review: it must not start edits nobody asked for.
- Nothing to say (no finding, no issue): no follow-up prompt.
- Bound: at most `REVIEW_LINES` = 12 lines, each clipped to `LINE_CHARS` = 300 characters, the
  rest counted ("n more; deck_outline lists them per slide"); lines in deck slide order, lint first
  within a slide, unanchored issues last. Framed `<oku-slides-deck-review>` in English like the
  guides block; the lines are localized (lint Fluent keys of t-1971, issue messages) and escaped
  (`&`, `<`): they quote deck text, untrusted.
- A stopped turn (cancel, new instruction), a failed reply or a stop reason other than `EndTurn`:
  no review.

## Steps (Oku sub-tasks)

1. t-2020 **Session builds the bounded deck review**: `turn_review.rs` + `turn_review_tests.rs`
   (speculoos): none without a deck change, none when clean, the line bound and the "more" count, the clip, escaping, slide order,
   locale `fr` on a lint line.
2. t-2021 **Agent turn sends one review follow-up**: `turn.rs`; fake-agent tests in `tests/turns.rs`: a changing turn on a
   deck with a placeholder gets exactly two `session/prompt` (the second the review), a follow-up
   that writes another placeholder gets no third one (no loop); a read-only turn gets one.
3. t-2022 **Docs for the turn review**: ARCHITECTURE.md of session and agent, a rule in `crates/oku-slides-agent/AGENTS.md`.

Measure: `replay compare` on the same scenario (controller, judged run not run here).
