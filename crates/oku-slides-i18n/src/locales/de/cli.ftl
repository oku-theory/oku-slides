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
