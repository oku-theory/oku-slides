cli-reading = { $path } lezen
cli-invalid-deck = ongeldige presentatie: { $path }
cli-deck-valid = geldige presentatie: { $slides } dia's
cli-deck-issue = probleem { $code }: { $issue }
cli-rendered = { $pages } pagina's → { $out } (compilatie { $compile }, SVG { $svg })
cli-asset-added = bron { $path } → { $id }
cli-saved = { $path }: { $pages } pagina's, pdf { $pdf } KB, bronnen { $sources } KB
cli-opened = { $path }: { $slides } dia's, { $assets } bronnen, { $fonts } lettertypen
cli-extracted = uitgepakt naar { $dir }
cli-knowledge-extracted = kennis: { $files } bestanden, { $images } afbeeldingen in { $dir }
cli-stripped = { $path }: kopie zonder bronnen
cli-pdf-modified = de pdf is na Oku Slides door een ander programma gewijzigd
cli-tag-bases-unsaved = { $path }: opgeslagen zonder de gegevens van de gelabelde versies { $tags }: ze bij die labels lezen mislukt in dit bestand
cli-iterations = --iterations moet > 0 zijn
cli-no-block = de presentatie heeft geen blok om te bewerken
cli-blob-missing = bronnenblob niet gevonden
cli-roundtrip-mismatch = de opnieuw gelezen presentatie wijkt af van de opgeslagen versie
cli-bench-world = omgeving opbouwen (lettertypen)  { $time }
cli-bench-first = eerste compilatie                { $time }  ({ $pages } pagina's)
cli-bench-same = hercompilatie zonder wijziging   { $time }
cli-bench-edited-text = Bewerkte tekst { $n }
cli-bench-edit = hercompilatie na set_text        { $time }
cli-bench-svg = SVG van elke dia                 { $time }  ({ $each } per dia)
cli-bench-pdf = pdf-export                       { $time }  ({ $size } KB)
cli-bench-embed = bronnenblob insluiten            { $time }
cli-bench-extract = blob teruglezen                  { $time }
cli-bench-roundtrip = heen-en-terug presentatie        identiek
cli-bench-history = stap in de geschiedenis          { $mean } ms gemiddeld, p50 { $p50 } ms
cli-serving = Oku Slides (dev) op http://{ $host }:{ $port }
cli-serving-token = open { $url } (het token is geldig tot de server stopt)
cli-models-dir = dicteermodellen: { $dir }
cli-stopped = server gestopt
cli-not-found = niet gevonden
cli-bad-request = ongeldig verzoek: { $reason }
cli-sse-full = te veel gebeurtenisstromen al geopend
cli-forbidden = verzoek geweigerd: het komt niet van de lokale interface
cli-unauthorized = verzoek geweigerd: toegangstoken ontbreekt of is onjuist
cli-exposed = luistert op { $host }: de server is bereikbaar vanaf het netwerk; alleen clients die het token van deze start tonen, worden bediend. Houd [serve] host op 127.0.0.1 als u het netwerk niet nodig hebt
cli-imported = { $path }: { $slides ->
       [one] { $slides } dia
      *[other] { $slides } dia's
    }, { $pages ->
       [one] { $pages } pagina
      *[other] { $pages } pagina's
    }, { $losses ->
       [one] { $losses } verlies
      *[other] { $losses } verliezen
    }, { $requests ->
       [one] { $requests } widgetverzoek
      *[other] { $requests } widgetverzoeken
    }
cli-import-write-failed = kon de geïmporteerde presentatie { $path } niet schrijven
cli-import-hifi-no-target = --pack en --theme horen bij de modus retrofit: import met hoge getrouwheid (--mode hifi) maakt een eigen pakket en thema
cli-import-reference-hifi-only = --reference hoort bij de hifi-modus: een retrofit-import wordt niet met een referentieweergave vergeleken
cli-import-scored = Visueel verschil met { $witness }: gemiddeld { $mean }, { $above ->
    [0] geen dia
    [one] { $above } dia
   *[other] { $above } dia’s
} boven { $threshold }
cli-import-unscored = { $reason }

cli-about = Oku Slides-presentaties weergeven en opslaan
cli-arg-fonts = Extra lettertypemap (TTF/OTF); standaard: paths.fonts in de instellingen
cli-cmd-check = Een presentatie en haar kennisbank controleren
cli-arg-deck = Presentatie (JSON of .oku-slides.pdf)
cli-cmd-render = Elke dia naar SVG renderen, met de elementkaders
cli-arg-input = deck.json- of .oku-slides.pdf-bestand
cli-arg-out = Uitvoermap
cli-arg-theme = Het thema van de presentatie vervangen: een ingebouwd thema of een uit de bibliotheek, op naamruimte, id of naam
cli-cmd-save = Een presentatie opslaan als .oku-slides.pdf (pdf + bronnenblob)
cli-arg-output = Te schrijven bestand
cli-arg-assets = Bronnenmap: elk bestand wordt een sha256:…-bron
cli-arg-embed-fonts = Ook de lettertypen van --fonts in de bronnen insluiten
cli-cmd-open = Een .oku-slides.pdf opnieuw openen: de presentatie, de bronnen en de kennisbank uitpakken
cli-arg-extract = Map waarin deck.json, assets/, fonts/ en de kennisbank (knowledge/) worden geschreven; bestaande bestanden worden overschreven, er wordt niets verwijderd
cli-cmd-strip = Een .oku-slides.pdf kopiëren zonder bronnenblob
cli-cmd-bench = Compilatie- en exporttijden meten
cli-arg-iterations = Metingen per stap
cli-cmd-schema = Het JSON-schema van de bewerkingen tonen
cli-cmd-serve = Ontwikkelserver: de interface in een browser, zonder Tauri
cli-arg-serve-input = Te openen presentatie (.oku-slides.pdf of .json)
cli-arg-port = Poort; standaard: serve.port in de instellingen
cli-arg-ui = Map van de gebouwde interface (ui/dist)
cli-cmd-usage = Telt het in presentaties vastgelegde agentgebruik op
cli-arg-usage-decks = Presentaties (.oku-slides.pdf of JSON); een beurt die in meerdere voorkomt, telt één keer
cli-arg-usage-by = Groepeert rijen per dag, maand, model, agent, tabblad of presentatie (UTC-dagen)
cli-arg-usage-since = Eerste bewaarde UTC-dag (JJJJ-MM-DD)
cli-arg-usage-until = Laatste bewaarde UTC-dag (JJJJ-MM-DD)
cli-arg-usage-json = Toont het rapport als JSON
cli-cmd-import = Een PowerPoint-presentatie (.pptx) importeren als .oku-slides.pdf
cli-arg-pptx = PowerPoint-presentatie (.pptx)
cli-arg-mode = retrofit: de inhoud op een bestaand sjabloonpakket en thema; hifi: getrouwe kopie, op een daarvoor gemaakt pakket en thema
cli-arg-pack = Lay-outpakket voor retrofit (naamruimte, id of map); herhaalbaar, standaard essentiel
cli-arg-import-theme = Doelthema: een ingebouwd thema of een uit de bibliotheek, op naamruimte, id of naam; standaard: het standaardthema
cli-arg-report = Ook het importrapport (JSON) schrijven: verliezen, vervangingen, dekking
cli-arg-no-system-fonts = In modus hifi de lettertypen van de presentatie niet tussen de systeemlettertypen zoeken
cli-arg-reference = In hifi-modus elke dia vergelijken met een referentieweergave van de presentatie: auto (standaard: [import] witness, anders office2pdf), office2pdf, soffice (LibreOffice) of niet (none)

cli-cmd-replay = Speelt de opdrachten van een scenario stap voor stap af met een agent
cli-cmd-replay-run = Speelt de stappen van het scenario af met één agent: dia-afbeeldingen, controlepunt, antwoorden en kosten per stap
cli-arg-replay-scenario = Scenariobestand (scenario.toml)
cli-arg-replay-agent = Agentvoorinstelling uit de instellingen, met optioneel een model (voorinstelling:model); twee met + verbonden (eenvoudig+complex) laten de beurtrouter kiezen; standaard: de doelen van de instellingen
cli-arg-replay-steps = Af te spelen stappen: 23..60, 23 of 23..
cli-arg-replay-from = Speel af vanaf deze stap tot het einde, verder vanaf het controlepunt van --base
cli-arg-replay-base = Agentmap van een eerdere uitvoering vanaf wiens controlepunt verder wordt gegaan
cli-arg-replay-variant = Map waarvan instructions/ en packs/ voor de uitvoering worden geïnstalleerd
cli-arg-replay-keep-pins = Houd de pakketten en thema's die het startdeck of checkpoint vastzet, in plaats van ze vóór de eerste stap op de huidige versie van de bibliotheek te zetten
cli-arg-replay-fulfilment-judge = Vervullingsrechter van de run, als preset of preset:model; zijn preset moet confine declareren; uit tenzij opgegeven, nooit overgenomen uit de app-instellingen
cli-arg-replay-out = Map van de uitvoeringen; standaard: runs/ naast het scenario
cli-arg-replay-step-timeout = Tijd voor elke stap, in milliseconden
cli-cmd-replay-judge = Een runmap opnieuw ter plekke beoordelen volgens de rubric
cli-arg-replay-run-dir = Agentmap van de te beoordelen run
cli-arg-replay-judge-final-only = Alleen het eindresultaat beoordelen; de oude oordelen van de stappen vervallen
cli-arg-replay-judge = Beoordelaarsopdracht, gesplitst als een shellregel maar nooit via een shell uitgevoerd; standaard: claude -p
cli-arg-replay-judge-model = Model van de standaard beoordelaarsopdracht
cli-arg-replay-judge-samples = Beoordelaarsaanroepen per ronde, gemiddeld (minstens 1)
cli-arg-replay-final-judge-samples = Beoordelaarsaanroepen op het eindresultaat, gemiddeld (standaard: --judge-samples)
cli-arg-replay-judge-timeout = Tijd voor de beoordelaar per stap, in seconden
cli-arg-replay-final-judge-timeout = Tijd voor de beoordelaar voor het eindresultaat, in seconden
cli-arg-replay-no-judge = De run niet beoordelen
cli-replay-step = Stap { $step } klaar in { $seconds } s, gewijzigde dia's: { $changed }
cli-replay-packs-updated = Pakket- en thema-updates bij de start overgenomen, verplaatste pins: { $count }
cli-replay-model-not-used = { $used ->
    [none] De agent biedt geen modelkeuze: model { $asked } is niet gebruikt.
   *[other] De agent draaide op model { $used }, niet op { $asked }: geef een model-id op die de agent aanbiedt.
}
cli-replay-done = Uitvoering geschreven naar { $dir }. Stappen: { $steps }, bekende kosten: { $cost } USD, stappen met onbekende kosten: { $unknown }, gemarkeerde antwoorden: { $flagged }
cli-replay-judge-step = Stap { $step } beoordeeld: { $headline }/5
cli-replay-judge-step-unjudged = Stap { $step } niet beoordeeld: { $reason }
cli-replay-judge-final = Eindresultaat beoordeeld: { $headline }/5
cli-replay-judge-final-unjudged = Eindresultaat niet beoordeeld: { $reason }
cli-replay-judged = Run { $dir } opnieuw beoordeeld. Bekende kosten: { $cost } USD, rondes met onbekende kosten: { $unknown }
cli-replay-no-manifest = geen manifest.json in de packmap
cli-replay-stack-closed = de agent stopte met het sturen van gebeurtenissen voor het einde van de beurt
cli-replay-no-tab = de werkruimte van het afspelen heeft geen tabblad
cli-replay-error-read = Kan { $path } niet lezen: { $message }
cli-replay-error-toml = { $path } is geen geldig scenario: { $message }
cli-replay-error-missing-file = Bestand { $path } van stap { $step } niet gevonden
cli-replay-error-path-outside-scenario = Pad { $path } van stap { $step } ligt buiten de scenariomap
cli-replay-error-unsorted-steps = Stap { $step } staat niet op volgorde: stapnummers moeten oplopen
cli-replay-error-empty-scenario = Scenario { $path } heeft geen stappen
cli-replay-error-bad-range = Ongeldig stapbereik ‘{ $text }’: verwacht 23..60, 23 of 23..
cli-replay-error-bad-weights = Ongeldige scoregewichten: { $reason }
cli-replay-error-unanswered-ask = Geen regel of standaardwaarde beantwoordt de vraag van de agent ‘{ $question }’
cli-replay-error-choice-not-offered = Het antwoord op ‘{ $question }’ is geen van de opties: { $labels }
cli-replay-error-rule-kind-mismatch = Regel { $rule } voor ‘{ $question }’ zet { $field }, wat een vraag van het type { $ask } niet aanneemt
cli-replay-error-bad-agent = Ongeldige agent ‘{ $text }’: verwacht voorinstelling, voorinstelling:model of twee ervan met + verbonden
cli-replay-error-run-record-invalid = Ongeldig uitvoeringsverslag { $path }: { $message }
cli-replay-error-write = Kan { $path } niet schrijven: { $message }
cli-replay-error-unknown-preset = Geen agentvoorinstelling ‘{ $preset }’; bekende voorinstellingen: { $known }
cli-replay-error-pack-refused = Pack { $pack } geweigerd: { $diagnostics }
cli-replay-error-out-dir-tracked = Uitvoermap { $path } staat in een git-repository en wordt niet genegeerd: voeg hem toe aan .gitignore of kies een andere map
cli-replay-error-out-dir-check = Kan niet bepalen of git de uitvoermap { $path } volgt: { $message }
cli-replay-error-missing-checkpoint = Verdergaan onmogelijk: het controlepunt van stap { $step } ontbreekt ({ $path })
cli-replay-error-step-failed = Stap { $step } mislukt: { $error }; run.json bewaart de gedane stappen
cli-replay-error-theme-refused = Thema ‘{ $theme }’ kan niet worden toegepast: { $message }
cli-replay-error-pack-update-refused = Het startdeck weigerde een pakket- of thema-update: { $message }
cli-replay-error-no-step-in-range = Geen stap van het scenario in { $range }
cli-replay-error-run-exists = Uitvoeringsmap { $path } bestaat al
cli-replay-error-verdict-parse = Het antwoord van de beoordelaar is geen geldig oordeel: { $message }
cli-replay-error-judge-error = De beoordelaar is mislukt: { $message }
cli-replay-error-judge-timeout = De beoordelaar antwoordde niet binnen { $seconds } s
cli-replay-error-child-timeout = De opdracht eindigde niet binnen { $seconds } s
cli-replay-error-child-failed = De opdracht is mislukt ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = De opdracht schreef meer dan { $limit } bytes
cli-replay-error-child-spawn = Kan { $program } niet starten: { $message }
cli-replay-error-bad-judge-command = Ongeldige beoordelaarsopdracht “{ $text }”: { $message }
cli-replay-error-judge-not-found = Beoordelaarsprogramma { $program } niet gevonden
cli-replay-error-scenario-mismatch = Run { $run } is geen run van scenario { $scenario }: { $reason }
cli-replay-error-duplicate-agent = Agent { $agent } is twee keer opgegeven: elke agent heeft een eigen runmap nodig
cli-replay-error-agents-failed = Agents mislukt: { $agents }
cli-replay-error-router-unavailable = De beurtrouter kan niet draaien: { $message }
cli-cmd-replay-compare = Vergelijk uitvoeringen naast elkaar in een HTML-pagina: scores, verschillen met de eerste uitvoering, kosten en dia-afbeeldingen
cli-arg-replay-compare-runs = Agentmappen van de te vergelijken uitvoeringen (minstens twee); de eerste is de referentie voor de verschillen
cli-arg-replay-compare-out = Te schrijven HTML-bestand; standaard: compare.html naast de map van de eerste uitvoering
cli-replay-compare-row = { $agent }: totaalscore { $headline } ({ $delta } ten opzichte van de eerste), gemiddelde van de stappen { $steps }, kosten { $cost } USD, rondes met onbekende kosten: { $unknown }, gemarkeerde antwoorden: { $flagged }
cli-replay-compare-routes = { $agent }: eenvoudig { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } terugval
   *[other] { $fallbacks } terugvallen
}
cli-replay-compare-cache = { $agent }: { $share } % van de invoer uit de promptcache gelezen
cli-replay-compare-cache-unknown = { $agent }: aandeel uit de cache onbekend (een stap zonder cachetelling)
cli-replay-compared = Vergelijking geschreven naar { $path }
cli-replay-agent-failed = { $agent } is mislukt: { $error }
cli-replay-error-compare-too-few = Er zijn minstens twee uitvoeringen nodig om ze te vergelijken
cli-replay-error-compare-mismatch = Deze uitvoeringen zijn niet vergelijkbaar: ze verschillen in { $field }
replay-report-started = gestart { $at }
replay-report-judge = beoordelaar { $model } · rubric { $rubric }
replay-report-not-judged = niet beoordeeld
replay-report-resumed = Hervat bij stap { $step } vanaf het controlepunt { $checkpoint } van { $run }
replay-report-totals = Totalen
replay-report-cost = kosten { $cost } USD
replay-report-unknown-turns = { $unknown } rondes met onbekende kosten
replay-report-duration-flagged = duur { $seconds } s · gemarkeerde antwoorden: { $flagged }
replay-report-seconds = { $seconds } s
replay-report-cache = uit de cache gelezen { $share } %
replay-report-fulfilment = { $agent }: vervullingsrechter, kosten { $cost } USD ({ $share } % van de kosten van agent en rechter, { $unknown } met onbekende kosten), iets gevonden { $found }, niets { $nothing }, mislukt { $failed }, niet herkend { $other }
replay-report-step = Stap { $id }
replay-report-skipped = overgeslagen
replay-report-manual-edit = handmatige bewerking
replay-report-step-unknown = (stap niet in het scenario)
replay-report-reference-text = Referentietekst
replay-report-reference = Referentie
replay-report-substitutions = Vervangingen
replay-report-slides = Dia's
replay-report-judge-title = Beoordeling
replay-report-answers = Antwoorden
replay-report-warning = waarschuwing: { $text }
replay-report-stopped = gestopt: { $reason }
replay-report-error = fout: { $text }
replay-report-deck = Deck
replay-report-final-deck = Eindeck
replay-report-verdict = cijfer { $headline }/5 · spreiding { $spread } · steekproeven { $samples }
replay-report-sample = Steekproef { $n }
replay-report-slide-comment = dia { $slide }: { $comment }
replay-report-unjudged = niet beoordeeld: { $reason }
replay-report-raw-output = Ruwe uitvoer van de beoordelaar
replay-report-layout-richness = rijkdom van de lay-outs
replay-report-widget-craft = kwaliteit van de widgets
replay-report-hierarchy-polish = verfijning van de hiërarchie
replay-report-defects = gebreken
replay-report-instruction-fidelity = naleving van de instructies
replay-report-fact-fidelity = feitelijke juistheid
replay-report-picture-unavailable = { $caption } (afbeelding niet beschikbaar)
replay-report-flagged = gemarkeerd (standaard)
replay-report-comparison = Vergelijking
replay-report-comparison-title = Vergelijking - { $scenario }
replay-report-vs-first = Scores ten opzichte van de eerste uitvoering
replay-report-col-agent = agent
replay-report-col-headline = cijfer
replay-report-col-steps-mean = gemiddelde van de stappen
replay-report-col-cost = kosten (USD)
replay-report-col-duration = duur
replay-report-col-flagged = gemarkeerde antwoorden
replay-report-col-routes = routes
replay-report-routes = eenvoudig { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } terugval
   *[other] { $fallbacks } terugvallen
}
replay-report-col-lint = dia-lint
replay-report-col-cache = uit de cache gelezen
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] dia-lint: geen bevindingen
   *[other] dia-lint: { $counts }
}
replay-report-lint-blocking = { $errors } blokkerend
replay-report-step-missing = stap niet in deze uitvoering
replay-report-final-decks = Eindecks
replay-report-cost-unknown = { $cost } (+{ $unknown } rondes met onbekende kosten)
replay-report-train-title = Training
replay-report-train-best = beste variant { $path }
replay-report-train-curve = Trainingsscore per iteratie
replay-report-train-iterations = Iteraties
replay-report-train-col-train = { $agent } training
replay-report-train-col-holdout = { $agent } controle
replay-report-train-col-kept = behouden
replay-report-train-col-reason = reden
replay-report-train-col-rationale = onderbouwing
replay-report-train-diff = Beste variant vergeleken met de startvariant
replay-report-train-binary = Binair bestand, niet getoond
replay-report-train-unchanged = De beste variant is de startvariant
cli-replay-error-variant-layout = Variant { $path } geweigerd: { $reason }
cli-replay-error-bad-train-config = Ongeldige trainingsoptie: { $reason }
cli-replay-error-baseline-failed = De referentieherhaling gaf geen score: { $reason }
cli-replay-error-train-not-resumable = De training kan niet worden hervat: { $reason ->
       [no-setup] de train.json dateert van vóór --resume en legt geen opzet vast
       [older-format] de train.json is geschreven door een oudere versie, waarvan deze de scores niet kan lezen
       [scenario-differs] het scenario wijkt af van dat van de training
       [train-range-differs] het trainingsbereik wijkt af van het vastgelegde
       [holdout-range-differs] het controlebereik wijkt af van dat van de training
       [start-variant-differs] de startvariant wijkt af van die van de training
       [judge-differs] de beoordelaar wijkt af van die van de training
       [judge-samples-differ] het aantal beoordelaarssteekproeven wijkt af van dat van de training
       [final-judge-samples-differ] het aantal beoordelaarssteekproeven op het eindresultaat wijkt af van dat van de training
       [rubric-differs] de rubric wijkt af van die van de training
       [pins-frozen-in-training] de training heeft zijn pins bevroren: hervat met --keep-pins
       [pins-adopted-in-training] de training nam de pins van de bibliotheek over: hervat zonder --keep-pins
       [train-base-differs] het controlepunt waar het trainingsbereik begint wijkt af van het vastgelegde
       [holdout-base-differs] het controlepunt waar het controlebereik begint wijkt af van dat van de training
       [agents-differ] de agents wijken af van die van de training
       [baseline-scores-missing] de basisscores ontbreken
       [scores-mismatch] de scores passen niet bij de agents
       [note-missing] de notitie { $path } ontbreekt
      *[best-variant-changed] de beste variant { $path } is veranderd sinds hij werd behouden
    }
cli-replay-error-unknown-cost = { $turns } beurten of aanroepen hebben onbekende kosten: geef --allow-unknown-cost mee om door te trainen
cli-replay-error-optimizer-wrote-outside = De optimalisator wijzigde { $path }, buiten zijn variantmap: training gestopt
cli-replay-error-optimizer-failed = De optimalisator is mislukt: { $message }
cli-replay-error-child-io = Kan de uitvoer van { $program } niet lezen: { $message }
cli-replay-error-guard-too-many-files = { $root } bevat meer dan { $limit } items om tijdens de training te bewaken
cli-replay-error-judge-samples-too-few = Training vraagt minstens 2 beoordelingsmonsters van het eindresultaat, niet { $samples }
cli-replay-error-base-step-failed = Stap { $step } van de basisrun { $path } is mislukt: daar kan niet worden hervat
cli-cmd-replay-train = Varianten van instructies en pakketten trainen: een optimalisator stelt ze voor, herhalingen en de beoordelaar scoren ze
cli-arg-replay-train-base = Agentmap van een eerdere run op wiens controlepunten beide bereiken hervatten
cli-arg-replay-train-train = Stappen waarop de varianten worden getraind: 23..60, 23 of 23..
cli-arg-replay-train-holdout = Achtergehouden stappen die controleren dat een variant niet achteruitgaat
cli-arg-replay-train-iterations = Maximaal aantal iteraties na de referentie
cli-arg-replay-train-max-cost = Kostenplafond in USD: zodra het bereikt is, start geen iteratie meer
cli-arg-replay-train-out = Map van de training; standaard: train/ naast het scenario
cli-arg-replay-train-variant = Map van de startvariant (instructions/ en packs/); standaard: de ingebouwde instructies
cli-arg-replay-train-optimizer = Opdracht van de optimalisator, gesplitst als een shellregel maar nooit via een shell uitgevoerd; standaard: claude -p
cli-arg-replay-train-optimizer-timeout = Tijd voor de optimalisator per voorstel, in seconden
cli-arg-replay-train-final-judge-samples = Beoordelaarsaanroepen op het eindresultaat van elk bereik, gemiddeld (minstens 2)
cli-arg-replay-train-allow-unknown-cost = Doortrainen wanneer sommige aanroepen geen kosten melden
cli-arg-replay-train-resume = De training in de uitvoermap hervatten en de voltooide, beoordeelde runs hergebruiken
cli-replay-train-done = Training geschreven naar { $dir }. Iteraties: { $iterations }, beste variant: { $best }, bekende kosten: { $cost } USD, aanroepen met onbekende kosten: { $unknown }
cli-replay-error-bad-optimizer-command = Ongeldige optimalisatoropdracht “{ $text }”: { $message }
cli-replay-error-optimizer-not-found = Optimalisatorprogramma { $program } niet gevonden
