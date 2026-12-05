# Key figure values must be numbers (t-1972)

Epic t-1969. The replay judge flags key-figure widgets used for words ("Domain", "1st",
"CI/CD", a lone "0"). Refuse such a value in the core, on the model of `check_row_colors`
(t-1954): the op that sets it fails with a Fluent error naming the value and suggesting another
form.

## Which value is a key figure

No built-in widget is a key figure: the agent writes its own big-number widget in a deck pack
(`widgets.md`). So the widget declares it: `p.plain(figure: true)` marks a plain parameter as a
key figure. The core never guesses from a widget or parameter name (no silent heuristic); an
unflagged widget is not checked, so `widgets.md` and `design.md` require the flag and the `kpi`
example carries it.

- Schema (`widget.rs`): `ParamSchema.figure: bool` (`serde(default)`, serialized only when
  true, so existing descriptors, snapshots and pack hashes are unchanged). Allowed only on a
  top-level `plain` parameter without `bind`; anywhere else (other type, bound, list column) the
  widget is refused with `SchemaFault::FigureNotPlain` (`widget-fault-figure-not-plain`). A
  bound value lives in `deck.params` and a list column's in a deck data, edited by other ops
  (`set_deck_param`, `edit_data`); accepting the flag there would check nothing. A figure's
  `default`, when given, must itself be accepted (`SchemaFault::FigureDefault`,
  `widget-fault-figure-default`). Every `ParamSchema` literal in the workspace gets
  `figure: false` (core, import hifi, session tests).
- Typst (`params.typ`): `plain(…, figure: false)` writes `figure: true` only when set.
- One figure per element: a row of key figures is a row of elements. Figure columns in a list
  are a follow-up task under t-1969.

## Grammar of an accepted value (`figure.rs`, hand-written, no new dependency)

The grammar is the union of the 20 UI locales' scripts and conventions, with no locale input:
the deck's language is not known to the op, and a figure written in any of them must pass.
Scanning works on chars only (no byte slicing); a value over 64 chars is refused unread.

After trimming (`char::is_whitespace`, which covers U+00A0 and U+202F), empty is accepted: a
cleared field is an empty optional value, like empty prose, not a hidden bug. Otherwise the
value is `lead number tail`:

- `lead`: optional, made of signs and marks `+ - − ± ~ ≈ ∼ < > ≤ ≥ × %`, currency signs
  (`$ € £ ¥ ₹ ₩ ₽ ₺ ৳ ₫ ₪ ฿ ¢ ₦ ₱ ₴ ₸ ₼ ﷼`), spaces between them, one to three ASCII capitals
  glued to `$` (`US$`, `R$`, `HK$`), or one ISO 4217 code of a fixed list followed by a space
  (`CHF 12`, `EUR 5`). Other capitals (`NO 1`, `Q3`, `AI 3`) are not a lead.
- `number`: decimal digits of one script (ASCII, Arabic-Indic U+0660 and U+06F0, Devanagari,
  Bengali, Thai, full-width; mixing scripts is refused), groups joined by one separator between
  two digits: `.` `,` `'` `’` space, U+00A0, U+202F, Arabic `٫` `٬`. So `1 900`, `1,900`,
  `1.900`, `1'900`, `1,00,000`, `٣٫٥` all read as numbers. Group sizes are not checked.
- `tail`: optional, at most 16 chars after trimming (a unit, `%`, `k€`, `x`, `/5`, `in 3`,
  `M users`); longer words belong in the label. The tail is lenient on purpose: the rule is
  that a figure *carries* a number, so `3 domains` passes.

Refused although they hold digits:

- **Ordinals**: a rank names a position, not an amount. A tail glued to the digits whose start
  is an ordinal marker, followed by the end or a char that is not alphanumeric, is refused.
  Matching folds case and accents with `oku_slides_i18n::fold`. Markers: `st nd rd th` (en),
  `er re e ere eme nde` (fr, folded), `º ª` (es, pt, it), `.` alone at the end (de, pl, tr:
  `1.`; `1.5` stays a number), `e ste de` (nl), `-й -я -е -го -ий -га` (ru, uk), `वाँ वां वीं
  वें` (hi), `ম য় র্থ ষ্ঠ তম লা` (bn), `位 番目 番 째 번째 위 등` (ja, zh, ko). So `1e6`
  (marker followed by a digit) passes and `1st,` is refused. Words before the number (`第1`,
  `thứ 1`, `ที่ 1`, `No. 1`, `#1`, `Q3`) never match `lead`. `°` stays accepted (a
  temperature, an angle); `30º` is refused as an ordinal.
- **A lone zero**: digits all zero with no lead and no tail (`0`, `00`, `0,0`) is a leftover
  placeholder; `0 incidents`, `0 %` and `$0` pass.

## Where it is checked

`ops/figure_check.rs`: `Figures`, a map from (owner id, param) to the value of every figure
param on the slide and its elements, taken before the op. `refs::Guard` holds it beside the
data views and, after the data check, checks each figure param whose value is absent from the
map or differs (a new element, `ReplaceElement`, `SetKind` turning a value into a figure all
count as new). Either refusal restores the saved slide once. `refs::scope` stays the single,
exhaustive list of ops that may change a slide's params. An unchanged invalid value (a deck
stored earlier, a merge, undo) does not block an unrelated edit; reporting it in `validate` is
a follow-up under t-1969. Values are strings in the deck model; a non-string never reaches a
plain param.

Error: `OpInner::NotAFigure { subject, value }`, kind `OpErrorKind::NotAFigure`, message
`op-not-a-figure` in all 20 locales, naming the element, the value and suggesting a title with
text, cards or a comparison. The value in the message goes through `validate::peer_text` (control and
bidi format chars removed, cut to 64 chars with `…`): it comes from the agent or an import. `error/mod.rs` is already over
1000 lines: the step moves a block out so it ends under 1000.

## Steps

1. Schema flag, Typst descriptor, `FigureNotPlain` and `FigureDefault` faults and their Fluent
   keys (all locales), `ParamSchema` literals, round-trip test (absent when false).
2. `figure.rs` grammar (`is_figure`), table tests in `figure_tests.rs` (each script, separators,
   leads, every ordinal marker and its look-alikes, lone zero, length caps, mixed scripts).
3. Op check, `NotAFigure` error and key; tests on the kind plus `fr` and `ja`; tests for an
   unchanged invalid value, `SetKind`, `ReplaceElement`, `AddElement`, restore on refusal;
   regression `tests/regressions/issue_1972_key_figure_not_number.rs` (`Domain`, `1st`, `CI/CD`,
   `0` through `Op::apply`).
4. Docs: `widgets.md` (`kpi` example with `figure: true`, one figure per element), `design.md`
   (figures are numbers, declare the flag), Typst README descriptor table and KPI example, core
   `ARCHITECTURE.md` (kept at 50 lines) and a rule in core `AGENTS.md`.
