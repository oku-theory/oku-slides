cli-reading = lese { $path }
cli-invalid-deck = ungültige Präsentation: { $path }
cli-deck-valid = gültige Präsentation: { $slides } Folien
cli-deck-issue = Problem { $code }: { $issue }
cli-rendered = { $pages } Seiten → { $out } (Kompilierung { $compile }, SVG { $svg })
cli-asset-added = Ressource { $path } → { $id }
cli-saved = { $path }: { $pages } Seiten, PDF { $pdf } KB, Quellen { $sources } KB
cli-opened = { $path }: { $slides } Folien, { $assets } Ressourcen, { $fonts } Schriften
cli-extracted = extrahiert nach { $dir }
cli-knowledge-extracted = Wissen: { $files } Dateien, { $images } Bilder in { $dir }
cli-stripped = { $path }: Kopie ohne Quellen
cli-pdf-modified = das PDF wurde nach Oku Slides mit einem anderen Programm geändert
cli-tag-bases-unsaved = { $path }: ohne die Daten der getaggten Versionen { $tags } gespeichert: Lesen an diesen Tags schlägt in dieser Datei fehl
cli-iterations = --iterations muss > 0 sein
cli-no-block = die Präsentation hat keinen bearbeitbaren Block
cli-blob-missing = Quellen-Blob nicht gefunden
cli-roundtrip-mismatch = die erneut gelesene Präsentation weicht von der gespeicherten ab
cli-bench-world = Aufbau der Umgebung (Schriften)  { $time }
cli-bench-first = erste Kompilierung               { $time }  ({ $pages } Seiten)
cli-bench-same = Neukompilierung ohne Änderung    { $time }
cli-bench-edited-text = Bearbeiteter Text { $n }
cli-bench-edit = Neukompilierung nach set_text    { $time }
cli-bench-svg = SVG aller Folien                 { $time }  ({ $each } pro Folie)
cli-bench-pdf = PDF-Export                       { $time }  ({ $size } KB)
cli-bench-embed = Einbetten des Quellen-Blobs      { $time }
cli-bench-extract = Zurücklesen des Blobs            { $time }
cli-bench-roundtrip = Hin- und Rückweg der Präsentation identisch
cli-bench-history = Verlaufsschritt               { $mean } ms im Durchschnitt, p50 { $p50 } ms
cli-serving = Oku Slides (dev) unter http://{ $host }:{ $port }
cli-serving-token = öffnen Sie { $url } (das Token gilt, bis der Server stoppt)
cli-models-dir = Diktiermodelle: { $dir }
cli-stopped = Server gestoppt
cli-not-found = nicht gefunden
cli-bad-request = ungültige Anfrage: { $reason }
cli-sse-full = zu viele Ereignisströme bereits geöffnet
cli-forbidden = Anfrage abgelehnt: sie stammt nicht von der lokalen Oberfläche
cli-unauthorized = Anfrage abgelehnt: Zugriffstoken fehlt oder ist falsch
cli-exposed = lauscht auf { $host }: der Server ist aus dem Netzwerk erreichbar; nur Clients, die das Token dieses Starts vorlegen, werden bedient. Lassen Sie [serve] host auf 127.0.0.1, wenn Sie das Netzwerk nicht brauchen
cli-imported = { $path }: { $slides ->
       [one] { $slides } Folie
      *[other] { $slides } Folien
    }, { $pages ->
       [one] { $pages } Seite
      *[other] { $pages } Seiten
    }, { $losses ->
       [one] { $losses } Verlust
      *[other] { $losses } Verluste
    }, { $requests ->
       [one] { $requests } Widget-Anfrage
      *[other] { $requests } Widget-Anfragen
    }
cli-import-write-failed = das importierte Deck { $path } konnte nicht geschrieben werden
cli-import-hifi-no-target = --pack und --theme gelten nur im Modus retrofit: der originalgetreue Import (--mode hifi) erzeugt sein eigenes Paket und Design
cli-import-reference-hifi-only = --reference gehört zum hifi-Modus: ein Retrofit-Import wird nicht mit einem Referenz-Rendering verglichen
cli-import-scored = Visuelle Abweichung zu { $witness }: { $mean } im Mittel, { $above ->
    [0] keine Folie
    [one] { $above } Folie
   *[other] { $above } Folien
} über { $threshold }
cli-import-unscored = { $reason }

cli-about = Oku-Slides-Präsentationen rendern und speichern
cli-arg-fonts = Zusätzlicher Schriftordner (TTF/OTF); Standard: paths.fonts in den Einstellungen
cli-cmd-check = Eine Präsentation und ihre Wissensbasis prüfen
cli-arg-deck = Präsentation (JSON oder .oku-slides.pdf)
cli-cmd-render = Jede Folie als SVG rendern, mit den Elementrahmen
cli-arg-input = deck.json- oder .oku-slides.pdf-Datei
cli-arg-out = Ausgabeordner
cli-arg-theme = Das Design der Präsentation ersetzen: ein mitgeliefertes oder eines aus der Bibliothek, per Namensraum, ID oder Name
cli-cmd-save = Eine Präsentation als .oku-slides.pdf speichern (PDF + Quellen-Blob)
cli-arg-output = Zu schreibende Datei
cli-arg-assets = Ressourcenordner: Jede Datei wird zu einer sha256:…-Ressource
cli-arg-embed-fonts = Auch die Schriften aus --fonts in die Quellen einbetten
cli-cmd-open = Eine .oku-slides.pdf erneut öffnen: Präsentation, Ressourcen und Wissensbasis extrahieren
cli-arg-extract = Ordner, in den deck.json, assets/, fonts/ und die Wissensbasis (knowledge/) geschrieben werden; vorhandene Dateien werden überschrieben, keine gelöscht
cli-cmd-strip = Eine .oku-slides.pdf ohne Quellen-Blob kopieren
cli-cmd-bench = Kompilierungs- und Exportzeiten messen
cli-arg-iterations = Messungen pro Schritt
cli-cmd-schema = Das JSON-Schema der Operationen ausgeben
cli-cmd-serve = Entwicklungsserver: die Oberfläche im Browser, ohne Tauri
cli-arg-serve-input = Zu öffnende Präsentation (.oku-slides.pdf oder .json)
cli-arg-port = Port; Standard: serve.port in den Einstellungen
cli-arg-ui = Ordner der gebauten Oberfläche (ui/dist)
cli-cmd-usage = Die in Präsentationen gespeicherte Agent-Nutzung addieren
cli-arg-usage-decks = Präsentationen (.oku-slides.pdf oder JSON); ein in mehreren vorhandener Durchgang zählt einmal
cli-arg-usage-by = Zeilen nach Tag, Monat, Modell, Agent, Tab oder Präsentation gruppieren (UTC-Tage)
cli-arg-usage-since = Erster berücksichtigter UTC-Tag (JJJJ-MM-TT)
cli-arg-usage-until = Letzter berücksichtigter UTC-Tag (JJJJ-MM-TT)
cli-arg-usage-json = Den Bericht als JSON ausgeben
cli-cmd-import = Eine PowerPoint-Präsentation (.pptx) als .oku-slides.pdf importieren
cli-arg-pptx = PowerPoint-Präsentation (.pptx)
cli-arg-mode = retrofit: der Inhalt auf einem vorhandenen Vorlagenpaket und Design; hifi: originalgetreue Kopie, auf einem eigens erzeugten Paket und Design
cli-arg-pack = Layout-Paket für retrofit (Namensraum, ID oder Ordner); mehrfach angebbar, Standard essentiel
cli-arg-import-theme = Ziel-Design: ein mitgeliefertes oder eines aus der Bibliothek, per Namensraum, ID oder Name; Standard: das Standarddesign
cli-arg-report = Zusätzlich den Importbericht (JSON) schreiben: Verluste, Ersatzlösungen, Abdeckung
cli-arg-no-system-fonts = Im Modus hifi die Schriften der Präsentation nicht unter den Systemschriften suchen
cli-arg-reference = Im hifi-Modus jede Folie mit einem Referenz-Rendering der Präsentation vergleichen: auto (Standard: [import] witness, sonst office2pdf), office2pdf, soffice (LibreOffice) oder nicht (none)

cli-cmd-replay = Spielt die Anweisungen eines Szenarios Schritt für Schritt mit einem Agenten ab
cli-cmd-replay-run = Spielt die Schritte des Szenarios mit einem Agenten ab: Folienbilder, Prüfpunkt, Antworten und Kosten jedes Schritts
cli-arg-replay-scenario = Szenariodatei (scenario.toml)
cli-arg-replay-agent = Agenten-Voreinstellung aus den Einstellungen, optional mit Modell (Voreinstellung:Modell); zwei mit + verbunden (einfach+komplex) lassen den Zug-Router zwischen ihnen wählen; Standard: die Ziele der Einstellungen
cli-arg-replay-steps = Abzuspielende Schritte: 23..60, 23 oder 23..
cli-arg-replay-from = Ab diesem Schritt bis zum Ende abspielen, fortgesetzt am Prüfpunkt von --base
cli-arg-replay-base = Agentenordner eines früheren Laufs, an dessen Prüfpunkt fortgesetzt wird
cli-arg-replay-variant = Ordner, dessen instructions/ und packs/ für den Lauf installiert werden
cli-arg-replay-keep-pins = Die im Startdeck oder Checkpoint gepinnten Pakete und Themes behalten, statt sie vor dem ersten Schritt auf die aktuelle Version der Bibliothek zu setzen
cli-arg-replay-fulfilment-judge = Erfüllungsprüfer des Laufs, als preset oder preset:model; sein preset muss confine deklarieren; aus, wenn nicht angegeben, nie aus den App-Einstellungen übernommen
cli-arg-replay-out = Ordner der Läufe; Standard: runs/ neben dem Szenario
cli-arg-replay-step-timeout = Zeit für jeden Schritt, in Millisekunden
cli-cmd-replay-judge = Einen Lauf-Ordner erneut vor Ort anhand der Bewertungsskala beurteilen
cli-arg-replay-run-dir = Agent-Ordner des zu beurteilenden Laufs
cli-arg-replay-judge-final-only = Nur das finale Deck bewerten; die alten Urteile der Schritte werden verworfen
cli-arg-replay-judge = Befehl des Bewerters, wie eine Shell-Zeile zerlegt, aber nie über eine Shell ausgeführt; Standard: claude -p
cli-arg-replay-judge-model = Modell des Standard-Bewerterbefehls
cli-arg-replay-judge-samples = Bewerteraufrufe pro Durchgang, gemittelt (mindestens 1)
cli-arg-replay-final-judge-samples = Aufrufe des Bewerters für das finale Deck, gemittelt (Standard: --judge-samples)
cli-arg-replay-judge-timeout = Zeit für den Bewerter pro Schritt, in Sekunden
cli-arg-replay-final-judge-timeout = Zeit für den Bewerter für das finale Deck, in Sekunden
cli-arg-replay-no-judge = Den Lauf nicht beurteilen
cli-replay-step = Schritt { $step } in { $seconds } s erledigt, geänderte Folien: { $changed }
cli-replay-packs-updated = Paket- und Theme-Updates zu Beginn übernommen, verschobene Pins: { $count }
cli-replay-model-not-used = { $used ->
    [none] Der Agent bietet keine Modellauswahl: Das Modell { $asked } wurde nicht verwendet.
   *[other] Der Agent lief mit dem Modell { $used }, nicht mit { $asked }: Geben Sie eine Modell-ID an, die der Agent anbietet.
}
cli-replay-done = Lauf in { $dir } geschrieben. Schritte: { $steps }, bekannte Kosten: { $cost } USD, Schritte mit unbekannten Kosten: { $unknown }, markierte Antworten: { $flagged }
cli-replay-judge-step = Schritt { $step } beurteilt: { $headline }/5
cli-replay-judge-step-unjudged = Schritt { $step } nicht beurteilt: { $reason }
cli-replay-judge-final = Finales Deck beurteilt: { $headline }/5
cli-replay-judge-final-unjudged = Finales Deck nicht beurteilt: { $reason }
cli-replay-judged = Lauf { $dir } erneut beurteilt. Bekannte Kosten: { $cost } USD, Durchgänge mit unbekannten Kosten: { $unknown }
cli-replay-no-manifest = keine manifest.json im Pack-Ordner
cli-replay-stack-closed = der Agent hat vor dem Ende des Zugs aufgehört, Ereignisse zu senden
cli-replay-no-tab = der Arbeitsbereich des Abspielens hat keinen Tab
cli-replay-error-read = { $path } kann nicht gelesen werden: { $message }
cli-replay-error-toml = { $path } ist kein gültiges Szenario: { $message }
cli-replay-error-missing-file = Datei { $path } von Schritt { $step } nicht gefunden
cli-replay-error-path-outside-scenario = Pfad { $path } von Schritt { $step } liegt außerhalb des Szenarioordners
cli-replay-error-unsorted-steps = Schritt { $step } steht falsch: Schrittnummern müssen steigen
cli-replay-error-empty-scenario = Szenario { $path } hat keinen Schritt
cli-replay-error-bad-range = Ungültiger Schrittbereich „{ $text }“: erwartet 23..60, 23 oder 23..
cli-replay-error-bad-weights = Ungültige Gewichtung der Bewertungen: { $reason }
cli-replay-error-unanswered-ask = Keine Regel und kein Standardwert beantwortet die Frage des Agenten „{ $question }“
cli-replay-error-choice-not-offered = Die Antwort auf „{ $question }“ ist keine ihrer Optionen: { $labels }
cli-replay-error-rule-kind-mismatch = Regel { $rule } für „{ $question }“ setzt { $field }, das eine Frage vom Typ { $ask } nicht annimmt
cli-replay-error-bad-agent = Ungültiger Agent „{ $text }“: erwartet Voreinstellung, Voreinstellung:Modell oder zwei davon mit + verbunden
cli-replay-error-run-record-invalid = Ungültiges Laufprotokoll { $path }: { $message }
cli-replay-error-write = { $path } kann nicht geschrieben werden: { $message }
cli-replay-error-unknown-preset = Keine Agenten-Voreinstellung „{ $preset }“; bekannte Voreinstellungen: { $known }
cli-replay-error-pack-refused = Pack { $pack } abgelehnt: { $diagnostics }
cli-replay-error-out-dir-tracked = Ausgabeordner { $path } liegt in einem Git-Repository und wird nicht ignoriert: in .gitignore aufnehmen oder einen anderen Ordner wählen
cli-replay-error-out-dir-check = Ob git den Ausgabeordner { $path } verfolgt, lässt sich nicht feststellen: { $message }
cli-replay-error-missing-checkpoint = Fortsetzen unmöglich: Der Prüfpunkt von Schritt { $step } fehlt ({ $path })
cli-replay-error-step-failed = Schritt { $step } fehlgeschlagen: { $error }; run.json behält die erledigten Schritte
cli-replay-error-theme-refused = Design „{ $theme }“ kann nicht angewendet werden: { $message }
cli-replay-error-pack-update-refused = Das Startdeck hat ein Paket- oder Theme-Update abgelehnt: { $message }
cli-replay-error-no-step-in-range = Kein Schritt des Szenarios in { $range }
cli-replay-error-run-exists = Laufordner { $path } existiert bereits
cli-replay-error-verdict-parse = Die Antwort des Bewerters ist kein gültiges Urteil: { $message }
cli-replay-error-judge-error = Der Bewerter ist fehlgeschlagen: { $message }
cli-replay-error-judge-timeout = Der Bewerter hat nicht innerhalb von { $seconds } s geantwortet
cli-replay-error-child-timeout = Der Befehl endete nicht innerhalb von { $seconds } s
cli-replay-error-child-failed = Der Befehl ist fehlgeschlagen ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = Der Befehl hat mehr als { $limit } Bytes geschrieben
cli-replay-error-child-spawn = { $program } kann nicht gestartet werden: { $message }
cli-replay-error-bad-judge-command = Ungültiger Bewerterbefehl „{ $text }“: { $message }
cli-replay-error-judge-not-found = Bewerterprogramm { $program } nicht gefunden
cli-replay-error-scenario-mismatch = Lauf { $run } ist kein Lauf des Szenarios { $scenario }: { $reason }
cli-replay-error-duplicate-agent = Agent { $agent } wurde doppelt angegeben: Jeder Agent braucht einen eigenen Laufordner
cli-replay-error-agents-failed = Agenten fehlgeschlagen: { $agents }
cli-replay-error-router-unavailable = Der Zug-Router kann nicht laufen: { $message }
cli-cmd-replay-compare = Läufe nebeneinander in einer HTML-Seite vergleichen: Noten, Abweichungen vom ersten Lauf, Kosten und Folienbilder
cli-arg-replay-compare-runs = Agentenordner der zu vergleichenden Läufe (mindestens zwei); der erste ist die Referenz der Abweichungen
cli-arg-replay-compare-out = Zu schreibende HTML-Datei; Standard: compare.html neben dem Ordner des ersten Laufs
cli-replay-compare-row = { $agent }: Gesamtnote { $headline } ({ $delta } gegenüber dem ersten Lauf), Mittel der Schritte { $steps }, Kosten { $cost } USD, Durchgänge mit unbekannten Kosten: { $unknown }, markierte Antworten: { $flagged }
cli-replay-compare-routes = { $agent }: einfach { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } Rückfall
   *[other] { $fallbacks } Rückfälle
}
cli-replay-compare-cache = { $agent }: { $share } % der Eingabe aus dem Prompt-Cache gelesen
cli-replay-compare-cache-unknown = { $agent }: Anteil aus dem Cache unbekannt (ein Schritt ohne Cache-Zählung)
cli-replay-compared = Vergleich in { $path } geschrieben
cli-replay-agent-failed = { $agent } ist fehlgeschlagen: { $error }
cli-replay-error-compare-too-few = Zum Vergleichen sind mindestens zwei Läufe nötig
cli-replay-error-compare-mismatch = Diese Läufe sind nicht vergleichbar: sie unterscheiden sich in { $field }
replay-report-started = gestartet { $at }
replay-report-judge = Beurteiler { $model } · Raster { $rubric }
replay-report-not-judged = nicht beurteilt
replay-report-resumed = Fortgesetzt bei Schritt { $step } ab dem Kontrollpunkt { $checkpoint } von { $run }
replay-report-totals = Summen
replay-report-cost = Kosten { $cost } USD
replay-report-unknown-turns = { $unknown } Durchgänge mit unbekannten Kosten
replay-report-duration-flagged = Dauer { $seconds } s · markierte Antworten: { $flagged }
replay-report-seconds = { $seconds } s
replay-report-cache = aus dem Cache gelesen { $share } %
replay-report-fulfilment = { $agent }: Erfüllungsprüfer, Kosten { $cost } USD ({ $share } % der Kosten von Agent und Prüfer, { $unknown } mit unbekannten Kosten), Fehlendes gefunden { $found }, nichts { $nothing }, fehlgeschlagen { $failed }, nicht erkannt { $other }
replay-report-step = Schritt { $id }
replay-report-skipped = übersprungen
replay-report-manual-edit = manuelle Änderung
replay-report-step-unknown = (Schritt nicht im Szenario)
replay-report-reference-text = Referenztext
replay-report-reference = Referenz
replay-report-substitutions = Ersetzungen
replay-report-slides = Folien
replay-report-judge-title = Beurteilung
replay-report-answers = Antworten
replay-report-warning = Warnung: { $text }
replay-report-stopped = gestoppt: { $reason }
replay-report-error = Fehler: { $text }
replay-report-deck = Deck
replay-report-final-deck = Endgültiges Deck
replay-report-verdict = Gesamtnote { $headline }/5 · Streuung { $spread } · Stichproben { $samples }
replay-report-sample = Stichprobe { $n }
replay-report-slide-comment = Folie { $slide }: { $comment }
replay-report-unjudged = nicht beurteilt: { $reason }
replay-report-raw-output = Rohausgabe des Beurteilers
replay-report-layout-richness = Layoutvielfalt
replay-report-widget-craft = Widget-Qualität
replay-report-hierarchy-polish = Hierarchie-Feinschliff
replay-report-defects = Mängel
replay-report-instruction-fidelity = Befolgung der Anweisungen
replay-report-fact-fidelity = Faktentreue
replay-report-picture-unavailable = { $caption } (Bild nicht verfügbar)
replay-report-flagged = markiert (Standard)
replay-report-comparison = Vergleich
replay-report-comparison-title = Vergleich - { $scenario }
replay-report-vs-first = Noten gegenüber dem ersten Lauf
replay-report-col-agent = Agent
replay-report-col-headline = Gesamtnote
replay-report-col-steps-mean = Mittel der Schritte
replay-report-col-cost = Kosten (USD)
replay-report-col-duration = Dauer
replay-report-col-flagged = markierte Antworten
replay-report-col-routes = Routen
replay-report-routes = einfach { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } Rückfall
   *[other] { $fallbacks } Rückfälle
}
replay-report-col-lint = Folien-Lint
replay-report-col-cache = aus dem Cache gelesen
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] Folien-Lint: keine Befunde
   *[other] Folien-Lint: { $counts }
}
replay-report-lint-blocking = { $errors } blockierend
replay-report-step-missing = Schritt nicht in diesem Lauf
replay-report-final-decks = Endgültige Decks
replay-report-cost-unknown = { $cost } (+{ $unknown } Durchgänge mit unbekannten Kosten)
replay-report-train-title = Training
replay-report-train-best = beste Variante { $path }
replay-report-train-curve = Trainingswert pro Iteration
replay-report-train-iterations = Iterationen
replay-report-train-col-train = { $agent } Training
replay-report-train-col-holdout = { $agent } Kontrolle
replay-report-train-col-kept = behalten
replay-report-train-col-reason = Grund
replay-report-train-col-rationale = Begründung
replay-report-train-diff = Beste Variante im Vergleich zur Startvariante
replay-report-train-binary = Binärdatei, nicht angezeigt
replay-report-train-unchanged = Die beste Variante ist die Startvariante
cli-replay-error-variant-layout = Variante { $path } abgelehnt: { $reason }
cli-replay-error-bad-train-config = Ungültige Trainingsoption: { $reason }
cli-replay-error-baseline-failed = Die Referenzwiedergabe ergab keine Bewertung: { $reason }
cli-replay-error-train-not-resumable = Das Training kann nicht fortgesetzt werden: { $reason ->
       [no-setup] seine train.json ist älter als --resume und enthält keine Einrichtung
       [older-format] seine train.json stammt von einer älteren Version, deren Bewertungen diese nicht lesen kann
       [scenario-differs] das Szenario weicht von dem des Trainings ab
       [train-range-differs] der Trainingsbereich weicht vom gespeicherten ab
       [holdout-range-differs] der Kontrollbereich weicht von dem des Trainings ab
       [start-variant-differs] die Startvariante weicht von der des Trainings ab
       [judge-differs] der Beurteiler weicht von dem des Trainings ab
       [judge-samples-differ] die Zahl der Beurteilerstichproben weicht von der des Trainings ab
       [final-judge-samples-differ] die Zahl der Beurteilerstichproben am finalen Deck weicht von der des Trainings ab
       [rubric-differs] das Raster weicht von dem des Trainings ab
       [pins-frozen-in-training] das Training hat seine Pins eingefroren: mit --keep-pins fortsetzen
       [pins-adopted-in-training] das Training hat die Pins der Bibliothek übernommen: ohne --keep-pins fortsetzen
       [train-base-differs] der Prüfpunkt, mit dem der Trainingsbereich beginnt, weicht vom gespeicherten ab
       [holdout-base-differs] der Prüfpunkt, mit dem der Kontrollbereich beginnt, weicht von dem des Trainings ab
       [agents-differ] die Agenten weichen von denen des Trainings ab
       [baseline-scores-missing] seine Basiswerte fehlen
       [scores-mismatch] seine Bewertungen passen nicht zu seinen Agenten
       [note-missing] seine Notiz { $path } fehlt
      *[best-variant-changed] die beste Variante { $path } hat sich geändert, seit sie behalten wurde
    }
cli-replay-error-unknown-cost = { $turns } Runden oder Aufrufe haben unbekannte Kosten: --allow-unknown-cost übergeben, um weiterzutrainieren
cli-replay-error-optimizer-wrote-outside = Der Optimierer hat { $path } außerhalb seines Variantenordners geändert: Training gestoppt
cli-replay-error-optimizer-failed = Der Optimierer ist fehlgeschlagen: { $message }
cli-replay-error-child-io = Die Ausgabe von { $program } kann nicht gelesen werden: { $message }
cli-replay-error-guard-too-many-files = { $root } enthält mehr als { $limit } Einträge, die während des Trainings überwacht werden müssten
cli-replay-error-judge-samples-too-few = Das Training braucht mindestens 2 Bewertungsproben des finalen Decks, nicht { $samples }
cli-replay-error-base-step-failed = Schritt { $step } des Basislaufs { $path } ist fehlgeschlagen: von dort kann nicht fortgesetzt werden
cli-cmd-replay-train = Anweisungs- und Paketvarianten trainieren: ein Optimierer schlägt sie vor, Wiedergaben und der Bewerter benoten sie
cli-arg-replay-train-base = Agentenordner eines früheren Laufs, auf dessen Prüfpunkten beide Bereiche fortsetzen
cli-arg-replay-train-train = Schritte, auf denen die Varianten trainiert werden: 23..60, 23 oder 23..
cli-arg-replay-train-holdout = Zurückgehaltene Schritte, die prüfen, dass eine Variante sich nicht verschlechtert
cli-arg-replay-train-iterations = Höchstzahl an Iterationen nach der Referenz
cli-arg-replay-train-max-cost = Kostengrenze in USD: ist sie erreicht, startet keine Iteration mehr
cli-arg-replay-train-out = Ordner des Trainings; Standard: train/ neben dem Szenario
cli-arg-replay-train-variant = Ordner der Startvariante (instructions/ und packs/); Standard: die eingebauten Anweisungen
cli-arg-replay-train-optimizer = Befehl des Optimierers, wie eine Shell-Zeile zerlegt, aber nie über eine Shell ausgeführt; Standard: claude -p
cli-arg-replay-train-optimizer-timeout = Zeit für den Optimierer pro Vorschlag, in Sekunden
cli-arg-replay-train-final-judge-samples = Aufrufe des Bewerters für das finale Deck jedes Bereichs, gemittelt (mindestens 2)
cli-arg-replay-train-allow-unknown-cost = Weitertrainieren, wenn manche Aufrufe keine Kosten melden
cli-arg-replay-train-resume = Das Training im Ausgabeordner fortsetzen und seine abgeschlossenen, bewerteten Läufe wiederverwenden
cli-replay-train-done = Training in { $dir } geschrieben. Iterationen: { $iterations }, beste Variante: { $best }, bekannte Kosten: { $cost } USD, Aufrufe mit unbekannten Kosten: { $unknown }
cli-replay-error-bad-optimizer-command = Ungültiger Optimiererbefehl „{ $text }“: { $message }
cli-replay-error-optimizer-not-found = Optimiererprogramm { $program } nicht gefunden
