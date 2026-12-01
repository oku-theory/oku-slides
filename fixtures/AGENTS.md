# fixtures — agent rules

## Pitfalls

- Never let fixtures/*.json gain CRLF line endings; tests compare them byte for byte. (t-218)

## Testing

- Never regenerate fixtures/compat; a replica or sources format bump adds a fixture made by the release that writes it, and a format may get another fixture when a test needs another shape. (plan:2026-11-29-deck-format-compat, t-1875)
- Never hand-edit fixtures/markdown-corpus.json; fix crates/oku-slides-core/src/rich_markdown/write.rs or markdown.ts with a targeted test instead. (plan:2026-09-27-markdown-lezer)
- Keep fixtures/widgets/builtin-registry.json equal to the live registry of the base and essentiel packs; a render test enforces it. (plan:2026-10-18-packs-lot2-base)
- Write import fixtures as hand-written unzipped OOXML that tests zip on the fly, and snapshot SourceDeck and ImportPlan. (spec:2026-10-09-import-pptx-design)
- Keep third-party decks only in fixtures/import/corpus, unchanged, in LFS, with source, licence and sha256 in its README; use them to calibrate, never to snapshot. (t-909)
- Treat fixtures/ui/layout-bounds.json as the reference for set_interface's static bounds; the Rust (app_tools.rs) and TS (columns.ts) constants are tested against it. (plan:2026-11-01-lot-m-hands-free, t-1001)
- Keep the list test widget's Typst source only in fixtures/widgets/frise-test.typ and reuse the shared helpers. (plan:2026-10-04-suivis-listes, t-532)
- Keep fixtures/replay/ to hand-made scenarios (smoke, fakes only) and the question surfaces the session builds (surfaces/) with tiny images; real scenarios and their runs live in git-ignored data/, never here. (t-1898, t-1909)
