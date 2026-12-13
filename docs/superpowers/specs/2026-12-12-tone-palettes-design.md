# Tone palettes: readable chrome and widgets on painted slides (t-2142)

## Intent

An Essentiel `content` or `chapter` slide painted `dark` or `accent` repaints its page,
text, kicker, header, footer, list markers and links. Everything else keeps the colours of
a light page, so on some themes it disappears or blends in. Users pick a painted slide to
make it stand out, so the slide's own marks have to stay visible on it, on every built-in
theme and on themes written later.

Measured on main (WCAG contrast):

| Problem | Theme | Contrast |
|---|---|---|
| Kicker on a dark slide | neutre | 2.76:1 |
| Title rule on an accent slide | pro (only theme with a rule) | 1:1 |
| Callout `accent` on an accent slide | all | 1:1 |
| Chart panel, bar track (`surface`) on an accent slide | pro | 1.72:1 |
| Compare row rules (`rule`) on an accent slide | pro | 1.72:1 |
| Bar fill (`accent`) over its `surface` track, any slide | pro | 1.72:1 |

## Goals

- Each tone (`dark`, `accent`) is a palette in the token JSON: `bg`, `ink`, `muted`,
  `accent`, `on-accent`, `rule`. A theme overrides any of them under
  `component.essentiel.tone.<tone>`.
- **Page and panels.** On a painted slide, what is drawn straight on the page takes the
  tone's colours: Essentiel's chrome (title, kicker, title rule, header, footer) and the
  marks widgets draw on the page (callout band, compare rules, stat and device marks).
  What a widget draws inside its own light panel (card, table, chart, bar track, process,
  flow and before-after panels) keeps the deck's normal colours, as the Essentiel guide
  already says ("Cards, tables and charts keep light surfaces on a painted slide").
- Every built-in theme (neutre, papier, pro) meets the contrast targets below on both
  tones and inside panels, checked by a test that reads the token JSON.
- The pro bar fill reads on its track on every slide.
- The painted-slide regression test catches a widget mark drawn in the chrome's accent
  colour (the ticket's "subtracting chrome by colour hides accent marks").

## Non-goals

- No change to the `default` tone: a light slide stays pixel-identical.
- No new tone, no per-slide colour param, no dark panels.
- No change to host-drawn charts: their palette stays per deck, on their light panel.
- `page-tone()` and `page-ink()` stay; older base versions embedded in decks call them.
  Replacing the `oku-slides-page-tone` state is a separate ticket.

## Anti-goals

- A palette computed in Typst from the page colour (mixing, opacity): the theme author
  loses control and the JSON stops being the single source.
- A per-widget `if painted` choice of each colour: that is how these gaps appeared.
- A new `state` read during layout (t-2090).

## Contrast targets

Text on what it sits on: 4.5:1. A mark that carries meaning (title rule, callout band, row
rule, bar fill) against what it sits on: 3:1. A light panel against the page: no minimum
(WCAG 1.4.11 does not cover container edges), but every pair inside it must hold.

| Where | Pair | Target |
|---|---|---|
| Tone | `ink`, `muted`, `accent` (kicker, links) on `bg` | 4.5 |
| Tone | `on-accent` on `accent` (callout band text) | 4.5 |
| Tone | `accent` on `bg` as a mark (title rule, callout band) | 3 |
| Tone | `rule` on `bg` | 3 |
| Panel (global) | `ink` on `surface` | 4.5 |
| Panel (global) | bar fill on its track | 3 |

## Approaches considered

- **A. Each tone remaps the palette for what sits on the page (chosen), panels keep the
  deck's colours.** One rule covers every widget, theme authors control each pair, and
  the existing light-panel decision stands. Cost: widgets ask one core helper for the colours
  of what they draw on the page.
- A'. Dark panels too: every colour on the slide follows the tone. Rejected: host-drawn
  charts would need a per-slide theme, every component colour naming a theme colour
  (pro card `bg: "white"`) would need a per-tone override, and it reverses the
  light-panel decision.
- B. A few per-tone tokens read by each widget on a painted page. Every future widget
  must remember the check.
- C. Colours derived from the page fill. Violates the single-source rule.

## Design

- **Tokens.** `packs/essentiel/layouts.json` declares the six keys for both tones, each
  default naming a global token, so neutre gets a valid palette with no override.
  Proposed defaults (builder may adjust values that fail the test):
  - `dark`: bg `ink`, ink `bg`, muted `rule`, accent `accent-on-dark`, on-accent `ink`,
    rule `rule`.
  - `accent`: bg `accent`, ink `on-accent`, muted `on-accent`, accent `bg`, on-accent
    `accent`, rule `on-accent`.
  - `default-tokens.json` gains the global `accent-on-dark` (neutre value about `#8fb0ec`,
    7.8:1 on `#1d1c1a`), which pro already defines.
- **Theme overrides.** pro `tone.accent`: accent `surface-dark` (`#00154e`, 7.95:1 on
  `#00bef4`), on-accent `white`, rule `on-accent`. papier `tone.accent`: accent
  `accent-soft` (4.77:1), on-accent `ink`. Builder sets the remaining keys to meet the
  test.
- **Carrying the palette.** `slide()` and `chapter()` build the page tokens (a copy of
  `t` whose `color` entries `bg`, `ink`, `ink-muted`, `accent`, `on-accent`, `rule` take
  the tone's values) and pass them down the style chain, like `filled` (core.typ). A core
  helper returns them in a context (the deck tokens on a light page). Essentiel's chrome
  draws with them.
- **Page marks and panels.** An element's `ctx.tokens` stays the deck's tokens, so panels
  keep their colours with no change and older base versions embedded in decks render as
  before. A base widget asks the core helper for the colour of each mark it draws on the
  page (callout band and text, compare row rules, the marks `page-ink()` covers today).
  The callout keeps each of its three tones readable on a painted page; on a light page
  it is unchanged.
- **Bar fill.** Base declares a component token for the bar fill (default `accent`);
  pro sets it to `accent-text` (`#0072b0`, 4.1:1 on `#e1e5ea`).
- **Tests.**
  - A Rust test computes every pair in the table for each built-in theme, both tones and
    the panel pairs, from the JSON, with the existing `luminance`/`contrast` helpers
    moved where both tests can use them.
  - `issue_2043_new_widgets_on_painted_slides.rs` gains a case where a widget mark has
    the chrome's accent colour and must still be counted, and checks the callout, title
    rule and compare row rules.
  - A light slide renders identically before and after (existing snapshot tests).
- **Versions and guides.** Append the new essentiel, base and theme versions; add the
  previous base as a fixture per the base lineage rule. Update the Essentiel guides'
  `tone` lines within their length budgets.

## Accepted limits

- User themes without `tone` overrides change on painted slides: they get the new defaults.
  That is the fix, not a regression.
- A deck on an older base with the new Essentiel keeps today's callout and compare colours
  on painted slides: old widgets never read the page tokens.
- A user theme with a very pale `accent` can fail the `accent` tone's targets. The guide
  says so; there is no computed fallback (anti-goal).
- A painted slide whose content overflows onto a second page is not covered.
- Themes without `accent-on-dark` show the default light blue for the `dark` tone's accent
  marks; the edit guide tells authors to set it.

## Left to the builder

- Exact hex values for the theme overrides not listed, within the targets.
- The callout's colours per tone on a painted page, within the targets.
- The style-chain carrier (a field of the existing `ref.supplement` record or another
  unused one) and the name of the core helper that reads it.
- Whether `default-tokens.json` itself is versioned and needs a line.
