# Tone Palettes Implementation Plan (t-2142)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Essentiel's chrome and the base widgets' page marks stay readable on slides painted `dark` or `accent`, for every built-in theme.

**Architecture:** Each tone is a six-colour palette in Essentiel's manifest tokens (themes override it). `slide()`/`chapter()` put the toned tokens on the style chain; a core helper `page-tokens(t)` returns them. Essentiel's chrome and base widgets' on-page marks draw with them; element `ctx.tokens` and panels keep the deck's tokens.

**Tech Stack:** Typst (typst/oku-slides), Rust regression tests (crates/oku-slides-render: speculoos, rstest, insta — all already dev-deps).

**Spec:** docs/superpowers/specs/2026-12-12-tone-palettes-design.md

## Global Constraints

- Tone keys, both tones: `bg`, `ink`, `muted`, `accent`, `on-accent`, `rule`. In the page tokens they replace the global `color` entries `bg`, `ink`, `ink-muted` (from `muted`), `accent`, `on-accent`, `rule`.
- **Resolution order:** resolve all six tone values against the unmodified deck tokens `t` first, then build the copy. Never resolve against a partly replaced copy (the defaults swap `bg`/`ink` and `bg`/`accent`).
- Essentiel defaults: `dark` bg `ink`, ink `bg`, muted `rule`, accent `accent-on-dark`, on-accent `ink`, rule `rule`; `accent` bg `accent`, ink `on-accent`, muted `on-accent`, accent `bg`, on-accent `accent`, rule `on-accent`.
- `default-tokens.json` gains `accent-on-dark` = `#8fb0ec`. It is not versioned itself; the Essentiel and theme versions carry the change.
- pro `tone.accent`: accent `surface-dark`, on-accent `white`, rule `on-accent`. pro `tone.dark`: on-accent `surface-dark` (default `ink` gives 4.33:1 on `#00bef4`). papier `tone.accent`: accent `accent-soft`, on-accent `ink`. Other overrides only where the palette test fails; record each in the report.
- Targets: text 4.5:1, marks 3:1 (table in the spec). Panel fill vs page: no minimum.
- A `default`-tone slide keeps every colour it draws, except pro's bar fill (Task 2, intended). Element `ctx.tokens` stays the deck's tokens; `page-tone()`, `page-ink()`, `set-page-tone` keep signatures and results.
- No new `state`; the carrier rides the `ref.supplement` record like `filled` (typst/oku-slides/AGENTS.md, t-2090). `_no-fill` gains `page-tokens: none`.
- Only `stack` lays out child elements, and it draws no panel, so a page mark never sits inside a light panel: no carrier reset is needed.
- Versions: one new line each in `packs/essentiel/versions.txt`, `packs/base/versions.txt`, `themes/versions.txt` per changed theme (neutre, papier, pro), with `parent` updated. A file edited by both tasks gets one version: Task 2 replaces the hash Task 1 appended (pro), never appends a second line.
- Base lineage: fixture `fixtures/packs/base-308b6f9b` (copy of main's current base, the last line of `packs/base/versions.txt`) with README; previous fixture README says "the one before"; `#[case("base-308b6f9b")]` after `base-edcbe48f` in `crates/oku-slides-session/src/library_tests.rs:568`; `fixture_pack("packs/base-edcbe48f")` in `guides_builtin_tests.rs:135` and `deck_packs_updates_tests.rs:77` moves to `base-308b6f9b`; `builtin_pack_shipped_versions_counts_each_line` Base 20 → 21 (`crates/oku-slides-render/src/builtin_packs_tests.rs:229`). The widget-file count (18) does not change.
- Guide budgets (5500 chars): base `edit` 5434, `use` 5078 — base guides must not grow. Measure Essentiel, pro, papier, neutre guides before and after; none may pass 5500.
- Rust tests: speculoos with `asserting(&format!(...))`; matrix tests collect every failing pair into a `Vec<String>` and assert it is empty; comments in English (translate the French header of `tests/regressions/main.rs` since it is edited).
- Commits cite t-2142; no dead code (delete helpers a change supersedes).

## Review Focus

1. A theme with no `tone` overrides gets a palette meeting the targets → neutre in every matrix test.
2. A deck-level `accent`/`ink` override flows into the palette → `deck_token_override_flows_into_the_palette` (Task 1).
3. A painted slide without title/kicker, and a painted chapter, render with the palette → `painted_slide_without_title_renders`, `painted_chapter_uses_the_palette` (Task 1).
4. A deck on the previous base with the new Essentiel renders a painted slide → `old_base_renders_a_painted_slide` (Task 2).
5. All three callout tones on both painted tones → `callout_band_reads_on_the_page` (Task 2).

Accepted limits (spec): an older base on a new Essentiel keeps today's callout colours; a user theme with a very pale accent can fail the accent tone (guide says so, no fallback); painted slides that overflow to a second page are not covered.

---

### Task 1: Tone palettes, page tokens carrier, Essentiel chrome

**Files:**
- Modify: `typst/oku-slides/src/default-tokens.json` (`accent-on-dark`), `src/core.typ` (`_no-fill`, `with-page-tokens`, `page-tokens`), `lib.typ` (export), `packs/essentiel/layouts.json` (six keys × two tones, `edit` and `use` guide tone lines, parent), `packs/essentiel/layouts/_commun.typ` (`_tone`, `slide`, `chapter`), `themes/pro.json`, `themes/papier.json` (overrides, guide lines naming tone keys, parents), `themes/neutre.json` (`use` guide: standard colours list gains `accent-on-dark`, parent), the pro README line calling `accent-on-dark` pro-only, the three `versions.txt`.
- Rust: `crates/oku-slides-render/tests/common/mod.rs` (helpers below), create `tests/regressions/issue_2142_tone_palettes.rs` (declared in sorted order in `tests/regressions/main.rs`), `issue_2043_new_widgets_on_painted_slides.rs` (use the common helpers; delete `luminance`, `contrast`, `page_colors` and any `hex` copy left unused).

**Interfaces:**
- Typst core, exported from lib.typ:
  - `with-page-tokens(tokens, body)`: `body` with `tokens` in field `page-tokens` of the `ref.supplement` record (`(..s, page-tokens: tokens)`).
  - `page-tokens(t)`: call in a context; the carried tokens, else `t` (light page — intended, documented in the comment).
- Essentiel: `_tone(ctx, t, tone)` → `none` for `default`, else `(bg, ink, muted, accent, on-accent, rule, tokens)` with `tokens` = `t` whose six `color` entries hold the resolved colours.
- Rust `tests/common/mod.rs`:
  - `pub fn luminance(hex: &str) -> f64`, `pub fn contrast(a: &str, b: &str) -> f64` (moved).
  - `pub struct Palette { pub bg: String, pub ink: String, pub muted: String, pub accent: String, pub on_accent: String, pub rule: String }` (lowercase `#rrggbb`).
  - `pub fn tone_palette(theme: &str, tone: &str, deck: Option<&serde_json::Value>) -> Palette`: theme override, else Essentiel default, each resolved against the theme's (plus deck) global colours in the order above; panics naming theme, tone and key when one is missing.

- [ ] **Step 1: Write the failing tests** in `issue_2142_tone_palettes.rs`, plus `contrast_of_black_on_white_is_21` in common's test use:
  - `tone_palette_meets_the_targets(#[values("neutre","papier","pro")] theme, #[values("dark","accent")] tone)`: ink, muted, accent on bg ≥ 4.5; on-accent on accent ≥ 4.5; rule on bg ≥ 3.0.
  - `panel_pairs_meet_the_targets(theme)`: global ink on surface ≥ 4.5.
  - `rendered_chrome_matches_the_palette(theme, tone)`: render a painted content slide with title, kicker, header and footer (the 2043 `painted` pattern); assert page rect fill = `bg`, title fill = `ink`, kicker fill = `accent`, header/footer fill = `muted`, and for pro the title rule = `accent`. This ties `tone_palette` to Typst.
  - `deck_token_override_flows_into_the_palette(tone)`: neutre with deck `color.accent = "#7a1f5c"`, `color.ink = "#202a44"`; assert the rendered fills equal `tone_palette(…, Some(deck))` and differ from the undecked palette.
  - `painted_slide_without_title_renders(theme, tone)`: no title, no kicker, a bullet list; renders, page bg = palette `bg`, list text = palette `ink`.
  - `painted_chapter_uses_the_palette(theme, tone)`: chapter slide; title fill = `ink`, number fill = `accent`, page = `bg`.
  - `light_slide_colours_are_unchanged(theme)`: a `default` content slide with title, kicker, callout (each tone), stat, bar, compare, device; insta `assert_snapshot!` of the ordered list of fills and strokes (not the SVG). Generate the snapshot **now, before any Typst edit** (`tests/regressions/snapshots/`), commit it with the test; later steps never re-accept it except the reviewed pro bar line in Task 2.
- [ ] **Step 2: Run** `timeout 3600 cargo nextest run -p oku-slides-render --test regressions issue_2142` (outside the sandbox). Expected FAIL: neutre dark accent 2.76, pro dark on-accent 4.33, pro accent rule 1.0, rendered-chrome mismatches; `light_slide_colours_are_unchanged` PASS.
- [ ] **Step 3: Implement** tokens, carrier, export; `_tone` per the resolution order; `slide()`/`chapter()` wrap the page body in `with-page-tokens(tn.tokens, …)` and draw title, kicker, title rule, markers, links and chapter colours from `tn`; header/footer keep the `chrome-with(muted: tn.muted)` route; keep `set-page-tone(tn.bg)` and the `text.fill` the page sets (so `page-ink()` stays the tone's ink for stat, device, flow, bar).
- [ ] **Step 4: Run** the 2142, 2043 and 1951 files: PASS.
- [ ] **Step 5: Versions and guides** per Global Constraints (hash: the Python replica of `PackFiles::canonical()` used in t-2143, theme hash as `theme_tests.rs` computes it). Run `timeout 3600 cargo nextest run -p oku-slides-render -p oku-slides-session`: PASS (deadlock-10s timeouts in `workspace::deck_packs*` are load; rerun those alone).
- [ ] **Step 6: Commit** `feat(essentiel): tone palettes for painted slides, page tokens on the style chain (t-2142)`; body says user themes without tone overrides change on painted slides by design.

### Task 2: Base widgets draw page marks with the page tokens

**Files:**
- Modify: `typst/oku-slides/packs/base/widgets/callout.typ`, `compare.typ`, `bar.typ`, `packs/base/widgets.json` (`component.base.bar.fill`, parent, no guide growth), `themes/pro.json` (`component.base.bar.fill: "accent-text"`, replacing Task 1's pro hash), base version and lineage per Global Constraints.
- Test: `issue_2043_new_widgets_on_painted_slides.rs`, `issue_2142_tone_palettes.rs`, a session test for the old base.

**Interfaces:**
- Consumes: `page-tokens(t)`, `tone_palette`, `contrast`, `Palette` (Task 1).
- Produces: base component token `component.base.bar.fill` (default `"accent"`, control `color`).

Callout colours (P = `page-tokens(t)`; painted = `page-tone() != none`):

| Callout tone | Band | Text and icon | Left rule |
|---|---|---|---|
| accent | P.accent | P.on-accent | — |
| dark | P.ink | painted: P.bg; light: `surface` | — |
| soft | `surface` (light panel) | deck `ink` | deck `accent` |

On a light page P = `t`, so every colour equals today's.

- [ ] **Step 1: Write the failing tests:**
  - 2043 `callout_band_reads_on_the_page(theme, tone, #[values("accent","dark","soft")] callout)`: the band (largest rect after the page rect) and text fills equal the table's colours from `tone_palette`; accent/dark: band vs page bg ≥ 3.0, text vs band ≥ 4.5; soft: text vs `surface` ≥ 4.5.
  - 2043 `compare_row_rules_read_on_the_page(theme, tone)`: compare's row-rule strokes equal palette `rule` and are ≥ 3.0 on bg.
  - 2043 `a_mark_in_the_chrome_accent_still_counts`: pro accent slide with title and an accent callout; assert the band fill equals the title-rule fill and the count of that fill in `drawn` rises by ≥ 1 over the slide without the callout.
  - 2142 `bar_fill_reads_on_its_track(theme)`: the rendered bar fill equals the `component.base.bar.fill` colour (pro `accent-text`, others `accent`) and is ≥ 3.0 on `surface`, value and progress modes.
  - session `old_base_renders_a_painted_slide` (next to `deck_packs_updates_tests.rs`): a deck pinned to `base-308b6f9b` with an accent callout on an accent Essentiel slide renders without error.
- [ ] **Step 2: Run** the files; expected FAIL on callout accent/dark, compare rules on pro accent (1.72), pro bar (1.72).
- [ ] **Step 3: Implement** the callout table, compare row rules from P.rule, bar fill from the token. Panels and `ctx.tokens` unchanged.
- [ ] **Step 4: Run** the files: PASS. `light_slide_colours_are_unchanged`: only pro's bar line changes; accept that one line after checking it is `accent-text`.
- [ ] **Step 5: Versions** per Global Constraints. Run `timeout 3600 just test` in the background: PASS (load timeouts as above).
- [ ] **Step 6: Commit** `fix(base): callout, compare rules and bar fill read on painted slides (t-2142)`.
