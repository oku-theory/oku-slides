# Writes that change nothing visible, and current slide numbers (t-2041)

## Intent

Replay training on the phygital scenario (Sonnet 5.5, train 121..140) kept no instruction
variant; the judge's main criticism is instruction fidelity (1.5-2/5): the agent reports changes
the render does not show (slides it "edited" render byte-identical), and edits the wrong slide
when the user says "slide N" after slides moved. Prompt-only variants stayed within judge noise,
so the fix is in code: the tool replies themselves say what did not happen.

## Goals

1. A write whose render is unchanged on a slide it edited, or that changes the deck's look
   (tokens, theme, packs) while no page changes, says so in its reply, so the agent cannot
   report it as done.
2. The agent sees the current slide numbering at each turn, and again in any write reply that
   added, removed or moved slides, so "slide N" resolves against the current deck.

## Non-goals

- Static per-op analysis (a frame on a flow element, `elements` beside non-empty `blocks`): it
  would copy each Typst layout's logic into Rust. The render comparison covers these cases.
- A per-element check for mixed writes (one op visible, another ignored): revisit only if the
  replay shows such writes (approach C).
- Detecting a merge that leaves its source slide: no simple deterministic signal; separate task.
- Instruction changes.

## Anti-goals

- Flagging writes meant to be invisible (speaker notes, data without a view, knowledge files).
- A second lint path beside `LintMark` / `lint_since` / `with_warnings`.

## Approaches

- **A (chosen): extend the write lint.** `LintMark` also keeps each slide's page hash; after the
  write, slides whose model changed (notes aside) but whose page hash did not are reported, as
  is a look-only deck change that changed no page. Generic: no widget knowledge, works for user
  packs and tokens.
- B: static analysis of ops against layout semantics: precise per op, but duplicates Typst
  logic, misses tokens and user packs.
- C: A plus comparing a `set_frame` target's rendered box with the asked frame: catches mixed
  writes, at the cost of zone-coordinate mapping. Deferred.

## Design

### Unchanged render (session, `lint.rs`)

- `LintMark` gains the drawn-content hashes of each slide's pages (`Layout` pages map slide id to
  its first page; a slide owns the pages up to the next slide's, so content run onto another page
  counts; `RemoteCompiled::page_look`), the slide order, the deck's look (`theme`, `themes`, `tokens`,
  `widgets`, `layouts`: pins and a small JSON value, cloned) and the session's render count (one
  more per installed render). No render yet: no hashes, nothing reported.
- Unknown is not unchanged. Nothing is reported unless, since the mark: a new render was
  installed (a failed re-render keeps the old one, whose hashes would match); no query is
  pending (a chart waiting on its data draws a placeholder that changes later); the slide ids
  are the same, in the same order; and every slide's page hash is known and equal. A write that
  passes these left the whole render identical.
- Then each slide whose `kind` or `params` changed is reported (`notes` are invisible by
  design); when none changed and the look did, the deck is reported instead.
- Worded through Fluent in the lint lines' `document.ftl`, all shipped locales: one line
  `lint-unchanged-slides` naming the slides (number and id, at most 8, the rest counted), or
  `lint-unchanged-deck`: the render did not change, so nothing the user sees changed; do not
  report it as done; check that the layout or widget reads what was set (a frame in a flow slot,
  a param a mode ignores, a token no slide uses).

### Drawn-content hash (render, render worker)

`Compiled::page_hash` (Typst's `hash128` of the page) also hashes source spans and introspection
tags: a token no slide reads, or any edit earlier in the generated source, changes every later
page's hash. `Compiled::page_look` hashes only what the page draws: the page fill, and for each
frame item its position plus group transform and clip, text font, size, paints and glyphs
(id, advances, offsets), shape geometry and paints, image and size, each group's item count, and
a link's URL and size (a click opens it; an in-document target only by its size, its location
moving with the source); tags are skipped. The worker sends every page's (`Compiled::page_looks`,
`CompiledHeader::page_looks`, protocol bumped); `RemoteCompiled::page_look` reads it, refusing a
header whose hashes are not one per page, each 32 hexadecimal digits (`Frame`). The SVG cache keeps keying on `page_hash`.

### Slide numbering

- `numbering(deck)`: `["1 \"s-a\"", "2 \"s-b\"", …]` in deck order, ids quoted like the
  context's other deck strings (`bounds::quoted`: escapes, `<` encoded, never clipped short
  enough to break an id); at most 60 within 4096 bytes (hostile ids escape long), then a literal
  `… +N` (data, not prose: no Fluent key).
- Context block (`agent_context`): one `slides:` line, the entries joined by ` · `, in deck,
  help and history modes (the deck the agent edits there); absent in pack and theme modes.
- Write replies: when the slide id sequence differs from the mark's (also before any render), a
  `slides` field with `numbering`.

### Reply shape (`lint_reply`)

`Session::write_check` (replacing `lint_lines_since`) returns a `WriteCheck`: the unchanged line
(at most one), the lint warnings and the numbering when the order changed. `with_warnings`
puts `unchanged` in its own field (never cut by `MAX_WARNINGS`, already bounded), then
`warnings`, then `slides`; the reply is `untrusted` when any is present. All call sites
(`change_told`, `change_packs`, undo/redo, `pack_update`) get it.

## Validation

- TDD: session tests (unchanged slide, notes-only edit not flagged, token change with no page
  change, slide moved: numbering present), MCP reply shape test, context block test, a
  non-English locale test on the keys.
- Replay 121..140 before and after (about $7 each with the judge), `replay compare`; watch
  instruction fidelity on 124, 125, 136, 137, 139 and count `unchanged` fields in transcripts.

## Left to the builder

Exact Fluent wording; module placement within `lint.rs` (or a sibling module if it passes 500
lines).

## Deferred

- Params meant to be invisible (bindings, metadata) count as model changes: a write touching only
  them is reported unchanged. The replay measures how often; narrow it only if it shows.
- The `slides:` context line costs up to 60 ids per turn; the replay's token use measures it.
