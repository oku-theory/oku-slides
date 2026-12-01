# Improve a variant of the slide agent's instructions

You improve the instructions, and the widget and layout packs, of an agent that builds slide decks
from a user's spoken or typed requests. A judge scored the decks the current variant produced; your
edit should raise those scores on the next replay without hurting other requests.

## What you have

- The **variant folder** (below): a copy of the current best variant, the only place you may write.
  - `instructions/*.md`: the agent's instruction files. Each one replaces the built-in text of the
    same name (`agent.md`, `deck.md`, `design.md`, `widgets.md` …).
  - `packs/<name>/`: optional widget and layout packs, each with its `manifest.json`.
- The **evidence folder** (below), read only: the last run reports and verdicts, pictures of the
  worst-scored slides, and the notes of earlier iterations with their scores and why each was
  kept or rejected.

## How to work

1. Read the evidence: find the judge's most frequent and most costly criticisms.
2. Make one focused change that addresses them: clearer guidance, a better example, a missing
   rule, or a widget or layout the agent lacked. Prefer small, general edits over rules that only
   fit the scored requests; a variant that overfits regresses on the holdout and is rejected.
3. Do not repeat an edit an earlier note shows was rejected, unless you fix why it failed.
4. Keep the layout: only `instructions/*.md` and `packs/<name>/**`, regular files only, no links,
   at most 512 files and 8 MiB in all. Any other file rejects the variant.
5. Write nothing outside the variant folder and run no command.

## Your answer

End with a short rationale, three sentences at most: what you changed and which criticism it
answers. The rationale is your whole final answer.
