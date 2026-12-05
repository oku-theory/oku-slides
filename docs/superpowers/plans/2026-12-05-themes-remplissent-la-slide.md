# Themes fill the slide by default (t-1970)

Goal: content no longer sits in the top third of an `essentiel/content` slide. Card grids
and columns stretch to the body height, short content is balanced vertically, and the
title keeps a token-driven gap above the body. Engine only (typst/oku-slides), no prompt.

## Design

- One new essentiel token, `body.align` (`top` or `middle`, default `middle`): where a
  body shorter than its zone sits. `top` gives back the old look.
- Core (`typst/oku-slides/src/core.typ`) holds the layout helpers; it stays free of widgets:
  - a state set by `filled(al, body)` and read by `body-fill()` (cleared by
    `clear-body-fill()`): none outside a region of fixed height, else how to align short
    content in it (`top` or `horizon`);
  - `sit(al, body)`: centers with fractional space (`stack(1fr, body, 1fr)`), not `align`,
    which nested content inherits (a free text frame would center its text);
  - `stretched-grid(cols, gap, al, bodies)`: when every row fits an equal share of the
    height, rows take `1fr` and each cell is `filled`; else the grid keeps its height and
    is `sit` in the region, so a full slide never overflows.
- `data.typ` measures an element's box at the region height when `body-fill()` is set,
  so a stretched card's box (and the editor's handles) cover the whole cell.
- `_layout` in essentiel:
  - `columns` and `split`: `stretched-grid`, content aligned by `body.align`.
  - `default`: with no growing block, the stack is `sit` by `body.align`; a growing
    block is `filled` for its share. `center` and `quote` keep their own centering.
- base/card: in a filled region it fills the height and sits its content by the state.
- base/stack: declares `grow: true`; reads and clears the state, then its columns or grid
  go through `stretched-grid`, its rows mode is `sit` as a whole.
- Title gap: `title.gap` stays the token; a regression test checks that a key figure
  starts at least `space.lg` below the title; a free element stays at its frame whatever `body.align`.

## Steps (sub-tasks)

1. t-1988 Fill step 1: essentiel body.align token and stretched columns/split, balanced default body.
2. t-1989 Fill step 2: base card fills a stretched cell, stack grows and stretches its grid.
3. t-1990 Fill step 3: guides, pack versions, golden snapshot, regression tests, before/after PNGs.
   Guides are the base and essentiel use/edit texts; the golden snapshot is re-recorded for the
   intended change (each changed page checked by eye); regressions cover no overflow of a full
   slide, stretched cards, a balanced body and the title gap; the PNGs stay outside the repo.

## Deviation to surface

The golden render test is pixel-locked "never re-record". This task changes the default
look on purpose, so its pages that hold short content change; the snapshot is
re-recorded once, after checking each changed page by eye, and the change is named in
the commit.
