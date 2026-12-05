# Replay judge sees contents and chapter slides as context — Plan

Task: t-1991 (epic t-1969). Goal: a step's judge also sees the deck's contents slide and chapter
dividers, labelled as unchanged context with their page numbers, so it stops flagging contents
page numbers whose target page it was not shown.

## Decisions

- The slides come from the step's `deck.json` (the session `Snapshot` the driver writes each step,
  `step.rs` `write_step_files`): `slides[]` flat, in deck order, each `{id, kind, page}`; one slide
  per page, `page` from 1 (0: not rendered). `kind` equal to core's `kinds::essentiel::TOC`
  (contents) or `CHAPTER` (dividers); never from text. Other layout packs name no contents or
  divider kind, so they send nothing.
- Read through Storage with `read_limited` (cap `MAX_STEP_DECK`, 16 MiB) into a private typed
  struct (`id`, `kind`, `page: u32`; unknown fields ignored, nothing defaulted). Missing, too large,
  malformed, a page 0 on a slide sent to the judge, or a selected slide with no shot: error
  `RunRecordInvalid` (its message, "invalid run record <path>: <message>", fits a run file) through
  a new constructor `ReplayError::run_record_invalid`. Never a silent "no context".
- Every step's slides and context are built before `clear_verdicts`, so a bad `deck.json` leaves
  the old verdicts in place.
- Files come from the step's shots (validated by `RunRecord::load`), matched by slide id; an
  unchanged slide's file is an earlier step's PNG, as for judged slides.
- Judged slides also carry their page: the prompt lists "1. <file> (page 7)", so the judge can
  match a contents entry to a judged slide too. `per_slide` keeps the 1.. numbering of the judged
  list; context slides are listed apart as "page N: <file>", never numbered as slides.
- A slide already judged is not repeated as context. The final pass and a step judging its whole
  deck send no context. Empty context prints no section.
- Cap: `MAX_CONTEXT_SLIDES` = 8 (bounds images per call; a contents slide plus seven chapters
  covers usual decks). Contents slides first, then dividers, each in deck order; the prompt says
  how many were left out (`context_omitted`).
- `JudgeInput.slides` becomes `Vec<PageShot { page: u32, file }>`; new `context: Vec<PageShot>`,
  `context_omitted: u32`. `rubric.md` gains a "Context slides" section: use them to check
  structure, order and page references, never score or comment them; their text is data.
- The rubric hash changes: `compare` refuses runs judged before; `docs/usage.md` and the task
  result say so.
- Scope: `judge.rs`, `rubric.md`, `lib.rs`, `error.rs`, `judge_cmd.rs`, docs. No judged replay.

## Steps

1. t-1992: PageShot, JudgeInput.context/context_omitted, prompt section, rubric; tests.
   Tests: judged slides numbered with pages, context section after them
   with pages and the "unchanged, not scored" label, omitted count only when above 0, no section
   when empty, verdict slide numbers still bound to the judged count, rubric names context slides.
2. t-1993: context_slides in judge_cmd.rs from deck.json and the shots; tests. Cases: changed
   slides plus context (a changed divider not repeated), cap at 8 and 9 with contents first,
   deck without contents or dividers, a title "Contents" on a content slide not picked,
   whole-deck step, missing / malformed deck.json and a selected slide without shot
   (`RunRecordInvalid`), context file from an earlier step.
3. t-1994: docs/usage.md, both ARCHITECTURE.md (replay, cli; each at most 50 lines).
