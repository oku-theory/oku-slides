# Interfaccia dell’app (React). Caricata da ui/src/i18n.ts tramite la richiesta «messages».
ui-loading = Caricamento…

## Documento

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · pacchetto di layout
   *[other] { $name } · pacchetto di widget
}
ui-title-rename = Rinomina la presentazione
ui-title-field = Titolo della presentazione
ui-status-unsaved = modifiche non salvate
ui-status-saved = salvato
ui-status-never-saved = non ancora salvato
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } layout
       *[other] { $count } layout
    }
   *[other] { $count ->
        [one] { $count } widget
       *[other] { $count } widget
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } diapositiva
   *[other] { $count } diapositive
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } avviso
   *[other] { $count } avvisi
}
ui-warnings-more = { $count ->
    [one] { $count } altro avviso
   *[other] altri { $count } avvisi
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Presentazione: { $text }
ui-confirm-quit-pack = Uscire senza salvare il pacchetto modificato?
ui-confirm-quit-theme = Uscire senza salvare il tema modificato?
ui-confirm-quit-read-only-theme = { $theme } non può essere salvato qui. Chiudere questa scheda e perdere le sue modifiche?
ui-confirm-update-opener = Aggiornare «{ $deck }» a questa versione del pacchetto «{ $pack }»?
ui-confirm-update-opener-copy = Passare «{ $deck }» alla copia «{ $pack }»?
ui-confirm-update-opener-theme = Aggiornare «{ $deck }» a questa versione del tema «{ $pack }»?
ui-close-writes-pending = Questa scheda sta ancora salvando: chiudila di nuovo tra un momento.
ui-confirm-close-writes-pending = Questa scheda sta ancora salvando. Chiuderla comunque e perdere ciò che non è stato salvato?
ui-confirm-close-writes-pending-linked = Questa scheda sta ancora salvando, e queste schede di pacchetto si chiudono con lei senza essere salvate: { $tabs }. Chiuderle comunque e perdere ciò che non è stato salvato?
ui-confirm-close-tab-writes-pending = «{ $tab }» sta ancora salvando. Chiuderla comunque e perdere ciò che non è stato salvato?
ui-confirm-quit-read-only-pack = { $pack } non può essere salvato qui. Chiudere questa scheda e perdere le sue modifiche? Per conservarle, chiedi all'agente di salvarlo come nuovo pacchetto.
ui-confirm-discard-ok = Chiudi senza salvare
ui-confirm-update-ok = Aggiorna
ui-confirm-update-later = Non ora

## Notifiche

ui-toast-copied = Copia salvata
ui-toast-field-gone = Il campo che stavi modificando non esiste più: il testo inserito è perso.
ui-toast-edit-replaced = Questo testo è cambiato mentre lo modificavi: la tua versione l'ha sostituito. Annulla ripristina l'altra.

## Barra degli strumenti

ui-toolbar-undo = Annulla
ui-toolbar-undo-label = Annulla: { $label }
ui-toolbar-redo = Ripeti
ui-toolbar-redo-label = Ripeti: { $label }
ui-divider-pile = Larghezza della pila di slide
ui-divider-notes = Larghezza del filo dell'agente
ui-toolbar-theme = Tema
ui-toolbar-finish = Fine
ui-pack-deck-only = Salvato solo in questa presentazione
ui-toolbar-open = Apri
ui-menu = Menu
ui-menu-new-widget-pack = Nuovo pacchetto di widget
ui-menu-new-layout-pack = Nuovo pacchetto di layout
ui-menu-new-theme = Nuovo tema
ui-toolbar-add-label = Aggiungi alla diapositiva
ui-side-packs = Pacchetti della presentazione
ui-side-packs-update = Pacchetti della presentazione — aggiornamenti disponibili
ui-side-panel = Pannello laterale
ui-side-fold = Comprimi il pannello laterale
ui-side-unfold = Espandi il pannello laterale
ui-toolbar-history = Mostra la cronologia
ui-toolbar-thumbs-show = Mostra miniature
ui-toolbar-thumbs-hide = Nascondi miniature
ui-toolbar-remove-slide = Elimina la diapositiva
ui-toolbar-remove-hint = Diapositiva { $n } · annulla con ⌘Z

## Etichette di annullamento

ui-undo-add-widget = Aggiungi «{ $name }»
ui-undo-new-slide = Nuova diapositiva: { $name }
ui-undo-move-slide = Sposta la diapositiva
ui-undo-remove-slide = Elimina la diapositiva
ui-undo-remove = Elimina
ui-undo-paste = Incolla
ui-undo-place-on-grid = Posiziona sulla griglia
ui-undo-move-on-grid = Sposta sulla griglia
ui-undo-resize-on-grid = Ridimensiona sulla griglia
ui-undo-change-anchor = Cambia l’ancoraggio
ui-undo-move = Sposta
ui-undo-resize = Ridimensiona
ui-undo-edit-slide = Modifica la diapositiva
ui-undo-rename-pack = Rinomina il pacchetto
ui-undo-rename-deck = Rinomina la presentazione

## Pila delle diapositive

ui-pile-slides = Diapositive
ui-pile-layouts = Layout
ui-pile-add-slide = Nuova diapositiva
ui-pile-drag-hint = Trascina per spostare · ⌥↑ ⌥↓
ui-slide-alt = Diapositiva { $n }

## Palco

ui-stage-rendering = Rendering…
ui-stage-elements = Elementi della diapositiva
ui-stage-fields = Campi della diapositiva
ui-stage-edit-text = Modifica il testo
ui-stage-hint-plain = Invio o Tab per passare al successivo · Esc per annullare
ui-stage-hint-rich = Tab per passare al successivo · ⌘ Invio per confermare · «- » per un punto elenco · «# » per un titolo · ⌘B grassetto, ⌘I corsivo, ⌘K link
ui-field = { $kind ->
    [title] Titolo
    [subtitle] Sottotitolo
    [kicker] Occhiello
    [text] Testo
    [body] Corpo
    [author] Autore
    [date] Data
    [organization] Organizzazione
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Testo
    [card] Scheda
    [image] Immagine
    [shape] Forma
    [chart] Grafico
    [table] Tabella
    [stack] Pila
   *[other] { $kind }
}
ui-grid-cell = col. { $cols } · riga { $rows }
ui-ghost-zone = Zona

## Note della diapositiva

ui-notes = Strumenti della diapositiva
ui-stepper-less = { $label }: uno in meno
ui-stepper-more = { $label }: uno in più
ui-list-item = elemento
ui-list-add = Aggiungi { $item }
ui-list-remove = Rimuovi { $item }
ui-list-move = Sposta { $item }
ui-list-full = L'elenco è pieno ({ $max })
ui-list-data-header = Dati dell'elenco
ui-list-data-shared = Condivisi da { $count ->
    [one] { $count } vista
   *[other] { $count } viste
}
ui-list-data-bind = Dati
ui-list-data-read-only = Da una query: sola lettura
ui-list-cell-refused = Questo valore non è adatto a questo campo, quindi la slide qui non mostra nulla. Modificalo per correggerlo.
ui-list-cell-refused-query = Questo valore non è adatto a questo campo, quindi la slide qui non mostra nulla. Lo decide la query.
ui-list-cell-refused-unread = Questo valore non è adatto a questo campo ed è troppo lungo per mostrarlo qui.
ui-list-cell-refused-empty = (valore rifiutato)
ui-list-cell-refused-asset = Questo file non è adatto a questo campo, quindi la slide qui non mostra nulla.
ui-list-cells-refused-more = { $count ->
    [one] Ancora { $count } cella non è adatta
   *[other] Ancora { $count } celle non sono adatte
}
ui-undo-list-move = Sposta { $item }
ui-agent-color-other = Altro colore
ui-agent-thread = Agente
ui-agent-new-conversation = Nuova conversazione
ui-agent-undo-turn = Annulla questo turno
ui-agent-detach = Apri l'agente in una finestra separata
ui-agent-attach = Riporta l'agente nella finestra principale
ui-agent-window-empty = Nessun agente per questa scheda
ui-agent-kept-in-draft = Nessun posto dove scrivere: testo conservato nella bozza
ui-agent-panel-missing = Agente non pronto: testo conservato nella bozza
ui-agent-md-table = Tabella scorrevole
ui-draft = Bozza
ui-draft-send = Invia all'agente
ui-draft-send-title = Invia all'agente (⌘↩)
ui-draft-discard = Scarta
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Allegati
ui-draft-remove-image = Rimuovi questa immagine
ui-attachment-remove = Rimuovi { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } è vuoto.
ui-attach-too-large = { $name } supera il limite di { NUMBER($mb) } MB.
ui-attach-too-many-images = La bozza contiene già tutte le immagini possibili ({ $max }).
ui-attach-too-many-documents = La bozza contiene già tutti i documenti possibili ({ $max }).
ui-attach-not-ready = Gli allegati non sono ancora pronti: riprova tra un momento.
ui-attach-too-many-files = Troppi file alla volta: il limite è { $max }.
ui-image-drop-insecure = Questa pagina non può inserire immagini: aprila nell'app o da un indirizzo locale.
ui-image-drop-too-large = Insieme, queste immagini superano il limite di { NUMBER($mb) } MB.
ui-image-drop-no-room = Questa diapositiva non ha spazio per un'immagine.
ui-image-drop-not-image = Su una diapositiva si possono trascinare solo immagini PNG, JPEG, GIF e WebP.
ui-image-drop-shrunk = { $count ->
    [one] Un'immagine è stata ridotta per rientrare nel limite di dimensione.
   *[other] { $count } immagini sono state ridotte per rientrare nel limite di dimensione.
}
ui-image-drop-animated = { $name } è animata e supera il limite di { NUMBER($mb) } MB: ridurla ne manterrebbe solo il primo fotogramma.
ui-image-drop-unreadable = { $name } non può essere letto come immagine.
ui-attach-files = Allega file
ui-draft-send-needs-text = Dica cosa farne
ui-agent-state-idle = Agente
ui-agent-state-starting = L'agente si avvia…
ui-agent-state-working = L'agente sta lavorando…
ui-agent-dock = In corso
ui-agent-jump = ↓ Turno corrente
ui-agent-tool-input = Argomenti
ui-agent-tool-output = Risultato
ui-agent-sheet = Domanda dell'agente
ui-agent-sheet-keys = 1–4 scegli · Invio conferma · E ritocca · Esc annulla
ui-agent-variants = Varianti
ui-agent-drawer-keys = Clic o 1–4 · Esc chiude
ui-agent-confirm = Conferma dell'agente

## Dettatura

ui-dictation = Dettatura
ui-dictation-start = Detta
ui-dictation-start-title = Detta (⌘D)
ui-dictation-type = Scrivi all'agente
ui-dictation-type-title = Scrivi all'agente (⌘K)
ui-dictation-agent-stop = Ferma l'agente (⌘⇧D o Esc)
ui-dictation-agent-working = L'agente sta lavorando…
ui-dictation-agent-working-hint = ⌘⇧D o Esc lo ferma
ui-dictation-finish = Termina la dettatura
ui-dictation-finish-title = Termina (⌘D)
ui-dictation-finish-send-title = Termina e invia (⌘D)
ui-dictation-cancel = Annulla
ui-dictation-preparing = Preparazione della dettatura…
ui-dictation-heard-nothing = Non si è sentito nulla: parla un po’ più vicino al microfono
ui-dictation-to-cursor = al cursore
ui-dictation-to-draft = nella bozza
ui-dictation-downloading = Download del modello { $name }
ui-dictation-download-progress = { $percent }% · { $received } di { $total } · una sola volta
ui-dictation-listening = In ascolto · { $time }
ui-dictation-transcribing = Trascrizione dell’ultima frase…
ui-dictation-stop-in = Arresto tra { $duration }
ui-dictation-speak = Parla, il testo compare qui…
ui-dictation-auto-stop = si ferma dopo { $duration } di silenzio
ui-dictation-to-download = { $size } da scaricare
ui-dictation-settings = Impostazioni
ui-dictation-language-auto = Rilevamento automatico
ui-dictation-model-unavailable = Lingua non supportata
ui-dictation-api-key-missing = { $var } non è impostata
ui-hands-free-on = Ascolto a mani libere attivo
ui-hands-free-pause = Metti in pausa o riprendi l'ascolto a mani libere (⌘D)
ui-hands-free-paused = Mani libere in pausa
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } s
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## Selettore di modelli

ui-picker-new-slide = Nuova diapositiva
ui-picker-set-mine = { $name } · miei
ui-picker-set-received = { $name } · ricevuti
ui-picker-keys = ← → per sfogliare · Invio per aggiungere · Esc per chiudere
ui-picker-close = Chiudi
ui-picker-list = Layout
ui-widget-picker-filter = Filtra per nome, etichetta o descrizione
ui-widget-picker-empty = Nessun widget corrisponde a «{ $query }».
ui-widget-picker-list = Widget
ui-widget-picker-keys = Frecce per scorrere · Invio per aggiungere · Esc per chiudere

## Grafico

ui-chart-panel = Grafico
ui-chart-kinds = Tipo di grafico
ui-chart-kind = { $kind ->
    [line] Linee
    [pie] Torta
    [scatter] Dispersione
    [radar] Radar
    [waterfall] Cascata
   *[bar] Barre
}
ui-chart-no-data = Questo grafico non ha una tabella di dati.
ui-chart-options = Opzioni del grafico
ui-chart-stack = In pila
ui-chart-waterfall-hint = Spunta Totale per una barra di totale.
ui-chart-waterfall-hint-colors = Scegli il colore di una barra a fine riga.
ui-chart-colors = Colori delle serie
ui-chart-color-of = Colore di { $name }
ui-chart-color-auto = Automatico
ui-chart-color-pick = Colore { $n }
ui-chart-row-color-header = Colore della barra
ui-chart-row-color-of = Colore della barra della riga { $row }
ui-chart-column-name = Nome della colonna { $col }
ui-chart-remove-column = Elimina la colonna
ui-chart-cell = Riga { $row }, colonna { $col }
ui-chart-remove-row = Elimina la riga
ui-chart-add-row = Riga
ui-chart-add-column = Colonna
ui-chart-series = Serie { $n }

## Tabella

ui-table-panel = Tabella
ui-table-options = Opzioni della tabella
ui-table-header-row = Riga di intestazione
ui-table-header-column = Prima colonna come intestazione
ui-table-striped = Righe alternate
ui-table-alignment = Allineamento delle colonne
ui-table-align-of = Allineamento di { $name }
ui-table-align = { $align ->
    [start] Inizio
    [center] Centro
    [end] Fine
   *[auto] Automatico
}
ui-table-column = Colonna { $n }
ui-table-no-data = Questa tabella non ha dati.
ui-show-as = Mostra come
ui-show-as-table = Mostra come tabella
ui-show-as-chart = Mostra come grafico

## File

ui-file-open-prompt = Percorso del file da aprire (.oku-slides.pdf, .json o .pptx)
ui-file-filter-presentations = Presentazioni
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Salva con nome (percorso completo)

## Schede

ui-tabs = Presentazioni aperte
ui-tab-new = Nuova scheda
ui-tab-close = Chiudi scheda
ui-tab-unsaved = Modifiche non salvate
ui-tab-kind-pack = { $title }, pacchetto{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, tema{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Tema
ui-preview-theme = Tema di anteprima
ui-preview-label = Anteprima:
ui-preview-span = Spazio dell’anteprima
ui-preview-span-full = Larghezza intera
ui-preview-span-half = Metà
ui-preview-span-third = Terzo
ui-tab-move-new-window = Sposta in una nuova finestra
ui-tab-move-to = Sposta nella finestra { $n }
ui-tab-close-others = Chiudi le altre schede
ui-close-cancel = Annulla
ui-disk-replaced-question = { $file } è stato sostituito sul disco da un'altra presentazione.
ui-disk-replaced-overwrite = Sovrascrivi
ui-disk-replaced-save-as = Salva con nome…
ui-same-deck-question = { $file } è una versione della presentazione aperta nella scheda «{ $title }».
ui-same-deck-merge = Unisci in quella scheda
ui-same-deck-apart = Apri a parte
ui-history = Cronologia
ui-history-version = Versione del { $date }
ui-history-restore = Ripristina
ui-history-close = Chiudi la cronologia
ui-history-anonymous = Anonimo
ui-history-slider = Versioni della presentazione
ui-history-removed-since = eliminata da allora
ui-history-changed-since = modificata da allora
ui-history-added-since = diapositive aggiunte da allora: { $count }
ui-help = Guida
ui-help-caption = Diapositiva { $index } di { $count } · sola lettura
ui-slide-previous = Diapositiva precedente
ui-slide-next = Diapositiva successiva
ui-present = Presentazione
ui-present-slide = Slide { $index } di { $count }
ui-present-screen = Presenta a schermo intero
ui-help-close = Chiudi la guida
ui-help-search = Cerca nella guida
ui-help-search-placeholder = Cerca…
ui-help-search-empty = Nessun risultato
ui-help-search-count = { $count ->
    [one] 1 risultato
   *[other] { $count } risultati
}
ui-widgets-common = Comune
ui-widgets-new = Nuovo widget
ui-widgets-name = Nome del widget (minuscole, cifre e trattini)
ui-layouts-name = Nome del layout (minuscole, cifre e trattini)
ui-widgets-name-taken = Questo nome è già in uso
ui-widgets-name-letter = Il nome deve iniziare con una lettera
ui-widgets-empty = Questo pacchetto non ha ancora widget.
ui-layouts-new = Nuovo layout
ui-layouts-empty = Questo pacchetto non ha ancora layout.
ui-confirm-delete-ok = Elimina
ui-widgets-preview = Anteprima del widget
ui-widgets-no-preview = Nessuna anteprima
ui-widgets-field-bound = Collegato alla presentazione: qui in sola lettura
ui-widgets-source = Codice sorgente
ui-widgets-settings-tab = Parametri
ui-widgets-unsaved = Non salvato
ui-widgets-in-error = Widget con errori
ui-widgets-none-in-error = Nessun widget ha errori
ui-widgets-open = Apri il widget { $name }
ui-widgets-delete-named = Elimina { $name }
ui-widgets-confirm-delete = Eliminare il widget «{ $name }»?
ui-layouts-confirm-delete = Eliminare il layout «{ $name }»?
ui-pile-menu = Azioni per { $name }
ui-pile-menu-rename = Rinomina
ui-pile-menu-delete = Elimina
ui-pile-menu-duplicate = Duplica
ui-pack-pile-hint = Trascina per spostare · ⌥↑ ⌥↓ · Doppio clic o F2 per rinominare
ui-theme-name = Nome del tema
ui-theme-unsaved = Modifiche al tema non salvate
ui-widgets-removed-by-agent = L'agente ha eliminato il widget { $name }.
ui-layouts-removed-by-agent = L'agente ha eliminato il layout { $name }.

## Importa

ui-import-title = Importa una presentazione PowerPoint
ui-import-mode = Modalità di importazione
ui-import-hifi = Copia fedele
ui-import-hifi-note = Mantiene l'aspetto dell'originale, con un tema e layout creati per questa presentazione.
ui-import-retrofit = Usa i miei layout
ui-import-retrofit-note = Ricostruisce le diapositive con pacchetti di layout e un tema della libreria.
ui-import-layout-packs = Pacchetti di layout
ui-import-theme-default = Tema predefinito
ui-import-no-packs = Nessun pacchetto di layout nella libreria.
ui-import-tune = Rifinisci con l'agente
ui-import-tune-note = L'agente confronta ogni diapositiva con l'originale e corregge le differenze.
ui-import-tune-note-retrofit = L'agente confronta ogni diapositiva con l'originale e progetta widget per le forme che i tuoi layout non mostrano.
ui-import-tune-unavailable = Nessun agente utilizzabile: { $reason }
ui-import-submit = Importa
ui-import-busy = Importazione in corso…
ui-import-dismiss-waiting = Salta i file in attesa ({ $count })
ui-update-available = Oku Slides { $version } è disponibile.
ui-update-install = Installa e riavvia
ui-update-see-release = Vedi la versione
ui-update-later = Più tardi
ui-update-notice-close = Chiudi
ui-update-installing = Download dell'aggiornamento… { $percent }%
ui-update-downloading = Download dell'aggiornamento…
ui-update-up-to-date = Oku Slides è aggiornato.
ui-update-check = Verifica aggiornamenti…
ui-about = Informazioni su Oku Slides
ui-about-version = Versione { $version }
ui-about-changelog = Novità
ui-about-breaking = incompatibile
ui-about-close = Chiudi

ui-shortcut-theme = tema, temi, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Guide per gli agenti
ui-guides-edit = Come modificare
ui-guides-use = Come usare
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Integrata
ui-guides-origin-local = Tua
ui-guides-origin-received = Ricevuta
ui-guides-approve = Approva questa guida
ui-guides-awaiting = Non inviata all'agente finché non la approvi.
ui-guides-awaiting-mixed = Per approvarla, annulla le tue modifiche a queste guide, oppure riscrivi o svuota la guida ancora in attesa.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Questa presentazione porta pacchetti o temi
ui-received-intro = Controlla cosa contiene ciascuno. Niente entra nella tua libreria e nessuna guida arriva all'agente prima della tua conferma.
ui-received-offline = Pacchetti e temi non possono leggere i tuoi file né la rete.
ui-received-add = Aggiungi alla mia libreria
ui-received-approve = Approva le guide
ui-received-dismiss = OK
ui-received-later = Più tardi
ui-received-install = Verrà aggiunto alla tua libreria
ui-received-kind-widgets = Widget
ui-received-kind-layouts = Layout
ui-received-kind-theme = Tema
ui-received-relation-new-pack = Nuovo pacchetto
ui-received-relation-new-version = Nuova versione
ui-received-relation-held = Già nella tua libreria
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Spazio dei nomi: { $namespace }
ui-received-items = Contenuto: { $names }
ui-received-more = { $names } e altri { $count }
ui-received-requires = Richiede: { $names }
ui-received-tokens = Token: { $names }
ui-received-fonts = Font: { $names }
ui-received-profiles = { $count ->
    [one] { $count } profilo di layout
   *[other] { $count } profili di layout
  }
ui-received-code = Codice Typst: { NUMBER($kb) } KB
ui-trace-gone = Questo elemento non esiste più
ui-inspector = Ispettore
ui-inspector-data = Dati
ui-inspector-no-theme = Nessun tema
ui-inspector-offer = Proposto dall'agente
ui-data-pane = Dati
ui-data-pane-close = Chiudi i dati
ui-data-pane-resize = Ridimensiona i dati
ui-data-pane-maximize = Ingrandisci i dati
ui-data-pane-restore = Riduci i dati
ui-data-shared-by = Condivisi da { $count ->
    [one] { $count } vista
   *[other] { $count } viste
}
ui-data-tab = Dati
ui-data-add = Aggiungi dati
ui-data-rename = Rinomina
ui-data-remove = Rimuovi
ui-data-column-type = Tipo di colonna
ui-data-type-text = Testo
ui-data-type-number = Numero
ui-data-type-integer = Intero
ui-data-type-bool = Sì/no
ui-data-type-date = Data
ui-data-views = { $count ->
    [one] { $count } vista
   *[other] { $count } viste
}
ui-data-unused = Non usati
ui-data-size = Colonne: { $columns } · Righe: { $rows }
ui-data-page = Righe { $first }–{ $last } di { $total }
ui-data-previous = Righe precedenti
ui-data-next = Righe successive
ui-data-open = Apri i dati
ui-data-add-query = Aggiungi query
ui-data-kind-manual = Inseriti a mano
ui-data-kind-query = Query
ui-data-state-pending = Calcolo in corso…
ui-data-state-ready = Pronta
ui-data-state-failed = Non riuscita
ui-data-query-sql = Query SQL
ui-data-query-apply = Applica
ui-data-query-inputs = Legge:
ui-data-query-edit = Modifica la query
ui-data-tags-title = Etichette
ui-data-tags-add = Etichetta questa versione
ui-data-tags-name = Nome dell’etichetta
ui-data-tags-remove = Rimuovi l’etichetta «{ $name }»
ui-data-tags-previous = Letta da PREVIOUS
ui-data-tags-unreadable = Cronologia assente qui
ui-themes = Temi
ui-offer-open = Apri: { $title }
ui-offer-settings = Impostazioni proposte: { $title }
ui-knowledge-awaiting = { $count ->
    [one] Questa presentazione contiene { $count } file di conoscenza che non hai approvato
   *[other] Questa presentazione contiene { $count } file di conoscenza che non hai approvato
  }: l'agente non può leggerli.
ui-knowledge-review = Esamina…
ui-knowledge-over-limit = La base di conoscenza supera i suoi limiti ({ $limits }). Solo eliminare dei file la riporta sotto: chiedi all'agente di eliminarne alcuni.
ui-knowledge-limit-too-many-files = troppi file
ui-knowledge-limit-file-too-large = un file troppo grande
ui-knowledge-limit-total-too-large = dimensione totale troppo grande
ui-knowledge-dialog-title = Conoscenza ricevuta
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = Mostra
ui-knowledge-hide = Nascondi
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } carattere nascosto è mostrato come ⟨U+…⟩.
   *[other] { $count } caratteri nascosti sono mostrati come ⟨U+…⟩.
  }
ui-knowledge-approve = Approva
ui-knowledge-too-large = Questo file è troppo grande per essere approvato: eliminalo.
ui-knowledge-more = { $count ->
    [one] Altro { $count } file non è elencato.
   *[other] Altri { $count } file non sono elencati.
  }
ui-knowledge-close = Chiudi
ui-knowledge-link-broken = Questo file non è nella base di conoscenza.
ui-knowledge-tree-label = File di conoscenza
ui-knowledge-empty = Questa presentazione non ha ancora conoscenza.
ui-knowledge-awaiting-badge = In attesa di approvazione
ui-knowledge-file-gone = { $path } è stato rimosso dalla base di conoscenza.
ui-knowledge-trace-gone = Questo file non è più nella base di conoscenza
ui-knowledge-truncated = Il resto di questo file ({ NUMBER($kb) } KB) non è mostrato.
ui-knowledge-in-history = La base di conoscenza non è disponibile durante la consultazione della cronologia.
ui-knowledge-header-invalid = Il frontmatter di questo file non è leggibile: viene mostrato il testo grezzo.
ui-markdown-failed = Questo testo non può essere mostrato.
ui-markdown-link-blocked = Questo link non può essere aperto da qui.
ui-knowledge-close-file = Chiudi il file
ui-knowledge-open-files = File aperti
ui-knowledge-header-type = Tipo
ui-knowledge-header-status = Stato
ui-knowledge-header-tags = Etichette
ui-knowledge-header-generated = Generato
ui-knowledge-header-verified = Verificato
ui-knowledge-header-stale = Non aggiornato
ui-knowledge-header-sources = Fonti
ui-knowledge-tab-title = { $name } — Conoscenza
ui-data-canvas-tab-title = { $name } — Dati
ui-knowledge-open = Base di conoscenza
ui-knowledge-open-failed = Impossibile mostrare la base di conoscenza.
ui-tab-open-data-canvas = Tela dei dati
ui-data-canvas-in-history = La presentazione mostra la cronologia: la tela dei dati torna quando la si chiude.
ui-data-canvas-graph-failed = Impossibile leggere il grafo dei dati.
ui-data-canvas-reveal-failed = Impossibile mostrare la diapositiva.
ui-data-canvas-previous = versione precedente
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Grafo dei dati
ui-data-canvas-aria-node = Premi Invio o Spazio per selezionare un nodo.
ui-data-canvas-aria-edge = Premi Invio o Spazio per selezionare un collegamento.
ui-data-canvas-controls = Controlli della tela
ui-data-canvas-zoom-in = Ingrandisci
ui-data-canvas-zoom-out = Riduci
ui-data-canvas-fit = Adatta alla vista
ui-data-canvas-minimap = Mappa d'insieme
ui-data-canvas-derive = Nuovi dati derivati
ui-data-canvas-derive-more = Selezionati anche: { $count }
ui-data-canvas-expand = Mostra sempre la griglia
ui-data-canvas-columns = Colonne
ui-data-picker-title = Quali dati?
ui-data-picker-keys = ↑ ↓ per scorrere · Invio per scegliere · Esc per annullare
ui-data-picker-list = I dati della presentazione
ui-data-picker-new = Nuovi dati
ui-data-picker-failed = Impossibile leggere i dati della presentazione.
ui-data-picker-old-chart = Il pacchetto Base di questa presentazione è precedente ai dati: aggiornalo in Pacchetti della presentazione per scegliere i dati di questo grafico.
