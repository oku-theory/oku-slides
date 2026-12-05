# Title count lint — Plan

Task: t-1977 (epic t-1969), built on the slide lint of t-1971 (`plan:2026-12-05-slide-lint`).
Goal: warn the agent when a slide title announces a count ("Five problems") its body does not
show (three cards). A warning in the write replies, `deck_outline` and the replay counts (all three
already read every `Finding` generically), never a refusal.

## Decisions

- **One more lint rule**: `FindingKind::TitleCount { said: u32, shown: u32 }`, key `title_count`,
  module `lint/title_count.rs` (+ `title_count_tests.rs`), Fluent `lint-title-count`. No second
  framework: same `Finding`, same worker pass, same session wording and replay counts (`KEYS`).
- **Language**: the deck's `params.lang`, else the interface language the worker was given with
  `SetLanguage` (the agent writes in it; nothing sets `params.lang` today, so deck-language only
  would make the rule inert); `lint(deck, layout, thresholds, lang: Option<&str>)`, resolved with
  `shipped`. No language, or one Oku does not ship: the rule is skipped and logged at debug —
  without its words and exclusions, digits alone would raise false positives.
- **Words from Fluent** (`document.ftl`, 20 locales, comma-separated forms, no placeable), read by
  a new i18n `own_forms(locale, key)` (lowercased, trimmed, never borrowed from English: the lookup
  `voice_forms` already does, which now folds `own_forms`). Not folded: fold merges Vietnamese
  number words with other words (`năm`/`nam`). Keys: `lint-count-2` … `lint-count-10` (number
  words with their inflected forms; words that are also common other words left out, like French
  *neuf*, Vietnamese bare forms that fold-collide are kept accented only), `lint-count-measures`
  (right after a number, make it a measure, unit, currency or date: months, durations, magnitudes,
  `kg`, `GB`, `USD`), `lint-count-labels` (right before a number, make it a label: step, part,
  chapter, page, `第`; a labelled title is skipped whole, as in "Step 2 of 4").
- **Matching** on the lowercased title, cut to `max_title_chars` (200). A boundary character is
  whitespace or punctuation other than hyphens and apostrophes (so `two-factor`, `three-way` are
  not counts; combining marks are word characters). A form whose edge is in a script written
  without spaces (Han, kana, Thai) has no boundary on that side; it carries its counter (`三つ`,
  `三个`, `สามข้อ`), and on its left it must not follow a numeral character (a digit or a
  character of the locale's number forms: `二十个` is not `十个`) nor a label (`第三个`).
- **What is a count in the title**: a number word, or a run of digits (ASCII or fullwidth; other
  native digits are not read) standing alone, valued in `min_title_count..=max_title_count`
  (2..=10). Not a count: a digit run touching a letter (`Q3`, `3D`, `5G`, `2x`, `3つ` — CJK digit
  counts come through their Fluent forms), joined to another digit run by `.`, `,`, `/`, `:`, `-`,
  `–`, `—`, `'` or one space (`3.5`, `1,000`, `5 000`, `3/4`, `10:30`, `2024-03`, `3–5`), followed
  by `.` with text after it (ordinal `3. Platz`; a title ending `… 5.` still counts), next to `%`, `‰` or a currency sign, a year (out of range), or
  followed by a measure word. Each value counts once per title.
- **What the body shows**: sizes of its groups of at least two: in each slot (the slide's blocks or
  free elements, a stack's children, any depth), the elements of each same kind (three cards and
  an image: 3); the slots of one slide or element that hold something (three columns of one
  card: 3); a list parameter's items; the list paragraphs of a rich parameter. A slide with no
  such group, or holding a `base/chart` or `base/table` element (its count lives in data), is not
  checked.
- **Mismatch**: each title count equal to no group size gives one finding on the slide
  (`element: None`), `shown` the largest group size (saturating to `u32`). At most
  `max_title_count - min_title_count + 1` findings per slide by construction. A nested group
  matching ("Four pillars" over three cards of four bullets) passes: a false negative, accepted
  for low false positives.
- **Wire**: `FindingKind` gains a variant, so the worker `PROTOCOL_VERSION` 12 → 13 (serve test,
  ARCHITECTURE). Replay counts gain `title_count` through `counts()`; old `run.json` still load.
- Forms are parsed once per locale and cached (`Mutex<HashMap>` keyed by the shipped code, so
  `fr-CA` and `fr` share one entry; poison taken back).
- **The title** is the slide's `title` parameter (plain text, or rich runs joined, as `placeholder`
  reads text); markdown markers are punctuation, so `**Five** problems` still reads five. A slide
  without one is not checked.
- **Language wiring**: `DeckParams.lang` when set (unshipped: the rule is skipped, never another
  language's words), else the tag the worker stored from `SetLanguage` (`Serve.lang`; the host
  sends `Localizer::locale()` on every slot opening, so sessions and replay always have one).
  Findings follow the language of the render that made them: after a language switch they refresh
  on the next render (accepted, as for the other rules' fallback frames).
- Digit then hyphen then letter (`3-step plan`) is not a count, like `three-way`. "Top 5 tips"
  over three items warns: accepted (a warning only), recorded in a test.

## Steps (Oku sub-tasks of t-1977)

1. (t-2023) i18n: `own_forms` (`voice_forms` built on it); keys `lint-count-2..10`,
   `lint-count-measures`, `lint-count-labels`, `lint-title-count` in 20 locales, same order;
   tests: every locale defines every count key non-empty with no empty form; within each locale
   no form shared by two numbers nor by a number and a measure or label; `fr`/`ru`/`ja` forms
   differ from English; existing `voice_tests` still pass (`voice_forms` = `own_forms` + fold).
2. (t-2024) render: rule, thresholds, `lint(…, lang)`, `KEYS`; table-driven tests with a positive
   control for each exclusion (en, fr, ru, ja, zh, th, de, vi): exact findings, boundaries 1/2/10/11,
   two counts, count matching another group, same-kind grouping, chart skip, labels, measures,
   `二十个`, `5 000`, `neuf`, deck lang over interface, `fr-CA`, unshipped and no language,
   empty/missing title, long title cut, `**Five**`, `3-step`, "Top 5". Call sites of `lint`: the
   worker `serve.rs` and every render lint `*_tests.rs`; `KEYS` test. Worker stores `lang` from
   `SetLanguage`; protocol 13 (`serve_tests`).
3. (t-2025) session `lines` arm, tests on the key and `fr`; docs: render (signature, rule list),
   worker (protocol 13), i18n (`own_forms`) ARCHITECTURE.md, all three at 50 lines already, so
   each addition condenses an existing line; `docs/usage.md` (lint rules, replay counts); render AGENTS.md: "Read
   title count words only from Fluent through own_forms, per deck language; never hard-code
   number words. (plan:2026-12-05-title-count-lint, t-1977)".
