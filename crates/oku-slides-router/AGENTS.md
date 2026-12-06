# crates/oku-slides-router — agent rules

Read `ARCHITECTURE.md` first for what this code is. This file is how to work on it.

## Invariants

- Send a turn to complex whenever the model cannot answer: not loaded, past its budget, failing, a non-finite logit, a lost thread. Never fail, stall or degrade a turn for the router. (spec:2026-12-05-turn-router-design, t-1997)
- Keep the turn's text in the process: logs carry the route and its reason, never the text; the model is local and nothing is sent out. (spec:2026-12-05-turn-router-design, t-1997)
- Never make `classify` wait for a download or a load; only `ready` waits, and only replay calls it. (spec:2026-12-05-turn-router-design, t-1997)
- Keep a load failure for the app's run: `Failed` is never left, so each later turn is a `failed` fallback and the download is not retried before a restart. (spec:2026-12-05-turn-router-design, t-1997)
- Run the model only on the router thread, and every load in `catch_unwind`, so a panic is a failure and the state never stays `Loading`. (t-1997)
- Download only the pinned files: commit, size and sha256, through `oku-slides-platform::models`. (spec:2026-12-05-turn-router-design, t-1997)
- Route to simple only when `p_simple` is strictly above the threshold; the hard rules (not a deck, first turn, Tune, attachment, over 1,500 characters) win over the model. (t-1997)
- Depend on no agent or session crate: the caller passes `router.md`'s text. (spec:2026-12-05-turn-router-design, t-1997)

## Pitfalls

- The threshold (0.168, settings `[agent] router_threshold`) was fitted with the text of `crates/oku-slides-agent/src/instructions/router.md` on Qwen3-0.6B; change the model, the template wording or the examples and fit it again with the bake-off. (t-1997)
- The two answer words are read as their first token with a leading space (" simple", " complex"); a tokenizer that gives both the same one is refused (`SameToken`). (t-1997)

## Testing

- Test the runtime against `Router::with_backend` or `with_provisioner` with a scripted `Backend`, never the real model; only the bake-off example loads it. (t-1997)
