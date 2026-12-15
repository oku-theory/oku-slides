pdf-unreadable = PDF nicht lesbar
pdf-unsupported-version = Dieses PDF wurde mit einer neueren Version von Oku Slides erstellt
pdf-corrupted = Die Quellen in diesem PDF sind beschädigt
pdf-write = Das PDF konnte nicht geschrieben werden

render-compile = Die Präsentation konnte nicht gerendert werden
render-pdf = Der PDF-Export ist fehlgeschlagen
render-no-page = Diese Seite existiert nicht
render-setup = Der Renderer konnte nicht starten
render-image = Das Bild der Folie konnte nicht erzeugt werden
render-missing-image = fehlendes Bild
diagnostic-error = Fehler
diagnostic-warning = Warnung
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = Hinweis: { $hint }
diagnostic-unknown-color = das Design hat keine Farbe „{ $name }“: sie wird in ink-muted gezeichnet
diagnostic-recolor-failed = das Bild kann nicht umgefärbt werden ({ $mode }): es wird unverändert gezeichnet
render-chart-failed = Diagramm konnte nicht gezeichnet werden

registry-bad-pack-id = Ungültige Paket-Kennung: { $id }
registry-base-pack-broken = Das integrierte Paket ist beschädigt ({ $file }); installieren Sie die App neu.
registry-duplicate-pack = Zwei Pakete der Präsentation teilen sich { $pack }.
registry-compile = Die Widgets des Pakets konnten nicht kompiliert werden
registry-missing = Das Paket deklariert keine Widgets
render-timeout = Das Rendern dauerte länger als { $seconds } s und wurde abgebrochen
render-out-of-memory = Das Rendern benötigte mehr als { $mib } MiB Speicher und wurde abgebrochen
render-worker-lost = Der Rendering-Prozess wurde beendet: { $reason }
render-frame = Unlesbare Nachricht des Rendering-Prozesses: { $reason }
render-page-too-large = Diese Folie ist zu groß für die Vorschau (mehr als { $mib } MiB, oft wegen eines sehr großen Bildes). Sie lässt sich weiterhin als PDF oder PNG exportieren.
render-stale = Das Rendern wurde ersetzt; bitte erneut versuchen
render-pack-disabled = Die Widgets des Pakets „{ $pack }“ sind für diese Sitzung deaktiviert
render-protocol = Der Rendering-Prozess gehört zu einer anderen Version von Oku Slides; starten Sie die Anwendung neu
render-chart-ink = Diesem dunklen Design fehlt die nutzbare Farbe „{ $color }“; seine Diagramme wären unleserlich
render-remote = Der Rendering-Prozess konnte die Anfrage nicht ausführen: { $reason }
registry-schema-remote = Ungültige Widget-Registry: { $message }
probe-not-probed = Noch nicht geprüft: Die Zeit für die Widgets des Pakets ist abgelaufen. Die Prüfung folgt beim nächsten Rendern.
probe-too-many-files = Das Paket hat mehr als { $max } Widget-Dateien: Diese wird nicht geladen.
probe-too-large = Größer als { $max } KiB: nicht geladen.

import-unreadable = Diese Präsentation kann nicht gelesen werden
import-not-a-presentation = Diese Datei ist keine PowerPoint-Präsentation
import-protected = Diese Präsentation ist verschlüsselt oder im alten .ppt-Format: Speichern Sie sie zuerst als .pptx
import-too-large = Diese Präsentation ist zu groß für den Import
import-output-too-large = Das entstehende Deck würde die für einen Import zulässige Größe überschreiten
import-no-profiles = Die gewählten Layout-Pakete bieten kein Profil an.
import-generated-registry = Die für diesen Import erzeugten Layouts sind ungültig.
import-generated-pack = Das Manifest der für diesen Import erzeugten Layouts kann nicht geschrieben werden.
import-plan-refused = Das für diesen Import erstellte Deck ist ungültig.
import-loss-list-levels = Listenebenen auf eine Ebene reduziert
import-loss-merged-cells = Verbundene Zellen aufgelöst
import-loss-percent-stacked = 100-%-gestapeltes Diagramm als gestapelt dargestellt
import-loss-chart-format = Zahlenformat { $format } des Diagramms nicht übernommen
import-loss-run-style = { $effect ->
    [underline] Unterstreichung verloren
    [strike] Durchstreichung verloren
    [baseline] Hoch- oder Tiefstellung verloren
    [caps] Großbuchstaben verloren
    [font] Schriftart eines Abschnitts durch die des Felds ersetzt
    [tracking] Zeichenabstand eines Abschnitts durch den des Felds ersetzt
    [weight] Normaler Abschnitt wie das Feld fett dargestellt
    [slant] Aufrechter Abschnitt wie das Feld kursiv dargestellt
   *[highlight] Hervorhebung verloren
}
import-loss-transform = Drehung, Spiegelung oder Zuschnitt verloren
import-loss-color-dropped = Die Farbe { $color } hat keine ähnliche Designfarbe: Designfarbe verwendet
import-loss-text-truncated = Text gekürzt, um die Grenzen einzuhalten
import-loss-table-truncated = Tabelle gekürzt, um die Grenzen einzuhalten
import-loss-chart-truncated = Diagrammdaten gekürzt, um die Grenzen einzuhalten
import-loss-opaque = { $reason ->
    [media] Video oder Ton nicht importiert (kein Ersatzbild)
    [ole] Eingebettetes Objekt nicht importiert (kein Ersatzbild)
    [math] Formel nicht importiert (kein Ersatzbild)
    [smartart] SmartArt nicht importiert (kein Ersatzbild)
   *[unknown] Nicht unterstütztes Objekt nicht importiert (kein Ersatzbild)
}
import-loss-smartart-layout = SmartArt ohne Zeichnung: Der Text wird als Karten angeordnet, das Diagrammlayout geht verloren
import-loss-unsupported-image = Bild im Format { $format } nicht importiert
import-loss-hidden-slide = Ausgeblendete Folie als sichtbar importiert
import-loss-effects = Schatten, Spiegelungen und 3D-Effekte verloren
import-loss-series-dropped = Ein Kreisdiagramm zeigt nur eine Datenreihe: { $kept } behalten, { $dropped } verworfen
import-loss-repeated-decor = { $slides ->
   [one] Kopf- oder Fußzeile „{ $text }“ auf { $slides } Folie wiederholt, weggelassen: das Design zeichnet eigene
  *[other] Kopf- oder Fußzeile „{ $text }“ auf { $slides } Folien wiederholt, weggelassen: das Design zeichnet eigene
}
import-loss-no-slot = Inhalt weggelassen: das gewählte Layout hat keinen Platz dafür
import-loss-moved-to-notes = Text in die Sprechernotizen verschoben: die Titelfolie hat keinen Platz dafür
import-loss-items-dropped = Zu viele Elemente auf der Folie: { $dropped } Elemente ausgelassen
import-loss-page-fitted = Quellseite { $width } × { $height } pt ist nicht 16:9: Inhalt skaliert und zentriert
import-loss-paragraph-style = Ausrichtung, Zeilen- oder Absatzabstand oder Einzug eines Absatzes an das Feld angeglichen
import-loss-shape-style = { $effect ->
    [gradient] Farbverlauf als Volltonfarbe dargestellt
    [picture] Füllbild auf den Rahmen der Form gestreckt
    [dash] Gestrichelte Linie durchgehend dargestellt
    [arrow] Pfeilspitzen der Linie nicht gezeichnet
   *[geometry] Unbekannte Form als Rechteck dargestellt
}
import-loss-layout-dropped = Zu viele Layouts für ein Paket: „{ $layout }“ hat kein Widget; seine Folien nutzen das leere Widget und erhalten seine Dekoration als Elemente
import-loss-decor-truncated = { $omitted ->
    [one] Dekoration gekürzt, um in die Größe einer Paketdatei zu passen: { $omitted } Element ausgelassen
   *[other] Dekoration gekürzt, um in die Größe einer Paketdatei zu passen: { $omitted } Elemente ausgelassen
}
import-loss-table-style = Tabellenstil angenähert: eigene Zellhintergründe, Rahmen, Spaltenbreiten, Zeilenhöhen oder Textgrößen gehen verloren
import-loss-overflow = Element „{ $element }“ ragt über den Folienrand hinaus
import-loss-empty-data = Tabelle oder Diagramm ohne Daten: nichts eingefügt
import-reference-unavailable = Keine visuelle Bewertung: { $cause ->
    [timeout] das Referenz-Rendering hat zu lange gedauert
    [memory] das Referenz-Rendering hat zu viel Speicher benötigt
    [pages] das Referenz-Rendering hat { $reference ->
        [one] { $reference } Seite
       *[other] { $reference } Seiten
    } für { $deck } im Deck
    [missing] LibreOffice (soffice) wurde nicht gefunden; Pfad in import.soffice angeben
    [refused] LibreOffice wurde gefunden, kann hier aber nicht laufen; in import.soffice die Programmdatei angeben (…/LibreOffice.app/Contents/MacOS/soffice), kein Skript
   *[failed] der Referenz-Renderer konnte die Präsentation nicht lesen
}
import-region-suspect = Abweichung zurückgestellt, ein bekannter Fehler des Referenz-Renderers: { $limit ->
    [autofit] er verkleinert an sein Feld angepassten Text, wenn PowerPoint keine Skalierung gespeichert hat
    [tracking] er zeichnet gesperrten Text breiter
    [chart] er zeichnet Diagramme nur ungefähr
    [default_font] er zeichnet Text, dessen Schrift nur die Standardwerte der Präsentation nennen, in seiner Ersatzschrift
    [no_substitute] er kennt für diese Schrift keinen Ersatz und zeichnet sie in einer anderen
    [smart_art_style] er zeichnet SmartArt-Text in seinem eigenen Stil
   *[smart_art] er zeichnet SmartArt-Text zu klein
}
import-font-substituted = { $family } ersetzt durch { $by } mit passenden Metriken
import-font-missing = { $family } nicht gefunden: der Text verwendet { $by }
import-font-restricted = { $family }: die Lizenz verbietet, einige Schnitte in die Präsentation einzubetten; Text in diesen Stilen verwendet die übrigen Schnitte
import-font-restricted-substituted = { $family } darf nicht in die Präsentation eingebettet werden (Lizenz): ersetzt durch { $by } mit passenden Metriken
import-font-restricted-missing = { $family } darf nicht in die Präsentation eingebettet werden (Lizenz): der Text verwendet { $by }
import-font-too-large = { $family }: Dateien zu groß, um sie in das Deck einzubetten; der Text verwendet { $by }
import-font-missing-no-fallback = { $family } nicht gefunden, ebenso wenig die Fließtextschrift des Themes: der Text wird mit der Standardschrift der Engine dargestellt
import-font-too-large-no-fallback = { $family }: Dateien zu groß, um sie in das Deck einzubetten, und die Fließtextschrift des Themes ist ebenfalls nicht verfügbar: der Text wird mit der Standardschrift der Engine dargestellt
import-font-restricted-no-fallback = { $family } darf nicht in die Präsentation eingebettet werden (Lizenz), und die Fließtextschrift des Themes ist ebenfalls nicht verfügbar: der Text wird mit der Standardschrift der Engine dargestellt
import-warning-effect-ignored = Effekt nicht importiert: { $detail }
import-warning-approximated = Näherungsweise dargestellt: { $detail }
import-warning-unreadable-item = Unlesbares Element übersprungen: { $detail }
import-warning-unreadable-part = Unlesbarer Teil: { $detail }
import-warning-missing-part = Fehlender Teil: { $detail }
import-warning-unsupported-chart = Nicht unterstütztes Diagramm: { $detail }
import-warning-unsupported-image = Bildformat nicht unterstützt: { $detail }
import-warning-oversized-image = Bild zu groß für den Import (Pixelanzahl): { $detail }
import-warning-external-image = Verknüpftes Bild außerhalb der Datei, nicht importiert: { $detail }
import-warning-unsafe-svg = SVG-Bild von unsicheren Inhalten bereinigt oder verworfen: { $detail }
import-warning-unknown-table-style = Unbekannte Tabellenformatvorlage: { $detail }
import-warning-unsafe-link = Link abgelehnt: { $detail }
import-warning-nesting-too-deep = Verschachtelung zu tief, abgeschnitten: { $detail }
import-warning-font-embedded-unreadable = Eingebettete Schriftart unlesbar: { $detail }
import-warning-truncated = Zu viele Warnungen: weitere werden ausgelassen
render-chart-too-many-values = zu viele Werte zum Zeichnen ({ $count }, höchstens { $max })

lint-at-slide = Folie { $number } ({ $slide })
lint-at-element = Folie { $number } ({ $slide }), Element { $element }
lint-underfilled = { $at }: der Inhalt füllt nur { $fill } % des Inhaltsbereichs; Inhalt ergänzen, vergrößern oder ein luftigeres Layout wählen
lint-empty-body = { $at }: { $kind ->
    [headings] der Inhalt besteht nur aus Überschriftzeilen ohne Text; schreibe den Inhalt darunter oder entferne die Folie
   *[empty] der Inhalt unter dem Titel ist leer; schreibe den Inhalt, den der Titel ankündigt, oder entferne die Folie
}
lint-overflow = { $at }: { $side ->
    [page] läuft auf eine weitere Seite über; Text kürzen oder die Folie teilen
    [right] ragt { $pt } pt über den rechten Rand; kürzen oder schmaler machen
   *[bottom] ragt { $pt } pt über den unteren Rand; Text kürzen oder die Folie teilen
}
lint-overlap = { $at }: sein Text liegt über { $with } ({ $pct } % des kleineren); eines von beiden verschieben oder in der Größe ändern
lint-placeholder = { $at }: { $field } enthält noch den Platzhalter „{ $text }“; den echten Text schreiben
lint-title-count = { $at }: Der Titel kündigt { $said } an, aber keine Gruppe des Inhalts hat so viele (die größte hat { $shown }); Titel und Folie in Einklang bringen
lint-param-weights-count = { $at }: das Verhältnis { $param } hat { $parts ->
    [one] { $parts } Teil
   *[other] { $parts } Teile
    } für { $columns ->
    [one] { $columns } Spalte
   *[other] { $columns } Spalten
    }, daher werden die Spalten gleich breit gezeichnet; ein Verhältnis mit { $columns ->
    [one] { $columns } Teil
   *[other] { $columns } Teilen
    } wählen oder equal
lint-param-zero-total = { $at }: die Werte von { $param } ergeben null, daher wird das Element leer gezeichnet; geben Sie mindestens einem Segment einen Wert über null
lint-param-negative-value = { $at }: ein Wert von { $param } liegt unter null, daher wird das Element leer gezeichnet; verwenden Sie null oder mehr
lint-param-missing-target = { $at }: im Fortschrittsmodus fehlt { $param }, daher wird der Balken leer gezeichnet; geben Sie den Wert an, der den Balken füllt
lint-param-target-not-positive = { $at }: { $param } ist nicht größer als null, daher wird der Balken leer gezeichnet; legen Sie ein Ziel über null fest
lint-param-unknown-endpoint = { $at }: eine Verbindung in { $param } führt von „{ $from }“ zu „{ $to }“, aber einer dieser Schlüssel gehört zu keinem Eintrag, daher wird sie nicht gezeichnet; verwenden Sie den Schlüssel eines vorhandenen Eintrags
lint-param-self-link = { $at }: eine Verbindung in { $param } führt von „{ $key }“ zu sich selbst, daher wird sie nicht gezeichnet; verbinden Sie zwei verschiedene Einträge
lint-param-duplicate-link = { $at }: die Verbindung in { $param } von „{ $from }“ zu „{ $to }“ steht zweimal da, daher wird sie einmal gezeichnet; entfernen Sie die Kopie
lint-param-cycle = { $at }: die Verbindung in { $param } von „{ $from }“ zu „{ $to }“ schließt einen Kreis, daher wird sie nicht gezeichnet; lassen Sie die Verbindungen in eine Richtung laufen
lint-param-duplicate-key = { $at }: mehrere Einträge in { $param } haben den Schlüssel „{ $key }“, daher wird nur der erste gezeichnet; geben Sie jedem Eintrag einen eigenen Schlüssel
lint-param-missing-cells = { $at }: eine Zeile von { $param } hat { $found ->
    [one] { $found } Wert
   *[other] { $found } Werte
    } für { $expected ->
    [one] { $expected } Spalte
   *[other] { $expected } Spalten
    }, daher werden die fehlenden leer gezeichnet; die fehlenden Werte ergänzen
lint-param-extra-cells = { $at }: eine Zeile von { $param } hat { $found ->
    [one] { $found } Wert
   *[other] { $found } Werte
    } für { $expected ->
    [one] { $expected } Spalte
   *[other] { $expected } Spalten
    }, daher werden die überzähligen nicht gezeichnet; sie entfernen
lint-param-several-recommended = { $at }: { $count ->
    [one] { $count } Eintrag in { $param } ist als empfohlen markiert
   *[other] { $count } Einträge in { $param } sind als empfohlen markiert
    }, daher wird nur der erste hervorgehoben; nur einen markieren
lint-param-span-columns = { $at }: { $param } überspannt { $span ->
    [one] { $span } Spalte
   *[other] { $span } Spalten
    }, es gibt aber nur { $columns ->
    [one] { $columns } Spalte
   *[other] { $columns } Spalten
    }, daher wird die erste Zelle in einfacher Größe gezeichnet; Spalten hinzufügen oder einen Wert wählen, der eine Spalte überspannt
lint-unchanged-slides = { $slides }: Das Rendering hat sich nicht geändert, also hat sich nichts geändert, was der Nutzer sieht; melden Sie es nicht als erledigt; prüfen Sie, ob das Layout oder Widget liest, was gesetzt wurde (ein Rahmen in einem Fluss-Slot, ein Parameter, den sein Modus ignoriert)
lint-unchanged-deck = Das Aussehen der Präsentation hat sich geändert, aber das Rendering keiner Folie, also hat sich nichts geändert, was der Nutzer sieht; melden Sie es nicht als erledigt; prüfen Sie, ob eine Folie liest, was gesetzt wurde (ein Token, das kein Widget nutzt, ein bereits aktives Theme)
lint-unavailable = Der Schreibvorgang ist erledigt, aber das Folien-Lint konnte nicht laufen ({ $reason }), daher wird kein Befund gemeldet: prüfen Sie die Präsentation mit deck_outline, bevor Sie sie für sauber erklären.
lint-reason-stale = das letzte Rendering der Präsentation wurde nicht abgeschlossen
lint-review-unavailable = Die Prüfung der Präsentation konnte nicht laufen ({ $reason }), über ihre Warnungen ist nichts bekannt: prüfen Sie die Präsentation mit deck_outline, bevor Sie sie für sauber erklären.
review-text-gone = Ohne Auftrag aus der Präsentation entfernt: { $tokens }. Prüfen Sie, ob das gewollt war.
review-text-gone-more = Ohne Auftrag aus der Präsentation entfernt: { $tokens } und { $more } weitere. Prüfen Sie, ob das gewollt war.
review-text-stale = „{ $old }“ wurde auf { $done } zu „{ $new }“, die alte Formulierung steht aber noch auf { $left }. Wenden Sie die Änderung auch dort an, wenn die Anfrage sie abdeckt.
review-list-more = { $list } und { $more } weitere
lint-count-2 = zwei
lint-count-3 = drei
lint-count-4 = vier
lint-count-5 = fünf
lint-count-6 = sechs
lint-count-7 = sieben
lint-count-8 = acht
lint-count-9 = neun
lint-count-10 = zehn
lint-count-measures = jahre, jahren, jahr, monate, monaten, monat, wochen, woche, tage, tagen, tag, stunden, stunde, minuten, minute, sekunden, millionen, million, mio, milliarden, milliarde, mrd, tausend, prozent, mal, kg, km, gb, tb, mb, usd, eur, euro, dollar, januar, jänner, februar, märz, april, mai, juni, juli, august, september, oktober, november, dezember, uhr
lint-count-labels = schritt, phase, teil, kapitel, seite, folie, abschnitt, stufe, level, runde, version, tag, woche, jahr, quartal, nr, von, modul, lektion, anhang, abbildung, tabelle, punkt, nummer
lint-count-ranks = top, beste, besten, schlechteste
lint-param-short-trend = { $at }: ein Verlauf in { $param } hat nur eine Zahl, daher wird keine Verlaufslinie gezeichnet; gib mindestens zwei Zahlen an oder entferne ihn
lint-param-gauge-range = { $at }: bei einer Messuhr in { $param } liegt das Maximum nicht über dem Minimum, daher wird nur ihre Spur gezeichnet; setze ein Maximum über dem Minimum
