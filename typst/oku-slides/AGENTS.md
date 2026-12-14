# typst/oku-slides — agent rules

## Invariants

- Render table cell texts as plain strings, never as Typst markup or through eval. (spec:2026-10-08-widget-tableau-design, plan:2026-10-08-widget-tableau)
- Wrap every plain and rich widget param in field() so its editable box is emitted. (spec:2026-09-27-widgets-typst-design)
- Render a heading paragraph as a styled par, never a Typst heading, so it stays out of the TOC and PDF bookmarks. (plan:2026-10-30-titres-markdown)
- Restrict p.list columns to plain, rich, number, flag, choice, asset or one nested p.list level; never name one id, kind or with a slash. (spec:2026-10-04-parametre-liste-design, t-495)
- Ensure an empty field never changes layout, so export output stays identical. (spec:2026-09-28-champs-editables-design)
- Emit list items as enum.item and list.item, never one enum or list per paragraph. (t-173)
- When shipping a font for a new script, add it to script-fallback in tokens.typ and to the issue_0176 test. (t-177)
- Declare zone sizing and typography in the widget schema (grow, typography); never test a kind name in the core library. (plan:2026-10-18-packs-lot2-base)
- Append the new base version to packs/base/versions.txt whenever a file of packs/base changes; never remove a line, so decks embedding an older base stay trusted. (plan:2026-10-18-packs-lot2-base)
- Append the new essentiel version to packs/essentiel/versions.txt whenever a file of packs/essentiel changes. (plan:2026-10-19-packs-lot3-essentiel)
- Append `<namespace> <hex>` to themes/versions.txt whenever a built-in theme JSON changes, with the previous version as its parent; never remove a line. (spec:2026-10-31-agent-guides-design, t-1411)
- Write every non-empty example text of packs/base and packs/essentiel as an ftl:session-example- marker with its key in all 20 locales; the session translates only those, only for built-in ids. (plan:2026-10-23-packs-lot5-ui, t-1111)
- Keep the core library free of widgets: slide layouts live in packs/essentiel, element widgets in packs/base. (plan:2026-10-19-packs-lot3-essentiel)
- Pass layout context down the style chain, never through a state read during layout; each state read adds layout passes. (plan:2026-12-06-pack-render-memory, t-2090)
- Never write here().position() into box metadata; the host reads the page and position from the metadata location. (plan:2026-12-06-pack-render-memory, t-2090)

## Pitfalls

- Name a theme font by the family Typst reads in the shipped file (`Newsreader 16pt`, not `Newsreader`); an unknown name warns at every use. The UI maps an optical-size name to its variable face. (t-2196)
- Write a conditional set rule as set rule if cond; a set inside an if block applies to nothing. (t-841)
- Change the example widget fixtures and the Typst README code blocks together; a test compares them verbatim. (plan:2026-10-02-creation-widgets)
- Scale a table down only if it still overflows after wrapping, never from a zero measurement. (spec:2026-10-08-widget-tableau-design)
- Declare a component token in its owning pack manifest's tokens, never in default-tokens.json; a theme sets it under component.<namespace>. (plan:2026-10-22-packs-lot4-themes)
- Stack template fields with fields-stack, not stack, or empty-field markers get spacing or stay inert. (spec:2026-09-28-champs-editables-design)
- Attach empty-field markers with place() to neighbor items; never wrap the stack in layout(), it shifts rendering. (spec:2026-09-28-champs-editables-design)

## Testing

- Keep the golden render test pixel-identical on Typst changes; treat any diff as a bug, never re-record it. (plan:2026-09-28-champs-editables)

## Settled decisions

- Take chart colors from the theme chart.palette token, overridable by the deck, never from hardcoded palettes. (t-77)
- Make widgets read colors and sizes from theme tokens via color-of and size-of, never hard-coded values. (plan:2026-10-02-creation-widgets)
- Pass lenient: true to color-of only for deck style and run colors; elsewhere an unknown color name must still panic. (t-1293)
- Model repeated widget items with p.list; never simulate a list with numbered params like date1, date2. (plan:2026-10-04-parametre-liste)
- Do not wrap the cover author and date in field(); they share one line and field() renders a block. (plan:2026-09-28-champs-editables)
- Do not wrap base/flow graph keys (key, from, to) in field(); they are never drawn, only matched to join nodes. (t-2048)
- Do not turn a base/compare cell into markup: a cell is a plain string, and only exactly `✓` or `✗` (trimmed) becomes an icon. (t-2049)
- Keep a base/stat `trend` a plain text of numbers (a figure column forbids a list column beside it): read it with one regex, draw nothing under two numbers, and let lint/params.rs report that case; a gauge arc draws from p.number params. (t-2189)
- Declare each widget's params in its own .typ file as the single source of truth; add no JSON manifest. (spec:2026-09-27-widgets-typst-design, t-270)
- Fix a slot's flow or free mode in the schema, never through another param's value. (spec:2026-09-27-widgets-typst-design)
