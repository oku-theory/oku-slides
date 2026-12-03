# Agent models listed before the first message — Plan

Task: t-1955. Goal: the "Dictation and agent" box lists the active agent's models (Claude, Codex,
Gemini…) before the agent's first reply, not only after it.

## Decisions

- ACP gives the model list only in session replies: nothing can list it without a session.
  Launching the agent just to read it would break "idle, no agent runs", so the app **remembers**
  what each preset's agent offered last and lists that until a session of the current launch tells.
- Remembered per preset id with the agent fingerprint (command and args): a changed command
  forgets the list. Told only by a session of the launch epoch whose agent is known
  (`ModelBoard::launched`, set by `Link` under its launch lock), so an agent switch never files a
  list under the wrong preset. A session telling no model option forgets the list.
- Persisted in `<data>/agent-models.json` (`model_memory`: bounded read, atomic write), read once
  at start and written after a change, off the runtime threads, by `AppVoice`'s models task
  (weak reference). An unreadable file is logged and remembers nothing. A failed write is retried at the
  next change; the read never brings back a preset a session already told about.
- A model picked from a remembered list is saved as before and asked before the next prompt only
  if the session offers it (unchanged lazy rule). The box shows the list with the chosen model
  selected if listed (else none) and the note `voice-agent-model-remembered`.
- An agent that never ran still lists its models after its first reply.

## Steps (done)

1. `session_model`: `Offered::Remembered`, `Offered::offers`, `RememberedModels`, board `launched`,
   `recall`, `unsaved`; tests.
2. `model_memory` (load/save) and tests; `Link` tells the board each launch's agent.
3. `AgentChoice::recall_models`/`save_models`, `check_model` on any listed model; `AppVoice` task.
4. session: `AgentModelsView::Remembered`, panel, `voice-agent-model-remembered` in 20 locales.
5. Stack tests (relaunched agent lists before replying; file saved), docs and help.
