pdf-unreadable = Onleesbare pdf
pdf-unsupported-version = Deze pdf is gemaakt met een nieuwere versie van Oku Slides
pdf-corrupted = De bronnen in deze pdf zijn beschadigd
pdf-write = De pdf kon niet worden geschreven

render-compile = De presentatie kon niet worden weergegeven
render-pdf = De pdf-export is mislukt
render-no-page = Deze pagina bestaat niet
render-image = Afbeelding van de dia kon niet worden gemaakt

render-setup = De renderer kon niet starten
render-missing-image = ontbrekende afbeelding
diagnostic-error = fout
diagnostic-warning = waarschuwing
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = tip: { $hint }
diagnostic-unknown-color = het thema heeft geen kleur ‘{ $name }’: die wordt in ink-muted getekend
diagnostic-recolor-failed = de afbeelding kan niet worden omgekleurd ({ $mode }): ze wordt ongewijzigd getekend
render-chart-failed = grafiek kon niet worden getekend

registry-bad-pack-id = Ongeldige id van pakket: { $id }
registry-base-pack-broken = Het ingebouwde pakket is beschadigd ({ $file }); installeer de app opnieuw.
registry-duplicate-pack = Twee pakketten van de presentatie delen { $pack }.
registry-compile = De widgets van het pakket konden niet worden gecompileerd
registry-missing = Het pakket declareert geen widgets
render-timeout = Het renderen duurde langer dan { $seconds } s en is afgebroken
render-out-of-memory = Het renderen had meer dan { $mib } MiB geheugen nodig en is afgebroken
render-worker-lost = Het renderproces is gestopt: { $reason }
render-frame = Onleesbaar bericht van het renderproces: { $reason }
render-page-too-large = Deze dia is te groot voor de voorvertoning (meer dan { $mib } MiB, vaak door een zeer grote afbeelding). Hij kan nog wel als PDF of PNG worden geëxporteerd.
render-stale = De render is vervangen; probeer het opnieuw
render-pack-disabled = De widgets van pakket “{ $pack }” zijn uitgeschakeld voor deze sessie
render-protocol = Het renderproces hoort bij een andere versie van Oku Slides; start de applicatie opnieuw
render-chart-ink = Dit donkere thema heeft geen bruikbare kleur “{ $color }”, dus de grafieken zouden onleesbaar zijn
render-remote = Het renderproces kon het verzoek niet uitvoeren: { $reason }
registry-schema-remote = Ongeldig widgetregister: { $message }
probe-not-probed = Nog niet gecontroleerd: de tijd voor de widgets van het pakket is op. Dit gebeurt bij de volgende weergave.
probe-too-many-files = Het pakket heeft meer dan { $max } widgetbestanden: dit bestand wordt niet geladen.
probe-too-large = Groter dan { $max } KiB: niet geladen.

import-unreadable = Deze presentatie kan niet worden gelezen
import-not-a-presentation = Dit bestand is geen PowerPoint-presentatie
import-protected = Deze presentatie is versleuteld of in het oude .ppt-formaat: sla haar eerst op als .pptx
import-too-large = Deze presentatie is te groot om te importeren
import-output-too-large = Het resulterende deck zou de toegestane grootte voor een import overschrijden
import-no-profiles = De gekozen lay-outpakketten bieden geen profiel aan.
import-generated-registry = De voor deze import gegenereerde lay-outs zijn ongeldig.
import-generated-pack = Het manifest van de voor deze import gegenereerde lay-outs kan niet worden geschreven.
import-plan-refused = Het voor deze import opgebouwde deck is ongeldig.
import-loss-list-levels = Lijstniveaus teruggebracht tot één
import-loss-merged-cells = Samengevoegde cellen gesplitst
import-loss-percent-stacked = 100%-gestapelde grafiek als gestapeld weergegeven
import-loss-chart-format = Getalnotatie { $format } van de grafiek niet behouden
import-loss-run-style = { $effect ->
    [underline] Onderstreping verloren
    [strike] Doorhaling verloren
    [baseline] Superscript of subscript verloren
    [caps] Hoofdletters verloren
    [font] Lettertype van een passage vervangen door dat van het vak
    [tracking] Letterafstand van een passage vervangen door die van het vak
    [weight] Normale passage vet weergegeven zoals het vak
    [slant] Rechte passage cursief weergegeven zoals het vak
   *[highlight] Markering verloren
}
import-loss-transform = Draaiing, spiegeling of bijsnijding verloren
import-loss-color-dropped = De kleur { $color } heeft geen nabije themakleur: themakleur gebruikt
import-loss-text-truncated = Tekst ingekort om binnen de grenzen te blijven
import-loss-table-truncated = Tabel ingekort om binnen de grenzen te blijven
import-loss-chart-truncated = Grafiekgegevens ingekort om binnen de grenzen te blijven
import-loss-opaque = { $reason ->
    [media] Video of geluid niet geïmporteerd (geen vervangende afbeelding)
    [ole] Ingesloten object niet geïmporteerd (geen vervangende afbeelding)
    [math] Vergelijking niet geïmporteerd (geen vervangende afbeelding)
    [smartart] SmartArt niet geïmporteerd (geen vervangende afbeelding)
   *[unknown] Niet-ondersteund object niet geïmporteerd (geen vervangende afbeelding)
}
import-loss-smartart-layout = SmartArt zonder tekening: de tekst is als kaarten geplaatst, de diagramindeling gaat verloren
import-loss-unsupported-image = Afbeelding in { $format }-indeling niet geïmporteerd
import-loss-hidden-slide = Verborgen dia als zichtbaar geïmporteerd
import-loss-effects = Schaduwen, weerspiegelingen en 3D-effecten verloren
import-loss-series-dropped = Een cirkeldiagram toont één reeks: { $kept } behouden, { $dropped } weggelaten
import-loss-repeated-decor = { $slides ->
   [one] Kop- of voettekst “{ $text }” herhaald op { $slides } dia weggelaten: het thema tekent er zelf een
  *[other] Kop- of voettekst “{ $text }” herhaald op { $slides } dia’s weggelaten: het thema tekent er zelf een
}
import-loss-no-slot = Inhoud weggelaten: de gekozen lay-out heeft er geen plaats voor
import-loss-moved-to-notes = Tekst verplaatst naar de sprekersnotities: de titeldia heeft er geen plaats voor
import-loss-items-dropped = Te veel elementen op de dia: { $dropped } elementen weggelaten
import-loss-page-fitted = Bronpagina van { $width } × { $height } pt is geen 16:9: inhoud geschaald en gecentreerd
import-loss-paragraph-style = Uitlijning, regelafstand, alinea-afstand of inspringing van een alinea gelijkgetrokken met het vak
import-loss-shape-style = { $effect ->
    [gradient] Kleurverloop weergegeven als effen kleur
    [picture] Opvulafbeelding uitgerekt tot het kader van de vorm
    [dash] Stippellijn doorgetrokken weergegeven
    [arrow] Pijlpunten van de lijn niet getekend
   *[geometry] Onbekende vorm weergegeven als rechthoek
}
import-loss-layout-dropped = Te veel lay-outs voor één pakket: ‘{ $layout }’ heeft geen widget; de dia's ervan gebruiken de lege widget en krijgen de decoratie als elementen
import-loss-decor-truncated = { $omitted ->
    [one] Decoratie ingekort om in de grootte van een pakketbestand te passen: { $omitted } element weggelaten
   *[other] Decoratie ingekort om in de grootte van een pakketbestand te passen: { $omitted } elementen weggelaten
}
import-loss-table-style = Tabelstijl benaderd: eigen celachtergronden, randen, kolombreedtes, rijhoogtes of tekstgroottes gaan verloren
import-loss-overflow = Element ‘{ $element }’ steekt buiten de rand van de dia
import-loss-empty-data = Tabel of grafiek zonder gegevens: niets geplaatst
import-reference-unavailable = Geen visuele score: { $cause ->
    [timeout] de referentieweergave duurde te lang
    [memory] de referentieweergave gebruikte te veel geheugen
    [pages] de referentieweergave heeft { $reference ->
        [one] { $reference } pagina
       *[other] { $reference } pagina’s
    } voor { $deck } in de presentatie
    [missing] LibreOffice (soffice) is niet gevonden; geef het pad op in import.soffice
    [refused] LibreOffice is gevonden maar kan hier niet draaien; geef het programmabestand op in import.soffice (…/LibreOffice.app/Contents/MacOS/soffice), geen script
   *[failed] de referentierenderer kon de presentatie niet lezen
}
import-region-suspect = Afwijking terzijde gelegd, een bekende fout van de referentierenderer: { $limit ->
    [autofit] hij verkleint tekst die in zijn vak moet passen wanneer PowerPoint geen schaal heeft opgeslagen
    [tracking] hij tekent tekst met letterafstand breder
    [chart] hij tekent grafieken slechts bij benadering
    [default_font] hij tekent tekst waarvan alleen de standaardinstellingen van de presentatie het lettertype noemen in zijn reservelettertype
    [no_substitute] hij heeft geen vervanger voor dit lettertype en tekent het in een ander
    [smart_art_style] hij tekent SmartArt-tekst in zijn eigen stijl
   *[smart_art] hij tekent SmartArt-tekst te klein
}
import-font-substituted = { $family } vervangen door { $by }, met passende metrieken
import-font-missing = { $family } niet gevonden: de tekst gebruikt { $by }
import-font-restricted = { $family }: de licentie verbiedt sommige stijlen in de presentatie in te sluiten; tekst in die stijlen gebruikt de overige stijlen
import-font-restricted-substituted = { $family } mag niet in de presentatie worden ingesloten (licentie): vervangen door { $by }, met passende metrieken
import-font-restricted-missing = { $family } mag niet in de presentatie worden ingesloten (licentie): de tekst gebruikt { $by }
import-font-too-large = { $family }: bestanden te groot om in het deck in te sluiten; de tekst gebruikt { $by }
import-font-missing-no-fallback = { $family } niet gevonden, net als het hoofdtekstlettertype van het thema: de tekst wordt weergegeven met het standaardlettertype van de engine
import-font-too-large-no-fallback = { $family }: bestanden te groot om in het deck in te sluiten, en het hoofdtekstlettertype van het thema is ook niet beschikbaar: de tekst wordt weergegeven met het standaardlettertype van de engine
import-font-restricted-no-fallback = { $family } mag niet in de presentatie worden ingesloten (licentie), en het hoofdtekstlettertype van het thema is ook niet beschikbaar: de tekst wordt weergegeven met het standaardlettertype van de engine
import-warning-effect-ignored = Effect niet geïmporteerd: { $detail }
import-warning-approximated = Benaderd weergegeven: { $detail }
import-warning-unreadable-item = Onleesbaar element overgeslagen: { $detail }
import-warning-unreadable-part = Onleesbaar onderdeel: { $detail }
import-warning-missing-part = Ontbrekend onderdeel: { $detail }
import-warning-unsupported-chart = Niet-ondersteunde grafiek: { $detail }
import-warning-unsupported-image = Afbeeldingsindeling niet ondersteund: { $detail }
import-warning-oversized-image = Afbeelding te groot om te importeren (aantal pixels): { $detail }
import-warning-external-image = Gekoppelde afbeelding buiten het bestand, niet geïmporteerd: { $detail }
import-warning-unsafe-svg = SVG-afbeelding ontdaan van onveilige inhoud, of weggelaten: { $detail }
import-warning-unknown-table-style = Onbekende tabelstijl: { $detail }
import-warning-unsafe-link = Koppeling geweigerd: { $detail }
import-warning-nesting-too-deep = Nesting te diep, afgekapt: { $detail }
import-warning-font-embedded-unreadable = Ingesloten lettertype onleesbaar: { $detail }
import-warning-truncated = Te veel waarschuwingen: de rest wordt weggelaten
render-chart-too-many-values = te veel waarden om te tekenen ({ $count }, hoogstens { $max })

lint-at-slide = dia { $number } ({ $slide })
lint-at-element = dia { $number } ({ $slide }), element { $element }
lint-underfilled = { $at }: de inhoud vult maar { $fill }% van het inhoudsvlak; voeg inhoud toe, vergroot hem of kies een ruimere opmaak
lint-empty-body = { $at }: { $kind ->
    [headings] de inhoud bestaat alleen uit kopregels zonder tekst; schrijf de inhoud eronder of verwijder de dia
   *[empty] de inhoud onder de titel is leeg; schrijf de inhoud die de titel aankondigt, of verwijder de dia
}
lint-overflow = { $at }: { $side ->
    [page] loopt over op een andere pagina; kort de tekst in of splits de dia
    [right] steekt { $pt } pt over de rechterrand; kort hem in of maak hem smaller
   *[bottom] steekt { $pt } pt over de onderrand; kort de tekst in of splits de dia
}
lint-overlap = { $at }: de tekst staat over { $with } ({ $pct }% van de kleinste); verplaats een van beide of pas de grootte aan
lint-placeholder = { $at }: { $field } bevat nog de plaatshouder ‘{ $text }’; schrijf de echte tekst
lint-title-count = { $at }: de titel kondigt { $said } aan, maar geen groep in de inhoud heeft er zoveel (de grootste heeft { $shown }); laat titel en dia overeenkomen
lint-param-weights-count = { $at }: de verhouding { $param } heeft { $parts ->
    [one] { $parts } deel
   *[other] { $parts } delen
    } voor { $columns ->
    [one] { $columns } kolom
   *[other] { $columns } kolommen
    }, dus de kolommen worden gelijk getekend; kies een verhouding van { $columns ->
    [one] { $columns } deel
   *[other] { $columns } delen
    }, of equal
lint-param-zero-total = { $at }: de waarden van { $param } tellen op tot nul, dus het element wordt leeg getekend; geef minstens één segment een waarde boven nul
lint-param-negative-value = { $at }: een waarde van { $param } is kleiner dan nul, dus het element wordt leeg getekend; gebruik nul of meer
lint-param-missing-target = { $at }: de voortgangsmodus heeft geen { $param }, dus de balk wordt leeg getekend; geef de waarde die de balk vult
lint-param-target-not-positive = { $at }: { $param } is niet groter dan nul, dus de balk wordt leeg getekend; kies een doel boven nul
lint-param-unknown-endpoint = { $at }: een verbinding in { $param } loopt van ‘{ $from }’ naar ‘{ $to }’, maar een van deze sleutels hoort bij geen item, dus wordt ze niet getekend; gebruik de sleutel van een bestaand item
lint-param-self-link = { $at }: een verbinding in { $param } loopt van ‘{ $key }’ naar zichzelf, dus wordt ze niet getekend; verbind twee verschillende items
lint-param-duplicate-link = { $at }: de verbinding in { $param } van ‘{ $from }’ naar ‘{ $to }’ staat er twee keer, dus wordt ze één keer getekend; verwijder de kopie
lint-param-cycle = { $at }: de verbinding in { $param } van ‘{ $from }’ naar ‘{ $to }’ sluit een kring, dus wordt ze niet getekend; laat de verbindingen één kant op gaan
lint-param-duplicate-key = { $at }: meerdere items in { $param } hebben de sleutel ‘{ $key }’, dus wordt alleen het eerste getekend; geef elk item een eigen sleutel
lint-param-missing-cells = { $at }: een rij van { $param } heeft { $found ->
    [one] { $found } waarde
   *[other] { $found } waarden
    } voor { $expected ->
    [one] { $expected } kolom
   *[other] { $expected } kolommen
    }, dus de ontbrekende worden leeg getekend; vul de ontbrekende waarden aan
lint-param-extra-cells = { $at }: een rij van { $param } heeft { $found ->
    [one] { $found } waarde
   *[other] { $found } waarden
    } voor { $expected ->
    [one] { $expected } kolom
   *[other] { $expected } kolommen
    }, dus de extra worden niet getekend; verwijder ze
lint-param-several-recommended = { $at }: { $count ->
    [one] { $count } item in { $param } is als aanbevolen gemarkeerd
   *[other] { $count } items in { $param } zijn als aanbevolen gemarkeerd
    }, dus alleen de eerste wordt uitgelicht; houd er maar een
lint-param-span-columns = { $at }: de { $param } beslaat { $span ->
    [one] { $span } kolom
   *[other] { $span } kolommen
    } maar { $columns ->
    [one] er is maar { $columns } kolom
   *[other] er zijn maar { $columns } kolommen
    }, dus de eerste cel wordt op enkele grootte getekend; voeg kolommen toe of kies een waarde die één kolom beslaat
lint-unchanged-slides = { $slides }: de weergave is niet veranderd, dus niets wat de gebruiker ziet is veranderd; meld het niet als gedaan; controleer of de lay-out of widget leest wat is ingesteld (een kader in een doorloopslot, een parameter die de modus negeert)
lint-unchanged-deck = het uiterlijk van de presentatie is veranderd maar de weergave van geen enkele dia, dus niets wat de gebruiker ziet is veranderd; meld het niet als gedaan; controleer of een dia leest wat is ingesteld (een token dat geen widget gebruikt, een thema dat al actief is)
lint-unavailable = Het schrijven is gedaan, maar de slide-lint kon niet draaien ({ $reason }), dus er wordt geen bevinding gemeld: controleer de presentatie met deck_outline voordat je zegt dat ze schoon is.
lint-reason-stale = de laatste weergave van de presentatie is niet voltooid
lint-review-unavailable = De controle van de presentatie kon niet draaien ({ $reason }), dus er is niets bekend over de waarschuwingen: controleer de presentatie met deck_outline voordat je zegt dat ze schoon is.
review-text-gone = Ongevraagd uit de presentatie verwijderd: { $tokens }. Controleer of dat de bedoeling was.
review-text-gone-more = Ongevraagd uit de presentatie verwijderd: { $tokens } en { $more } meer. Controleer of dat de bedoeling was.
review-text-stale = “{ $old }” werd “{ $new }” op { $done }, maar de oude tekst staat nog op { $left }. Pas de wijziging daar ook toe als het verzoek dat dekt.
review-list-more = { $list } en { $more } meer
lint-count-2 = twee
lint-count-3 = drie
lint-count-4 = vier
lint-count-5 = vijf
lint-count-6 = zes
lint-count-7 = zeven
lint-count-8 = acht
lint-count-9 = negen
lint-count-10 = tien
lint-count-measures = jaar, jaren, maanden, maand, weken, week, dagen, dag, uur, uren, minuten, minuut, seconden, miljoen, miljard, duizend, keer, maal, procent, kg, km, gb, tb, mb, usd, eur, euro, dollar, januari, februari, maart, april, mei, juni, juli, augustus, september, oktober, november, december
lint-count-labels = stap, fase, deel, hoofdstuk, pagina, dia, sectie, niveau, ronde, versie, dag, week, jaar, kwartaal, nr, van, module, les, bijlage, figuur, tabel, punt, nummer
lint-count-ranks = top, beste, slechtste
lint-param-short-trend = { $at }: een trend in { $param } heeft maar één getal, dus er wordt geen sparkline getekend; geef minstens twee getallen of verwijder hem
lint-param-gauge-range = { $at }: een meter in { $param } heeft een maximum dat niet boven het minimum ligt, dus alleen het spoor wordt getekend; stel een maximum boven het minimum in
