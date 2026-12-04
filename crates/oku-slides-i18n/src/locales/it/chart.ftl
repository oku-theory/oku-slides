chart-invalid-option = opzioni non valide: { $reason }
chart-patch-dataset = una patch di opzioni non può modificare `dataset`: usa edit_data
chart-patch-object = la patch deve essere un oggetto JSON
chart-render = impossibile disegnare il grafico
chart-ids-length = dataset.ids richiede un id per riga e dataset.columns uno per colonna
chart-ids-duplicate = un id di riga o di colonna è ripetuto
chart-ids-invalid = un id di riga o di colonna ha da 1 a 64 lettere, cifre, - o _
chart-no-series = serve almeno una serie
chart-unknown-column = la colonna «{ $name }» non è nel dataset (colonne: { $columns })
chart-column-out-of-range = la colonna { $index } è fuori dal dataset ({ $count } colonne)
chart-no-default-column = nessuna colonna { $index } nel dataset: specifica `encode`
chart-category-data = senza dataset, l’asse delle categorie richiede `data`
chart-mixed-series = una serie { $kind } non può essere combinata con barre o linee
chart-horizontal-lines = le linee non sono supportate in orizzontale
chart-series-numbers = serie { $index }: i dati devono essere numeri
chart-series-empty = la serie { $index } non ha dati
chart-single-series = un grafico { $kind } ha esattamente una serie
chart-pie-item = pie: ogni elemento dei dati deve essere {"{"} name, value {"}"}
chart-pie-empty = grafico a torta senza dati
chart-scatter-mixed = un grafico a dispersione non può essere combinato con altri tipi
chart-scatter-point = serie { $index }: ogni punto deve essere [x, y]
chart-radar-indicators = radar senza dataset: `radar.indicator` è obbligatorio
chart-radar-item = radar: ogni elemento dei dati deve essere {"{"} name, value: [..] {"}"}
chart-radar-empty = radar senza dati
chart-radar-values = radar: «{ $name }» ha { $values } valori per { $axes } assi
chart-default-series = Serie { $n }
chart-default-category = Categoria
chart-default-value = Valore
chart-default-name = Nome
chart-default-axis = Asse
chart-default-total = Totale
chart-default-x = { $name } (x)
chart-patch-inline-data = con un dataset, i dati devono restare nel dataset: modificali con edit_data
chart-bad-color = colore non valido: { $color } (atteso #rgb o #rrggbb)
chart-waterfall-dataset = un grafico a cascata legge i dati solo da dataset
chart-waterfall-colors-only = i colori waterfall valgono solo per un grafico a cascata
chart-bad-row-id = identificatore di riga non valido in waterfall.rowColors
chart-too-many-row-colors = troppi colori di riga (al massimo { $max })
chart-no-dataset = il grafico non ha una tabella di dati (dataset)
chart-table-empty = la tabella deve avere almeno una riga e una colonna
chart-table-ragged = tutte le righe della tabella devono avere lo stesso numero di celle
chart-table-too-large = una tabella ha al massimo { $rows } righe e { $columns } colonne
chart-table-cell-too-long = una cella della tabella contiene al massimo { $max } caratteri
chart-table-not-finite = i numeri della tabella devono essere finiti
chart-table-chart-option = chart deve essere un oggetto di opzioni del grafico
chart-table-chart-columns = chart-columns deve elencare identificatori di colonna validi e distinti (da 1 a 64 lettere, cifre, - o _)
chart-table-geometry = column-widths e row-heights danno un peso finito e positivo per colonna o riga
chart-axis-interval = l’intervallo (interval) di un asse deve essere un numero maggiore di 0
chart-axis-bounds = il massimo (max) di un asse deve essere maggiore del suo minimo (min)
chart-bar-gap = barCategoryGap va solo su una serie di barre: una percentuale da 0% a meno di 100%, o una lunghezza in punti pari o superiore a 0
chart-ref-and-inline = un'opzione non può avere un riferimento ai dati e dati in linea: tienine uno solo
chart-ref-null = `data` non può essere null: rimuovi invece la chiave
chart-columns-invalid = `columns` richiede `data` ed elenca da 1 a 64 identificatori di colonna validi e distinti
chart-axis-name-value-only = il nome di un asse va solo sull’asse dei valori, quello che mostra i numeri: indicarvi l’unità
chart-row-colors-bars-only = rowColors va solo su una serie a barre
chart-bad-series-row-id = { $count ->
    [0] nessuna riga «{ $id }» per rowColors di una serie: questo grafico non ha ancora identificatori di riga; sono generati quando i suoi dati entrano nel deck, leggili con data_read
   *[other] rowColors di una serie nomina «{ $id }», che non è una riga del grafico; i suoi identificatori di riga: { $ids }
}
chart-row-ids-next = { $list }, { $id }
chart-row-ids-more = { $rest ->
    [one] { $list } e { $rest } altro
   *[other] { $list } e altri { $rest }
}
chart-malformed-series-row-id = una chiave di rowColors di una serie non è un identificatore di riga (da 1 a 64 lettere, cifre, - o _): leggi gli identificatori con data_read
chart-axis-interval-fine = un intervallo d’asse inferiore a 1 non può graduare da 1000 in poi: usare un intervallo maggiore, o cambiare la scala dei valori e indicare l’unità
chart-axis-name-no-axis = questo tipo di grafico non ha assi: non può avere un nome d’asse
