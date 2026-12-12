# Slide numbering window (t-2097)

## Intent

`lint::numbering` gives the agent the deck's slide numbers (`1 "id" · 2 "id" · …`) so that
"slide N" resolves against the deck as it is now. It lists the first 60 slides
(`MAX_NUMBERED`) within 4096 bytes (`MAX_NUMBERING_BYTES`), then `… +N`. On a deck of more
than 60 slides the agent can no longer resolve "slide 85", nor see the new number of a slide
it just moved past 60.

## Goals, non-goals

- Goal: list the numbers the agent most likely needs: around the slides a write moved or
  added (the write reply's `slides`), around the slide the user is on (the context's
  `slides:` line).
- Non-goals: listing whole long decks; changing the caps; changing anything for a deck of
  60 slides or fewer (every slide is listed, as today).
- Anti-goal: a reply or context line that grows with the deck.

## Approaches

- **A, window around a focus (picked by the user, 2026-12-12).** Same caps; the listed slides
  are those nearest a focus, plus slide 1.
- B, raise the cap: costs tokens on every turn and still stops somewhere.
- C, compact ranges (ids near the focus, bare number ranges elsewhere): richer, harder to
  read and test, for little gain over A.

## Design

- `numbering(deck, focus: &[usize])` (0-based positions). Each slide gets the distance to its
  nearest focus; slide 1 always has distance 0. Slides are taken by distance, then position,
  up to `MAX_NUMBERED`, stopping at the first one that would pass `MAX_NUMBERING_BYTES`
  (today's rule). With no focus, the order is by position: today's output.
- Output in deck order. Each run of skipped slides between or after listed ones becomes one
  `… +k` entry (the existing tail marker, now also between entries). Data, not prose: no
  Fluent key. Markers sit outside the caps (at most one per listed entry, plus one).
- Context (`agent/context.rs`): the focus is `ui.slide`'s position when it is in the deck,
  else none.
- Write reply (`write_check`, only when ids or order moved): the focus is the positions of
  slides absent from the mark, plus the first and last positions where the new order differs
  from the mark's (clamped to the last slide, for a removal at the end). Moving slide 5 to
  140 thus shows both ends.
- MCP `WRITE_CHECKS` text says the numbers are around the moved slides, `… +N` counting the
  skipped ones. `ARCHITECTURE.md` (session) is updated.

## Left to the builder

Helper names and the test deck shapes; tests on a 150-slide deck: focus at 120, two foci,
a removal, the byte cap with hostile ids, and no change at 60 slides or fewer.
