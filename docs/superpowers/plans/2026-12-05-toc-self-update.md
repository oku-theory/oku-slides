# Agent instructions: the contents slide updates itself (t-1973)

The `essentiel/toc` layout derives its entries and page numbers from the chapter dividers at
render time. `design.md` still told the agent to "keep the table of contents slide in step",
asking for manual upkeep that only costs tokens and edits. The replay judge's drift flags came
from its partial view of changed slides; the judge is out of scope (user decision).

## Step (single)

1. RED: a test in `crates/oku-slides-agent/src/instructions_tests.rs` asserting the deck design
   text says the contents slide updates itself and no longer asks to keep it in step.
2. GREEN: reword `crates/oku-slides-agent/src/instructions/design.md` line 36.
3. Check no other instruction file (agent instructions, pack guides) asks to maintain it.
