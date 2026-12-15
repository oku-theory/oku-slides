# Images beyond icons: plan (t-2188)

Spec: `docs/superpowers/specs/2026-12-13-images-beyond-icons-design.md`.

1. Typst framing: `crop-image`, `focus_x`, `focus_y`, `zoom`, `mask`, `credit` on `base/image`; host loader.
2. Illustrations: eleven SVGs in `_commun.typ`, `illustration` param, core catalog and parity test.
3. Recolor: `tints.rs` in the render crate, `recolor` param, `/tints/` files, theme colors.
4. Pack housekeeping: version line, registry fixtures, snapshots, guides, README examples.
5. Photo bank: Openverse client behind a trait, `photo_search`, `photo_use`, `illustrations` tools, consent, Fluent errors.
6. Agent prompts and docs, ARCHITECTURE.md files.
7. Render examples and look at them; `just ci`; review; land.
