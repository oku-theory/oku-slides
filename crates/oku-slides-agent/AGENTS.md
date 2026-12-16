# crates/oku-slides-agent — agent rules

Read `ARCHITECTURE.md` first for what this code is. This file is how to work on it.

## Invariants

- Check a typed prompt for an answer first, then for a shortcut word, before any agent launch; a shortcut never interrupts a turn. Route utterances only in the host voice router, before any agent launch: stop, then the wake phrase, then the focus gate, then a shortcut word (not while presenting), then an answer, then the presentation lexicon, else a prompt; while a tab presents, voice reaches its agent only after the wake phrase and a nav word goes to the page at once. Drop an utterance begun while the read-aloud spoke (Speaker::hears); read aloud only the focused tab, muted while it presents unless in_presentation and a Wake turn; a turn failure reads only its variant's host template (SpokenFailure), never the error message. (spec:2026-10-19-raccourci-theme-design, t-1071, plan:2026-11-01-lot-m-hands-free, t-998, t-1002)
- Refuse agent and agent.* keys in settings writes. (spec:2026-10-23-reglages-dictee-a2ui-design, t-786)
- Hold a PromptGuard from AppVoice while a tab prompts the ACP agent, across a queued prompt. (spec:2026-10-23-reglages-dictee-a2ui-design)
- Never quote user data in localized agent command errors; keep the details in Display for logs. (plan:2026-10-10-agent-panneau-configuration)
- Route a resumed session only after its load reply; ignore its replay updates until its first prompt. (spec:2026-10-08-sessions-par-perspective-design)
- Never advertise fs or terminal capabilities to the ACP agent; it acts only through MCP tools. Give the ACP session its conversation's work dir (work/<uuid>, removed by a new conversation), never the deck folder or the data dir, stripped of AGENT_CONFIG_NAMES (there and in work/) before every new, resumed or loaded session, and empty agent-process at each launch; each fulfilment judgement gets one fresh confined session (no MCP server) of the judge's own process (fulfilment-agent) in data/fulfilment-work/<uuid>, closed or cancelled and removed whatever the outcome; confinement relies on `tools: []` and `settingSources: []` (claude-agent-acp 0.81.2), not on the work folder. (spec:2026-09-26-agent-vocal-design, spec:2026-11-01-agent-sandbox-and-received-packs-design, t-1413, t-1498, t-2183, spec:2026-12-15-fulfilment-judge-design)
- Reject set_draft when the draft exceeds 256 KiB of UTF-8 or its origin exceeds 64 bytes. (spec:2026-10-09-agent-detachable-design)
- Never let follow or set_draft start a tab agent; without one, refuse set_draft with a localized error. The host prefill may start a tab's entry, never its ACP agent, and never overwrites a non-empty draft. (spec:2026-10-09-agent-detachable-design, t-1277)
- Open the turn as soon as the prompt arrives, before any step that can fail, so errors show in it; before end_turn, send at most one deck review (Session::turn_review), only after an EndTurn reply of an uncut deck-tab turn; its reply ends the turn; the review carries the text checks, and the request only when it has several items or a text check found something, never a second prompt; at most one fulfilment judgement per turn, before that review and only when Session::fulfilment_input is Some (a cut, failure or stale deck words the review without it). (plan:2026-10-03-agent-a2ui, t-1974, plan:2026-12-05-turn-review, t-2178, t-2194, t-2183, spec:2026-12-15-fulfilment-judge-design)
- Route all conversation writes through the per-tab keeper queue; the actor only holds live ACP state, except the work-folder uuid that Session::agent_work_dir mints and persists during setup, merged with the keeper's writes under the session lock. (spec:2026-10-08-sessions-par-perspective-design, t-1498)
- When the agent process dies mid-turn, show a localized error and still close the turn undo group. (spec:2026-09-26-agent-vocal-design)
- Reuse an agent connection only if it is open. (spec:2026-10-10-agent-panneau-configuration-design)
- Persist only a sha256 fingerprint of the agent command and args, never the command in clear. (spec:2026-10-08-sessions-par-perspective-design)
- Ignore late agent commands for a closed tab; tab ids are never reused. (spec:2026-09-27-agent-onglets-design)
- A prompt during a turn cancels and replaces only that tab's turn; never touch other tabs. (spec:2026-09-27-agent-onglets-design)
- Kill the agent and report it stopped if its handshake is not done within READY_WITHIN (120 s). (spec:2026-09-27-agent-onglets-design)
- Call Stack after_change only for requests that change the deck. (t-249, t-252)
- Keep started and closed tabs under one stack table lock so a closed tab never starts again. (t-253)
- Send the import instructions only in a Tune turn, hidden before the context; the thread shows only its short text. (t-692)
- Load every instruction text through InstructionSource, so a file of the same name in paths.instructions overrides it without a rebuild; list a new one in config.default.toml and docs/usage.md. (t-1867)
- Start a Tune turn only from the host through Stack::tune; never deserialize AgentCommand::Tune from the UI. (t-692)
- Choose the agents of a turn and the fulfilment judge from the settings alone (`[agent] simple`, `complex` and `fulfilment_judge`); never add a manual override, a picker or an agent-callable way to pick one. (spec:2026-12-05-turn-router-design, t-1997, t-2003, t-2183)
- Route a turn to complex whenever the router cannot decide (not loaded, too slow, failing) and for every tab that is not a deck (help, pack, theme and so on), and for the rest of the app run once the simple target failed to start (the user told once); a router failure never fails a turn. (spec:2026-12-05-turn-router-design, t-1997, t-2042)
- Never send the message text out of the process for routing: the router is local, and logs carry the route and its reason only. (spec:2026-12-05-turn-router-design, t-1997)
- Keep the recap of missed turns in memory only, per tab: never write it to the deck, the conversation or a file; it ends with the app run or a new conversation. (spec:2026-12-05-turn-router-design, t-1997)
- Classify a turn before connecting its target; a command that arrives meanwhile drops the turn and its route. (spec:2026-12-05-turn-router-design, t-1997)
- Ask the chosen agent model before a prompt only if the session offers it and uses another; never restart the agent for it. (plan:2026-10-29-modele-agent-acp, t-1257)

## Pitfalls

- Hold only a weak hub reference in relay tasks, or the hub and the Stack are never dropped. (plan:2026-09-26-agent-vocal)
- Keep the ACP session known when a request fails on a closed connection; the keeper resumes it later. (plan:2026-10-08-sessions-par-perspective)
- When the MCP relay lags, resend only visible_surfaces. (plan:2026-10-08-sessions-par-perspective)
- Keep is_cancelled after ToolServer start and the relay biased selects; only next is test-pinned. (t-815)
- Do not rely on widget_touched being replayed after relay lag; only Changed and Surfaces are replayed. (plan:2026-10-03-widgets-agent-a2ui)
- Treat PromptResponse.usage as the turn's own tokens, as claude, codex and gemini adapters send; its unstable feature is a draft, so recheck on every ACP bump. (t-1307)

## Testing

- In stack tests, never sample relayed events right after handle; wait for an event and continue from it. (plan:2026-10-09-agent-detachable)
- Test ACP and multi-tab flows against the scripted fake agent in src/bin/fake_agent.rs, not a real agent. (spec:2026-09-27-agent-onglets-design)

## Settled decisions

- Do not resume a session recorded under another agent fingerprint; open a new session instead. (plan:2026-10-10-agent-panneau-configuration)
- Show the memory-lost card only when a resume was attempted and refused, not when none was tried. (plan:2026-10-09-tickets-debloques-t598)
- Show free agent text only as one-line turn narration, never as an answer, except in the fallback receipt. (spec:2026-10-03-agent-a2ui-design)
- Let users only pick configured agent presets; never add or edit agent commands from the UI. (spec:2026-10-10-agent-panneau-configuration-design)
- Keep one thread per tab and one ACP session per tab and routed target, each kept under its lane key and restored on reopen; never switch a session between targets. (spec:2026-10-24-onglets-pack-theme-design, t-1154, t-2066)
- Write agent instructions in English only, leaving what holds only for a built-in pack or theme to its guides, and never put a pack's or theme's guide text in the instruction files (guides travel in the turn's guides block); pass the interface language in each turn context. (t-774, t-771, spec:2026-10-31-agent-guides-design, t-1411)
- Pick the deck language as declared params.lang, else inferred from slides, else the user's language. (t-780)
- Hold every import tuning bound in session code that refuses with TuneError; import.md only explains the bounds and never enforces them. (ADR-0009, t-924)
- Never wait for a late cost update; the cumulative cost counts it once, in whichever turn takes it first. (t-1309)
- Record the model value the agent reports, even an alias like default or auto; ACP gives no resolved id. (t-1308)
