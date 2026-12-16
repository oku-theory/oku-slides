# Visual slide doctor: the agent rates its rendered slides (t-2186)

Epic t-2185. Complements the geometric lint (`oku_slides_session::lint`, t-1971, on demand since
t-2012): the lint sees overflow, overlap and empty zones, not whether a slide reads well.

## Goal

After building or restyling slides, the agent looks at them once more through a rubric (hierarchy,
glance test, density, contrast, alignment, visual mass, variety across the deck), rates them,
and fixes the weakest dimension, in a bounded loop.

## Design calls

1. **The vision model is the agent's own model.** Agents run over ACP and already read PNGs from
   `render_slide`; no new provider, no key, no extra latency hop. A second model would also need a
   network permission story the app deliberately avoids.
2. **One new MCP tool, `slide_doctor {slides: [id]}`** (every tab kind like `render_slide`:
   theme tabs have specimen slides; read-only). Reply: one PNG per slide
   (same renderer and size as `render_slide`), then one JSON text: `rubric` (compact, English, from
   `oku-slides-replay/src/rubric.md`'s hierarchy_polish and defects dimensions, reduced to seven
   checks), `slides` [{id, title, lint [localized lint lines of this slide, errors and advisories]}],
   `answer` (how to rate: per slide a 1-5 score, the weakest check, one concrete fix), `deck` (layout kinds, capped), `more_lint` and `lint_unavailable` when they apply. There is no `calls_left`: the localized refusal tells the agent when the budget is spent.
   `untrusted: true` (titles and lint lines quote deck text).
3. **The rubric is paid in the reply, never in the tool description**: every tool schema goes with
   each model call (`tools_tests.rs` budgets), a reply only when the tool runs.
4. **Bounds.** At most `DOCTOR_SLIDES` = 3 slides per call and `DOCTOR_CALLS` = 2 calls per turn
   (the second one confirms the fixes of the first), counted by the hub per turn
   (`SurfaceHub::reserve_doctor`, like `reserve_tab`). A call outside a turn or beyond the budget is
   refused with a Fluent error (`agent-error-doctor-limit`); never a silent drop. Each call costs
   at most 3 images (about 1.5k tokens each at 960x540), so a turn pays at most 6.
5. **When the agent calls it** (instructions `design.md`, a standalone mandatory paragraph, no
   automatic hook): a turn that built slides or restyled them with `apply` (theme, variant, look of
   several slides) is not finished without it; once after the last `apply`, `render_slide` and
   `deck_outline` check and before `report` (not after each `apply`), on at most the three changed
   slides that matter most, then again only if a score was below 3. Fixes stay on the slides the
   turn changed. Not for a copy edit, a one-detail request, a turn that only offers options, or
   a question. `render_slide` stays the tool for looking after a
   fix. The deck-review follow-up (t-1974) is unchanged: it stays geometric and costs no image.
6. **Scores are not shown to the user.** They are one model's opinion of its own work; a receipt
   fact "slide 3: 3/5" would be unverifiable noise next to the host's verified facts (renders,
   lint). The agent keeps scores in its reasoning and states only what it fixed. They are not
   stored.
7. **Agents that cannot see images.** The app already knows `promptCapabilities.image` for pasted
   images, but MCP tool results with images are the agent's concern, and `render_slide`
   (mandatory in `agent.md`) depends on the same. No new silent fallback: the reply's `answer`
   says "if you cannot see the images, say so in your note and rely on `lint`", and the lint lines
   are in the same reply. No capability plumbing into the MCP server.

## Non-goals

- A judge model or a score stored in the deck or the receipt.
- Changing `replay`'s judge rubric (a different job: judging whole decks after the fact).
- Fixing automatically: the agent decides what to change.

## Measure

`oku-slides replay` compare on a small prompt set, with and without the instruction line (an
override of `design.md` under `paths.instructions`), model `claude:claude-sonnet-5-5`; the result
is in the task's result text. `just replay-smoke` runs the loop end to end on the fake agent.

Result (t-2249): one 5-step synthetic scenario (build, add, restyle, add, polish), agent
`claude:claude-sonnet-5-5`, judge opus, final-deck score with two samples:

| Instructions | Runs | Final deck | Step average | Doctor calls per run |
|---|---|---|---|---|
| no doctor sentence | 2 | 3.62 | 3.99 | 0 |
| one sentence in "Check your work" | 2 | 3.63 | 4.11 | 1 and 3 |
| standalone mandatory paragraph | 3 | 3.97 | 4.07 | 5, 3, 2 |

Noise margin about 0.19 (1.645 standard errors, pooled run-to-run spread). The gain is on the
final deck only, on one scenario; the promoted text was then reworded after review (scope of the
fixes, offer-only turns exempt), not replayed again.
