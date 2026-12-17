cli-reading = reading { $path }
cli-invalid-deck = invalid deck: { $path }
cli-deck-valid = valid deck: { $slides } slides
cli-deck-issue = issue { $code }: { $issue }
cli-rendered = { $pages } pages → { $out } (compilation { $compile }, SVG { $svg })
cli-asset-added = asset { $path } → { $id }
cli-saved = { $path }: { $pages } pages, PDF { $pdf } KB, sources { $sources } KB
cli-opened = { $path }: { $slides } slides, { $assets } assets, { $fonts } fonts
cli-extracted = extracted to { $dir }
cli-knowledge-extracted = knowledge: { $files } files, { $images } images in { $dir }
cli-stripped = { $path }: copy without sources
cli-pdf-modified = the PDF was changed by another tool after Oku Slides
cli-tag-bases-unsaved = { $path }: saved without the data of the tagged versions { $tags }: reading them at those tags will fail in this file
cli-iterations = --iterations must be > 0
cli-no-block = the deck has no block to edit
cli-blob-missing = sources blob not found
cli-roundtrip-mismatch = the reread deck differs from the saved one
cli-bench-world = building the world (fonts)       { $time }
cli-bench-first = first compilation               { $time }  ({ $pages } pages)
cli-bench-same = recompilation without change    { $time }
cli-bench-edited-text = Edited text { $n }
cli-bench-edit = recompilation after set_text    { $time }
cli-bench-svg = SVG of every slide              { $time }  ({ $each } per slide)
cli-bench-pdf = PDF export                      { $time }  ({ $size } KB)
cli-bench-embed = embedding the sources blob      { $time }
cli-bench-extract = reading the blob back           { $time }
cli-bench-roundtrip = deck round trip                 identical
cli-bench-history = history step                       { $mean } ms on average, p50 { $p50 } ms
cli-serving = Oku Slides (dev) at http://{ $host }:{ $port }
cli-serving-token = open { $url } (the token is valid until the server stops)
cli-models-dir = dictation models: { $dir }
cli-stopped = server stopped
cli-not-found = not found
cli-bad-request = invalid request: { $reason }
cli-sse-full = too many event streams already open
cli-forbidden = request refused: it does not come from the local interface
cli-unauthorized = request refused: missing or wrong access token
cli-exposed = listening on { $host }: the server is reachable from the network; only clients that present this launch's token are served. Keep [serve] host on 127.0.0.1 unless you need the network
cli-imported = { $path }: { $slides ->
       [one] { $slides } slide
      *[other] { $slides } slides
    }, { $pages ->
       [one] { $pages } page
      *[other] { $pages } pages
    }, { $losses ->
       [one] { $losses } loss
      *[other] { $losses } losses
    }, { $requests ->
       [one] { $requests } widget request
      *[other] { $requests } widget requests
    }
cli-import-write-failed = could not write the imported deck { $path }
cli-import-hifi-no-target = --pack and --theme belong to retrofit mode: the high-fidelity import (--mode hifi) generates its own pack and theme
cli-import-reference-hifi-only = --reference belongs to hifi mode: a retrofit import is not compared with a reference render
cli-import-scored = Visual gap to { $witness }: { $mean } on average, { $above ->
    [0] no slide
    [one] { $above } slide
   *[other] { $above } slides
} above { $threshold }
cli-import-unscored = { $reason }

cli-about = Render and store Oku Slides decks
cli-arg-fonts = Extra font folder (TTF/OTF); default: paths.fonts in the settings
cli-cmd-check = Check a deck and its knowledge base
cli-arg-deck = Deck (JSON or .oku-slides.pdf)
cli-cmd-render = Render each slide to SVG, with the element boxes
cli-arg-input = deck.json or .oku-slides.pdf file
cli-arg-out = Output folder
cli-arg-theme = Replace the deck's theme: a built-in or library theme, by namespace, id or name
cli-cmd-save = Save a deck as .oku-slides.pdf (PDF + sources blob)
cli-arg-output = File to write
cli-arg-assets = Asset folder: each file becomes a sha256:… asset
cli-arg-embed-fonts = Also embed the --fonts fonts in the sources
cli-cmd-open = Reopen an .oku-slides.pdf: extract the deck, its assets and its knowledge base
cli-arg-extract = Folder to write deck.json, assets/, fonts/ and the knowledge base (knowledge/) into; existing files are overwritten, none are deleted
cli-cmd-strip = Copy an .oku-slides.pdf without its sources blob
cli-cmd-bench = Measure compilation and export times
cli-arg-iterations = Measurements per step
cli-cmd-schema = Print the JSON schema of the operations
cli-cmd-serve = Development server: the interface in a browser, without Tauri
cli-arg-serve-input = Deck to open (.oku-slides.pdf or .json)
cli-arg-port = Port; default: serve.port in the settings
cli-arg-ui = Folder of the built interface (ui/dist)
cli-cmd-usage = Sum the agent usage recorded in decks
cli-arg-usage-decks = Decks (.oku-slides.pdf or JSON); a turn found in several counts once
cli-arg-usage-by = Group rows by day, month, model, agent, tab or deck (UTC days)
cli-arg-usage-since = First UTC day kept (YYYY-MM-DD)
cli-arg-usage-until = Last UTC day kept (YYYY-MM-DD)
cli-arg-usage-json = Print the report as JSON
cli-cmd-import = Import a PowerPoint presentation (.pptx) as an .oku-slides.pdf deck
cli-arg-pptx = PowerPoint presentation (.pptx)
cli-arg-mode = retrofit: the content on an existing pack and theme; hifi: faithful copy, on a pack and theme generated for it
cli-arg-pack = Layout pack for retrofit (namespace, id or folder); repeatable, default essentiel
cli-arg-import-theme = Target theme: a built-in or library theme, by namespace, id or name; default: the default theme
cli-arg-report = Also write the import report (JSON): losses, fallbacks, coverage
cli-arg-no-system-fonts = In hifi mode, do not look for the presentation's fonts among the system fonts
cli-arg-reference = In hifi mode, compare each slide with a reference render of the presentation: auto (the default: [import] witness, office2pdf unless set), office2pdf, soffice (LibreOffice) or not (none)

cli-cmd-replay = Replay a scenario's prompts against an agent, step by step
cli-cmd-replay-run = Replay the scenario's steps with one agent: slide pictures, checkpoint, answers and cost of each step
cli-arg-replay-scenario = Scenario file (scenario.toml)
cli-arg-replay-agent = Agent preset of the settings, with an optional model (preset:model); two joined by + (simple+complex) run the turn router between them; default: the targets of the settings
cli-arg-replay-steps = Steps to replay: 23..60, 23 or 23..
cli-arg-replay-from = Replay from this step to the end, resuming on the checkpoint of --base
cli-arg-replay-base = Agent folder of an earlier run whose checkpoint the replay resumes on
cli-arg-replay-variant = Folder whose instructions/ and packs/ are installed for the run
cli-arg-replay-keep-pins = Keep the packs and themes the start deck or checkpoint pins, instead of moving them to the library's current version before the first step
cli-arg-replay-fulfilment-judge = Fulfilment judge of the run, as preset or preset:model; its preset must declare confine; off unless given, never taken from the app settings
cli-arg-replay-out = Folder of the runs; default: runs/ next to the scenario
cli-arg-replay-step-timeout = Time given to each step, in milliseconds
cli-cmd-replay-judge = Judge a run folder again, in place, against the rubric
cli-arg-replay-run-dir = Agent folder of the run to judge
cli-arg-replay-judge-final-only = Judge only the final deck; the steps' old verdicts are dropped
cli-arg-replay-judge = Judge command, split like a shell line but never run through a shell; default: claude -p
cli-arg-replay-judge-model = Model of the default judge command
cli-arg-replay-judge-samples = Judge calls per pass, averaged (at least 1)
cli-arg-replay-final-judge-samples = Judge calls on the final deck, averaged (default: --judge-samples)
cli-arg-replay-judge-timeout = Time given to the judge for each step, in seconds
cli-arg-replay-final-judge-timeout = Time given to the judge for the final deck, in seconds
cli-arg-replay-no-judge = Do not judge the run
cli-replay-step = Step { $step } done in { $seconds } s, changed slides: { $changed }
cli-replay-packs-updated = Pack and theme updates adopted at the start, pins moved: { $count }
cli-replay-model-not-used = { $used ->
    [none] The agent offers no model choice: model { $asked } was not used.
   *[other] The agent ran on model { $used }, not { $asked }: give a model id the agent offers.
}
cli-replay-done = Run written to { $dir }. Steps: { $steps }, known cost: { $cost } USD, steps of unknown cost: { $unknown }, flagged answers: { $flagged }
cli-replay-judge-step = Step { $step } judged: { $headline }/5
cli-replay-judge-step-unjudged = Step { $step } not judged: { $reason }
cli-replay-judge-final = Final deck judged: { $headline }/5
cli-replay-judge-final-unjudged = Final deck not judged: { $reason }
cli-replay-judged = Run { $dir } judged again. Known cost: { $cost } USD, passes of unknown cost: { $unknown }
cli-replay-no-manifest = no manifest.json in the pack folder
cli-replay-stack-closed = the agent stopped sending events before the turn ended
cli-replay-no-tab = the replay workspace has no tab
cli-replay-error-read = Cannot read { $path }: { $message }
cli-replay-error-toml = { $path } is not a valid scenario: { $message }
cli-replay-error-missing-file = File { $path } of step { $step } not found
cli-replay-error-path-outside-scenario = Path { $path } of step { $step } is outside the scenario folder
cli-replay-error-unsorted-steps = Step { $step } is out of order: step ids must increase
cli-replay-error-empty-scenario = Scenario { $path } has no step
cli-replay-error-bad-range = Invalid step range “{ $text }”: expected 23..60, 23 or 23..
cli-replay-error-bad-weights = Invalid score weights: { $reason }
cli-replay-error-unanswered-ask = No rule or default answers the agent's question “{ $question }”
cli-replay-error-choice-not-offered = The answer to “{ $question }” is not among its options: { $labels }
cli-replay-error-rule-kind-mismatch = Rule { $rule } for “{ $question }” sets { $field }, which a { $ask } question does not take
cli-replay-error-bad-agent = Invalid agent “{ $text }”: expected preset, preset:model, or two of them joined by +
cli-replay-error-run-record-invalid = Invalid run record { $path }: { $message }
cli-replay-error-write = Cannot write { $path }: { $message }
cli-replay-error-unknown-preset = No agent preset “{ $preset }”; known presets: { $known }
cli-replay-error-pack-refused = Pack { $pack } refused: { $diagnostics }
cli-replay-error-out-dir-tracked = Output folder { $path } is in a git repository and not ignored: add it to .gitignore or choose another folder
cli-replay-error-out-dir-check = Cannot tell whether git tracks output folder { $path }: { $message }
cli-replay-error-missing-checkpoint = Cannot resume: the checkpoint of step { $step } is missing ({ $path })
cli-replay-error-step-failed = Step { $step } failed: { $error }; run.json keeps the steps done
cli-replay-error-theme-refused = Theme “{ $theme }” cannot be applied: { $message }
cli-replay-error-pack-update-refused = The start deck refused a pack or theme update: { $message }
cli-replay-error-no-step-in-range = No step of the scenario in { $range }
cli-replay-error-run-exists = Run folder { $path } already exists
cli-replay-error-verdict-parse = The judge's answer is not a valid verdict: { $message }
cli-replay-error-judge-error = The judge failed: { $message }
cli-replay-error-judge-timeout = The judge did not answer within { $seconds } s
cli-replay-error-child-timeout = The command did not end within { $seconds } s
cli-replay-error-child-failed = The command failed ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = The command wrote more than { $limit } bytes
cli-replay-error-child-spawn = Cannot start { $program }: { $message }
cli-replay-error-bad-judge-command = Invalid judge command “{ $text }”: { $message }
cli-replay-error-judge-not-found = Judge program { $program } not found
cli-replay-error-scenario-mismatch = Run { $run } is not a run of scenario { $scenario }: { $reason }
cli-replay-error-duplicate-agent = Agent { $agent } is given twice: each agent needs its own run folder
cli-replay-error-agents-failed = Agents failed: { $agents }
cli-replay-error-router-unavailable = The turn router cannot run: { $message }
cli-cmd-replay-compare = Compare runs side by side in an HTML page: scores, deltas against the first run, cost and slide pictures
cli-arg-replay-compare-runs = Agent folders of the runs to compare (at least two); the first is the reference of the deltas
cli-arg-replay-compare-out = HTML file to write; default: compare.html beside the first run's folder
cli-replay-compare-row = { $agent }: overall score { $headline } ({ $delta } against the first run), mean of the steps { $steps }, cost { $cost } USD, turns of unknown cost: { $unknown }, flagged answers: { $flagged }
cli-replay-compare-routes = { $agent }: simple { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } fallback
   *[other] { $fallbacks } fallbacks
}
cli-replay-compare-cache = { $agent }: { $share } % of the input read from the prompt cache
cli-replay-compare-cache-unknown = { $agent }: cache read share unknown (a step without cache counts)
cli-replay-compared = Comparison written to { $path }
cli-replay-agent-failed = { $agent } failed: { $error }
cli-replay-error-compare-too-few = At least two runs are needed to compare them
cli-replay-error-compare-mismatch = These runs cannot be compared: they differ in { $field }
replay-report-started = started { $at }
replay-report-judge = judge { $model } · rubric { $rubric }
replay-report-not-judged = not judged
replay-report-resumed = Resumed at step { $step } from the checkpoint { $checkpoint } of { $run }
replay-report-totals = Totals
replay-report-cost = cost { $cost } USD
replay-report-unknown-turns = { $unknown } turns of unknown cost
replay-report-duration-flagged = duration { $seconds } s · flagged answers: { $flagged }
replay-report-seconds = { $seconds } s
replay-report-cache = cache read { $share } %
replay-report-fulfilment = { $agent }: fulfilment judge cost { $cost } USD ({ $share } % of agent and judge cost, { $unknown } of unknown cost), found { $found }, nothing { $nothing }, failed { $failed }, unrecognized { $other }
replay-report-step = Step { $id }
replay-report-skipped = skipped
replay-report-manual-edit = manual edit
replay-report-step-unknown = (step not in the scenario)
replay-report-reference-text = Reference text
replay-report-reference = Reference
replay-report-substitutions = Substitutions
replay-report-slides = Slides
replay-report-judge-title = Judge
replay-report-answers = Answers
replay-report-warning = warning: { $text }
replay-report-stopped = stopped: { $reason }
replay-report-error = error: { $text }
replay-report-deck = Deck
replay-report-final-deck = Final deck
replay-report-verdict = headline { $headline }/5 · spread { $spread } · samples { $samples }
replay-report-sample = Sample { $n }
replay-report-slide-comment = slide { $slide }: { $comment }
replay-report-unjudged = not judged: { $reason }
replay-report-raw-output = Raw judge output
replay-report-layout-richness = layout richness
replay-report-widget-craft = widget craft
replay-report-hierarchy-polish = hierarchy polish
replay-report-defects = defects
replay-report-instruction-fidelity = instruction fidelity
replay-report-fact-fidelity = fact fidelity
replay-report-picture-unavailable = { $caption } (picture unavailable)
replay-report-flagged = flagged (default)
replay-report-comparison = Comparison
replay-report-comparison-title = Comparison - { $scenario }
replay-report-vs-first = Scores against the first run
replay-report-col-agent = agent
replay-report-col-headline = headline
replay-report-col-steps-mean = steps mean
replay-report-col-cost = cost (USD)
replay-report-col-duration = duration
replay-report-col-flagged = flagged answers
replay-report-col-routes = routes
replay-report-routes = simple { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } fallback
   *[other] { $fallbacks } fallbacks
}
replay-report-col-lint = slide lint
replay-report-col-cache = cache read
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] slide lint: no findings
   *[other] slide lint: { $counts }
}
replay-report-lint-blocking = { $errors } blocking
replay-report-step-missing = step not in this run
replay-report-final-decks = Final decks
replay-report-cost-unknown = { $cost } (+{ $unknown } turns of unknown cost)
replay-report-train-title = Training
replay-report-train-best = best variant { $path }
replay-report-train-curve = Train score per iteration
replay-report-train-iterations = Iterations
replay-report-train-col-train = { $agent } train
replay-report-train-col-holdout = { $agent } holdout
replay-report-train-col-kept = kept
replay-report-train-col-reason = reason
replay-report-train-col-rationale = rationale
replay-report-train-diff = Best variant against the start variant
replay-report-train-binary = Binary file, not shown
replay-report-train-unchanged = The best variant is the start variant
cli-replay-error-variant-layout = Variant { $path } refused: { $reason }
cli-replay-error-bad-train-config = Invalid training option: { $reason }
cli-replay-error-baseline-failed = The baseline replay gave no score: { $reason }
cli-replay-error-train-not-resumable = The training cannot be resumed: { $reason ->
       [no-setup] its train.json predates --resume and records no setup
       [older-format] its train.json was written by an older version, whose scores this one cannot read
       [scenario-differs] the scenario differs from the training's
       [train-range-differs] the train range differs from the training's
       [holdout-range-differs] the holdout range differs from the training's
       [start-variant-differs] the start variant differs from the training's
       [judge-differs] the judge differs from the training's
       [judge-samples-differ] the number of judge samples differs from the training's
       [final-judge-samples-differ] the number of judge samples on the final deck differs from the training's
       [rubric-differs] the rubric differs from the training's
       [pins-frozen-in-training] the training froze its pins: resume it with --keep-pins
       [pins-adopted-in-training] the training adopted the library's pins: resume it without --keep-pins
       [train-base-differs] the checkpoint the train range starts from differs from the training's
       [holdout-base-differs] the checkpoint the holdout range starts from differs from the training's
       [agents-differ] the agents differ from the training's
       [baseline-scores-missing] its baseline scores are missing
       [scores-mismatch] its scores do not match its agents
       [note-missing] its note { $path } is missing
      *[best-variant-changed] the best variant { $path } changed since it was kept
    }
cli-replay-error-unknown-cost = { $turns } turns or calls have an unknown cost: pass --allow-unknown-cost to keep training
cli-replay-error-optimizer-wrote-outside = The optimizer changed { $path }, outside its variant folder: training stopped
cli-replay-error-optimizer-failed = The optimizer failed: { $message }
cli-replay-error-child-io = Cannot read the output of { $program }: { $message }
cli-replay-error-guard-too-many-files = { $root } holds more than { $limit } entries to watch during training
cli-replay-error-judge-samples-too-few = Training needs at least 2 final judge samples, not { $samples }
cli-replay-error-base-step-failed = Step { $step } of the base run { $path } failed: it cannot be resumed from
cli-cmd-replay-train = Train instruction and pack variants: an optimizer proposes them, replays and the judge score them
cli-arg-replay-train-base = Agent folder of an earlier run whose checkpoints both ranges resume on
cli-arg-replay-train-train = Steps the variants are trained on: 23..60, 23 or 23..
cli-arg-replay-train-holdout = Steps held out to check that a variant does not regress
cli-arg-replay-train-iterations = Most iterations after the baseline
cli-arg-replay-train-max-cost = Cost cap in USD: no iteration starts once it is reached
cli-arg-replay-train-out = Folder of the training; default: train/ next to the scenario
cli-arg-replay-train-variant = Start variant folder (instructions/ and packs/); default: the built-in instructions
cli-arg-replay-train-optimizer = Optimizer command, split like a shell line but never run through a shell; default: claude -p
cli-arg-replay-train-optimizer-timeout = Time given to the optimizer for each proposal, in seconds
cli-arg-replay-train-final-judge-samples = Judge calls on each range's final deck, averaged (at least 2)
cli-arg-replay-train-allow-unknown-cost = Keep training when some calls report no cost
cli-arg-replay-train-resume = Resume the training already in the output folder, reusing its finished, judged runs
cli-replay-train-done = Training written to { $dir }. Iterations: { $iterations }, best variant: { $best }, known cost: { $cost } USD, calls of unknown cost: { $unknown }
cli-replay-error-bad-optimizer-command = Invalid optimizer command “{ $text }”: { $message }
cli-replay-error-optimizer-not-found = Optimizer program { $program } not found
