pdf-unreadable = PDF illeggibile
pdf-unsupported-version = Questo PDF è stato scritto da una versione più recente di Oku Slides
pdf-corrupted = Le sorgenti di questo PDF sono danneggiate
pdf-write = Impossibile scrivere il PDF

render-compile = Impossibile generare la presentazione
render-pdf = Esportazione PDF non riuscita
render-no-page = Questa pagina non esiste
render-setup = Impossibile avviare il motore di rendering
render-image = Impossibile generare l'immagine della diapositiva
render-missing-image = immagine mancante
diagnostic-error = errore
diagnostic-warning = avviso
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = suggerimento: { $hint }
diagnostic-unknown-color = il tema non ha il colore «{ $name }»: viene disegnato in ink-muted
diagnostic-recolor-failed = l’immagine non può essere ricolorata ({ $mode }): viene disegnata così com’è
render-chart-failed = impossibile disegnare il grafico

registry-bad-pack-id = Identificatore del pacchetto non valido: { $id }
registry-base-pack-broken = Il pacchetto integrato è danneggiato ({ $file }); reinstalla l'app.
registry-duplicate-pack = Due pacchetti della presentazione condividono { $pack }.
registry-compile = Impossibile compilare i widget del pacchetto
registry-missing = Il pacchetto non dichiara i propri widget
render-timeout = Il rendering ha impiegato più di { $seconds } s ed è stato interrotto
render-out-of-memory = Il rendering ha richiesto più di { $mib } MiB di memoria ed è stato interrotto
render-worker-lost = Il processo di rendering si è arrestato: { $reason }
render-frame = Messaggio illeggibile dal processo di rendering: { $reason }
render-page-too-large = Questa slide è troppo grande per l'anteprima (più di { $mib } MiB, spesso a causa di un'immagine molto grande). Si può comunque esportare in PDF o PNG.
render-stale = Il rendering è stato sostituito; riprova
render-pack-disabled = I widget del pacchetto «{ $pack }» sono disattivati per questa sessione
render-protocol = Il processo di rendering appartiene a un'altra versione di Oku Slides; riavvia l'applicazione
render-chart-ink = Questo tema scuro non definisce un colore «{ $color }» utilizzabile: i suoi grafici sarebbero illeggibili
render-remote = Il processo di rendering non è riuscito a completare la richiesta: { $reason }
registry-schema-remote = Registro dei widget non valido: { $message }
probe-not-probed = Non ancora verificato: il tempo concesso ai widget del pacchetto è scaduto. Verrà verificato al prossimo rendering.
probe-too-many-files = Il pacchetto ha più di { $max } file di widget: questo non viene caricato.
probe-too-large = Più di { $max } KiB: non caricato.

import-unreadable = Impossibile leggere questa presentazione
import-not-a-presentation = Questo file non è una presentazione PowerPoint
import-protected = Questa presentazione è crittografata o nel vecchio formato .ppt: salvala prima come .pptx
import-too-large = Questa presentazione è troppo grande per essere importata
import-output-too-large = La presentazione risultante supererebbe la dimensione consentita per un'importazione
import-no-profiles = I pacchetti di layout scelti non propongono alcun profilo.
import-generated-registry = I layout generati per questa importazione non sono validi.
import-generated-pack = Impossibile scrivere il manifesto dei layout generati per questa importazione.
import-plan-refused = La presentazione creata per questa importazione non è valida.
import-loss-list-levels = Livelli dell'elenco ridotti a uno
import-loss-merged-cells = Celle unite separate
import-loss-percent-stacked = Grafico in pila al 100% mostrato in pila
import-loss-chart-format = Formato numerico { $format } del grafico non mantenuto
import-loss-run-style = { $effect ->
    [underline] Sottolineatura persa
    [strike] Barrato perso
    [baseline] Apice o pedice perso
    [caps] Maiuscole perse
    [font] Carattere di un passaggio sostituito da quello della casella
    [tracking] Spaziatura dei caratteri di un passaggio sostituita da quella della casella
    [weight] Passaggio normale reso in grassetto come la casella
    [slant] Passaggio dritto reso in corsivo come la casella
   *[highlight] Evidenziazione persa
}
import-loss-transform = Rotazione, capovolgimento o ritaglio persi
import-loss-color-dropped = Il colore { $color } non ha un colore vicino nel tema: usato un colore del tema
import-loss-text-truncated = Testo accorciato per rispettare i limiti
import-loss-table-truncated = Tabella accorciata per rispettare i limiti
import-loss-chart-truncated = Dati del grafico accorciati per rispettare i limiti
import-loss-opaque = { $reason ->
    [media] Video o audio non importato (nessuna immagine sostitutiva)
    [ole] Oggetto incorporato non importato (nessuna immagine sostitutiva)
    [math] Equazione non importata (nessuna immagine sostitutiva)
    [smartart] SmartArt non importato (nessuna immagine sostitutiva)
   *[unknown] Oggetto non supportato non importato (nessuna immagine sostitutiva)
}
import-loss-smartart-layout = SmartArt senza il disegno: il testo è disposto in schede, il layout del diagramma è perso
import-loss-unsupported-image = Immagine in formato { $format } non importata
import-loss-hidden-slide = Diapositiva nascosta importata come visibile
import-loss-effects = Ombre, riflessi ed effetti 3D persi
import-loss-series-dropped = Un grafico a torta mostra una sola serie: { $kept } mantenuta, { $dropped } scartate
import-loss-repeated-decor = { $slides ->
   [one] Intestazione o piè di pagina «{ $text }» ripetuto su { $slides } diapositiva omesso: il tema disegna i propri
  *[other] Intestazione o piè di pagina «{ $text }» ripetuto su { $slides } diapositive omesso: il tema disegna i propri
}
import-loss-no-slot = Contenuto omesso: il layout scelto non ha posto per esso
import-loss-moved-to-notes = Testo spostato nelle note del relatore: la copertina non ha posto per esso
import-loss-items-dropped = Troppi elementi nella diapositiva: { $dropped } elementi omessi
import-loss-page-fitted = La pagina di origine ({ $width } × { $height } pt) non è 16:9: contenuto ridimensionato e centrato
import-loss-paragraph-style = Allineamento, interlinea, spaziatura o rientro di un paragrafo uniformati a quelli della casella
import-loss-shape-style = { $effect ->
    [gradient] Sfumatura resa come colore pieno
    [picture] Immagine di riempimento adattata alla cornice della forma
    [dash] Linea tratteggiata resa continua
    [arrow] Punte di freccia della linea non disegnate
   *[geometry] Forma sconosciuta resa come rettangolo
}
import-loss-layout-dropped = Troppi layout per un pacchetto: «{ $layout }» non ha un widget; le sue slide usano il widget vuoto e ricevono la sua decorazione come elementi
import-loss-decor-truncated = { $omitted ->
    [one] Decorazione tagliata per stare nella dimensione di un file del pacchetto: { $omitted } elemento omesso
   *[other] Decorazione tagliata per stare nella dimensione di un file del pacchetto: { $omitted } elementi omessi
}
import-loss-table-style = Stile della tabella approssimato: si perdono sfondi delle celle, bordi, larghezze delle colonne, altezze delle righe o dimensioni del testo propri
import-loss-overflow = L’elemento «{ $element }» supera il bordo della slide
import-loss-empty-data = Tabella o grafico senza dati: non viene inserito nulla
import-reference-unavailable = Nessun punteggio visivo: { $cause ->
    [timeout] il rendering di riferimento ha richiesto troppo tempo
    [memory] il rendering di riferimento ha usato troppa memoria
    [pages] il rendering di riferimento ha { $reference ->
        [one] { $reference } pagina
       *[other] { $reference } pagine
    } per { $deck } nella presentazione
    [missing] LibreOffice (soffice) non trovato; indicarne il percorso in import.soffice
    [refused] LibreOffice trovato ma non eseguibile qui; indicarne il binario in import.soffice (…/LibreOffice.app/Contents/MacOS/soffice), non uno script
   *[failed] il renderer di riferimento non ha potuto leggere la presentazione
}
import-region-suspect = Scarto messo da parte, un errore noto del renderer di riferimento: { $limit ->
    [autofit] riduce il testo adattato alla sua casella quando PowerPoint non ha salvato alcuna scala
    [tracking] disegna più largo il testo spaziato
    [chart] disegna i grafici solo in modo approssimativo
    [default_font] disegna nel suo carattere di riserva un testo il cui carattere è indicato solo dalle impostazioni predefinite della presentazione
    [no_substitute] non ha un sostituto per questo carattere e ne disegna un altro
    [smart_art_style] disegna il testo degli SmartArt con il proprio stile
   *[smart_art] disegna il testo degli SmartArt troppo piccolo
}
import-font-substituted = { $family } sostituito da { $by }, con metriche compatibili
import-font-missing = { $family } non trovato: il testo usa { $by }
import-font-restricted = { $family }: la licenza vieta di incorporare alcune sue varianti nella presentazione; il testo in quegli stili usa le altre varianti
import-font-restricted-substituted = { $family } non può essere incorporato nella presentazione (licenza): sostituito da { $by }, con metriche compatibili
import-font-restricted-missing = { $family } non può essere incorporato nella presentazione (licenza): il testo usa { $by }
import-font-too-large = { $family }: file troppo grandi per essere incorporati nel deck; il testo usa { $by }
import-font-missing-no-fallback = { $family } non trovato, né il font del corpo del tema: il testo è reso con il font predefinito del motore
import-font-too-large-no-fallback = { $family }: file troppo grandi per essere incorporati nel deck, e nemmeno il font del corpo del tema è disponibile: il testo è reso con il font predefinito del motore
import-font-restricted-no-fallback = { $family } non può essere incorporato nella presentazione (licenza), e nemmeno il font del corpo del tema è disponibile: il testo è reso con il font predefinito del motore
import-warning-effect-ignored = Effetto non importato: { $detail }
import-warning-approximated = Resa approssimata: { $detail }
import-warning-unreadable-item = Elemento illeggibile ignorato: { $detail }
import-warning-unreadable-part = Parte illeggibile: { $detail }
import-warning-missing-part = Parte mancante: { $detail }
import-warning-unsupported-chart = Grafico non supportato: { $detail }
import-warning-unsupported-image = Formato immagine non supportato: { $detail }
import-warning-oversized-image = Immagine troppo grande da importare (numero di pixel): { $detail }
import-warning-external-image = Immagine collegata esterna al file, non importata: { $detail }
import-warning-unsafe-svg = Immagine SVG ripulita da contenuti non sicuri, o scartata: { $detail }
import-warning-unknown-table-style = Stile di tabella sconosciuto: { $detail }
import-warning-unsafe-link = Collegamento rifiutato: { $detail }
import-warning-nesting-too-deep = Annidamento troppo profondo, troncato: { $detail }
import-warning-font-embedded-unreadable = Carattere incorporato illeggibile: { $detail }
import-warning-truncated = Troppi avvisi: i successivi sono omessi
render-chart-too-many-values = troppi valori da disegnare ({ $count }, al massimo { $max })

lint-at-slide = diapositiva { $number } ({ $slide })
lint-at-element = diapositiva { $number } ({ $slide }), elemento { $element }
lint-underfilled = { $at }: il contenuto riempie solo il { $fill }% dell’area del corpo; aggiungi contenuto, ingrandiscilo o usa un layout più arioso
lint-empty-body = { $at }: { $kind ->
    [headings] il corpo contiene solo righe di intestazione e nessun contenuto; scrivi il contenuto sotto di esse o rimuovi la diapositiva
   *[empty] il corpo è vuoto sotto il titolo; scrivi il contenuto annunciato dal titolo o rimuovi la diapositiva
}
lint-overflow = { $at }: { $side ->
    [page] trabocca su un’altra pagina; accorcia il testo o dividi la diapositiva
    [right] supera il bordo destro di { $pt } pt; accorcialo o restringilo
   *[bottom] supera il bordo inferiore di { $pt } pt; accorcia il testo o dividi la diapositiva
}
lint-overlap = { $at }: il suo testo è disegnato sopra { $with } ({ $pct }% del più piccolo); sposta o ridimensiona uno dei due
lint-placeholder = { $at }: { $field } contiene ancora il segnaposto «{ $text }»; scrivi il testo vero
lint-title-count = { $at }: il titolo annuncia { $said }, ma nessun gruppo del contenuto ne ha altrettanti (il più grande ne ha { $shown }); fai concordare titolo e slide
lint-param-weights-count = { $at }: il rapporto { $param } ha { $parts ->
    [one] { $parts } parte
   *[other] { $parts } parti
    } per { $columns ->
    [one] { $columns } colonna
   *[other] { $columns } colonne
    }, quindi le colonne sono disegnate uguali; scegli un rapporto di { $columns ->
    [one] { $columns } parte
   *[other] { $columns } parti
    }, o equal
lint-param-zero-total = { $at }: i valori di { $param } sommano zero, quindi l’elemento è disegnato vuoto; dai ad almeno un segmento un valore maggiore di zero
lint-param-negative-value = { $at }: un valore di { $param } è minore di zero, quindi l’elemento è disegnato vuoto; usa zero o più
lint-param-missing-target = { $at }: la modalità avanzamento non ha { $param }, quindi la barra è disegnata vuota; indica il valore che la riempie
lint-param-target-not-positive = { $at }: il suo { $param } non è maggiore di zero, quindi la barra è disegnata vuota; indica un obiettivo maggiore di zero
lint-param-unknown-endpoint = { $at }: un collegamento di { $param } va da «{ $from }» a «{ $to }», ma una di queste chiavi non appartiene a nessun elemento, quindi non è disegnato; usa la chiave di un elemento esistente
lint-param-self-link = { $at }: un collegamento di { $param } unisce «{ $key }» a se stesso, quindi non è disegnato; collega due elementi diversi
lint-param-duplicate-link = { $at }: il collegamento di { $param } da «{ $from }» a «{ $to }» compare due volte, quindi è disegnato una volta; elimina la copia
lint-param-cycle = { $at }: il collegamento di { $param } da «{ $from }» a «{ $to }» chiude un ciclo, quindi non è disegnato; fai andare i collegamenti in un solo verso
lint-param-duplicate-key = { $at }: più elementi di { $param } hanno la chiave «{ $key }», quindi è disegnato solo il primo; dai a ogni elemento una chiave propria
lint-param-missing-cells = { $at }: una riga di { $param } ha { $found ->
    [one] { $found } valore
   *[other] { $found } valori
    } per { $expected ->
    [one] { $expected } colonna
   *[other] { $expected } colonne
    }, quindi quelli mancanti vengono disegnati vuoti; aggiungere i valori mancanti
lint-param-extra-cells = { $at }: una riga di { $param } ha { $found ->
    [one] { $found } valore
   *[other] { $found } valori
    } per { $expected ->
    [one] { $expected } colonna
   *[other] { $expected } colonne
    }, quindi quelli in più non vengono disegnati; rimuoverli
lint-param-several-recommended = { $at }: { $count ->
    [one] { $count } elemento di { $param } è contrassegnato come consigliato
   *[other] { $count } elementi di { $param } sono contrassegnati come consigliati
    }, quindi solo il primo è evidenziato; tenerne uno solo
lint-param-span-columns = { $at }: il suo { $param } occupa { $span ->
    [one] { $span } colonna
   *[other] { $span } colonne
    } ma { $columns ->
    [one] c’è solo { $columns } colonna
   *[other] ci sono solo { $columns } colonne
    }, quindi la prima cella è disegnata a dimensione singola; aggiungi colonne o scegli un valore che ne occupi una
lint-unchanged-slides = { $slides }: il rendering non è cambiato, quindi nulla di ciò che l’utente vede è cambiato; non segnalarlo come fatto; verifica che il layout o il widget legga ciò che è stato impostato (un riquadro in uno slot di flusso, un parametro che la sua modalità ignora)
lint-unchanged-deck = l’aspetto della presentazione è cambiato ma il rendering di nessuna diapositiva, quindi nulla di ciò che l’utente vede è cambiato; non segnalarlo come fatto; verifica che una diapositiva legga ciò che è stato impostato (un token che nessun widget usa, un tema già in uso)
lint-unavailable = La scrittura è fatta, ma il lint delle diapositive non ha potuto girare ({ $reason }), quindi non è segnalato alcun rilievo: controlla la presentazione con deck_outline prima di dirla pulita.
lint-reason-stale = l’ultimo rendering della presentazione non è stato completato
lint-review-unavailable = La revisione della presentazione non ha potuto girare ({ $reason }), quindi non si sa nulla dei suoi avvisi: controlla la presentazione con deck_outline prima di dirla pulita.
review-text-gone = Rimosso dalla presentazione senza che fosse richiesto: { $tokens }. Verifica che fosse voluto.
review-text-gone-more = Rimosso dalla presentazione senza che fosse richiesto: { $tokens } e altri { $more }. Verifica che fosse voluto.
review-text-stale = «{ $old }» è diventato «{ $new }» in { $done }, ma la vecchia formulazione è ancora in { $left }. Applica la modifica anche lì se la richiesta la copre.
review-list-more = { $list } e altri { $more }
lint-count-2 = due
lint-count-3 = tre
lint-count-4 = quattro
lint-count-5 = cinque
# Left empty on purpose: "sei" also means "you are", so it would raise false counts.
lint-count-6 = { "" }
lint-count-7 = sette
lint-count-8 = otto
lint-count-9 = nove
lint-count-10 = dieci
lint-count-measures = anni, anno, mesi, mese, settimane, settimana, giorni, giorno, ore, ora, minuti, minuto, secondi, milioni, milione, miliardi, miliardo, mila, volte, kg, km, gb, tb, mb, usd, eur, euro, dollari, gennaio, febbraio, marzo, aprile, maggio, giugno, luglio, agosto, settembre, ottobre, novembre, dicembre
lint-count-labels = passo, fase, parte, capitolo, pagina, slide, sezione, livello, turno, versione, giorno, settimana, anno, trimestre, n., n°, su, di, modulo, lezione, allegato, figura, tabella, punto, numero
lint-count-ranks = top, migliori, peggiori
lint-param-short-trend = { $at }: un andamento in { $param } ha un solo numero, quindi non viene disegnato alcun minigrafico; dai almeno due numeri o toglilo
lint-param-gauge-range = { $at }: un indicatore di { $param } ha un massimo non superiore al minimo, quindi viene disegnata solo la sua traccia; imposta un massimo sopra il minimo
