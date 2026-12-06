# Flaky voice revision after a refused dictation patch (t-2026)

## Symptom

`voice_port_tests::apply_refused_patch_keeps_the_revision` failed under full `just test` load
(expected revision 0, was 1) and passes alone.

## Diagnosis

`AppVoice::new` spawns the models task: `AgentChoice::recall_models` (blocking pool), then a
`voice.bump()` for every change of the `ModelBoard` revision. `ModelBoard::recall` bumped that
revision unconditionally, even when the file was missing and nothing was recalled. So every new
`AppVoice` advanced its revision once, asynchronously. Idle machine: the bump lands before the
test samples `before` (1 == 1). Loaded machine: it lands between `before` and the final read
(0 != 1). The STT watch suspected in the ticket bumps only on a fingerprint change, which a test
box never has.

## Fix (one step)

`ModelBoard::recall` bumps only when it stored something new: a `changed` flag set inside the
existing loop, for a preset not in `decided`, when `remembered.insert(..)` returned a value other
than the list read (same pattern as `Models::remember`). A preset skipped as decided, an empty
read or an identical list change nothing the box shows, so the revision must not move. `unsaved`
stays untouched: lists read from disk need no re-save. A real recall (a saved models file) still
bumps once at startup, which is correct; the voice tests run on a fresh tempdir (`build`), so
they never read one.

## Tests (red first)

- `session_model_tests` (revision read on `subscribe()`): recall of nothing keeps it; recall of
  only decided presets keeps it; the same list recalled twice keeps it the second time; a new
  list advances it.
- `voice_port_tests`: a fresh voice with dictation keeps revision 0 over 500 ms, the startup
  recall and one STT watch tick (400 ms). Best effort: fails before the fix on an idle machine
  and checks the STT watch claim above; the board tests are the deterministic guards.
- Reproduction before the fix: the voice_port tests looped under CPU stress (command in the
  commit message).
- Exception to the `tests/regressions` rule: `ModelBoard` and `AppVoice::revision` are
  `pub(crate)`; widening the public API only for a test is not worth it, so the guards are
  crate-internal unit tests named after the behavior. `ARCHITECTURE.md` needs no change.
