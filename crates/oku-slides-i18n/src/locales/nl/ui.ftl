# Interface de l’app (React). Chargé par ui/src/i18n.ts via la requête « messages ».
ui-loading = Laden…

## Document

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · lay-outpakket
   *[other] { $name } · widgetpakket
}
ui-title-rename = Presentatie hernoemen
ui-title-field = Titel van de presentatie
ui-status-unsaved = niet-opgeslagen wijzigingen
ui-status-saved = opgeslagen
ui-status-never-saved = nog niet opgeslagen
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } lay-out
       *[other] { $count } lay-outs
    }
   *[other] { $count ->
        [one] { $count } widget
       *[other] { $count } widgets
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } dia
   *[other] { $count } dia's
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } waarschuwing
   *[other] { $count } waarschuwingen
}
ui-warnings-more = { $count ->
    [one] nog { $count } waarschuwing
   *[other] nog { $count } waarschuwingen
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Presentatie: { $text }
ui-confirm-quit-pack = Afsluiten zonder het gewijzigde pakket op te slaan?
ui-confirm-quit-theme = Afsluiten zonder het gewijzigde thema op te slaan?
ui-confirm-quit-read-only-theme = { $theme } kan hier niet worden opgeslagen. Dit tabblad sluiten en de wijzigingen verliezen?
ui-confirm-update-opener = “{ $deck }” bijwerken naar deze versie van het pakket “{ $pack }”?
ui-confirm-update-opener-copy = “{ $deck }” overzetten naar de kopie “{ $pack }”?
ui-confirm-update-opener-theme = “{ $deck }” bijwerken naar deze versie van het thema “{ $pack }”?
ui-close-writes-pending = Dit tabblad slaat nog op: sluit het zo meteen opnieuw.
ui-confirm-close-writes-pending = Dit tabblad slaat nog op. Toch sluiten en verliezen wat niet is opgeslagen?
ui-confirm-close-writes-pending-linked = Dit tabblad slaat nog op, en deze pakkettabbladen sluiten mee zonder te zijn opgeslagen: { $tabs }. Toch sluiten en verliezen wat niet is opgeslagen?
ui-confirm-close-tab-writes-pending = “{ $tab }” slaat nog op. Toch sluiten en verliezen wat niet is opgeslagen?
ui-confirm-quit-read-only-pack = { $pack } kan hier niet worden opgeslagen. Dit tabblad sluiten en de wijzigingen verliezen? Vraag de agent om het als nieuw pakket op te slaan om ze te bewaren.
ui-confirm-discard-ok = Sluiten zonder opslaan
ui-confirm-update-ok = Bijwerken
ui-confirm-update-later = Niet nu

## Meldingen

ui-toast-copied = Kopie opgeslagen
ui-toast-field-gone = Het veld dat je bewerkte bestaat niet meer: je invoer is verloren.
ui-toast-edit-replaced = Deze tekst is veranderd terwijl je hem bewerkte: jouw versie heeft hem vervangen. Ongedaan maken zet de andere terug.

## Werkbalk

ui-toolbar-undo = Ongedaan maken
ui-toolbar-undo-label = Ongedaan maken: { $label }
ui-toolbar-redo = Opnieuw
ui-toolbar-redo-label = Opnieuw: { $label }
ui-divider-pile = Breedte van de diastapel
ui-divider-notes = Breedte van de agentdraad
ui-toolbar-theme = Thema
ui-toolbar-finish = Klaar
ui-pack-deck-only = Alleen in deze presentatie opgeslagen
ui-toolbar-open = Openen
ui-menu = Menu
ui-menu-new-widget-pack = Nieuw widgetpakket
ui-menu-new-layout-pack = Nieuw lay-outpakket
ui-menu-new-theme = Nieuw thema
ui-toolbar-add-label = Toevoegen aan de dia
ui-side-packs = Pakketten van de presentatie
ui-side-packs-update = Pakketten van de presentatie — updates beschikbaar
ui-side-panel = Zijpaneel
ui-side-fold = Zijpaneel inklappen
ui-side-unfold = Zijpaneel uitklappen
ui-toolbar-history = Geschiedenis tonen
ui-toolbar-thumbs-show = Miniaturen tonen
ui-toolbar-thumbs-hide = Miniaturen verbergen
ui-toolbar-remove-slide = Dia verwijderen
ui-toolbar-remove-hint = Dia { $n } · ongedaan maken met ⌘Z

## Labels voor ongedaan maken

ui-undo-add-widget = “{ $name }” toevoegen
ui-undo-new-slide = Nieuwe dia: { $name }
ui-undo-move-slide = Dia verplaatsen
ui-undo-remove-slide = Dia verwijderen
ui-undo-remove = Verwijderen
ui-undo-paste = Plakken
ui-undo-place-on-grid = Op het raster plaatsen
ui-undo-move-on-grid = Op het raster verplaatsen
ui-undo-resize-on-grid = Formaat op het raster wijzigen
ui-undo-change-anchor = Verankering wijzigen
ui-undo-move = Verplaatsen
ui-undo-resize = Formaat wijzigen
ui-undo-edit-slide = Dia bewerken
ui-undo-rename-pack = Pakket hernoemen
ui-undo-rename-deck = Presentatie hernoemen

## Diastapel

ui-pile-slides = Dia's
ui-pile-layouts = Lay-outs
ui-pile-add-slide = Nieuwe dia
ui-pile-drag-hint = Sleep om te verplaatsen · ⌥↑ ⌥↓
ui-slide-alt = Dia { $n }

## Podium

ui-stage-rendering = Weergeven…
ui-stage-elements = Dia-elementen
ui-stage-fields = Diavelden
ui-stage-edit-text = Tekst bewerken
ui-stage-hint-plain = Enter of Tab voor het volgende · Esc om te annuleren
ui-stage-hint-rich = Tab voor het volgende · ⌘ Enter om te bevestigen · ‘- ’ voor een opsommingsteken · ‘# ’ voor een kop · ⌘B vet, ⌘I cursief, ⌘K link
ui-field = { $kind ->
    [title] Titel
    [subtitle] Ondertitel
    [kicker] Bovenregel
    [text] Tekst
    [body] Hoofdtekst
    [author] Auteur
    [date] Datum
    [organization] Organisatie
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Tekst
    [card] Kaart
    [image] Afbeelding
    [shape] Vorm
    [chart] Grafiek
    [table] Tabel
    [stack] Stapel
   *[other] { $kind }
}
ui-grid-cell = kol. { $cols } · rij { $rows }
ui-ghost-zone = Zone

## Dianotities

ui-notes = Dia-hulpmiddelen
ui-stepper-less = { $label }: één minder
ui-stepper-more = { $label }: één meer
ui-list-item = item
ui-list-add = { $item } toevoegen
ui-list-remove = { $item } verwijderen
ui-list-move = { $item } verplaatsen
ui-list-full = De lijst is vol ({ $max })
ui-list-data-header = Gegevens van de lijst
ui-list-data-shared = Gedeeld door { $count ->
    [one] { $count } weergave
   *[other] { $count } weergaven
}
ui-list-data-bind = Gegevens
ui-list-data-read-only = Uit een query: alleen-lezen
ui-list-cell-refused = Deze waarde past niet bij dit veld, dus de dia toont hier niets. Bewerk de waarde om dit op te lossen.
ui-list-cell-refused-query = Deze waarde past niet bij dit veld, dus de dia toont hier niets. De query bepaalt de waarde.
ui-list-cell-refused-unread = Deze waarde past niet bij dit veld en is te lang om hier te tonen.
ui-list-cell-refused-empty = (geweigerde waarde)
ui-list-cell-refused-asset = Dit bestand past niet bij dit veld, dus de dia toont hier niets.
ui-list-cells-refused-more = { $count ->
    [one] Nog { $count } cel past niet
   *[other] Nog { $count } cellen passen niet
}
ui-undo-list-move = { $item } verplaatsen
ui-agent-color-other = Andere kleur
ui-agent-thread = Agent
ui-agent-new-conversation = Nieuw gesprek
ui-agent-undo-turn = Deze beurt ongedaan maken
ui-agent-detach = Open de agent in een apart venster
ui-agent-attach = Breng de agent terug naar het hoofdvenster
ui-agent-window-empty = Geen agent voor dit tabblad
ui-agent-kept-in-draft = Nergens om te schrijven: tekst bewaard in het concept
ui-agent-panel-missing = Agent niet gereed: tekst bewaard in het concept
ui-agent-md-table = Scrollbare tabel
ui-draft = Concept
ui-draft-send = Naar de agent sturen
ui-draft-send-title = Naar de agent sturen (⌘↩)
ui-draft-discard = Weggooien
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Bijlagen
ui-draft-remove-image = Deze afbeelding verwijderen
ui-attachment-remove = { $name } verwijderen
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } kB
}
ui-attach-empty = { $name } is leeg.
ui-attach-too-large = { $name } is groter dan de limiet van { NUMBER($mb) } MB.
ui-attach-too-many-images = Het concept bevat al zoveel afbeeldingen als mogelijk ({ $max }).
ui-attach-too-many-documents = Het concept bevat al zoveel documenten als mogelijk ({ $max }).
ui-attach-not-ready = Bijlagen zijn nog niet klaar: probeer het zo opnieuw.
ui-attach-too-many-files = Te veel bestanden tegelijk: de limiet is { $max }.
ui-image-drop-insecure = Deze pagina kan geen afbeeldingen plaatsen: open haar in de app of via een lokaal adres.
ui-image-drop-too-large = Samen zijn deze afbeeldingen groter dan de limiet van { NUMBER($mb) } MB.
ui-image-drop-no-room = Deze dia heeft geen ruimte voor een afbeelding.
ui-image-drop-not-image = Alleen PNG-, JPEG-, GIF- en WebP-afbeeldingen kunnen op een dia worden neergezet.
ui-image-drop-shrunk = { $count ->
    [one] Eén afbeelding is verkleind om binnen de groottelimiet te passen.
   *[other] { $count } afbeeldingen zijn verkleind om binnen de groottelimiet te passen.
}
ui-image-drop-animated = { $name } is geanimeerd en groter dan de limiet van { NUMBER($mb) } MB: verkleinen zou alleen het eerste frame behouden.
ui-image-drop-unreadable = { $name } kan niet als afbeelding worden gelezen.
ui-attach-files = Bestanden bijvoegen
ui-draft-send-needs-text = Zeg wat ermee moet gebeuren
ui-agent-state-idle = Agent
ui-agent-state-starting = De agent start…
ui-agent-state-working = De agent is bezig…
ui-agent-dock = Bezig
ui-agent-jump = ↓ Huidige beurt
ui-agent-tool-input = Argumenten
ui-agent-tool-output = Resultaat
ui-agent-sheet = Vraag van de agent
ui-agent-sheet-keys = 1–4 kiezen · Enter bevestigen · E bewerken · Esc annuleren
ui-agent-variants = Varianten
ui-agent-drawer-keys = Klik of 1–4 · Esc sluit
ui-agent-confirm = Bevestiging van de agent

## Dicteren

ui-dictation = Dicteren
ui-dictation-start = Dicteren
ui-dictation-start-title = Dicteren (⌘D)
ui-dictation-type = Schrijf naar de agent
ui-dictation-type-title = Schrijf naar de agent (⌘K)
ui-dictation-agent-stop = Stop de agent (⌘⇧D of Esc)
ui-dictation-agent-working = De agent is bezig…
ui-dictation-agent-working-hint = ⌘⇧D of Esc stopt hem
ui-dictation-finish = Dicteren beëindigen
ui-dictation-finish-title = Beëindigen (⌘D)
ui-dictation-finish-send-title = Beëindigen en verzenden (⌘D)
ui-dictation-cancel = Annuleren
ui-dictation-preparing = Dicteren voorbereiden…
ui-dictation-heard-nothing = Niets gehoord: spreek iets dichter bij de microfoon
ui-dictation-to-cursor = bij de cursor
ui-dictation-to-draft = in het concept
ui-dictation-downloading = Model { $name } downloaden
ui-dictation-download-progress = { $percent }% · { $received } van { $total } · slechts één keer
ui-dictation-listening = Luisteren · { $time }
ui-dictation-transcribing = Laatste zin transcriberen…
ui-dictation-stop-in = Stopt over { $duration }
ui-dictation-speak = Spreek, de tekst verschijnt hier…
ui-dictation-auto-stop = stopt na { $duration } stilte
ui-dictation-to-download = { $size } te downloaden
ui-dictation-settings = Instellingen
ui-dictation-language-auto = Automatische detectie
ui-dictation-model-unavailable = Taal niet ondersteund
ui-dictation-api-key-missing = { $var } is niet ingesteld
ui-hands-free-on = Handsfree luisteren actief
ui-hands-free-pause = Handsfree luisteren pauzeren of hervatten (⌘D)
ui-hands-free-paused = Handsfree gepauzeerd
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } s
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## Sjabloonkiezer

ui-picker-new-slide = Nieuwe dia
ui-picker-set-mine = { $name } · eigen
ui-picker-set-received = { $name } · ontvangen
ui-picker-keys = ← → om te bladeren · Enter om toe te voegen · Esc om te sluiten
ui-picker-close = Sluiten
ui-picker-list = Lay-outs
ui-widget-picker-filter = Filteren op naam, label of beschrijving
ui-widget-picker-empty = Geen widget komt overeen met ‘{ $query }’.
ui-widget-picker-list = Widgets
ui-widget-picker-keys = Pijltjes om te bladeren · Enter om toe te voegen · Esc om te sluiten

## Grafiek

ui-chart-panel = Grafiek
ui-chart-kinds = Grafiektype
ui-chart-kind = { $kind ->
    [line] Lijnen
    [pie] Cirkel
    [scatter] Spreiding
    [radar] Radar
    [waterfall] Waterval
   *[bar] Staven
}
ui-chart-no-data = Deze grafiek heeft geen gegevenstabel.
ui-chart-options = Grafiekopties
ui-chart-stack = Gestapeld
ui-chart-waterfall-hint = Vink Totaal aan voor een totaalbalk.
ui-chart-waterfall-hint-colors = Kies de kleur van een balk aan het eind van de rij.
ui-chart-colors = Reekskleuren
ui-chart-color-of = Kleur van { $name }
ui-chart-color-auto = Automatisch
ui-chart-color-pick = Kleur { $n }
ui-chart-row-color-header = Balkkleur
ui-chart-row-color-of = Kleur van de balk van rij { $row }
ui-chart-column-name = Naam van kolom { $col }
ui-chart-remove-column = Kolom verwijderen
ui-chart-cell = Rij { $row }, kolom { $col }
ui-chart-remove-row = Rij verwijderen
ui-chart-add-row = Rij
ui-chart-add-column = Kolom
ui-chart-series = Reeks { $n }

## Tabel

ui-table-panel = Tabel
ui-table-options = Tabelopties
ui-table-header-row = Koprij
ui-table-header-column = Eerste kolom als kop
ui-table-striped = Gestreepte rijen
ui-table-alignment = Kolomuitlijning
ui-table-align-of = Uitlijning van { $name }
ui-table-align = { $align ->
    [start] Begin
    [center] Gecentreerd
    [end] Einde
   *[auto] Automatisch
}
ui-table-column = Kolom { $n }
ui-table-no-data = Deze tabel bevat geen gegevens.
ui-show-as = Weergeven als
ui-show-as-table = Weergeven als tabel
ui-show-as-chart = Weergeven als grafiek

## Bestanden

ui-file-open-prompt = Pad van het te openen bestand (.oku-slides.pdf, .json of .pptx)
ui-file-filter-presentations = Presentaties
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Opslaan als (volledig pad)

## Tabbladen

ui-tabs = Geopende presentaties
ui-tab-new = Nieuw tabblad
ui-tab-close = Tabblad sluiten
ui-tab-unsaved = Niet-opgeslagen wijzigingen
ui-tab-kind-pack = { $title }, pakket{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, thema{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Thema
ui-preview-theme = Voorbeeldthema
ui-preview-label = Voorbeeld:
ui-preview-span = Voorbeeldvak
ui-preview-span-full = Volledige breedte
ui-preview-span-half = Half
ui-preview-span-third = Derde
ui-tab-move-new-window = Naar nieuw venster verplaatsen
ui-tab-move-to = Naar venster { $n } verplaatsen
ui-tab-close-others = Andere tabbladen sluiten
ui-close-cancel = Annuleren
ui-disk-replaced-question = { $file } is op de schijf vervangen door een andere presentatie.
ui-disk-replaced-overwrite = Overschrijven
ui-disk-replaced-save-as = Opslaan als…
ui-same-deck-question = { $file } is een versie van de presentatie die open is in het tabblad ‘{ $title }’.
ui-same-deck-merge = Samenvoegen in dat tabblad
ui-same-deck-apart = Apart openen
ui-history = Geschiedenis
ui-history-version = Versie van { $date }
ui-history-restore = Herstellen
ui-history-close = Geschiedenis sluiten
ui-history-anonymous = Anoniem
ui-history-slider = Versies van de presentatie
ui-history-removed-since = sindsdien verwijderd
ui-history-changed-since = sindsdien gewijzigd
ui-history-added-since = sindsdien toegevoegde dia's: { $count }
ui-help = Help
ui-help-caption = Dia { $index } van { $count } · alleen-lezen
ui-slide-previous = Vorige dia
ui-slide-next = Volgende dia
ui-present = Presentatie
ui-present-slide = Dia { $index } van { $count }
ui-present-screen = Presenteren op volledig scherm
ui-help-close = Help sluiten
ui-help-search = Zoeken in de help
ui-help-search-placeholder = Zoeken…
ui-help-search-empty = Geen resultaten
ui-help-search-count = { $count ->
    [one] 1 resultaat
   *[other] { $count } resultaten
}
ui-widgets-common = Gedeeld
ui-widgets-new = Nieuwe widget
ui-widgets-name = Widgetnaam (kleine letters, cijfers en koppeltekens)
ui-layouts-name = Lay-outnaam (kleine letters, cijfers en koppeltekens)
ui-widgets-name-taken = Deze naam is al in gebruik
ui-widgets-name-letter = De naam moet met een letter beginnen
ui-widgets-empty = Dit pakket heeft nog geen widget.
ui-layouts-new = Nieuwe lay-out
ui-layouts-empty = Dit pakket heeft nog geen lay-out.
ui-confirm-delete-ok = Verwijderen
ui-widgets-preview = Widgetvoorbeeld
ui-widgets-no-preview = Geen voorbeeld
ui-widgets-field-bound = Gekoppeld aan de presentatie: hier alleen-lezen
ui-widgets-source = Broncode
ui-widgets-settings-tab = Instellingen
ui-widgets-unsaved = Niet opgeslagen
ui-widgets-in-error = Widgets met fouten
ui-widgets-none-in-error = Geen enkele widget heeft fouten
ui-widgets-open = Widget { $name } openen
ui-widgets-delete-named = { $name } verwijderen
ui-widgets-confirm-delete = De widget “{ $name }” verwijderen?
ui-layouts-confirm-delete = De lay-out “{ $name }” verwijderen?
ui-pile-menu = Acties voor { $name }
ui-pile-menu-rename = Naam wijzigen
ui-pile-menu-delete = Verwijderen
ui-pile-menu-duplicate = Dupliceren
ui-pack-pile-hint = Sleep om te verplaatsen · ⌥↑ ⌥↓ · Dubbelklik of F2 om te hernoemen
ui-theme-name = Naam van het thema
ui-theme-unsaved = Themawijzigingen niet opgeslagen
ui-widgets-removed-by-agent = De agent heeft widget { $name } verwijderd.
ui-layouts-removed-by-agent = De agent heeft lay-out { $name } verwijderd.

## Importeren

ui-import-title = Een PowerPoint-presentatie importeren
ui-import-mode = Importmodus
ui-import-hifi = Getrouwe kopie
ui-import-hifi-note = Behoudt het uiterlijk van het origineel, met een thema en lay-outs voor deze presentatie.
ui-import-retrofit = Mijn lay-outs gebruiken
ui-import-retrofit-note = Bouwt de dia's opnieuw op met lay-outpakketten en een thema uit de bibliotheek.
ui-import-layout-packs = Lay-outpakketten
ui-import-theme-default = Standaardthema
ui-import-no-packs = Geen lay-outpakket in de bibliotheek.
ui-import-tune = Verfijnen met de agent
ui-import-tune-note = De agent vergelijkt elke dia met het origineel en corrigeert de verschillen.
ui-import-tune-note-retrofit = De agent vergelijkt elke dia met het origineel en ontwerpt widgets voor de vormen die je lay-outs niet kunnen tonen.
ui-import-tune-unavailable = Geen bruikbare agent: { $reason }
ui-import-submit = Importeren
ui-import-busy = Bezig met importeren…
ui-import-dismiss-waiting = Wachtende bestanden overslaan ({ $count })
ui-update-available = Oku Slides { $version } is beschikbaar.
ui-update-install = Installeren en opnieuw starten
ui-update-see-release = Release bekijken
ui-update-later = Straks
ui-update-notice-close = Sluiten
ui-update-installing = Update downloaden… { $percent }%
ui-update-downloading = Update downloaden…
ui-update-up-to-date = Oku Slides is up-to-date.
ui-update-check = Zoeken naar updates…
ui-about = Over Oku Slides
ui-about-version = Versie { $version }
ui-about-changelog = Wat is er nieuw
ui-about-breaking = niet compatibel
ui-about-close = Sluiten

ui-shortcut-theme = thema, thema's, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Gidsen voor agents
ui-guides-edit = Bewerken
ui-guides-use = Gebruiken
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Ingebouwd
ui-guides-origin-local = Van jou
ui-guides-origin-received = Ontvangen
ui-guides-approve = Deze gids goedkeuren
ui-guides-awaiting = Pas naar de agent gestuurd na jouw goedkeuring.
ui-guides-awaiting-mixed = Om goed te keuren: maak je wijzigingen aan deze gidsen ongedaan, of herschrijf of leeg de gids die nog wacht.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Deze presentatie brengt pakketten of thema's mee
ui-received-intro = Controleer wat elk bevat. Niets komt in je bibliotheek en geen gids bereikt de agent voordat je bevestigt.
ui-received-offline = Pakketten en thema's kunnen je bestanden en het netwerk niet lezen.
ui-received-add = Toevoegen aan mijn bibliotheek
ui-received-approve = Gidsen goedkeuren
ui-received-dismiss = OK
ui-received-later = Later
ui-received-install = Wordt aan je bibliotheek toegevoegd
ui-received-kind-widgets = Widgets
ui-received-kind-layouts = Lay-outs
ui-received-kind-theme = Thema
ui-received-relation-new-pack = Nieuw pakket
ui-received-relation-new-version = Nieuwe versie
ui-received-relation-held = Al in je bibliotheek
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Naamruimte: { $namespace }
ui-received-items = Inhoud: { $names }
ui-received-more = { $names } en nog { $count }
ui-received-requires = Vereist: { $names }
ui-received-tokens = Tokens: { $names }
ui-received-fonts = Lettertypen: { $names }
ui-received-profiles = { $count ->
    [one] { $count } lay-outprofiel
   *[other] { $count } lay-outprofielen
  }
ui-received-code = Typst-code: { NUMBER($kb) } kB
ui-trace-gone = Dit element bestaat niet meer
ui-inspector = Inspector
ui-inspector-data = Gegevens
ui-inspector-no-theme = Geen thema
ui-inspector-offer = Aangeboden door de agent
ui-data-pane = Gegevens
ui-data-pane-close = Gegevens sluiten
ui-data-pane-resize = Grootte van gegevens wijzigen
ui-data-pane-maximize = Gegevens vergroten
ui-data-pane-restore = Gegevens verkleinen
ui-data-shared-by = Gedeeld door { $count ->
    [one] { $count } weergave
   *[other] { $count } weergaven
}
ui-data-tab = Gegevens
ui-data-add = Gegevens toevoegen
ui-data-rename = Naam wijzigen
ui-data-remove = Verwijderen
ui-data-column-type = Kolomtype
ui-data-type-text = Tekst
ui-data-type-number = Getal
ui-data-type-integer = Geheel getal
ui-data-type-bool = Ja/nee
ui-data-type-date = Datum
ui-data-views = { $count ->
    [one] { $count } weergave
   *[other] { $count } weergaven
}
ui-data-unused = Ongebruikt
ui-data-size = Kolommen: { $columns } · Rijen: { $rows }
ui-data-page = Rijen { $first }–{ $last } van { $total }
ui-data-previous = Vorige rijen
ui-data-next = Volgende rijen
ui-data-open = Gegevens openen
ui-data-add-query = Query toevoegen
ui-data-kind-manual = Handmatig ingevoerd
ui-data-kind-query = Query
ui-data-state-pending = Wordt berekend…
ui-data-state-ready = Klaar
ui-data-state-failed = Mislukt
ui-data-query-sql = SQL-query
ui-data-query-apply = Toepassen
ui-data-query-inputs = Leest:
ui-data-query-edit = Query bewerken
ui-data-tags-title = Labels
ui-data-tags-add = Deze versie labelen
ui-data-tags-name = Naam van het label
ui-data-tags-remove = Label ‘{ $name }’ verwijderen
ui-data-tags-previous = Gelezen door PREVIOUS
ui-data-tags-unreadable = Geschiedenis ontbreekt hier
ui-themes = Thema's
ui-offer-open = Openen: { $title }
ui-offer-settings = Aangeboden instellingen: { $title }
ui-knowledge-awaiting = { $count ->
    [one] Deze presentatie bevat { $count } kennisbestand dat je niet hebt goedgekeurd
   *[other] Deze presentatie bevat { $count } kennisbestanden die je niet hebt goedgekeurd
  }: de agent kan ze niet lezen.
ui-knowledge-review = Bekijken…
ui-knowledge-over-limit = De kennisbank overschrijdt haar limieten ({ $limits }). Alleen bestanden verwijderen brengt haar er weer onder: vraag de agent er een paar te verwijderen.
ui-knowledge-limit-too-many-files = te veel bestanden
ui-knowledge-limit-file-too-large = een te groot bestand
ui-knowledge-limit-total-too-large = totale grootte te groot
ui-knowledge-dialog-title = Ontvangen kennis
ui-knowledge-size = { NUMBER($kb) } kB
ui-knowledge-show = Tonen
ui-knowledge-hide = Verbergen
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } verborgen teken wordt getoond als ⟨U+…⟩.
   *[other] { $count } verborgen tekens worden getoond als ⟨U+…⟩.
  }
ui-knowledge-approve = Goedkeuren
ui-knowledge-too-large = Dit bestand is te groot om goed te keuren: verwijder het.
ui-knowledge-more = { $count ->
    [one] Nog { $count } bestand staat niet in de lijst.
   *[other] Nog { $count } bestanden staan niet in de lijst.
  }
ui-knowledge-close = Sluiten
ui-knowledge-link-broken = Dit bestand staat niet in de kennisbank.
ui-knowledge-tree-label = Kennisbestanden
ui-knowledge-empty = Deze presentatie heeft nog geen kennis.
ui-knowledge-awaiting-badge = Wacht op goedkeuring
ui-knowledge-file-gone = { $path } is uit de kennisbank verwijderd.
ui-knowledge-trace-gone = Dit bestand staat niet meer in de kennisbank
ui-knowledge-truncated = De rest van dit bestand ({ NUMBER($kb) } KB) wordt niet getoond.
ui-knowledge-in-history = De kennisbank is niet beschikbaar tijdens het bekijken van de geschiedenis.
ui-knowledge-header-invalid = De frontmatter van dit bestand is onleesbaar: de ruwe tekst wordt getoond.
ui-markdown-failed = Deze tekst kon niet worden getoond.
ui-markdown-link-blocked = Deze link kan hier niet worden geopend.
ui-knowledge-close-file = Bestand sluiten
ui-knowledge-open-files = Geopende bestanden
ui-knowledge-header-type = Type
ui-knowledge-header-status = Status
ui-knowledge-header-tags = Labels
ui-knowledge-header-generated = Gegenereerd
ui-knowledge-header-verified = Geverifieerd
ui-knowledge-header-stale = Verouderd
ui-knowledge-header-sources = Bronnen
ui-knowledge-tab-title = { $name } — Kennis
ui-data-canvas-tab-title = { $name } — Gegevens
ui-knowledge-open = Kennisbank
ui-knowledge-open-failed = De kennisbank kon niet worden getoond.
ui-tab-open-data-canvas = Datacanvas
ui-data-canvas-in-history = Het deck toont zijn geschiedenis: het datacanvas komt terug als die sluit.
ui-data-canvas-graph-failed = De datagraaf kon niet worden gelezen.
ui-data-canvas-reveal-failed = De dia kon niet worden getoond.
ui-data-canvas-previous = vorige versie
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Datagraaf
ui-data-canvas-aria-node = Druk op Enter of Spatie om een knooppunt te selecteren.
ui-data-canvas-aria-edge = Druk op Enter of Spatie om een verbinding te selecteren.
ui-data-canvas-controls = Bediening van het canvas
ui-data-canvas-zoom-in = Inzoomen
ui-data-canvas-zoom-out = Uitzoomen
ui-data-canvas-fit = Passend in beeld
ui-data-canvas-minimap = Overzichtskaart
ui-data-canvas-derive = Nieuwe afgeleide gegevens
ui-data-canvas-derive-more = Ook geselecteerd: { $count }
ui-data-canvas-expand = Raster altijd tonen
ui-data-canvas-columns = Kolommen
ui-data-picker-title = Welke gegevens?
ui-data-picker-keys = ↑ ↓ om te bladeren · Enter om te kiezen · Esc om te annuleren
ui-data-picker-list = De gegevens van het deck
ui-data-picker-new = Nieuwe gegevens
ui-data-picker-failed = De gegevens van het deck konden niet worden gelezen.
ui-data-picker-old-chart = Het Base-pakket van deze presentatie is ouder dan de gegevens: werk het bij in Pakketten van de presentatie om de gegevens van deze grafiek te kiezen.
