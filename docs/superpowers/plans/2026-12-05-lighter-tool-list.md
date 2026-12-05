# Lighter tool list for the agent (t-1976)

Goal: cut the largest per-call token item the agent receives, measured on synthetic payloads.

## Measure (before)

The fake agent's `usage.json` holds scripted numbers, so we measured what the host sends on the
synthetic fixture deck (`fixtures/roadmap.json`, deck tab, through `McpCaller`):

- Tool list: 79 tools, 140,777 bytes of JSON (about 35k tokens), sent with every model call of every turn.
  `apply` 39,695 bytes, `show_variants` 36,078, then `show_params` 3,104 and the rest under 2.5 KB.
- Replies: `slide` up to 8,143 bytes (8 slides: 20,921), `widgets` 5,494, `a2ui_examples` 5,010,
  `deck_outline` 1,279; write replies are already `{ok: true}`. Instructions go on a session's first turn only.

`show_variants` repeats the whole `Op` schema (27 `$defs`, 37 KB) that `apply` already lists.

## Step

1. `Variant::ops` keeps deserializing as `Vec<Op>` (same refusals), but its schema is an array of
   objects described as "the same ops as `apply`'s `ops`". Test first: the `show_variants` schema has no
   `$defs` and stays under 2 KB; a bad op is still refused. Then measure again.

## Measure (after)

- `show_variants`: 36,078 → 922 bytes. Tool list: 140,777 → 105,573 bytes (−25%, about 8.8k fewer
  tokens on every model call; a 30-call turn reads about 260k fewer input tokens, mostly cached).

## Not in this change (follow-ups under t-1969)

- t-1995: a compact agent view of `slide` (no per-field style and font stack, no geometry the agent does not use).
- t-1996: trim `apply`'s op schema, now 39,695 of the 105,573 bytes.
