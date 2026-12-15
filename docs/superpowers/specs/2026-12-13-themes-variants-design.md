# Two themes and layout variants (t-2187)

Goal: decks stop looking alike. Add two built-in themes and per-layout composition variants, and teach the agent to vary them.

## Decisions

- **Editorial** (`editorial`): cream paper (`bg` #f5efe3), near-black ink, one oxblood accent, Playfair Display bold for display and titles, Newsreader (already bundled) for body. Big type (display 136, title 76), ink rules above titles, ruled capital header and footer, square corners, ink-edged cards and tables, near-black chapter and end slides.
- **Nocturne** (`nocturne`): near-black page, ivory text, one gold accent, Inter Light (already bundled) at wide tracking. The page is dark by itself (`app.scheme` dark); `tone.dark` is a deeper black (`surface-deep`), `tone.accent` is the gold page with near-black text.
- Font: Playfair Display (SIL OFL) is the only new font, five static instances (400, 700, 900, 400 italic, 700 italic) in `assets/fonts` as Git LFS pointers, with its license text; the font README lists it. No other font is added: fewer binaries to ship, and Inter and Newsreader already cover the other roles.
- Both themes carry `edit` and `use` guides, extend nothing, have constant ids and are registered like pro: `theme.rs` constants and `include_str!`, the render world's `LIBRARY_DATA`, and a first digest line in `themes/versions.txt` (no `parent`). They are listed after neutre, so the existing order and the default theme do not change.
- **Variants**: a `variant` choice on `essentiel/title` (`default`, `centered`, `top`), `essentiel/chapter` (`default`, `centered`, `side`) and `essentiel/content` (`default`, `centered`, `sidebar`). It is independent of `tone` and `layout`. `default` renders exactly as before (golden render unchanged). Variants are composition only and read the same tokens, so every theme gets them.
- Agent: the essentiel use guide gets a Variants section and `design.md` a Variety paragraph: keep `default` for most slides, vary on purpose, pick the theme before the layouts. Essentiel gets a new digest in `versions.txt`.
- No new theme token, so no Fluent key is added; layout param labels are not localized.

## Verification

Theme and guide tests cover both themes (ids, order, namespaces, versions, guides). Regression tests render each variant and check it differs from `default` and keeps contrast. A witness deck with every base widget and essentiel layout is rendered in each theme and the PNGs are viewed.
