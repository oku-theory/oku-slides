# Replay smoke: the fake agent offers the models a run asks for (t-2008)

Epic t-1969. `just replay-smoke` fails `replay_same_preset_two_models_get_two_folders`:
both runs stop at step 1 with "The agent offers no model choice: model m1 was not used."

## Diagnosis

- Reproduced alone (`--run-ignored only replay_same_preset_two_models_get_two_folders`): the
  runs `fake-m1` and `fake-m2` fail at step 1 with `cli-replay-model-not-used`, variant `none`.
- The suspect t-1957 (928dbe0de, models listed when the box opens) is ruled out: it does not
  touch the replay, and the error key did not exist before it.
- The cause is 45213e11a (t-1956, half an hour later): `replay run` now fails a step whose usage
  records name a model other than the one asked by `--agent preset:model`, or none
  (`OtherModel::Untold`), because `claude:sonnet` had silently run Opus. That check is intended.
- The test's agent script `fixtures/replay/smoke/fake-agent.json` never offered models (unchanged
  since 161f00f87): the fake agent ignored `m1`/`m2`, the usage records carry no model, and the
  check now rightly refuses the run. The test asks for models of an agent that offers none.

## Fix (behavior decision)

The fake agent offers the models the test asks for: a new script
`fixtures/replay/smoke/fake-agent-models.json` (one turn, `models` m1 and m2), used by
`replay_same_preset_two_models_get_two_folders`. `fake-agent.json` stays model-less so the other
smoke tests keep covering an agent without a model choice. The check is not weakened.

Regression test, in `tests/replay.rs` (the smoke binary `just replay-smoke` runs; the
`tests/regressions` binary has no fake agent): `replay_model_the_agent_does_not_offer_fails_the_step`
asks `fake:m3` of the agent offering m1 and m2, and the step fails naming m1 and m3 — the check
works end to end with a model-offering agent, which no smoke test covered.
