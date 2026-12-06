# oku-slides-router

The turn router: a small local LLM (Qwen3-0.6B, `Q4_K_M`, run with candle) that tells the turns a fast agent can take from those
that need the full one. Spec: `docs/superpowers/specs/2026-12-05-turn-router-design.md`. The agent crate asks it for a route before
each turn when `[agent] simple` and `complex` differ; the replay CLI waits for it.

## Modules

- `router`: `Router`, cheap to clone, clones share one model. One thread (`oku-router`) owns the model, a channel feeds it, a
  `State` (`Idle`, `Loading`, `Ready`, `Failed`) is watched. `start(models_dir, settings, storage)` builds nothing yet; `warm`
  (first call only) downloads the pinned files if missing, loads the model and runs one throw-away prefill, in the background;
  `classify(facts, template, threshold, budget)` returns a `Route`, never waiting for a download or a load; `ready()` (used by
  replay) resolves once the model is loaded (downloading it first), or fails. `Backend` is the model's seam (`logits(prompt)`);
  `with_backend` (tests) builds a router over a loaded one. `APP_BUDGET` (1 s): the app's budget per classification.
- `decide`: `Role` (`simple`, `complex`), `Route { role, reason }`, `RouteReason` (`Decided { p_simple }`, `Rule(HardRule)`,
  `Fallback(Fallback)`), `Fallback` (`not_ready`, `too_slow`, `failed`), `decide`: softmax of the logits of " simple" and "
  complex"; simple only when `p_simple` is strictly above the threshold.
- `facts`: `TurnFacts` (text, attachments, slide count, first turn, Tune, deck tab); `hard_rule` (checked in the order not-deck,
  first, tune, attachment, over `LONG_CHARS` = 1,500 characters; each sends the turn to complex, no model run); `prompt` (the
  template, the facts in a fixed English layout, the text).
- `arch`: `Loaded`, Qwen3 GGUF and its tokenizer on a device (Metal on macOS when it opens, else CPU); `chat_prompt` wraps the
  prompt in Qwen3's chat template (empty think block), ending on the answer prefix; `next_token_logits`: one prefill, last position,
  no generation, KV cache cleared at each call.
- `files`: the two `PinnedFile`s (`unsloth/Qwen3-0.6B-GGUF`, `Qwen/Qwen3-0.6B`'s tokenizer; by commit, size and sha256) and their
  folder `models/router--qwen3-0.6b`. `error`: `RouterError` (opaque). `examples/bakeoff.rs`: the model bake-off and threshold fit.

## Flow

`classify` starts `warm`, then settles a route: a hard rule first (no model); else, by the state, `Idle` or `Loading` is
`Fallback(NotReady)`, `Failed` is `Fallback(Failed)`; else the prompt goes to the router thread and the answer is awaited for at
most `budget` (`Fallback(TooSlow)` past it, the late answer discarded). A forward pass that errors, a non-finite logit or a lost
thread is `Fallback(Failed)`. A failure to download or load (or a panic while doing so) puts the state in `Failed` for good: no
retry before the app restarts, every later turn a `failed` fallback. The model compares two next-token logits, so a turn costs one
prefill: 192 ms median and 267 ms at the 95th percentile on Apple silicon (task 1 bake-off: Metal, release build, 26 turns), the
first prefill after loading excepted (the warm-up pays it).

## Why this model and this threshold

Bake-off on 26 labelled turns of a real deck (threshold 0.5): Qwen3-0.6B, Gemma 3 1B and LFM2 700M all routed every turn to complex,
so none beat the all-complex baseline (accuracy 0.77); Qwen3 won on size (397 MB, 1.2 GB RSS against 2.4 GB for Gemma 3) and latency
(LFM2 needed 7.7 s at the 95th percentile). A follow-up on 38 labelled turns tuned the few-shot examples of `router.md` and the
threshold: `p_simple > 0.168` gives, held out (leave-one-out), accuracy 0.79 at complex recall 0.92, with 26 % of the turns routed
simple (all-complex baseline: 0.63). The threshold and `router.md` were tuned together: change one and the other needs a new fit.

## Dependencies

`candle-core`, `candle-transformers` (Metal on macOS), `tokenizers`, `tokio` (sync, time), `oku-slides-platform`
(feature `download`: `PinnedFile`, the pinned download, `ModelsSettings`, `Storage`). It does not depend on the agent crate: the
caller passes `router.md`'s text with each classification.
