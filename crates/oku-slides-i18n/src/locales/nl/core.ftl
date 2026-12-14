op-slide-not-found = Dia niet gevonden: { $subject }
op-element-not-found = Element niet gevonden: { $subject }
op-duplicate-id = Id al in gebruik: { $subject }
op-index-out-of-range = Positie buiten bereik
op-invalid-value = Ongeldige waarde voor { $subject }
op-invalid-value-because = Ongeldige waarde voor { $subject }: { $reason }
op-value-no-value = de parameter heeft geen waarde
op-value-grid-tracks = een raster heeft 1 tot 24 kolommen en rijen
op-value-bad-item-id = een item-id is een niet-lege tekst zonder “/”
op-value-missing-item-id = elk item heeft een id nodig
op-value-too-deep = de elementen zijn te diep genest
op-value-empty-path = het pad is leeg
op-value-not-text = een tekst of null wordt verwacht
op-value-empty-frame = de breedte en hoogte moeten groter zijn dan 0
op-value-blocks-off-grid = flow-slots worden door de dia geschikt en een raster verbergt ze; verplaats eerst elk element naar een vrij slot
op-value-outside-grid = de cel ligt buiten het raster
op-value-not-tokens = een object of null wordt verwacht
op-value-not-a-slot = deze parameter is geen slot
op-value-out-of-bounds = het getal ligt buiten het toegestane bereik
op-value-unreadable = de waarde heeft niet de verwachte vorm
op-value-valign = top, middle of bottom wordt verwacht
op-value-weight = een geheel getal van 100 tot 900 wordt verwacht
op-value-path = het pad bestaat uit M-, L-, C-, Q- en Z-opdrachten met hun getallen en begint met M
knowledge-path-empty = het pad is leeg
knowledge-path-not-absolute = het pad moet beginnen met /
knowledge-path-bad-segment = een segment is leeg, eindigt op een punt of gebruikt een ander teken dan a-z, 0-9, punt, underscore en koppelteken
knowledge-path-dot-segment = een segment mag niet met een punt beginnen
knowledge-path-reserved = een segment is een gereserveerde systeemnaam
knowledge-path-too-deep = het pad heeft te veel segmenten
knowledge-path-too-long = het pad is te lang
knowledge-path-not-markdown = de bestandsnaam moet eindigen op .md
knowledge-frontmatter-missing = het bestand moet beginnen met een koptekstblok tussen ---
knowledge-frontmatter-unterminated = het koptekstblok heeft geen afsluitende ---
knowledge-frontmatter-too-large = het koptekstblok is te groot
knowledge-frontmatter-not-yaml = de koptekst is geen geldige YAML
knowledge-frontmatter-not-mapping = de koptekst moet een mapping met tekstsleutels zijn
knowledge-frontmatter-duplicate-key = de sleutel "{ $key }" komt twee keer voor in de koptekst
knowledge-frontmatter-alias = de koptekst mag geen YAML-ankers of -aliassen gebruiken
knowledge-frontmatter-tag = de koptekst mag geen YAML-tags gebruiken
knowledge-frontmatter-too-deep = de koptekst is te diep genest
knowledge-frontmatter-after-document-end = de koptekst bevat tekst na het YAML-documenteinde ...
knowledge-frontmatter-flow-mapping = de koptekst moet één blokmapping zijn, één sleutel per regel, zonder `...`-einde
knowledge-frontmatter-type-missing = de koptekst heeft een niet-leeg type nodig
knowledge-frontmatter-bad-timestamp = de waarde "{ $key }" in de koptekst moet een RFC 3339-datumtijd met tijdzoneverschil zijn
knowledge-frontmatter-not-allowed = de sleutel "{ $key }" is niet toegestaan in de koptekst van dit bestand
knowledge-reason-not-found = geen bestand op dit pad
knowledge-reason-exists = op dit pad bestaat al een bestand
knowledge-reason-id-missing = een nieuw bestand heeft een id nodig
knowledge-reason-id-invalid = een bestands-id bestaat uit 32 hexadecimale cijfers in kleine letters
knowledge-reason-id-taken = een ander bestand heeft dit id al
knowledge-reason-id-mismatch = het bestand op dit pad heeft een ander id
knowledge-reason-edit-empty-old = de te vervangen tekst mag niet leeg zijn
knowledge-reason-edit-no-match = de te vervangen tekst staat niet in het bestand
knowledge-reason-edit-ambiguous = de te vervangen tekst komt meer dan eens in het bestand voor
knowledge-reason-too-many-files = de bundel heeft te veel bestanden
knowledge-reason-file-too-large = het bestand is te groot
knowledge-reason-total-too-large = de bundel is te groot
knowledge-reason-over-limit = de kennisbank overschrijdt haar limieten: alleen bestanden verwijderen brengt haar er weer onder
knowledge-no-text-layer = deze pdf heeft geen tekstlaag (een scan): exporteer hem met tekst of plak de tekst
knowledge-legacy-format = dit oudere Office-formaat kan niet worden gelezen: sla het op als .pptx, .docx of .xlsx
knowledge-document-encrypted = dit document is beveiligd met een wachtwoord: sla een onbeveiligde kopie op
knowledge-unsupported-document = dit soort document kan niet worden geïmporteerd: PDF, DOCX, PPTX, XLSX, ODS, Markdown of tekst
knowledge-document-damaged = dit document is beschadigd en kan niet worden gelezen
knowledge-document-type-mismatch = de inhoud van dit bestand past niet bij de naam
knowledge-document-too-large = dit document is te groot om te importeren
op-knowledge = Kennisbestand { $path }: { $reason }
op-unknown-widget = Onbekende widget: { $subject }
op-unknown-namespace = Deze presentatie heeft geen pakket { $pack }.
op-pack-required = Het pakket { $pack } is nodig voor { $by }; verwijder dat eerst.
op-pack-in-use = Het pakket { $pack } wordt nog gebruikt door { $count ->
    [one] { $count } onderdeel
   *[other] { $count } onderdelen
}.
op-pack-requirement-missing = Het pakket { $pack } heeft { $required } nodig, maar deze presentatie heeft dat niet.
op-base-required = Elke presentatie behoudt het basiswidgetpakket.
op-pack-kind-conflict = Deze presentatie heeft al een pakket { $pack } van de andere soort (widgets of lay-outs).
op-theme-cycle = Thema's breiden elkaar uit in een lus: { $chain }.
op-theme-closure = De thema's die in deze presentatie zijn vastgezet, zijn niet precies het thema en zijn ouders ({ $namespace }).
op-unknown-param = Onbekende parameter: { $subject }
op-param-type-because = Ongeldige waarde voor { $subject }: { $reason }
op-param-shape-text = { $nullable ->
    [yes] een tekst of null wordt verwacht
   *[no] een tekst wordt verwacht
}
op-param-shape-choice = { $nullable ->
    [yes] een van zijn waarden of null wordt verwacht
   *[no] een van zijn waarden wordt verwacht
}
op-param-shape-paragraphs = { $nullable ->
    [yes] een lijst met alinea's of null wordt verwacht
   *[no] een lijst met alinea's wordt verwacht
}
op-param-shape-elements = { $nullable ->
    [yes] een lijst met elementen of null wordt verwacht
   *[no] een lijst met elementen wordt verwacht
}
op-param-shape-flag = { $nullable ->
    [yes] een booleaanse waarde of null wordt verwacht
   *[no] een booleaanse waarde wordt verwacht
}
op-param-shape-number = { $nullable ->
    [yes] een getal of null wordt verwacht
   *[no] een getal wordt verwacht
}
op-param-shape-bounded-number = { $nullable ->
    [yes] een getal binnen zijn grenzen of null wordt verwacht
   *[no] een getal binnen zijn grenzen wordt verwacht
}
op-param-shape-grid = { $nullable ->
    [yes] een raster of null wordt verwacht
   *[no] een raster wordt verwacht
}
op-param-shape-chart-option = { $nullable ->
    [yes] een grafiekoptie of null wordt verwacht
   *[no] een grafiekoptie wordt verwacht
}
op-param-shape-table-option = { $nullable ->
    [yes] een tabeloptie of null wordt verwacht
   *[no] een tabeloptie wordt verwacht
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] een grafiek- of tabeloptie of null wordt verwacht
   *[no] een grafiek- of tabeloptie wordt verwacht
}
op-param-shape-items = { $nullable ->
    [yes] een lijst met items of null wordt verwacht
   *[no] een lijst met items wordt verwacht
}
op-param-shape-list = { $nullable ->
    [yes] een lijst of null wordt verwacht
   *[no] een lijst wordt verwacht
}
op-param-shape-add-element-only = { $nullable ->
    [yes] elementen worden toegevoegd met add_element, of null
   *[no] elementen worden toegevoegd met add_element
}
op-param-shape-set-param-only = { $nullable ->
    [yes] een waarde wordt ingesteld met set_param, of null
   *[no] een waarde wordt ingesteld met set_param
}
op-param-shape-path-option = { $nullable ->
    [yes] een vormpad (object met d) of null wordt verwacht
   *[no] een vormpad (object met d) wordt verwacht
}
op-item-not-found = Geen item { $subject }
op-list-full = De lijst { $subject } is vol (maximaal { $max ->
   [one] { $max } item
  *[other] { $max } items
})
op-list-minimum = De lijst { $subject } heeft minstens { $min ->
   [one] { $min } item
  *[other] { $min } items
} nodig
op-list-cell-too-long = Een cel van de lijst { $subject } is te lang (kolom { $column })
op-list-id-too-long = Een item-id van de lijst { $subject } is te lang
op-list-too-many-items = De lijst { $subject } heeft te veel items (maximaal { $max })
op-list-too-many-fields = De items van de lijst { $subject } hebben te veel velden (maximaal { $max })
op-list-field-name-invalid = Een item van de lijst { $subject } heeft een ongeldige veldnaam
op-slot-rejects = { $subject } is hier niet toegestaan
op-wrong-category = { $subject } kan hier niet worden gebruikt
op-choice-out-of-range = Waarde niet toegestaan voor { $subject }
transaction-refused = Bewerking { $index } geweigerd: { $reason }

sources-unreadable = Onleesbare bronnen
deck-inline-data = Element { $element } bewaart zijn gegevens in zijn opties: dit deckbestand heeft niet het huidige formaat
sources-not-sources = Dit is geen Oku Slides-bronarchief
sources-unsupported-version = Deze bronnen zijn gemaakt met een nieuwere versie van Oku Slides: werk de app bij om ze te openen
sources-bad-name = Geweigerde bestandsnaam in de bronnen
sources-missing-deck = De presentatie ontbreekt in de bronnen
sources-too-large = De bronnen in dit bestand zijn te groot om te openen
sources-too-deep = Deze presentatie nest elementen te diep
sources-base-refused = Een gegevensbestand van dit deck is beschadigd of kon niet worden opgeslagen

issue-empty-slide-id = lege dia-id
issue-duplicate-slide-id = dubbele dia-id
issue-duplicate-element-id = dubbele element-id
issue-empty-element-id = lege id
issue-cell-outside-grid = cel buiten het raster
issue-empty-frame = kader zonder afmetingen
issue-free-without-frame = vrij element zonder kader
issue-unknown-widget = onbekende widget: { $kind }
issue-wrong-category = { $kind } kan hier niet worden gebruikt
issue-unknown-param = onbekende parameter: { $param }
issue-param-type = ongeldige waarde voor { $param }
issue-choice-out-of-range = waarde niet toegestaan voor { $param }
issue-slot-rejects = { $kind } wordt hier niet geaccepteerd
issue-placed-in-flow = element met een kader in een opgemaakte lijst
issue-unknown-bind = { $param } is gekoppeld aan een onbekende deckinstelling
issue-slot-too-deep = elementen zijn te diep genest
issue-invalid-style = ongeldige stijlwaarde: { $field } ({ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    })
issue-missing-asset = ontbrekende bron: { $asset }
issue-pack-version-mismatch = gewijzigde pakketversie verworpen: { $version }
issue-pack-version-missing = pakketversie ontbreekt in de bronnen: { $version }
issue-pack-pin-mismatch = Het ingebedde pakket { $pack } komt niet overeen met wat de presentatie verwacht.
issue-pack-tokens-invalid = Het ingebedde pakket { $pack } bevat een ongeldig componenttoken: { $reason }
issue-pack-kind-mismatch = Het ingebedde pakket { $pack } is niet van de soort die de presentatie verwacht (widgets of lay-outs).
issue-pack-kind-conflict = De naamruimte { $pack } is vastgezet als widgetpakket én als lay-outpakket: er kan er maar één worden gebruikt.
issue-pack-requirement-missing = Het pakket { $pack } heeft { $required } nodig, maar deze presentatie heeft dat niet.
issue-theme-version-mismatch = gewijzigde themaversie verworpen: { $version }
issue-theme-version-missing = themaversie ontbreekt in de bronnen: { $version }
issue-theme-pin-mismatch = Het ingebedde thema { $namespace } komt niet overeen met wat de presentatie verwacht.
issue-theme-closure = De thema's die in deze presentatie zijn vastgezet, zijn niet precies het thema en zijn ouders ({ $namespace }).
issue-usage-line-invalid = regel { $line } van het gebruikslogboek onleesbaar, genegeerd
issue-usage-line-forged = gebruiksbeurt { $turn } tweemaal met verschillende inhoud vastgelegd, één genegeerd
issue-usage-too-large = gebruikslogboek te groot, genegeerd
issue-usage-unreadable = gebruikslogboek onleesbaar, genegeerd
issue-usage-lines-dropped = { $count ->
    [one] { $count } extra regel van het gebruikslogboek genegeerd
   *[other] { $count } extra regels van het gebruikslogboek genegeerd
}
usage-range-bad-date = “{ $date }” is geen datum: gebruik JJJJ-MM-DD.
usage-range-reversed = De begindatum { $since } valt na de einddatum { $until }.
pack-token-entry-invalid = Ongeldig componenttoken “{ $path }” in het pakketmanifest.
pack-manifest-json = Het pakketmanifest kan niet worden gelezen: { $reason }
pack-manifest-order = De volgorde van de items van het pack is ongeldig bij “{ $name }”.
pack-manifest-data-count = Het pakket bevat { $count } gegevens, hoogstens { $max }.
pack-manifest-data-base = De gegevens ‘{ $data }’ van het pakket verwijzen naar een extern bestand; de gegevens van een pakket bevatten hun eigen cellen.
pack-manifest-data-cells = De gegevens van het pakket bevatten { $count ->
    [one] { $count } cel
   *[other] { $count } cellen
}, hoogstens { $max }.
issue-unsupported-link = niet-ondersteunde link: { $link }
issue-highlight-zero = markeerkleuren worden genummerd vanaf 1
-figure-advice = gebruik voor een woord of een rangorde een titel met tekst, kaarten of een vergelijking
issue-key-figure-not-number = Kerncijfer { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (gegevenstabel: { $item } / { $column })
   *[param] { $param }
  }: ‘{ $value }’ is geen getal; { -figure-advice }
issue-key-figure-not-number-more = Kerncijfer { $param }: { $count ->
    [one] nog { $count } waarde is geen getal, niet vermeld
   *[other] nog { $count } waarden zijn geen getallen, niet vermeld
}
issue-unreadable-element = onleesbaar element, apart gezet
issue-slot-repaired = element zonder bekend slot, geplaatst in { $slot }
issue-unreadable-item = onleesbaar lijstitem, apart gezet
issue-unreadable-row = onleesbare tabelrij, apart gezet
issue-data-truncated = gegevens ‘{ $data }’ te groot, bij het lezen ingekort en alleen-lezen bewaard
issue-data-name-taken = de gegevensnaam ‘{ $data }’ is al in gebruik
issue-data-cell-type = gegevens ‘{ $data }’: kolom ‘{ $column }’ bevat waarden die niet van het type { $type } zijn
issue-data-too-many = te veel gegevens in de presentatie ({ $count }); niet gelezen: { $dropped }
issue-data-base-missing = gegevens ‘{ $data }’: het basisbestand ontbreekt, alleen-lezen bewaard
issue-data-edits-lost = gegevens ‘{ $data }’: wijzigingen aan een vervangen tabel zijn bij het samenvoegen verloren gegaan
issue-data-inline-dropped = Element { $element }: een oudere versie bewaarde de gegevens van zijn grafiek of tabel in zijn opties; ze zijn verwijderd
issue-data-kind-unknown = gegevens ‘{ $data }’: onbekende soort ‘{ $kind }’, misschien van een nieuwere versie; niet gelezen
issue-data-query-cycle = gegevens ‘{ $data }’: hun query leest zichzelf terug, direct of via andere query’s; niet berekend
issue-data-query-missing-input = gegevens ‘{ $data }’: hun query leest ‘{ $input }’, dat niet in het deck staat; niet berekend
issue-data-query-invalid = gegevens ‘{ $data }’: hun query is ongeldig ({ $reason }); niet berekend
issue-data-query-failed = gegevens ‘{ $data }’: hun query is mislukt ({ $reason }); geen resultaat
issue-more = meer problemen niet getoond: { $count }
op-data-deck-full = De gegevens van de presentatie zouden hun limiet overschrijden: hoogstens { $max } { $what ->
    [row-ids] rij-id's
    [overlay] gewijzigde cellen
    [text] bytes tekst
   *[data] gegevens
}
op-data-missing = Gegevens ‘{ $data }’ niet gevonden
op-data-name-taken = De gegevensnaam ‘{ $name }’ is al in gebruik
op-data-column-in-use = Kolom ‘{ $column }’ wordt getoond door { $views }; koppel die eerst aan andere kolommen (bind_data met columns)
op-data-in-use = Deze gegevens worden getoond door { $views }{ $more ->
    [0] {""}
    [one] {" "}en { $more } andere weergave
   *[other] {" "}en { $more } andere weergaven
}; verwijder ze of koppel ze eerst aan andere gegevens
op-data-column-missing = Gegevens ‘{ $data }’ hebben geen kolom ‘{ $column }’
op-data-not-view = Parameter ‘{ $param }’ kan geen gegevens tonen: alleen een grafiek- of tabeloptie of een lijst kan dat
op-data-list-nested = Kolom ‘{ $column }’ van de lijst is zelf een lijst: een lijst met een geneste lijst kan geen gegevens tonen en wordt ter plekke bewerkt
op-data-list-column = De gegevens hebben geen kolom ‘{ $column }’ van een passend type (verwacht: { $expected ->
    [text-or-date] tekst of datums
    [bool] waar/onwaar
    [number] getallen
   *[text] tekst
})
op-data-list-inline = Lijst ‘{ $param }’ bevat geen inline items: koppel haar aan gegevens en bewerk haar dan met edit_list
op-data-list-too-large = De inline lijst overschrijdt { $max } items
op-data-truncated = Gegevens ‘{ $data }’ zijn bij het lezen ingekort en alleen-lezen; vervang de hele tabel om ze te bewerken
op-data-rebind = Element { $subject } toont al andere gegevens; gebruik bind_data om ze te wijzigen
op-data-internal = Een batch kan de basis of de overlay van een tabel niet instellen
op-data-batch-too-large = De batch is te groot: aantal cellen { $count }, hoogstens { $max }
op-data-inline = Element { $subject } draagt zijn gegevens in zijn opties; voeg ze toe als deckgegevens met add_data en koppel ze met bind_data
op-data-derived = gegevens ‘{ $data }’ worden afgeleid uit een query: bewerk de query, niet de rijen
op-data-source = Gegevens hebben een tabel of een query (sql), precies één van beide
op-data-cycle = Gegevens ‘{ $data }’ zouden zichzelf via hun query’s teruglezen; verwijder de lus
op-data-unknown-input = De query leest ‘{ $name }’, dat geen gegevens van het deck zijn
op-data-not-query = Gegevens ‘{ $data }’ zijn geen query; bewerk hun tabel met edit_data
op-data-read-by-queries = Deze gegevens worden gelezen door de query’s { $queries }{ $shown ->
    [0] {""}
   *[other] {" "}en getoond door { $views }
}{ $more ->
    [0] {""}
   *[other] {" "}en nog { $more }
}; bewerk of verwijder die eerst
op-data-rename-captured = De query van ‘{ $reader }’ noemt al een van zijn eigen tabellen ‘{ $name }’; hernoem die tabel in de query (set_query) of kies een andere naam
op-data-name-ambiguous = Meerdere gegevens heten ‘{ $name }’ en query’s lezen die naam zonder dat duidelijk is welke; pas eerst die query’s aan (set_query)
rich-markdown-invalid = Ongeldige opgemaakte tekst: { $reason ->
    [link] een linkadres wordt gecodeerd geschreven (%20, %28, %29, %5C, %3C)
    [highlight] een markeerkleur is een getal van 0 tot 255
   *[size] de tekst is te lang
}
issue-tag-malformed = onleesbaar label { $tag }, apart gezet
issue-tag-unreadable = label { $tag } wijst een versie aan die deze kopie van het deck niet heeft
issue-tag-duplicate = meerdere labels heten ‘{ $tag }’
issue-tags-dropped = ongelezen verwijderde labels: { $count }
op-not-a-figure = Kerncijfer { $subject }: ‘{ $value }’ is geen getal; { -figure-advice }
op-tag-name = Een labelnaam heeft 1 tot 100 tekens, zonder stuurtekens
op-tag-duplicate = Er heet al een label ‘{ $name }’; kies een andere naam
op-tag-too-many = Het deck heeft al { $max } labels, het maximum; verwijder er eerst een (remove_tag)
op-tag-not-alone = tag_version moet de enige op van zijn batch zijn
op-tag-in-use = Het label ‘{ $tag }’ wordt gelezen door de query’s { $data }{ $more ->
    [0] {""}
   *[other] {" "}en { $more } andere
}; bewerk ze eerst (set_query)
op-tag-stamp-external = Een tag_version-op kan zijn stempel niet opgeven; de app zet die
op-tag-unstamped = Deze tag_version-op is niet door de app voorbereid en heeft dus geen stempel
op-tag-too-large = De geschiedenis van het deck is te groot om te labelen
op-tag-missing = Het deck heeft geen label ‘{ $tag }’
op-data-query-unknown-tag = De query leest bij het label ‘{ $tag }’, dat geen label van het deck heeft
op-data-query-ambiguous-tag = De query leest bij het label ‘{ $tag }’, en meerdere labels hebben die naam
op-data-query-no-previous = De query leest bij PREVIOUS, maar het deck heeft nog geen label
issue-data-query-unknown-tag = gegevens ‘{ $data }’: hun query leest bij het label ‘{ $tag }’, dat niet in het deck staat; niet berekend
issue-data-query-ambiguous-tag = gegevens ‘{ $data }’: hun query leest bij het label ‘{ $tag }’, dat meerdere labels dragen; niet berekend
issue-data-query-no-previous = gegevens ‘{ $data }’: hun query leest bij PREVIOUS, maar het deck heeft geen label; niet berekend
issue-unreadable-slide = onleesbare dia, apart gezet
issue-unreadable-field = onleesbaar deckveld { $field }, hersteld
issue-knowledge-unreadable = onleesbaar kennisitem { $id }, apart gezet
issue-knowledge-entries-dropped = kennisitems ongelezen weggelaten: { $count } ({ $cause ->
        [files] te veel bestanden om te lezen
        [file-bytes] bestand te groot om te lezen
        [total-bytes] bundel te groot om te lezen
       *[unreadable] meer onleesbare items
    })
issue-knowledge-over-limit = kennisverzameling over een limiet: { $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    } (betrokken bestanden: { $count }, het eerste { $id }); alle bestanden blijven bewaard; alleen bestanden verwijderen brengt de bundel weer onder de limiet (tot dan worden schrijf- en bewerkacties geweigerd)
issue-knowledge-path-invalid = kennisbestand { $id } verplaatst naar /recovered: { $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = meerdere kennisbestanden stonden op { $path }: de andere zijn hernoemd
issue-knowledge-invalid = kennisbestand { $path } is ongeldig: { $reason ->
        [knowledge-frontmatter-missing] { knowledge-frontmatter-missing }
        [knowledge-frontmatter-unterminated] { knowledge-frontmatter-unterminated }
        [knowledge-frontmatter-too-large] { knowledge-frontmatter-too-large }
        [knowledge-frontmatter-not-yaml] { knowledge-frontmatter-not-yaml }
        [knowledge-frontmatter-not-mapping] { knowledge-frontmatter-not-mapping }
        [knowledge-frontmatter-duplicate-key] { knowledge-frontmatter-duplicate-key }
        [knowledge-frontmatter-alias] { knowledge-frontmatter-alias }
        [knowledge-frontmatter-tag] { knowledge-frontmatter-tag }
        [knowledge-frontmatter-too-deep] { knowledge-frontmatter-too-deep }
        [knowledge-frontmatter-after-document-end] { knowledge-frontmatter-after-document-end }
        [knowledge-frontmatter-flow-mapping] { knowledge-frontmatter-flow-mapping }
        [knowledge-frontmatter-type-missing] { knowledge-frontmatter-type-missing }
        [knowledge-frontmatter-bad-timestamp] { knowledge-frontmatter-bad-timestamp }
       *[knowledge-frontmatter-not-allowed] { knowledge-frontmatter-not-allowed }
    }
issue-knowledge-link-broken = kennisbestand { $path } linkt naar { $target }, dat niet in de bundel zit{ $reason ->
        [not-image] {" "}(geen afbeelding)
        [asset-missing] {" "}(bron ontbreekt in het deck)
       *[missing] {""}
    }
op-invalid-chart = Grafiek { $subject }: { $reason }
op-invalid-table = Tabel { $subject }: { $reason }

replica-corrupted = De geschiedenis van de presentatie in dit bestand is beschadigd
replica-too-large = De geschiedenis van de presentatie in dit bestand is te groot om te openen
replica-write = De geschiedenis van de presentatie kon niet worden bijgewerkt
replica-unrelated = Deze twee presentaties hebben geen gemeenschappelijke oorsprong
replica-unsupported-version = Deze presentatie gebruikt een deckformaat dat deze versie van Oku Slides niet kan lezen
replica-newer-version = Deze presentatie is gemaakt met een nieuwere versie van Oku Slides: werk de app bij om haar te openen.
replica-too-deep = Deze presentatie kan niet worden opgeslagen: verwijderde elementen zijn te diep genest in de geschiedenis. Maak je laatste verplaatsingen ongedaan en sla daarna opnieuw op.

widget-unreadable = De widgetdeclaraties konden niet worden gelezen
widget-fault-empty-name = Widget { $widget }: een widget of parameter heeft geen naam
widget-fault-duplicate-widget = Widget { $widget } is twee keer gedeclareerd
widget-fault-duplicate-param = Widget { $widget } declareert dezelfde parameter twee keer
widget-fault-empty-choice = Widget { $widget }: een keuze heeft geen waarden
widget-fault-default-not-in-choice = Widget { $widget }: de standaardwaarde van een keuze maakt geen deel uit van de waarden
widget-fault-default-wrong-type = Widget { $widget }: een standaardwaarde komt niet overeen met het type van zijn parameter
widget-fault-bind-not-plain = Widget { $widget }: alleen platte tekstparameters kunnen aan de presentatie worden gekoppeld
widget-fault-unknown-slot-kind = Widget { $widget }: een slot accepteert een onbekende elementwidget
widget-fault-empty-list = Widget { $widget }: een lijst heeft minstens één kolom nodig
widget-fault-column-type = Widget { $widget }: een lijstkolom kan plain, rich, number, flag, choice of asset (of een geneste p.list, één niveau) zijn; gebruik voor vrije inhoud per item p.slot met een kind-widget
widget-fault-reserved-name = Widget { $widget }: gereserveerde naam: id, kind of een naam met /
widget-fault-list-bounds = Widget { $widget }: het maximum van een lijst ligt onder het minimum
widget-fault-list-default-too-large = Widget { $widget }: de standaardwaarde van een lijst overschrijdt de groottegrenzen van lijsten
widget-fault-list-depth = Widget { $widget }: een geneste lijst kan geen lijstkolom bevatten; lijsten nesten slechts één niveau diep
widget-fault-list-default-below-min = Widget { $widget }: de standaardwaarde van een geneste lijst heeft minder items dan het minimum
widget-fault-slide-sizing = Widget { $widget } is een dia: alleen elementwidgets declareren grow of typography
widget-fault-pack-category = Widget { $widget } past niet bij zijn pack: layoutpacks bevatten dia-widgets, widgetpacks bevatten elementwidgets
widget-fault-unqualified = Widget { $widget } heeft geen pack-naamruimte
widget-fault-too-long = Widget { $widget }: een naam, label, waarde, beschrijving of lijst overschrijdt de limiet
widget-fault-figure-not-plain = Widget { $widget }: alleen een niet-gekoppelde parameter met platte tekst, op het hoogste niveau of als kolom van een niet-geneste lijst, kan een kerncijfer zijn
widget-fault-figure-default = Widget { $widget }: de standaardwaarde van een kerncijfer moet een getal zijn
issue-empty-item-id = lijst { $param } heeft een item zonder id
issue-duplicate-item-id = lijst { $param } heeft een dubbel item-id
issue-invalid-item-id = lijst { $param } heeft een itemkenmerk met een schuine streep
issue-list-bounds = lijst { $param } heeft te weinig of te veel items
issue-view-truncated = { $element } toont maar een deel van zijn gegevens ({ $what ->
    [rows] rijen
   *[columns] kolommen
}: { $shown } van { $total })
issue-render-budget = { $element } wordt niet getekend: de weergaven van het deck lezen meer gegevens dan een weergave toestaat
issue-data-missing = { $element } noemt de gegevens ‘{ $data }’, die niet in het deck staan
issue-view-column-missing = { $element } leest de kolom ‘{ $column }’, die niet in zijn gegevens staat
issue-view-unreadable = { $element } wordt niet getekend: de opties zijn niet leesbaar
issue-chart-row-color-stale = { $element } kan niet worden getekend: rowColors van zijn reeks noemt de rij ‘{ $id }’, die niet meer in zijn gegevens staat (verouderde sleutels: { $count }); haal ze uit rowColors of lees de rij-ids met data_read
issue-list-cut = { $element } toont slechts een deel van zijn gegevens als lijst (rijen: { $shown } van { $rows })
issue-list-cell-invalid = { $element } laat het veld ‘{ $column }’ weg in { $count ->
    [one] { $count } rij
   *[other] { $count } rijen
} (eerste: { $row }): de cellen passen niet bij dat veld
issue-list-pending = { $element } wacht tot zijn gegevens gelezen zijn: de items verschijnen na de volgende weergave
issue-list-inline-kept = Lijst ‘{ $param }’ kon niet in gegevens worden omgezet: ze houdt haar eigen items, alleen-lezen weergegeven
issue-list-lift-column-kept = Lijst ‘{ $param }’ heeft een kolom ‘{ $column }’ die haar widget niet meer heeft: bewaard in haar gegevens
issue-list-lift-column-text = Lijst ‘{ $param }’: waarden van ‘{ $column }’ die niet in het veld passen, zijn als tekst bewaard in ‘{ $kept }’
issue-list-lift-ids-redrawn = Lijst ‘{ $param }’: { $count ->
    [one] { $count } item-id is
   *[other] { $count } item-id's zijn
} vervangen
op-replica-full = De geschiedenis van de presentatie nadert { $max } MiB, het maximum om haar te heropenen: verwijder inhoud voordat je meer toevoegt.
issue-chart-annotation-stale = { $element } kan niet getekend worden: de annotaties van de reeks noemen de rij “{ $id }”, die de gegevens niet meer hebben (verouderde sleutels: { $count }); verwijder ze of lees de rij-id’s met data_read
