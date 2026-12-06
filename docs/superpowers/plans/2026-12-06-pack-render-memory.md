# Pack adoption out of memory (t-2090)

`replay run --update-packs` refused the adoption of base and essentiel from t-1970 on:
the render worker passed its 2048 MiB limit. Diagnosis on a synthetic deck (stack of
cards in columns above a text): it needed six layout passes (Typst stops at five, warns
"did not converge"), and the worker kept every past render in the comemo cache.

Three causes, one fix each, one step (no sub-task):

1. Box metadata wrote `here().position()`: the layout fed its own positions back.
   The host now takes the page and position from the metadata location (`layout()`),
   the metadata keeps only the aligned text's offset `dx`.
2. The body fill (`filled`, `body-fill`) was a `state`: every element read it in
   its layout, so those layouts depended on introspection and were redone each pass.
   It now travels in the style chain (`ref.supplement`), with an element depth so only
   the element directly in the region sees it; `clear-body-fill` becomes a no-op kept
   for the pack versions that call it. Library change: applies to every pinned version.
3. The worker never evicted the memo cache: `Renderer::compile` evicts with age 1
   after each compile (the next edit of the same deck still reuses it).

Test: `tests/regressions/issue_2090_stretched_cards_converge.rs` (no unsettled
warning); golden render and t-1970 tests unchanged. The memory limit stays.
