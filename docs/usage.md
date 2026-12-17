# Using Oku Slides

The workspace, hand editing, dictation and the agent. Settings are in
[configuration.md](configuration.md).

## The workspace

- **Pile** (left): slide thumbnails. Click to show, drag to reorder (or ⌥↑ / ⌥↓),
  `+` adds a slide from a layout.
- **Sheet** (middle): the slide exactly as it prints; elements are selected, moved
  and edited right on it.
- **Thread** (right): the conversation with the agent and the dictation draft. The
  menu only presents, opens a file and shows help: everything else, app settings
  included, is asked of the agent, so the app runs without keyboard or mouse.

## Editing by hand

| Gesture | Effect |
| --- | --- |
| Click | Select an element or a field (title, kicker…) |
| Drag, handles | Move or resize a free element, cell by cell |
| Double-click or Enter | Edit the text (one line per paragraph, `- ` for a bullet) |
| Arrows (Shift: 10 pt) | Move the selected free element by one cell (by 1 pt if it is placed by frame, off the grid) |
| Delete | Delete the selected element |
| ⌘C, ⌘X, ⌘V | Copy, cut, paste an element; pasted text becomes a text element |
| ⌘Z, ⌘⇧Z | Undo, redo (one gesture = one undo) |
| ⌘S, ⌘⇧S, ⌘O | Save now, save a copy, open |
| ⌘T, ⌘W, ⌘⇧N | New tab, close tab, new window |
| ⌃Tab, ⌃⇧Tab | Next, previous tab |
| ⌘⇧G | Show the guides |
| ⌘⇧E | Show or hide the inspector |
| ⌘K | Type an instruction for the agent |
| ⌘⇧K | The deck's knowledge base, in its own tab (also on the side panel's rail and in a deck tab's context menu) |
| ⌘⇧L | The deck's data canvas, in a tab after the deck (also in the Data tab and a deck tab's context menu) |
| ←, →, Delete or ⌫ on its file strip | In the knowledge tab: show the previous or next open file, close the shown one |
| ⌘1…⌘9 | Go to tab n (⌘9: the last one) |
| ⌘? | App help (read-only deck in French or English, otherwise English; `docs/aide/`) |

The bottom bar adds a text, a card, a shape, a chart, a table or a widget from the
deck's widget packs.

## Charts, tables, widgets

- **Charts**: a subset of ECharts options rendered to SVG (`oku-slides-chart`); the
  data is edited in a grid in the data pane under the stage (the inspector's Data button).
- **Tables**: the same data grid; header row, first column as header, striped rows
  and per-column alignment (automatic puts numbers at the end). A chart converts to
  a table and back.
- **Data**: a chart's or a table's data is a named deck data that several views can show;
  a cell edited in one view's grid changes them all. The side panel's Data tab lists each
  data with its size and views: add, rename, open it in the data pane (column types), or
  remove it, refused while a view shows it (the refusal names them). A pasted copy of a
  chart or table brings its own copy of the data (`name_2`). PowerPoint import keeps
  chart and table data, cut to what one deck holds (reported as truncated).
- **Widgets**: packs ship Typst widgets: `base` (text, card, image, shape, chart, table,
  stack) and layout packs such as `essentiel`, whose widgets are whole slides. In pack
  mode, the Widgets section of the pile opens their code next to a live preview. Rendering runs in a
  separate worker process, bounded in time and memory (`[render]` settings); past
  the limit, the faulty pack is disabled.
- **Images**: the `base/image` widget frames a picture (`focus_x`, `focus_y`, `zoom`
  crop around a point), masks it (`circle`, `rounded`, `pill`, `arch`) and recolors it
  (`duotone` or `soft`, in the theme's colors, cached by image and colors). Instead of a
  picture it draws one of 11 bundled illustrations (original CC0 drawings in the theme's
  colors, listed by the agent's `illustrations` tool). The agent can also look for a free
  photo on Openverse (`photo_search`, `photo_use`; CC0, public domain, or CC BY when it
  asks): each call first asks you, naming `api.openverse.org` and the words of the search
  that leave the app, and nothing else is ever contacted. A photo is saved like a pasted
  image; a CC BY photo keeps its credit line (title, author, license) shown under it.

## Grid, packs, themes

- **Grid**: every slide has a grid (12 × 6 by default), set in its layout (pack mode,
  the slide's settings); slides created from the layout inherit it.
  Snapping is always on: an element covers a block of cells, moves cell by cell
  (mouse or arrows), and each corner snaps to the nodes. The nodes show only
  during a drag, with the targeted cell. The geometry is computed
  identically by `ui/src/grid.ts` (editing) and `grid-frame` in `typst/oku-slides/src/zone.typ`
  (rendering).
- **Layout packs**: “New slide” lists the layouts of the layout packs the deck pins
  (built-in `typst/oku-slides/packs/essentiel/layouts.json`: title, contents, chapter,
  content, end, blank; user packs in the `layouts/` folder of the app data). A new slide
  starts from the layout's example values. A pack does not depend on the theme: a deck
  picks its packs and its theme independently.
- **Editing a pack** (ask the agent): the pack opens in its own tab, beside a preview of the deck, as a
  working deck, one slide per layout, seeded from its example; each edit on a slide is
  written to the layout's example at once (one undo step), and saving only saves the
  pack's name. Slides cannot be added, removed or moved there. A built-in pack is saved as a copy; a deck-only pack's tab is linked to its deck; “Done” closes the tab.
- **Themes**: a theme is a set of design tokens (colors, fonts, sizes, margins, components),
  versioned like packs. Papier, Pro, Neutre, Editorial and Nocturne are built in (`typst/oku-slides/themes/*.json`);
  user themes go to the `themes/` folder of the app data. A theme has a namespace and an ordered
  `extends` list (parents first, later ones win, cycles refused). The agent picks the deck's
  theme; the deck pins it and its whole `extends` closure, and a received file keeps its own
  (“File theme”). Component tokens are owned by packs (`component.base.*`,
  `component.essentiel.*`); a deck's `tokens` override the theme. “Open” on the theme row of
  “Deck packs” opens the theme in its own tab, on Essentiel's specimen slides: it sets tokens one
  by one (filter, state of each token, ↺) and `extends`, the slides follow every change, and it
  autosaves while it holds the theme; “Done” closes it. A built-in theme saved there becomes a
  variant that extends it. User themes without a namespace are ignored, with a
  notice.

## Files, tabs, history

- **Automatic saving**: every change goes to the file; a new deck goes to
  `Documents/Oku Slides` (`[paths] decks`).
- **Tabs and windows**: one deck per tab, several windows; everything comes back at
  next launch.
- **History** (ask the agent): a slider walks every version stored in the file;
  Restore makes one current again.
- **Merge** (ask the agent to merge the other PDF): two copies of the same deck, edited
  separately, merge without conflicts. Deck sources are a Loro CRDT (see
  [ADR 0002](adr/0002-sources-du-deck-en-crdt-loro.md) and
  [ADR 0005](adr/0005-elements-d-une-slide-en-arbre-loro.md)).

## Dictation

Everything happens on the machine, unless you choose the API engine
([OpenAI or Azure OpenAI](#dictation-through-azure-openai-in-a-company)).
NVIDIA's Parakeet TDT 0.6B v3 runs on ONNX Runtime (through
[parakeet-rs](https://crates.io/crates/parakeet-rs)), int8-quantized weights, on the CPU.
It understands 25 European languages and detects which one is spoken; for any other
language it is greyed out. On the first press of the mic, the model downloads once, then
listening starts on its own.

| Model | Size | Use |
| --- | --- | --- |
| Parakeet v3 | 670 MB | Default; fast and accurate, 25 European languages |

- **Voice detection** ([earshot](https://crates.io/crates/earshot)): only spoken
  passages are transcribed; listening stops by itself after a silence (1.5 s by default, adjustable,
  can be turned off), or after 10 s if nothing is said.
- **Sentence by sentence**: at each pause, the sentence that just ended is
  transcribed at final quality. The preview only re-transcribes the current sentence. On
  stop, only the last sentence remains to process.
- **Language**: Parakeet always detects it; the chosen language only decides whether
  the engine is available.

Models go to the app data folder
(`~/Library/Application Support/me.dartiguenave.oku-slides/models` on Mac);
`OKU_SLIDES_PATHS__MODELS` overrides it (see [Settings](configuration.md)).

| Gesture | Effect |
| --- | --- |
| ⌘D or the mic | Start, then stop dictation and send the draft to the agent (unless a turn is running) |
| ⌘⇧D | Dictate into the draft without sending, even while editing a text |
| Esc | Cancel listening or the download, stop the agent's turn |

While editing a text, ⌘D writes at the cursor. Elsewhere, dictation goes into a
**draft** in the right panel (each dictation is appended). Stopping it with the mic or ⌘D
sends the whole draft to the agent as an instruction (see [Agent](#agent)), unless a turn
is running; a dictation finished while a send is on its way stays in the draft. ⌘⇧D, or a dictation stopped on silence, stays in the draft: you review it, fix
it or extend it, then **send it to the agent** (⌘↩). A pause never sends for you.

```sh
just transcribe voice.wav parakeet                # split into sentences, transcribe, measure
OKU_SLIDES_STT__FAKE_MIC=voice.wav cargo run -p oku-slides-cli --features e2e-fakes -- --fonts assets/fonts serve fixtures/roadmap.json  # simulate the mic (e2e-fakes builds only)
```

### Dictation through Azure OpenAI in a company

The **API** engine sends each sentence to OpenAI or to an Azure OpenAI transcription
deployment instead of transcribing on the machine. A typical company setup: a
`gpt-4o-transcribe` deployment on an Azure resource, reached through a
gateway that wants its own headers, behind a proxy that inspects TLS.

1. **Put the secrets in environment variables.** Oku Slides never stores a key: it stores
   the *name* of a variable (capitals, digits and `_`, such as `AZURE_OPENAI_API_KEY`) and
   reads it when dictation starts. An app opened from the Finder does not see your shell's
   variables, so set them for the session, then restart the app:

   ```sh
   launchctl setenv AZURE_OPENAI_API_KEY "…"
   launchctl setenv GATEWAY_TOKEN "…"       # only if your gateway needs one
   ```

   Or start the app from a terminal where they are exported. On Linux and Windows, set
   them in the environment the app is launched from.
2. **Fill the dictation settings** (⚙ of the dictation bar, engine **API**):

   | Field | Value |
   | --- | --- |
   | API address | The resource address, `https://<resource>.openai.azure.com`, or your gateway's address in front of it (no `/openai/deployments/…` path) |
   | Model | The **deployment name** (letters, digits, `.`, `_`, `-`), not the model name |
   | Key variable | `AZURE_OPENAI_API_KEY`; its value goes in the `api-key` header |
   | Azure API version | The `api-version` your deployment supports, such as `2025-03-01-preview` |
   | Extra headers | `Name: value; Name: $VARIABLE`, such as `X-Tenant: acme; Ocp-Apim-Subscription-Key: $GATEWAY_TOKEN` |

   Each request goes to
   `<address>/openai/deployments/<deployment>/audio/transcriptions?api-version=<version>`.
   With an empty version, the OpenAI API is called instead (`<address>/audio/transcriptions`,
   key as `Authorization: Bearer`): use it for OpenAI itself or for an OpenAI-compatible
   endpoint, such as Azure's `https://<resource>.openai.azure.com/openai/v1`.
3. **Headers.** A `$VARIABLE` value is read from the environment at each start, like the
   key, and never stored; a literal is stored in clear in `config.json`, so put tokens in
   variables. At most 8 headers, values in printable ASCII without `;`. `Authorization`,
   `api-key`, `Host`, `Content-Type`, `Proxy-Authorization` and the other framing headers
   are reserved: the key always goes through the key variable. Only you can change the
   address, key variable, version and headers; the agent may only switch to the API once
   you have set them, after asking.
4. **Proxy and certificates.** Requests use `HTTPS_PROXY` / `NO_PROXY` (and, in the app,
   the system proxy settings), except to this computer. Certificates are checked against the
   system's trust store, so a company root CA installed in the Keychain (or the Linux and
   Windows stores) is trusted, TLS-inspecting proxies included. Redirects are not followed:
   give the final address.
5. **Check it.** The settings box shows **Key found** or the first variable that is not set.
   A refused request shows its HTTP status, with the service's message except for 401 and
   403, and every secret masked. Each sentence gets one attempt (no retry) within
   `[stt] api_timeout_secs` (30 s). To see the calls, start the app from a terminal with
   `OKU_SLIDES_DEBUG_NETWORK=1`: secret headers stay masked.

The same settings in `config.json` (models folder, app closed):

```json
{
  "version": 1,
  "model": "api",
  "api": {
    "url": "https://acme-ai.openai.azure.com",
    "model": "transcribe-prod",
    "key_env": "AZURE_OPENAI_API_KEY",
    "api_version": "2025-03-01-preview",
    "headers": [
      { "name": "X-Tenant", "value": { "literal": "acme" } },
      { "name": "Ocp-Apim-Subscription-Key", "value": { "env": "GATEWAY_TOKEN" } }
    ]
  }
}
```

Settings saved by version 7.0.0 or earlier with query parameters (`"query": […]`, the old way to pass
`api-version`) are not migrated: dictation reports invalid settings until you enter the
API fields again in the box.

## Agent

An agent edits the presentation on instruction. The instruction is dictated like any
text, or typed (⌘K), into the [draft](#dictation); **Send to the agent** (⌘↩) hands it over
[ACP](https://agentclientprotocol.com) to an agent launched by Oku Slides. Oku Slides
gives it no file or terminal access (ACP `fs` and `terminal` capabilities off): it
works through Oku Slides' tools, served over MCP on `127.0.0.1` with a token per tab.
The agent process itself runs with your user rights; any tool of its own it wants to
use goes through a permission request you answer. Its instructions are in English; the interface and
deck languages are passed in its context, and it answers in yours.

- **Everything undoes**: one agent turn is a single ⌘Z entry.
- **Slide lint**: after each edit the agent is told what the render shows wrong on the slides it
  touched (text spilling out of its box or the page, elements overlapping, a slide left mostly
  empty, a placeholder like “[Name]” left in, a title announcing “five problems” over three
  cards, a widget param drawn as a fallback, like a 2:1 column ratio on three columns), so it
  fixes them before answering. Overflow, placeholder and param findings come back as errors, the
  others (underfilled, empty body, overlap, title count) as advisories; a finding a slide already had is not
  repeated, and the lint runs only when the agent or a replay asks for it. A write is never reported failed
  because the lint could not run: the reply then says `lint_unavailable`.
- **What cannot be undone** (saving, opening, deleting a pack, changing an app setting
  other than the plain dictation ones) waits for your confirmation, like the permissions the
  agent requests: a click or, hands-free, a spoken answer (“yes” plus the action's verb for a
  risky one, only while the app window has the focus); never Enter, and never “always allow”.
- **Decisions**: the agent asks its questions in a card under the element (choices,
  rewordings: `1`–`4`, Enter, `E` to edit, Esc), proposes variants rendered in a
  drawer under the sheet, and live settings in a sticky note. A question can be
  answered by voice: through the draft, or hands-free by saying the answer.
- **Conversation**: one per tab, restored with the tab at next launch; tabs work at the
  same time. “New conversation” starts from scratch. ⌘⇧D during a turn stops it.
- **Detached window**: ⧉ at the top of the thread (or Window ▸ Agent in a Separate Window, on macOS) opens
  the agent in its own window, for a second screen. It follows the active tab of the
  front window.
- **Usage**: each turn's tokens, model, agent and cost (when the agent reports them) are
  recorded in the deck file itself, never marking it modified; a turn that fails is recorded
  too, with the cost and the tokens of the replies it got before the failure. A failed turn
  whose agent sent no cost shows an unknown cost even when it never reached a model (an
  authentication error, say): ACP does not tell that apart from a failure mid-reply. Ask the
  agent what the deck cost, or run `oku-slides usage`. `[usage] store_in_deck = false` records
  nothing and saves decks without it.
- **Dictation settings**: the ⚙ of the dictation bar opens a box in the agent area,
  live until closed (model, language, auto stop, silence, API). The agent opens it on
  request and changes plain dictation settings at once; it asks before switching to the API
  or downloading a model. The API address (https, or http for
  this computer) and the key variable (a name like `OPENAI_API_KEY`) stay yours, set in the
  box. The agents a turn runs on are chosen in `config.toml` (`[agent] simple` and `complex`), not in the box.

| Setting | Default |
| --- | --- |
| `[agent] simple`, `complex` / `OKU_SLIDES_AGENT__SIMPLE`, `OKU_SLIDES_AGENT__COMPLEX` | `claude` (each is `preset` or `preset:model`; equal targets run every turn, different ones are for the turn router; the old `selected` and a preset's `model` are ignored with a warning) |
| `[agent] fulfilment_judge` / `OKU_SLIDES_AGENT__FULFILMENT_JUDGE` | empty: no judge (a fast model that checks the request against the deck; `preset` or `preset:model`, run in its own agent process with no tools, so its preset must declare `confine`) |
| `[agent.presets.<id>]` `name`, `command`, `args`, `confine` | Claude, Codex, Gemini (`npx`, pinned versions); omp (its installed `omp acp`, restricted to the Oku Slides tools with an Oku system prompt). `confine = "claude_code"` declares that a preset is the Claude Code adapter, so the host can switch its tools off for the judge; Claude has it, and a preset of your own opts in by writing it |

Any ACP agent that accepts MCP servers over HTTP works.

**Routed agents.** With `simple` and `complex` on the same value (the default), that agent runs
every turn. With two different values, for example a fast model for small edits and a stronger
one for the rest, a small model that runs on your computer (Qwen3-0.6B, about 400 MB) reads each
turn before it starts and sends it to one of the two:

```toml
[agent]
simple = "claude:claude-haiku-5-5"
complex = "claude:claude-sonnet-5-5"
router_threshold = 0.168   # a turn goes to `simple` above this probability of being simple
```

- Only the settings choose the agents: there is no picker and no way to force one for a turn.
  Both can be on the same preset (one agent, one session per target, each on its own model, so
  neither loses its prompt cache) or on two presets (two agents, each started the first time a
  turn goes to it).
- The model is downloaded once, in the background, the first time a routed turn is sent; until it
  is loaded, turns go to `complex`. Your message never leaves the computer for routing.
- These turns always go to `complex`: the first turn of a tab's conversation since the app started, a message with
  an attachment, a message over 1,500 characters, an import's fine-tuning, and every turn of a
  tab that is not a deck (help, pack, theme and so on). So does any turn the router cannot decide within a second, or when
  it fails. If the model cannot be downloaded or loaded, or the router stops, every turn goes to
  `complex` until you restart the app.
- When a turn runs on the agent that did not run the previous one, it starts with a short recap
  of what the other one did in between (the last 20 turns, each reply cut to 600 characters).
  The recap lives in memory only: it is not saved in the deck and it goes when the app quits or
  the conversation is renewed.
- Each turn's usage record names the agent and model that ran it, and the route: `simple` or
  `complex`, with `decided:<probability>`, `rule:<rule>` or `fallback:<cause>`.
- With a `fulfilment_judge`, a deck turn that changed the deck and whose request has several
  items (or lost text it never named) is checked first: the judge reads the request and the deck
  outline, with no tools, within 20 seconds, and the turn shows "Checking the request…" meanwhile.
  What it finds missing goes into the turn's one deck review; when it finds nothing and the deck
  has no warning, no review is sent. When it fails (too slow, an answer it cannot read, a tool
  call), the review asks the agent to check each item itself. Three failures in a row set the
  judge aside for 10 minutes, and one that cannot start, or calls a tool, until the app restarts
  (the settings are read at launch, so a change takes effect then). Stopping the turn or
  sending another prompt stops the judge; stopping the turn after that prompt drops it, as
  during a reply.
- When the fulfilment judge ran on a turn, the record also holds its agent, model, tokens, cost and outcome (a judge that was given up, could not start or was cut before asking a model records a cost of zero, so it does not make the costs partial; an outcome a newer app wrote is kept as written, never dropping the record). `oku-slides usage` adds the judge's cost and tokens to the turn's; a judge never counts as a turn, and a row named by its model or agent holds the judge's spend when they differ from the turn's.
- `router.md` (the router's prompt) and `recap.md` only count when `simple` and `complex` differ.

The agent's instructions can be tuned without rebuilding: a file of the instructions folder
(`instructions/` in the data dir, or `[paths] instructions`) replaces the built-in text of the
same name: `agent.md` (core), `deck.md`, `knowledge.md`, `pack.md`, `theme.md`, `widgets.md`,
`design.md`, `import.md`, for the turn router `router.md` (its prompt) and `recap.md` (the
framing of the turns another target ran), and `fulfilment.md` (the fulfilment judge's system
prompt). The built-in texts are in `crates/oku-slides-agent/src/instructions/`. A file is read
again at each new conversation (`router.md` and `recap.md` at each routed turn, `fulfilment.md`
at app start); one that is unreadable or not UTF-8 is ignored
(logged). The `system-prompt` of the omp preset is in its `args`.

```sh
just agent-smoke fixtures/roadmap.json "Make the title of slide 2 punchier"   # real agent (network, account)
```


## Replay and judge

`oku-slides replay` replays a list of prompts step by step with a real agent, renders every
step, has a multimodal LLM judge score it, and writes an HTML report; `replay train` lets an
optimizer agent tune instruction and pack variants against those scores. It is a local bench,
never part of CI: runs are slow, cost money and vary from one run to the next. Design:
`docs/superpowers/specs/2026-11-30-replay-eval-design.md`.

### Scenario file

One TOML file; every path in it is relative to its folder and must stay inside it.

```toml
name = "bakery-pitch"
locale = "en"                    # UI locale of the run
theme = "pro"                    # optional: theme of the starting deck
reference_dir = "renders"        # optional: final reference PNGs (s01.png, s02.png…)

[defaults]
confirm = "accept"               # accept | refuse: confirmations no rule answers
choice = "flag"                  # flag (first option, flagged) | fail (stop the run)
permission = "allow"             # allow | reject: permission asks no rule answers

[weights]                        # optional; these are the defaults
layout_richness = 3
widget_craft = 3
hierarchy_polish = 2
defects = 2
instruction_fidelity = 1
fact_fidelity = 1

[[steps]]
id = 1                           # strictly increasing; gaps are fine
prompt = "We sell sourdough to cafés. Outline a five-slide pitch deck."

[[steps]]
id = 2
prompt = "Start the deck. Ask me if something is unclear."
reference = ["changes/v001.md"]  # what the reference deck did at this step
note = "Cover plus agenda expected."
expect = ["a cover slide", "an agenda listing five sections"]
judge = true                     # default: judged when a slide changed

[[steps.answers]]
match = "audience"               # case-insensitive substring of the question, used once
choice = "Investors"             # option label or index

[[steps.answers]]
match = "confirm"                # a kind (confirm, choice, text, permission): every ask of it
confirm = true

[[steps]]
id = 3
prompt = "Put our logo on every slide: https://example.com/logo.svg"
manual_edit = true               # the reference deck was edited by hand before this step

[[steps.substitute]]
for = "https://example.com/logo.svg"   # what the prompt names
file = "assets/logo.svg"               # attached instead; the prompt is sent unchanged

[[steps]]
id = 4
prompt = "(attachment)"
attachments = []
skip = true
note = "The attachment is not available locally."
```

- Answer rules also take `text = "…"` for free-text questions. An ask no rule answers falls
  back to `[defaults]` and is flagged in `answers.json` and the report. A rule whose label is
  not offered, or a free-text ask with no `text` rule, fails the step and stops the run.
- Steps with no deck effect still run: they build the agent's conversation.
- Unknown keys are refused, and so is a path that is absolute, contains `..`, is missing, or
  leaves the folder through a symlink.

### Commands

```sh
oku-slides replay run scn/scenario.toml                      # every step, the settings' agent, judged
oku-slides replay run scn/scenario.toml --steps 1..20 --no-judge
oku-slides replay run scn/scenario.toml --agent claude --agent codex:o3   # one run per agent
oku-slides replay run scn/scenario.toml --agent claude:claude-haiku-5-5+claude:claude-sonnet-5-5   # routed pair
oku-slides replay run scn/scenario.toml --from 21 --base scn/runs/<stamp>/claude
oku-slides replay judge --scenario scn/scenario.toml scn/runs/<stamp>/claude   # re-judge in place; --final-only: final deck only
oku-slides replay compare scn/runs/<a>/claude scn/runs/<b>/claude              # compare.html
oku-slides replay train scn/scenario.toml --base scn/runs/<stamp>/claude \
  --train 21..40 --holdout 41..50 --max-cost 40
```

- **`run`**: `--agent <preset>[:<model>]` (a preset of `[agent.presets]`; repeatable; default:
  the settings' `simple` and `complex`) or a routed pair `<simple>+<complex>` (each side a
  `<preset>[:<model>]`: the router picks one per turn, as in the app; the run folder is named
  `<simple>+<complex>`, so `compare` sets the routed run beside a simple-only and a complex-only
  run; the pair's run downloads and loads the router model first and fails up front if it
  cannot, and each `step.json` records the route, the agent and the model that ran the step;
  a step the router could not decide, which ran on `complex`, is flagged `router-fallback`), `--steps 23..60|23|23..`, `--from N --base <agent run folder>` (resume
  from that run's checkpoint of the previous step, in a new conversation), `--variant <dir>`
  (checked as in training: `instructions/*.md`, at least one, and `packs/<name>/` only; installed
  for the run only, its hash recorded in `run.json`), `--keep-pins` (by default, before the first
  step, the start deck takes every pack and theme update the run's library offers, through the
  packs panel's own "Use mine" and theme update: a scenario deck or checkpoint stays pinned to
  the versions it was saved with otherwise, so new base widgets never reach the agent; with
  `--variant`, its packs are adopted too; `run.json` records `packs_updated` and each pin moved,
  `from` and `to`; a refused update fails the run; `--keep-pins` freezes the pins, for a run to
  compare with an older one made that way), `--out <dir>` (default:
  `runs/` beside the scenario), `--step-timeout-ms` (default 15 minutes), `--no-judge`, `--fulfilment-judge <preset[:model]>` (the in-loop
  fulfilment judge of the app, on a preset that declares `confine`; off without the flag, whatever
  the app settings say; `run.json` records it in `meta.fulfilment_judge` and, per step, its cost
  and outcomes in `fulfilment`; its cost is added to the run's cost, and `compare` prints, per
  run, the judge's cost, its share of the known cost of the agent and the judge together (the
  scoring judge left out, with how many steps of unknown agent or judge cost it lacks) and how many judgements found items, nothing or failed, and how many
  hold an outcome a newer app wrote; it is not the scoring `--judge`).
  Each agent run gets fresh temporary data, decks and instruction folders; your own are never
  touched. The output folder is refused inside a git work tree unless git ignores it.
- **Judge flags** (`run`, `judge`, `train`): `--judge "<command>"` (split like a shell line,
  never run through a shell; default `claude -p`), `--judge-model` (default `opus`; pick one
  none of the compared agents uses), `--judge-samples N` (calls averaged per pass),
  `--final-judge-samples N` (calls averaged on the final deck; default: `--judge-samples`),
  `--judge-timeout` (300 s per step), `--final-judge-timeout` (900 s for the final deck). The
  judge scores six criteria from 1 to 5, weighted into a headline; an invalid answer is retried
  once, then the step is recorded unjudged with the raw output. A step's judge sees the slides
  that changed, with their pages, plus the deck's unchanged contents slide and chapter dividers
  (by layout kind, at most 8, contents first) as context to check structure and page
  references, never scored.
- **Report**: `run` and `judge` write `report.html` in the agent run folder: per step the
  prompt, note, substitutions, slide thumbnails, scores, judge comments and answers given
  (flagged ones marked), then the final deck beside the reference renders.
- **`compare`**: two or more agent run folders (the first is the baseline for deltas); refused
  when they differ in scenario, start step, checkpoint, judge model, rubric or `--keep-pins`
  (the versions adopted may differ). `--out` sets
  the HTML file (default `compare.html` beside the first run's folder). It prints, for each run
  where the router fell back, how many steps did, so a routed run that ran as complex-only is
  not mistaken for a good one. The context slides changed the rubric (t-1991): re-judge runs
  judged before (`replay judge`) to compare them with newer ones.
- **`train`**: `--train` and `--holdout` ranges, `--max-cost <USD>` (no iteration starts past
  it), `--iterations` (default 8), `--base` (a run holding the checkpoints of the steps before
  the train and the holdout ranges), `--variant <start dir>` (default: the built-in
  instructions), `--keep-pins` (as for `run`; the adoption is on every replay, the base run
  keeps its pins), `--optimizer "<command>"` (default `claude -p`), `--optimizer-timeout` (1800 s),
  `--allow-unknown-cost`, `--judge-samples` (steps, default 1), `--final-judge-samples` (at
  least 2, default 4). The baseline replays the
  train range twice and the holdout once; each iteration the optimizer edits a copy of the
  best variant, which is replayed and kept only if it beats the best by more than the noise
  margin with no holdout or agent regression. The margin is 1.645 standard errors of the
  difference (at least 0.1): the variance of a range's headline is the judge's (its final
  samples' variance pooled over every judged range, over the samples per deck) or the
  replay's (the baseline's two train replays), whichever is larger. Training stops after three iterations without
  gain. The repository is never changed: promote a variant by hand (instructions into
  `crates/oku-slides-agent/src/instructions/`, packs into `typst/oku-slides/packs/`).
  `--resume` goes on with the training already in `<out>` after an interruption, with the same
  scenario, ranges, agents, judge, samples, start variant, `--keep-pins` and `--base`
  checkpoints, or it is refused; a training an older version wrote cannot be resumed. Completed iterations are kept as logged; a failed baseline is
  redone, reusing each finished, judged run of the start variant made with the same options
  (`train.json` lists them under `resumes`); a run that failed is replayed, never patched. An
  interrupted iteration's `variant-NN/` and `evidence-NN/` are renamed `*-interrupted-K` and
  the iteration is redone. `--iterations` and `--max-cost` count the whole training, spent
  cost included.

`just replay-smoke` runs the whole pipeline against the fake agent and a fake judge.

### Output

```
<out>/<UTC stamp>/
  matrix.json, report.html        # several --agent: the agents side by side
  <agent>/
    run.json                      # git commit, preset, model, variant hash, range, judge, steps
    report.html
    reference/                    # reference files copied for the judge
    step-001/
      slides/01-<slide id>.png    # every slide, 960×540
      deck.json                   # session snapshot
      deck.oku-slides.pdf         # checkpoint used by --from
      transcript.jsonl answers.json usage.json judge.json step.json
```

Each step of `run.json` also counts the slide lint after it (`lint`: underfilled, empty body, overflow,
overlap, placeholder, title count and param findings, the deterministic checks the agent sees in its write replies);
the reports print them (with how many block, as the lint's own severity says: `lint_blocking`; the
advisories, underfilled, empty body, overlap and title count, are in the per-rule counts only), and `compare`
puts the last step's number of blocking findings beside each agent (advisories are not in it),
its difference with the first run in red when it grows. A run recorded before `lint_blocking`
existed has the counts but not that number: it is unknown, so `compare` shows `-` and the report
names no blocking count, rather than guessing it from the rules. A step also keeps its input tokens split
by prompt cache (`cache`: `input`, `read`, `write`, as the agent reports them; absent when the
agent reports no cache read or write). The report shows each step's cache read share,
`read / (input + read + write)` (assuming, as Claude agents report it, that `input` excludes
the cache), and the run's over all its replayed steps; `compare` shows each agent's, or `-` in
the page and an "unknown" line in the terminal when a step's is unknown.

`train` writes into `<out>` (default `train/` beside the scenario): `train.json`,
`report.html` (score curve, iterations, best variant's diff), `variant-NN/`,
`evidence-NN/` (what each optimizer call was shown), `iteration-NN.md` and the replays under
`runs/`.

### Cost

Every agent turn, judge call and optimizer call is billed by its provider. `run.json` keeps
the cost of each turn and judge pass, and the report sums them; a missing cost shows as
unknown, never as zero. A full
scenario of a hundred prompts or more takes hours; replay a range (`--steps`, or `--from`
with `--base`) to iterate. Each judge sample is one call per judged step plus one for the
final deck, so `--judge-samples` and `--final-judge-samples` multiply the judge cost.
`replay judge --final-only` judges only the final deck. `train` costs at least three
range replays for the baseline plus one or two per iteration, each final deck judged with
`--final-judge-samples` samples; `--max-cost` caps it, and an unknown cost stops it unless `--allow-unknown-cost`.
`train.json` holds the cost spent after every replay and optimizer call, so an interrupted
training's cost is known and `--resume` counts it against `--max-cost`.

### Privacy

Transcripts, prompts, attachments, reference files and slide renders go to the providers of
the replayed agents, of the judge and of the optimizer. Do not replay client material with
an agent or model its owner has not cleared. Keep scenarios and runs of real decks in a
git-ignored folder.

- The default judge runs `claude -p --restricted --strict-mcp-config --permission-mode dontAsk`
  with the Read tool only, allowed under the run folder, in that folder; the reference files it
  needs are copied there.
- The default optimizer runs the same way with Read, Write and Edit, writes allowed only under
  its variant folder, working in that folder plus a copy of its evidence.
- `--restricted` loads no user, project or local settings file, confines the file tools to the
  working folders and refuses a bypass mode; `--strict-mcp-config` skips MCP servers.
- That confinement is enforced by `claude`, not by Oku. Managed settings and a `--settings`
  argument still apply, and an enclosing project's `CLAUDE.md` or `AGENTS.md` may still be read.
- A custom `--judge` or `--optimizer` command gets none of these flags: it can read, and
  write, anything your user can.
- Around each optimizer call, a write guard fingerprints the scenario folder, the training
  folder, the `--base` run, the start variant, the evidence and the repository state, and stops
  training on any change. It only detects, after the fact, and only under those roots.
