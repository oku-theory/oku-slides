# Agent model list without a first message — Plan

Task: t-1957 (follows t-1955). Goal: the "Dictation and agent" box shows the active ACP agent's
model dropdown without sending a message, even for an agent that never ran.

## Decisions

- ACP tells models only in session replies, so opening the box launches the active agent and
  opens one session only to read them (`Link::list_models`). This amends "idle, no agent runs":
  the user asked for the list over keeping the agent idle until a prompt.
- Once per launch epoch, and only while that epoch told none (`ModelBoard::claim_listing`). A
  failed launch, a refused or unanswered session, or a switch during the listing releases the
  claim (`release_listing`): reopening the box retries. A failed launch shows in the box as for
  a prompt.
- The listing session is closed (`session/close`) when the agent supports it.
- The session runs in the process folder (`<data>/agent-process`, emptied at each launch), with
  no MCP server, and is never prompted; the tab opens its own session at its first prompt. Its
  options make the offer live (`Offered::Models`, with its config id), so a model picked then is
  asked before the tab's first prompt.
- Triggers: `show_settings` (the box opened) and an agent picked in the box (`user_select`).
  An agent switch asked by the agent does not list.
- The remembered list (t-1955) still shows at once, until the agent answers.

## Steps (done)

1. `ModelBoard::claim_listing`, `Link::list_models`, `AgentChoice::list_models`,
   `AppVoice::list_models`; called from `show_settings` and `user_select`; tests.
2. Notes `voice-agent-model-later`/`-asked` say "once it has started" in 20 locales; help, docs.
