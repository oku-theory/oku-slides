# Oku Slides

**Say it, see it on a slide.** Oku Slides is a desktop presentation editor you drive by
voice. You describe what you want, an AI agent of your choice builds and edits the slides,
and the result is a plain PDF that anyone can open and that Oku Slides can open again to
keep editing.

> **Beta.** Oku Slides is under active development: expect rough edges, and keep copies
> of decks that matter. Feedback and bug reports are welcome in
> [Issues](https://github.com/oku-theory/oku-slides/issues).

![The Oku Slides workspace: the slide in the middle, its thumbnails below, and the agent thread on the right after an edit it just applied](docs/images/workspace.png)

## Why Oku Slides

### Hands-free slides

Making slides is mostly layout work: aligning, resizing, restyling, keeping twenty slides
consistent. Oku Slides lets you skip it. Dictate an idea ("add a slide comparing our three
plans, as a table") and the agent does the layout. Every action in the app can be asked
of the agent, settings included, so you can build a whole deck without touching the
keyboard or the mouse, and still edit by hand whenever you prefer.

### Open, portable decks

An Oku Slides deck is a `.oku-slides.pdf` file. Any PDF viewer shows it as is, so you can
send it, print it or present it anywhere. Inside, the PDF carries its own sources (slides,
fonts, images, layouts, theme and full history), so Oku Slides reopens it as an editable
deck. No account, no cloud, no proprietary format: your decks live in your folders.
Two copies edited separately merge without conflicts.

For an example, open [the Oku Slides presentation](docs/oku-slides-presentation.oku-slides.pdf):
it reads as a regular PDF, and Oku Slides opens it as an editable deck.

### Software as a harness

Oku Slides does not ship its own AI. It is a **harness for agents**: it gives an agent the
tools to read and edit a deck, and the guardrails that keep you in control.

- **Bring your own agent.** Claude, Codex, Gemini and omp come preconfigured; any agent speaking
  the [Agent Client Protocol](https://agentclientprotocol.com) works.
- **Narrow, safe tools.** The agent gets no file system or terminal access from Oku Slides:
  it works only through the app's own tools, served locally with a token per tab.
- **Everything undoes.** A whole agent turn is a single ⌘Z.
- **You decide what can't be undone.** Saving, deleting or changing app settings waits for
  your confirmation, by click or by voice.
- **Decisions stay yours.** The agent asks questions in place, proposes variants side by
  side, and exposes live settings you can tweak.

The app is the stable, well-tested part; the agent is interchangeable. As agents improve,
Oku Slides improves with them, without giving up control of your documents.

## Features

- **Voice dictation, on device.** Parakeet running
  locally (25 European languages); voice detection, sentence-by-sentence transcription. Optionally
  OpenAI or Azure OpenAI for company setups.
- **Agent editing.** One conversation per tab, several tabs working at once, questions and
  variants rendered right on the slide, an optional detached agent window for a second screen.
- **Hand editing.** Select, move, resize and edit text directly on the slide; a snapping
  grid keeps everything aligned; full keyboard shortcuts.
- **Charts and tables.** Charts rendered as vector graphics, tables with headers, stripes
  and alignment, and a data grid to edit both. A chart converts to a table and back.
- **Layouts, themes and widgets.** Layout packs, themes built from design tokens (Papier,
  Pro and Neutre built in), and custom widgets written in [Typst](https://typst.app),
  edited with a live preview.
- **PowerPoint import.** Open a `.pptx` either as a faithful copy or remapped onto your own
  layouts and theme; the agent can then fine-tune the slides that differ most from the
  original.
- **History and merge.** Every version is stored in the file: walk back through it, restore
  one, or merge two copies of the same deck.
- **Tabs, windows, autosave.** One deck per tab, several windows, everything restored at
  next launch; every change is saved automatically.
- **20 interface languages.** The agent answers in yours.
- **Command-line tool.** Render, import, extract or strip decks from scripts.

## Getting started

1. Download the latest version for macOS 13.4 or later (Apple Silicon), Windows 10 or later,
   or Linux with glibc 2.39 or later (Ubuntu 24.04, Debian 13, Fedora 40 or newer) from
   [Releases](https://github.com/oku-theory/oku-slides/releases). The app updates itself.
   On macOS 12 or an Intel Mac, use
   [v10.3.1](https://github.com/oku-theory/oku-slides/releases/tag/v10.3.1), the last version
   for them, and decline its update offers.
2. Pick an agent. Claude is the default; Codex, Gemini or omp can be chosen instead (ask the
   agent, or see [configuration](docs/configuration.md)). Each agent needs its own account.
3. Press **⌘D** (or the mic) and speak. Your words land in a draft in the right panel:
   review it, then send it to the agent with **⌘↩**. You can also type an instruction
   with **⌘K**.
4. Your deck is saved automatically in `Documents/Oku Slides`. Share the `.oku-slides.pdf`
   as is.

Press **⌘?** in the app for the built-in help.

## Configuration

Settings live in an optional `config.toml` in the app data folder
(`~/Library/Application Support/me.dartiguenave.oku-slides/` on macOS, the XDG data folder on
Linux, `APPDATA` on Windows). Write only the keys you change: everything else keeps the
embedded default, and tables merge key by key. The file is read at launch; a key that does
not parse stops the launch and names the key. Any key can also be set by an environment
variable, `OKU_SLIDES_<SECTION>__<KEY>` (e.g. `OKU_SLIDES_AGENT__COMPLEX=codex`).

```toml
[paths]
decks = "/Users/julie/Slides"    # where new decks are saved (absolute path, no ~)
fonts = "/Users/julie/Fonts"     # extra TTF/OTF fonts

[i18n]
locale = "en"                    # absent: the system language

[author]
name = "Julie"                   # recorded in each deck's history

[stt.vad]
pause = 1.0                      # longer pause before a dictated sentence ends (s)
```

### A single agent

An agent turn goes to one of two targets, `simple` and `complex`. Each is `preset` or
`preset:model`, where `preset` is a key of `[agent.presets]` (`claude`, `codex`, `gemini` and
`omp` are built in) and `model` is a value of that agent's ACP model option. When both are
equal (the default), that agent handles every turn:

```toml
[agent]
simple = "codex"
complex = "codex"
```

Any agent speaking ACP can be added as a preset; it gets only the Oku Slides tools:

```toml
[agent]
simple = "mine"
complex = "mine"

[agent.presets.mine]
name = "My agent"                # shown in the app
command = "/usr/local/bin/my-acp-agent"
args = ["--acp"]
```

### A simple and a complex agent

When `simple` and `complex` differ, a local turn router sends each turn to one of them: quick
edits to a fast, cheap model, the rest to a stronger one. A turn whose probability of being
simple exceeds `router_threshold` (strictly between 0 and 1) goes to `simple`; a turn the
router cannot decide goes to `complex`.

```toml
[agent]
simple = "claude:claude-haiku-5-5"
complex = "claude:claude-sonnet-5-5"
router_threshold = 0.168         # default; higher sends fewer turns to `simple`
```

The two targets may use different agents (`simple = "gemini"`, `complex = "claude"`). A model
may contain `/` and `:`: the split is at the first `:` (`omp:deepseek/deepseek-chat:v3`).

### The judge agent

After a turn that changed the deck in answer to a request listing several items, a fast
*fulfilment judge* compares the request with a text outline of the deck and names the items
missing or only partly applied. The agent gets those findings in its deck review, to check and
fix before the turn ends; when nothing is missing and the deck has no warning, it gets no
review at all. Meanwhile the turn shows "Checking the request…". The judge is a third target,
in the same `preset[:model]` form, run in its own agent process with no tools, at most one
call per turn, within 20 seconds. Empty (the default) turns it off:

```toml
[agent]
simple = "claude:claude-haiku-5-5"
complex = "claude:claude-sonnet-5-5"
fulfilment_judge = "claude:claude-haiku-5-5"   # "" = off
```

Its preset must declare `confine`, which only `claude` does by default; a preset of your own
that runs the Claude Code ACP adapter opts in:

```toml
[agent]
fulfilment_judge = "my-claude:claude-haiku-5-5"

[agent.presets.my-claude]
name = "My Claude"
confine = "claude_code"
command = "npx"
args = ["-y", "@agentclientprotocol/claude-agent-acp@0.81.2"]
```

`OKU_SLIDES_AGENT__FULFILMENT_JUDGE` overrides the setting. When the judge fails (too slow,
an unreadable answer), the review asks the agent to check each item itself, as without a
judge. Three failures in a row set it aside for 10 minutes; one that cannot start or calls a
tool is given up until the app restarts. Its tokens and cost are recorded apart from the
agent's in the deck's usage, and `oku-slides usage` adds them to the turn's.
Design: [fulfilment judge spec](docs/superpowers/specs/2026-12-15-fulfilment-judge-design.md).

### The replay judge

The replay bench (`oku-slides replay`) has its own judge: a multimodal LLM that scores each
replayed step, chosen per command rather than in `config.toml`. The replayed agents are
presets of `config.toml`; the replay judge is a command line, by default `claude -p` confined
to the run folder with the Read tool only, on model `opus`:

```sh
# replay the settings' agents, judged by the default judge
oku-slides replay run scn/scenario.toml

# compare two agents and a routed pair, with a judge model none of them uses
oku-slides replay run scn/scenario.toml \
  --agent claude:claude-sonnet-5-5 --agent codex \
  --agent claude:claude-haiku-5-5+claude:claude-sonnet-5-5 \
  --judge-model claude-opus-5-5 --judge-samples 2 --final-judge-samples 4

# re-judge an existing run with a custom judge command (split like a shell line, no shell)
oku-slides replay judge --scenario scn/scenario.toml scn/runs/<stamp>/claude \
  --judge "/usr/local/bin/my-judge --json"
```

`--judge-model` applies to the default judge; a custom `--judge` command gets none of its
flags or confinement, so it can read and write anything your user can. To measure the
fulfilment judge, pass `replay run --fulfilment-judge claude:claude-haiku-5-5` (off without
the flag, whatever `config.toml` says); `compare` prints its cost, its share of the total and
how many judgements found items, nothing or failed. Timeouts, cost and
privacy: [Replay and judge](docs/usage.md#replay-and-judge).

### Tuning the system prompts

The agent's instructions are eleven Markdown files built into the app
([`crates/oku-slides-agent/src/instructions/`](crates/oku-slides-agent/src/instructions/)):
`agent.md` (core), `deck.md`, `knowledge.md`, `pack.md`, `theme.md`, `widgets.md`,
`design.md`, `import.md`, plus `router.md` (the turn router's prompt) and `recap.md` (how a
target reads the turns the other one ran), which count only when `simple` and `complex`
differ, and `fulfilment.md` (the fulfilment judge's system prompt).

**Overrides, without rebuilding.** A file of the same name in the instructions folder
replaces the built-in text; the others keep theirs. It is read again at each new
conversation (`fulfilment.md` at app start); an unreadable or non-UTF-8 file is ignored and
logged. Lay the folder out as a
replay *variant* (`instructions/*.md`, optional `packs/<name>/`), so the same files serve the
app and the bench:

```toml
[paths]
instructions = "/Users/julie/oku-tuning/instructions"   # e.g. design.md, widgets.md
```

```
oku-tuning/
  instructions/
    design.md        # copy of the built-in file, then edited
    widgets.md
```

Start from the built-in text (`crates/oku-slides-agent/src/instructions/<name>.md`), edit,
open a new conversation in the app and try a turn.

**Measure an override with `replay`.** Replays never read your own instructions folder: each
run gets a fresh one, and `--variant` installs the override in it. Replay the same range with
and without it, from the same checkpoints, then compare the judged scores:

```sh
oku-slides replay run scn/scenario.toml --steps 1..40 --no-judge        # base run: checkpoints
oku-slides replay run scn/scenario.toml --from 21 --base scn/runs/<base>/claude   # built-in
oku-slides replay run scn/scenario.toml --from 21 --base scn/runs/<base>/claude \
  --variant /Users/julie/oku-tuning                                      # with the override
oku-slides replay compare scn/runs/<built-in>/claude scn/runs/<override>/claude   # compare.html
```

**Fine-tune it with `replay train`.** Starting from your override (`--variant`; default: the
built-in text), an optimizer agent (`claude -p`, confined to its variant folder) edits a copy
of the best variant at each iteration. Each copy is replayed on a train range and kept only if
its judged score beats the best by more than the measured noise, with no regression on a
holdout range or on any agent:

```sh
oku-slides replay train scn/scenario.toml --base scn/runs/<base>/claude \
  --agent claude:claude-sonnet-5-5 --variant /Users/julie/oku-tuning \
  --train 21..40 --holdout 41..50 --max-cost 40 --iterations 8      # --resume after a stop
```

The training folder (`train/` beside the scenario) holds `train.json`, `report.html` (score
curve, diff of the best variant against the start) and each `variant-NN/`. Confirm the best
one on steps training never scored (`replay run --from 21 --variant train/variant-NN`, then
`compare`), then adopt it as your override:

```sh
cp train/variant-NN/instructions/*.md /Users/julie/oku-tuning/instructions/
```

Only `instructions/` acts as an override: the app does not read a variant's `packs/<name>/`
from that folder (a replay installs it as a new version of the pack in its own temporary
library). Ship a tuned pack through `typst/oku-slides/packs/`, below.

The app uses it from the next conversation. Training never changes the repository; to ship a
tuned text to everyone, copy it into `crates/oku-slides-agent/src/instructions/` (packs into
`typst/oku-slides/packs/`). Editing `router.md` shifts the router's probabilities: refit
`router_threshold` and judge the routed pair (`--agent <simple>+<complex>`) against each side
alone. Training costs real money and hours: set `--max-cost`, and never replay client material
with an agent, judge or optimizer its owner has not cleared. Full procedure:
[docs/agents/prompt-tuning.md](docs/agents/prompt-tuning.md).

Every section and key, with defaults: [Configuration](docs/configuration.md) and the commented
[`config.default.toml`](crates/oku-slides-platform/src/config.default.toml).

## Documentation

| Guide | Contents |
| --- | --- |
| [Using Oku Slides](docs/usage.md) | Workspace, shortcuts, charts, packs and themes, dictation, the agent |
| [Configuration](docs/configuration.md) | `config.toml`, every setting, environment variables |
| [Development](docs/development.md) | Repository layout, command-line tool, building and testing |
| [Presentation deck](docs/oku-slides-presentation.oku-slides.pdf) | Oku Slides in 12 slides, made with Oku Slides |
| [Architecture decisions](docs/adr/README.md) | Why things are built the way they are |
| [Security](SECURITY.md) | Reporting a vulnerability |

## Building from source

Oku Slides is written in Rust ([Tauri 2](https://tauri.app), [Typst](https://typst.app),
[Loro](https://loro.dev)) with a React + TypeScript interface. With Rust, [Bun](https://bun.sh),
[just](https://just.systems), cmake, the Tauri CLI, Git LFS and, on a Mac, Xcode:

```sh
git lfs install && git clone git@github.com:oku-theory/oku-slides.git && cd oku-slides
just doctor   # check prerequisites
just dev      # run the desktop app in development
```

See [Development](docs/development.md) for everything else.

## Credits

Dictation model: NVIDIA Parakeet TDT 0.6B v3, ONNX export by istupakov, CC-BY-4.0.

## License

Licensed under either of [Apache License 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT),
at your option.
