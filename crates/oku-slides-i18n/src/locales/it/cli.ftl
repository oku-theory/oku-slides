cli-reading = lettura di { $path }
cli-invalid-deck = presentazione non valida: { $path }
cli-deck-valid = presentazione valida: { $slides } diapositive
cli-deck-issue = problema { $code }: { $issue }
cli-rendered = { $pages } pagine → { $out } (compilazione { $compile }, SVG { $svg })
cli-asset-added = risorsa { $path } → { $id }
cli-saved = { $path }: { $pages } pagine, PDF { $pdf } KB, sorgenti { $sources } KB
cli-opened = { $path }: { $slides } diapositive, { $assets } risorse, { $fonts } font
cli-extracted = estratto in { $dir }
cli-knowledge-extracted = conoscenza: { $files } file, { $images } immagini in { $dir }
cli-stripped = { $path }: copia senza sorgenti
cli-pdf-modified = il PDF è stato modificato da un altro strumento dopo Oku Slides
cli-tag-bases-unsaved = { $path }: salvato senza i dati delle versioni etichettate { $tags }: leggerli a quelle etichette non riuscirà in questo file
cli-iterations = --iterations deve essere > 0
cli-no-block = la presentazione non ha alcun blocco da modificare
cli-blob-missing = blob delle sorgenti non trovato
cli-roundtrip-mismatch = la presentazione riletta è diversa da quella salvata
cli-bench-world = costruzione del mondo (font)      { $time }
cli-bench-first = prima compilazione                { $time }  ({ $pages } pagine)
cli-bench-same = ricompilazione senza modifiche    { $time }
cli-bench-edited-text = Testo modificato { $n }
cli-bench-edit = ricompilazione dopo set_text      { $time }
cli-bench-svg = SVG di ogni diapositiva           { $time }  ({ $each } per diapositiva)
cli-bench-pdf = esportazione PDF                  { $time }  ({ $size } KB)
cli-bench-embed = incorporamento del blob sorgenti  { $time }
cli-bench-extract = rilettura del blob                { $time }
cli-bench-roundtrip = andata e ritorno presentazione    identica
cli-bench-history = passo della cronologia          { $mean } ms in media, p50 { $p50 } ms
cli-serving = Oku Slides (dev) su http://{ $host }:{ $port }
cli-serving-token = apri { $url } (il token vale fino all'arresto del server)
cli-models-dir = modelli di dettatura: { $dir }
cli-stopped = server arrestato
cli-not-found = non trovato
cli-bad-request = richiesta non valida: { $reason }
cli-sse-full = troppi flussi di eventi già aperti
cli-forbidden = richiesta rifiutata: non proviene dall'interfaccia locale
cli-unauthorized = richiesta rifiutata: token di accesso mancante o errato
cli-exposed = in ascolto su { $host }: il server è raggiungibile dalla rete; vengono serviti solo i client che presentano il token di questo avvio. Lascia [serve] host su 127.0.0.1 se la rete non ti serve
cli-imported = { $path }: { $slides ->
       [one] { $slides } diapositiva
      *[other] { $slides } diapositive
    }, { $pages ->
       [one] { $pages } pagina
      *[other] { $pages } pagine
    }, { $losses ->
       [one] { $losses } perdita
      *[other] { $losses } perdite
    }, { $requests ->
       [one] { $requests } richiesta di widget
      *[other] { $requests } richieste di widget
    }
cli-import-write-failed = impossibile scrivere la presentazione importata { $path }
cli-import-hifi-no-target = --pack e --theme valgono solo in modalità retrofit: l'importazione ad alta fedeltà (--mode hifi) genera un proprio pacchetto e tema
cli-import-reference-hifi-only = --reference appartiene alla modalità hifi: un'importazione retrofit non è confrontata con un rendering di riferimento
cli-import-scored = Scarto visivo da { $witness }: { $mean } in media, { $above ->
    [0] nessuna slide
    [one] { $above } slide
   *[other] { $above } slide
} oltre { $threshold }
cli-import-unscored = { $reason }

cli-about = Genera e archivia presentazioni Oku Slides
cli-arg-fonts = Cartella di font aggiuntiva (TTF/OTF); predefinita: paths.fonts nelle impostazioni
cli-cmd-check = Verifica una presentazione e la sua base di conoscenza
cli-arg-deck = Presentazione (JSON o .oku-slides.pdf)
cli-cmd-render = Genera ogni diapositiva in SVG, con i riquadri degli elementi
cli-arg-input = File deck.json o .oku-slides.pdf
cli-arg-out = Cartella di output
cli-arg-theme = Sostituisci il tema della presentazione: uno incluso o della libreria, per spazio dei nomi, id o nome
cli-cmd-save = Salva una presentazione come .oku-slides.pdf (PDF + blob delle sorgenti)
cli-arg-output = File da scrivere
cli-arg-assets = Cartella delle risorse: ogni file diventa una risorsa sha256:…
cli-arg-embed-fonts = Incorpora nelle sorgenti anche i font di --fonts
cli-cmd-open = Riapri un .oku-slides.pdf: estrai la presentazione, le sue risorse e la sua base di conoscenza
cli-arg-extract = Cartella in cui scrivere deck.json, assets/, fonts/ e la base di conoscenza (knowledge/); i file esistenti vengono sovrascritti, nessuno viene eliminato
cli-cmd-strip = Copia un .oku-slides.pdf senza il blob delle sorgenti
cli-cmd-bench = Misura i tempi di compilazione ed esportazione
cli-arg-iterations = Misurazioni per fase
cli-cmd-schema = Stampa lo schema JSON delle operazioni
cli-cmd-serve = Server di sviluppo: l’interfaccia in un browser, senza Tauri
cli-arg-serve-input = Presentazione da aprire (.oku-slides.pdf o .json)
cli-arg-port = Porta; predefinita: serve.port nelle impostazioni
cli-arg-ui = Cartella dell’interfaccia compilata (ui/dist)
cli-cmd-usage = Somma l'uso dell'agente registrato nelle presentazioni
cli-arg-usage-decks = Presentazioni (.oku-slides.pdf o JSON); un turno presente in più presentazioni conta una volta
cli-arg-usage-by = Raggruppa le righe per giorno, mese, modello, agente, scheda o presentazione (giorni UTC)
cli-arg-usage-since = Primo giorno UTC incluso (AAAA-MM-GG)
cli-arg-usage-until = Ultimo giorno UTC incluso (AAAA-MM-GG)
cli-arg-usage-json = Stampa il rapporto in JSON
cli-cmd-import = Importa una presentazione PowerPoint (.pptx) come .oku-slides.pdf
cli-arg-pptx = Presentazione PowerPoint (.pptx)
cli-arg-mode = retrofit: il contenuto su un pacchetto e un tema esistenti; hifi: copia fedele, su un pacchetto e un tema generati apposta
cli-arg-pack = Pacchetto di layout per retrofit (spazio dei nomi, id o cartella); ripetibile, predefinito essentiel
cli-arg-import-theme = Tema di destinazione: uno incluso o della libreria, per spazio dei nomi, id o nome; predefinito: il tema predefinito
cli-arg-report = Scrivi anche il rapporto di importazione (JSON): perdite, sostituzioni, copertura
cli-arg-no-system-fonts = In modalità hifi, non cercare i caratteri della presentazione tra quelli di sistema
cli-arg-reference = In modalità hifi, confrontare ogni slide con un rendering di riferimento della presentazione: auto (predefinito: [import] witness, altrimenti office2pdf), office2pdf, soffice (LibreOffice) o no (none)

cli-cmd-replay = Riproduce le istruzioni di uno scenario con un agente, passo per passo
cli-cmd-replay-run = Riproduce i passi dello scenario con un agente: immagini delle slide, punto di ripresa, risposte e costo di ogni passo
cli-arg-replay-scenario = File dello scenario (scenario.toml)
cli-arg-replay-agent = Preimpostazione dell'agente nelle impostazioni, con un modello facoltativo (preimpostazione:modello); due unite da + (semplice+complesso) fanno scegliere tra loro al router dei turni; predefinito: le destinazioni delle impostazioni
cli-arg-replay-steps = Passi da riprodurre: 23..60, 23 o 23..
cli-arg-replay-from = Riproduce da questo passo fino alla fine, riprendendo dal punto di ripresa di --base
cli-arg-replay-base = Cartella dell'agente di un'esecuzione precedente dal cui punto di ripresa si riparte
cli-arg-replay-variant = Cartella le cui instructions/ e packs/ vengono installate per l'esecuzione
cli-arg-replay-keep-pins = Mantenere i pacchetti e i temi fissati dal deck iniziale o dal checkpoint, invece di portarli alla versione corrente della libreria prima del primo passo
cli-arg-replay-fulfilment-judge = Giudice di completezza dell’esecuzione, come preset o preset:model; il suo preset deve dichiarare confine; disattivato se non indicato, mai preso dalle impostazioni dell’app
cli-arg-replay-out = Cartella delle esecuzioni; predefinita: runs/ accanto allo scenario
cli-arg-replay-step-timeout = Tempo concesso a ogni passo, in millisecondi
cli-cmd-replay-judge = Giudicare di nuovo una cartella di esecuzione, sul posto, secondo la griglia
cli-arg-replay-run-dir = Cartella dell'agente dell'esecuzione da giudicare
cli-arg-replay-judge-final-only = Giudica solo la presentazione finale; i vecchi verdetti dei passi vengono scartati
cli-arg-replay-judge = Comando del giudice, diviso come una riga di shell ma mai eseguito da una shell; predefinito: claude -p
cli-arg-replay-judge-model = Modello del comando del giudice predefinito
cli-arg-replay-judge-samples = Chiamate al giudice per passata, mediate (almeno 1)
cli-arg-replay-final-judge-samples = Chiamate al giudice sulla presentazione finale, mediate (predefinito: --judge-samples)
cli-arg-replay-judge-timeout = Tempo concesso al giudice per ogni passo, in secondi
cli-arg-replay-final-judge-timeout = Tempo concesso al giudice per il deck finale, in secondi
cli-arg-replay-no-judge = Non giudicare l'esecuzione
cli-replay-step = Passo { $step } completato in { $seconds } s, slide modificate: { $changed }
cli-replay-packs-updated = Aggiornamenti di pacchetti e temi adottati all'inizio, versioni fissate spostate: { $count }
cli-replay-model-not-used = { $used ->
    [none] L’agente non offre una scelta di modello: il modello { $asked } non è stato usato.
   *[other] L’agente ha usato il modello { $used }, non { $asked }: indica un id di modello offerto dall’agente.
}
cli-replay-done = Esecuzione scritta in { $dir }. Passi: { $steps }, costo noto: { $cost } USD, passi dal costo ignoto: { $unknown }, risposte segnalate: { $flagged }
cli-replay-judge-step = Passo { $step } giudicato: { $headline }/5
cli-replay-judge-step-unjudged = Passo { $step } non giudicato: { $reason }
cli-replay-judge-final = Deck finale giudicato: { $headline }/5
cli-replay-judge-final-unjudged = Deck finale non giudicato: { $reason }
cli-replay-judged = Esecuzione { $dir } giudicata di nuovo. Costo noto: { $cost } USD, passate di costo sconosciuto: { $unknown }
cli-replay-no-manifest = nessun manifest.json nella cartella del pack
cli-replay-stack-closed = l'agente ha smesso di inviare eventi prima della fine del turno
cli-replay-no-tab = lo spazio di lavoro della riproduzione non ha schede
cli-replay-error-read = Impossibile leggere { $path }: { $message }
cli-replay-error-toml = { $path } non è uno scenario valido: { $message }
cli-replay-error-missing-file = File { $path } del passo { $step } non trovato
cli-replay-error-path-outside-scenario = Il percorso { $path } del passo { $step } è fuori dalla cartella dello scenario
cli-replay-error-unsorted-steps = Il passo { $step } è fuori ordine: i numeri dei passi devono crescere
cli-replay-error-empty-scenario = Lo scenario { $path } non ha passi
cli-replay-error-bad-range = Intervallo di passi non valido «{ $text }»: atteso 23..60, 23 o 23..
cli-replay-error-bad-weights = Pesi dei punteggi non validi: { $reason }
cli-replay-error-unanswered-ask = Nessuna regola né valore predefinito risponde alla domanda dell'agente «{ $question }»
cli-replay-error-choice-not-offered = La risposta a «{ $question }» non è tra le sue opzioni: { $labels }
cli-replay-error-rule-kind-mismatch = La regola { $rule } per «{ $question }» imposta { $field }, che una domanda { $ask } non accetta
cli-replay-error-bad-agent = Agente non valido «{ $text }»: atteso preimpostazione, preimpostazione:modello o due di queste unite da +
cli-replay-error-run-record-invalid = Registro di esecuzione non valido { $path }: { $message }
cli-replay-error-write = Impossibile scrivere { $path }: { $message }
cli-replay-error-unknown-preset = Nessuna preimpostazione dell'agente «{ $preset }»; preimpostazioni note: { $known }
cli-replay-error-pack-refused = Pack { $pack } rifiutato: { $diagnostics }
cli-replay-error-out-dir-tracked = La cartella di output { $path } è in un repository git e non è ignorata: aggiungila a .gitignore o scegli un'altra cartella
cli-replay-error-out-dir-check = Impossibile sapere se git traccia la cartella di output { $path }: { $message }
cli-replay-error-missing-checkpoint = Impossibile riprendere: manca il punto di ripresa del passo { $step } ({ $path })
cli-replay-error-step-failed = Passo { $step } non riuscito: { $error }; run.json conserva i passi completati
cli-replay-error-theme-refused = Impossibile applicare il tema «{ $theme }»: { $message }
cli-replay-error-pack-update-refused = Il deck iniziale ha rifiutato un aggiornamento di pacchetto o tema: { $message }
cli-replay-error-no-step-in-range = Nessun passo dello scenario in { $range }
cli-replay-error-run-exists = La cartella di esecuzione { $path } esiste già
cli-replay-error-verdict-parse = La risposta del giudice non è un verdetto valido: { $message }
cli-replay-error-judge-error = Il giudice non è riuscito: { $message }
cli-replay-error-judge-timeout = Il giudice non ha risposto entro { $seconds } s
cli-replay-error-child-timeout = Il comando non è terminato entro { $seconds } s
cli-replay-error-child-failed = Il comando non è riuscito ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = Il comando ha scritto più di { $limit } byte
cli-replay-error-child-spawn = Impossibile avviare { $program }: { $message }
cli-replay-error-bad-judge-command = Comando del giudice «{ $text }» non valido: { $message }
cli-replay-error-judge-not-found = Programma del giudice { $program } non trovato
cli-replay-error-scenario-mismatch = L'esecuzione { $run } non è un'esecuzione dello scenario { $scenario }: { $reason }
cli-replay-error-duplicate-agent = L'agente { $agent } è indicato due volte: ogni agente ha bisogno della propria cartella di esecuzione
cli-replay-error-agents-failed = Agenti falliti: { $agents }
cli-replay-error-router-unavailable = Il router dei turni non può funzionare: { $message }
cli-cmd-replay-compare = Confronta esecuzioni affiancate in una pagina HTML: punteggi, differenze rispetto alla prima esecuzione, costo e immagini delle diapositive
cli-arg-replay-compare-runs = Cartelle dell'agente delle esecuzioni da confrontare (almeno due); la prima è il riferimento delle differenze
cli-arg-replay-compare-out = File HTML da scrivere; predefinito: compare.html accanto alla cartella della prima esecuzione
cli-replay-compare-row = { $agent }: punteggio globale { $headline } ({ $delta } rispetto alla prima), media dei passi { $steps }, costo { $cost } USD, passate di costo ignoto: { $unknown }, risposte segnalate: { $flagged }
cli-replay-compare-routes = { $agent }: semplice { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } ripiego
   *[other] { $fallbacks } ripieghi
}
cli-replay-compare-cache = { $agent }: { $share } % dell’input letto dalla cache del prompt
cli-replay-compare-cache-unknown = { $agent }: quota letta dalla cache sconosciuta (un passo senza conteggio della cache)
cli-replay-compared = Confronto scritto in { $path }
cli-replay-agent-failed = { $agent } non è riuscito: { $error }
cli-replay-error-compare-too-few = Servono almeno due esecuzioni per confrontarle
cli-replay-error-compare-mismatch = Queste esecuzioni non sono confrontabili: differiscono per { $field }
replay-report-started = avviata { $at }
replay-report-judge = giudice { $model } · griglia { $rubric }
replay-report-not-judged = non giudicata
replay-report-resumed = Ripresa dal passo { $step } dal punto di controllo { $checkpoint } di { $run }
replay-report-totals = Totali
replay-report-cost = costo { $cost } USD
replay-report-unknown-turns = { $unknown } passate di costo ignoto
replay-report-duration-flagged = durata { $seconds } s · risposte segnalate: { $flagged }
replay-report-seconds = { $seconds } s
replay-report-cache = letto dalla cache { $share } %
replay-report-fulfilment = { $agent }: giudice di completezza, costo { $cost } USD ({ $share } % del costo di agente e giudice, { $unknown } di costo sconosciuto), trovato { $found }, niente { $nothing }, falliti { $failed }, non riconosciuti { $other }
replay-report-step = Passo { $id }
replay-report-skipped = saltato
replay-report-manual-edit = modifica manuale
replay-report-step-unknown = (passo assente dallo scenario)
replay-report-reference-text = Testo di riferimento
replay-report-reference = Riferimento
replay-report-substitutions = Sostituzioni
replay-report-slides = Diapositive
replay-report-judge-title = Giudice
replay-report-answers = Risposte
replay-report-warning = avviso: { $text }
replay-report-stopped = interrotto: { $reason }
replay-report-error = errore: { $text }
replay-report-deck = Deck
replay-report-final-deck = Deck finale
replay-report-verdict = voto { $headline }/5 · dispersione { $spread } · campioni { $samples }
replay-report-sample = Campione { $n }
replay-report-slide-comment = diapositiva { $slide }: { $comment }
replay-report-unjudged = non giudicato: { $reason }
replay-report-raw-output = Output grezzo del giudice
replay-report-layout-richness = ricchezza dei layout
replay-report-widget-craft = qualità dei widget
replay-report-hierarchy-polish = cura della gerarchia
replay-report-defects = difetti
replay-report-instruction-fidelity = fedeltà alle istruzioni
replay-report-fact-fidelity = fedeltà ai fatti
replay-report-picture-unavailable = { $caption } (immagine non disponibile)
replay-report-flagged = segnalata (predefinita)
replay-report-comparison = Confronto
replay-report-comparison-title = Confronto - { $scenario }
replay-report-vs-first = Punteggi rispetto alla prima esecuzione
replay-report-col-agent = agente
replay-report-col-headline = voto
replay-report-col-steps-mean = media dei passi
replay-report-col-cost = costo (USD)
replay-report-col-duration = durata
replay-report-col-flagged = risposte segnalate
replay-report-col-routes = instradamento
replay-report-routes = semplice { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } ripiego
   *[other] { $fallbacks } ripieghi
}
replay-report-col-lint = lint delle diapositive
replay-report-col-cache = letto dalla cache
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] lint delle diapositive: nessun problema
   *[other] lint delle diapositive: { $counts }
}
replay-report-lint-blocking = { $errors } bloccanti
replay-report-step-missing = passo assente da questa esecuzione
replay-report-final-decks = Deck finali
replay-report-cost-unknown = { $cost } (+{ $unknown } passate di costo ignoto)
replay-report-train-title = Addestramento
replay-report-train-best = variante migliore { $path }
replay-report-train-curve = Punteggio di addestramento per iterazione
replay-report-train-iterations = Iterazioni
replay-report-train-col-train = { $agent } addestramento
replay-report-train-col-holdout = { $agent } verifica
replay-report-train-col-kept = tenuta
replay-report-train-col-reason = motivo
replay-report-train-col-rationale = motivazione
replay-report-train-diff = Variante migliore rispetto alla variante iniziale
replay-report-train-binary = File binario, non mostrato
replay-report-train-unchanged = La variante migliore è la variante iniziale
cli-replay-error-variant-layout = Variante { $path } rifiutata: { $reason }
cli-replay-error-bad-train-config = Opzione di addestramento non valida: { $reason }
cli-replay-error-baseline-failed = La riesecuzione di riferimento non ha dato alcun punteggio: { $reason }
cli-replay-error-train-not-resumable = L'addestramento non può essere ripreso: { $reason ->
       [no-setup] il suo train.json precede --resume e non registra alcuna configurazione
       [older-format] il suo train.json è stato scritto da una versione precedente, di cui questa non può leggere i punteggi
       [scenario-differs] lo scenario è diverso da quello dell'addestramento
       [train-range-differs] l'intervallo di addestramento è diverso da quello registrato
       [holdout-range-differs] l'intervallo di verifica è diverso da quello dell'addestramento
       [start-variant-differs] la variante iniziale è diversa da quella dell'addestramento
       [judge-differs] il giudice è diverso da quello dell'addestramento
       [judge-samples-differ] il numero di campioni del giudice è diverso da quello dell'addestramento
       [final-judge-samples-differ] il numero di campioni del giudice sul deck finale è diverso da quello dell'addestramento
       [rubric-differs] la griglia è diversa da quella dell'addestramento
       [pins-frozen-in-training] l'addestramento ha congelato i suoi pin: riprendilo con --keep-pins
       [pins-adopted-in-training] l'addestramento ha adottato i pin della libreria: riprendilo senza --keep-pins
       [train-base-differs] il punto di ripresa da cui parte l'intervallo di addestramento è diverso da quello registrato
       [holdout-base-differs] il punto di ripresa da cui parte l'intervallo di verifica è diverso da quello dell'addestramento
       [agents-differ] gli agenti sono diversi da quelli dell'addestramento
       [baseline-scores-missing] mancano i suoi punteggi di riferimento
       [scores-mismatch] i suoi punteggi non corrispondono ai suoi agenti
       [note-missing] manca la sua nota { $path }
      *[best-variant-changed] la variante migliore { $path } è cambiata da quando è stata mantenuta
    }
cli-replay-error-unknown-cost = { $turns } turni o chiamate hanno un costo sconosciuto: passa --allow-unknown-cost per continuare l'addestramento
cli-replay-error-optimizer-wrote-outside = L'ottimizzatore ha modificato { $path }, fuori dalla sua cartella di variante: addestramento interrotto
cli-replay-error-optimizer-failed = L'ottimizzatore non è riuscito: { $message }
cli-replay-error-child-io = Impossibile leggere l'output di { $program }: { $message }
cli-replay-error-guard-too-many-files = { $root } contiene più di { $limit } voci da sorvegliare durante l'addestramento
cli-replay-error-judge-samples-too-few = L'addestramento richiede almeno 2 campioni del giudice sulla presentazione finale, non { $samples }
cli-replay-error-base-step-failed = Il passo { $step } dell'esecuzione di base { $path } è fallito: non si può ripartire da lì
cli-cmd-replay-train = Addestrare varianti di istruzioni e pacchetti: un ottimizzatore le propone, le riesecuzioni e il giudice le valutano
cli-arg-replay-train-base = Cartella agente di un'esecuzione precedente dai cui checkpoint ripartono entrambi gli intervalli
cli-arg-replay-train-train = Passi su cui si addestrano le varianti: 23..60, 23 o 23..
cli-arg-replay-train-holdout = Passi tenuti da parte per verificare che una variante non peggiori
cli-arg-replay-train-iterations = Numero massimo di iterazioni dopo il riferimento
cli-arg-replay-train-max-cost = Tetto di costo in USD: nessuna iterazione parte una volta raggiunto
cli-arg-replay-train-out = Cartella dell'addestramento; predefinita: train/ accanto allo scenario
cli-arg-replay-train-variant = Cartella della variante iniziale (instructions/ e packs/); predefinita: le istruzioni integrate
cli-arg-replay-train-optimizer = Comando dell'ottimizzatore, diviso come una riga di shell ma mai eseguito da una shell; predefinito: claude -p
cli-arg-replay-train-optimizer-timeout = Tempo concesso all'ottimizzatore per ogni proposta, in secondi
cli-arg-replay-train-final-judge-samples = Chiamate al giudice sulla presentazione finale di ogni intervallo, mediate (almeno 2)
cli-arg-replay-train-allow-unknown-cost = Continuare l'addestramento quando alcune chiamate non indicano il costo
cli-arg-replay-train-resume = Riprendere l'addestramento già presente nella cartella di output, riutilizzando le esecuzioni terminate e valutate
cli-replay-train-done = Addestramento scritto in { $dir }. Iterazioni: { $iterations }, variante migliore: { $best }, costo noto: { $cost } USD, chiamate di costo sconosciuto: { $unknown }
cli-replay-error-bad-optimizer-command = Comando dell'ottimizzatore «{ $text }» non valido: { $message }
cli-replay-error-optimizer-not-found = Programma dell'ottimizzatore { $program } non trovato
