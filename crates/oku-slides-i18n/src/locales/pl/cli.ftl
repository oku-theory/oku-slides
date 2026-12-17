cli-reading = odczyt { $path }
cli-invalid-deck = nieprawidłowa prezentacja: { $path }
cli-deck-valid = prawidłowa prezentacja: slajdy: { $slides }
cli-deck-issue = problem { $code }: { $issue }
cli-rendered = strony: { $pages } → { $out } (kompilacja { $compile }, SVG { $svg })
cli-asset-added = zasób { $path } → { $id }
cli-saved = { $path }: strony: { $pages }, PDF { $pdf } KB, źródła { $sources } KB
cli-opened = { $path }: slajdy: { $slides }, zasoby: { $assets }, czcionki: { $fonts }
cli-extracted = wyodrębniono do { $dir }
cli-knowledge-extracted = wiedza: { $files } plików, { $images } obrazów w { $dir }
cli-stripped = { $path }: kopia bez źródeł
cli-pdf-modified = plik PDF został zmieniony innym narzędziem po zapisaniu w Oku Slides
cli-tag-bases-unsaved = { $path }: zapisano bez danych oznaczonych wersji { $tags }: odczyt przy tych znacznikach nie powiedzie się w tym pliku
cli-iterations = --iterations musi być > 0
cli-no-block = prezentacja nie ma bloku do edycji
cli-blob-missing = nie znaleziono bloba źródeł
cli-roundtrip-mismatch = ponownie odczytana prezentacja różni się od zapisanej
cli-bench-world = budowanie środowiska (czcionki)  { $time }
cli-bench-first = pierwsza kompilacja              { $time }  (strony: { $pages })
cli-bench-same = rekompilacja bez zmian          { $time }
cli-bench-edited-text = Edytowany tekst { $n }
cli-bench-edit = rekompilacja po set_text        { $time }
cli-bench-svg = SVG każdego slajdu              { $time }  ({ $each } na slajd)
cli-bench-pdf = eksport PDF                     { $time }  ({ $size } KB)
cli-bench-embed = osadzanie bloba źródeł          { $time }
cli-bench-extract = ponowny odczyt bloba            { $time }
cli-bench-roundtrip = pełny obieg prezentacji         identyczna
cli-bench-history = krok historii                    { $mean } ms średnio, p50 { $p50 } ms
cli-serving = Oku Slides (dev) pod adresem http://{ $host }:{ $port }
cli-serving-token = otwórz { $url } (token jest ważny do zatrzymania serwera)
cli-models-dir = modele dyktowania: { $dir }
cli-stopped = serwer zatrzymany
cli-not-found = nie znaleziono
cli-bad-request = nieprawidłowe żądanie: { $reason }
cli-sse-full = zbyt wiele otwartych strumieni zdarzeń
cli-forbidden = żądanie odrzucone: nie pochodzi z lokalnego interfejsu
cli-unauthorized = żądanie odrzucone: brak tokenu dostępu lub jest błędny
cli-exposed = nasłuchiwanie na { $host }: serwer jest dostępny z sieci; obsługiwani są tylko klienci, którzy przedstawią token tego uruchomienia. Zostaw [serve] host na 127.0.0.1, jeśli nie potrzebujesz sieci
cli-imported = { $path }: { $slides ->
       [one] { $slides } slajd
       [few] { $slides } slajdy
       [many] { $slides } slajdów
      *[other] { $slides } slajdu
    }, { $pages ->
       [one] { $pages } strona
       [few] { $pages } strony
       [many] { $pages } stron
      *[other] { $pages } strony
    }, { $losses ->
       [one] { $losses } strata
       [few] { $losses } straty
       [many] { $losses } strat
      *[other] { $losses } straty
    }, { $requests ->
       [one] { $requests } prośba o widżet
       [few] { $requests } prośby o widżet
       [many] { $requests } próśb o widżet
      *[other] { $requests } prośby o widżet
    }
cli-import-write-failed = nie udało się zapisać zaimportowanej prezentacji { $path }
cli-import-hifi-no-target = --pack i --theme dotyczą tylko trybu retrofit: import o wysokiej wierności (--mode hifi) tworzy własny pakiet i motyw
cli-import-reference-hifi-only = --reference należy do trybu hifi: import retrofit nie jest porównywany z renderowaniem referencyjnym
cli-import-scored = Różnica wizualna względem { $witness }: średnio { $mean }, { $above ->
    [0] żaden slajd
    [one] { $above } slajd
    [few] { $above } slajdy
   *[other] { $above } slajdów
} powyżej { $threshold }
cli-import-unscored = { $reason }

cli-about = Renderowanie i zapisywanie prezentacji Oku Slides
cli-arg-fonts = Dodatkowy folder czcionek (TTF/OTF); domyślnie: paths.fonts w ustawieniach
cli-cmd-check = Sprawdź prezentację i jej bazę wiedzy
cli-arg-deck = Prezentacja (JSON lub .oku-slides.pdf)
cli-cmd-render = Renderuj każdy slajd do SVG, z ramkami elementów
cli-arg-input = Plik deck.json lub .oku-slides.pdf
cli-arg-out = Folder wyjściowy
cli-arg-theme = Zastąp motyw prezentacji: wbudowany lub z biblioteki, wskazany przestrzenią nazw, identyfikatorem lub nazwą
cli-cmd-save = Zapisz prezentację jako .oku-slides.pdf (PDF + blob źródeł)
cli-arg-output = Plik do zapisania
cli-arg-assets = Folder zasobów: każdy plik staje się zasobem sha256:…
cli-arg-embed-fonts = Osadź w źródłach także czcionki z --fonts
cli-cmd-open = Otwórz ponownie plik .oku-slides.pdf: wyodrębnij prezentację, jej zasoby i bazę wiedzy
cli-arg-extract = Folder, do którego zostaną zapisane deck.json, assets/, fonts/ i baza wiedzy (knowledge/); istniejące pliki są nadpisywane, żadne nie są usuwane
cli-cmd-strip = Skopiuj plik .oku-slides.pdf bez bloba źródeł
cli-cmd-bench = Zmierz czasy kompilacji i eksportu
cli-arg-iterations = Liczba pomiarów na krok
cli-cmd-schema = Wypisz schemat JSON operacji
cli-cmd-serve = Serwer deweloperski: interfejs w przeglądarce, bez Tauri
cli-arg-serve-input = Prezentacja do otwarcia (.oku-slides.pdf lub .json)
cli-arg-port = Port; domyślnie: serve.port w ustawieniach
cli-arg-ui = Folder zbudowanego interfejsu (ui/dist)
cli-cmd-usage = Sumuje użycie agenta zapisane w prezentacjach
cli-arg-usage-decks = Prezentacje (.oku-slides.pdf lub JSON); tura obecna w kilku liczy się raz
cli-arg-usage-by = Grupuje wiersze według dnia, miesiąca, modelu, agenta, karty lub prezentacji (dni UTC)
cli-arg-usage-since = Pierwszy uwzględniony dzień UTC (RRRR-MM-DD)
cli-arg-usage-until = Ostatni uwzględniony dzień UTC (RRRR-MM-DD)
cli-arg-usage-json = Wyświetla raport jako JSON
cli-cmd-import = Zaimportuj prezentację PowerPoint (.pptx) jako .oku-slides.pdf
cli-arg-pptx = Prezentacja PowerPoint (.pptx)
cli-arg-mode = retrofit: treść na istniejącym pakiecie i motywie; hifi: wierna kopia, na pakiecie i motywie wygenerowanych dla niej
cli-arg-pack = Pakiet układów dla retrofit (przestrzeń nazw, identyfikator lub folder); można powtarzać, domyślnie essentiel
cli-arg-import-theme = Motyw docelowy: wbudowany lub z biblioteki, wskazany przestrzenią nazw, identyfikatorem lub nazwą; domyślnie: motyw domyślny
cli-arg-report = Zapisz też raport importu (JSON): straty, zamienniki, pokrycie
cli-arg-no-system-fonts = W trybie hifi nie szukaj czcionek prezentacji wśród czcionek systemowych
cli-arg-reference = W trybie hifi porównać każdy slajd z renderowaniem referencyjnym prezentacji: auto (domyślnie: [import] witness, w przeciwnym razie office2pdf), office2pdf, soffice (LibreOffice) lub nie (none)

cli-cmd-replay = Odtwarza polecenia scenariusza z agentem, krok po kroku
cli-cmd-replay-run = Odtwarza kroki scenariusza z jednym agentem: obrazy slajdów, punkt kontrolny, odpowiedzi i koszt każdego kroku
cli-arg-replay-scenario = Plik scenariusza (scenario.toml)
cli-arg-replay-agent = Ustawienie wstępne agenta z ustawień, z opcjonalnym modelem (ustawienie:model); dwa połączone znakiem + (proste+złożone) uruchamiają router tur; domyślnie: cele z ustawień
cli-arg-replay-steps = Kroki do odtworzenia: 23..60, 23 lub 23..
cli-arg-replay-from = Odtwarza od tego kroku do końca, wznawiając od punktu kontrolnego z --base
cli-arg-replay-base = Folder agenta wcześniejszego przebiegu, od którego punktu kontrolnego wznawia się odtwarzanie
cli-arg-replay-variant = Folder, którego instructions/ i packs/ są instalowane na czas przebiegu
cli-arg-replay-keep-pins = Zachowaj pakiety i motywy przypięte przez talię startową lub punkt wznowienia, zamiast przenosić je przed pierwszym krokiem do bieżącej wersji biblioteki
cli-arg-replay-fulfilment-judge = Sędzia realizacji prośby w uruchomieniu, jako preset lub preset:model; jego preset musi deklarować confine; wyłączony, jeśli nie podano, nigdy nie brany z ustawień aplikacji
cli-arg-replay-out = Folder przebiegów; domyślnie: runs/ obok scenariusza
cli-arg-replay-step-timeout = Czas na każdy krok, w milisekundach
cli-cmd-replay-judge = Ponownie ocenić folder przebiegu, na miejscu, według kryteriów
cli-arg-replay-run-dir = Folder agenta przebiegu do oceny
cli-arg-replay-judge-final-only = Oceń tylko końcową prezentację; dawne oceny kroków zostaną usunięte
cli-arg-replay-judge = Polecenie oceniającego, dzielone jak wiersz powłoki, ale nigdy nie uruchamiane przez powłokę; domyślnie: claude -p
cli-arg-replay-judge-model = Model domyślnego polecenia oceniającego
cli-arg-replay-judge-samples = Wywołania oceniającego na przebieg oceny, uśrednione (co najmniej 1)
cli-arg-replay-final-judge-samples = Wywołania oceniającego dla końcowej prezentacji, uśrednione (domyślnie: --judge-samples)
cli-arg-replay-judge-timeout = Czas dla oceniającego na każdy krok, w sekundach
cli-arg-replay-final-judge-timeout = Czas dla oceniającego na końcową prezentację, w sekundach
cli-arg-replay-no-judge = Nie oceniać przebiegu
cli-replay-step = Krok { $step } ukończony w { $seconds } s, zmienione slajdy: { $changed }
cli-replay-packs-updated = Aktualizacje pakietów i motywów przyjęte na starcie, przeniesione przypięcia: { $count }
cli-replay-model-not-used = { $used ->
    [none] Agent nie oferuje wyboru modelu: model { $asked } nie został użyty.
   *[other] Agent działał na modelu { $used }, a nie { $asked }: podaj identyfikator modelu, który agent oferuje.
}
cli-replay-done = Przebieg zapisany w { $dir }. Kroki: { $steps }, znany koszt: { $cost } USD, kroki o nieznanym koszcie: { $unknown }, oznaczone odpowiedzi: { $flagged }
cli-replay-judge-step = Krok { $step } oceniony: { $headline }/5
cli-replay-judge-step-unjudged = Krok { $step } nieoceniony: { $reason }
cli-replay-judge-final = Końcowa prezentacja oceniona: { $headline }/5
cli-replay-judge-final-unjudged = Końcowa prezentacja nieoceniona: { $reason }
cli-replay-judged = Przebieg { $dir } oceniony ponownie. Znany koszt: { $cost } USD, oceny o nieznanym koszcie: { $unknown }
cli-replay-no-manifest = brak manifest.json w folderze pakietu
cli-replay-stack-closed = agent przestał wysyłać zdarzenia przed końcem tury
cli-replay-no-tab = obszar roboczy odtwarzania nie ma karty
cli-replay-error-read = Nie można odczytać { $path }: { $message }
cli-replay-error-toml = { $path } nie jest prawidłowym scenariuszem: { $message }
cli-replay-error-missing-file = Nie znaleziono pliku { $path } z kroku { $step }
cli-replay-error-path-outside-scenario = Ścieżka { $path } z kroku { $step } wychodzi poza folder scenariusza
cli-replay-error-unsorted-steps = Krok { $step } jest w złej kolejności: numery kroków muszą rosnąć
cli-replay-error-empty-scenario = Scenariusz { $path } nie ma kroków
cli-replay-error-bad-range = Nieprawidłowy zakres kroków „{ $text }”: oczekiwano 23..60, 23 lub 23..
cli-replay-error-bad-weights = Nieprawidłowe wagi ocen: { $reason }
cli-replay-error-unanswered-ask = Żadna reguła ani wartość domyślna nie odpowiada na pytanie agenta „{ $question }”
cli-replay-error-choice-not-offered = Odpowiedź na „{ $question }” nie należy do jego opcji: { $labels }
cli-replay-error-rule-kind-mismatch = Reguła { $rule } dla „{ $question }” ustawia { $field }, czego pytanie typu { $ask } nie przyjmuje
cli-replay-error-bad-agent = Nieprawidłowy agent „{ $text }”: oczekiwano ustawienia, ustawienie:model lub dwóch połączonych znakiem +
cli-replay-error-run-record-invalid = Nieprawidłowy zapis przebiegu { $path }: { $message }
cli-replay-error-write = Nie można zapisać { $path }: { $message }
cli-replay-error-unknown-preset = Brak ustawienia wstępnego agenta „{ $preset }”; znane ustawienia: { $known }
cli-replay-error-pack-refused = Pakiet { $pack } odrzucony: { $diagnostics }
cli-replay-error-out-dir-tracked = Folder wyjściowy { $path } jest w repozytorium git i nie jest ignorowany: dodaj go do .gitignore lub wybierz inny folder
cli-replay-error-out-dir-check = Nie można ustalić, czy git śledzi folder wyjściowy { $path }: { $message }
cli-replay-error-missing-checkpoint = Nie można wznowić: brak punktu kontrolnego kroku { $step } ({ $path })
cli-replay-error-step-failed = Krok { $step } nie powiódł się: { $error }; run.json zachowuje wykonane kroki
cli-replay-error-theme-refused = Nie można zastosować motywu „{ $theme }”: { $message }
cli-replay-error-pack-update-refused = Talia startowa odrzuciła aktualizację pakietu lub motywu: { $message }
cli-replay-error-no-step-in-range = Brak kroku scenariusza w { $range }
cli-replay-error-run-exists = Folder przebiegu { $path } już istnieje
cli-replay-error-verdict-parse = Odpowiedź oceniającego nie jest prawidłowym werdyktem: { $message }
cli-replay-error-judge-error = Oceniający zawiódł: { $message }
cli-replay-error-judge-timeout = Oceniający nie odpowiedział w ciągu { $seconds } s
cli-replay-error-child-timeout = Polecenie nie zakończyło się w ciągu { $seconds } s
cli-replay-error-child-failed = Polecenie nie powiodło się ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = Polecenie zapisało więcej niż { $limit } bajtów
cli-replay-error-child-spawn = Nie można uruchomić { $program }: { $message }
cli-replay-error-bad-judge-command = Nieprawidłowe polecenie oceniającego „{ $text }”: { $message }
cli-replay-error-judge-not-found = Nie znaleziono programu oceniającego { $program }
cli-replay-error-scenario-mismatch = Przebieg { $run } nie jest przebiegiem scenariusza { $scenario }: { $reason }
cli-replay-error-duplicate-agent = Agent { $agent } podano dwa razy: każdy agent potrzebuje własnego folderu przebiegu
cli-replay-error-agents-failed = Agenci zakończeni błędem: { $agents }
cli-replay-error-router-unavailable = Router tur nie może działać: { $message }
cli-cmd-replay-compare = Porównaj przebiegi obok siebie na stronie HTML: oceny, różnice względem pierwszego przebiegu, koszt i obrazy slajdów
cli-arg-replay-compare-runs = Foldery agenta porównywanych przebiegów (co najmniej dwa); pierwszy jest punktem odniesienia dla różnic
cli-arg-replay-compare-out = Plik HTML do zapisania; domyślnie: compare.html obok folderu pierwszego przebiegu
cli-replay-compare-row = { $agent }: ocena ogólna { $headline } ({ $delta } względem pierwszego), średnia kroków { $steps }, koszt { $cost } USD, oceny o nieznanym koszcie: { $unknown }, oznaczone odpowiedzi: { $flagged }
cli-replay-compare-routes = { $agent }: prosty { $simple }/{ $routed }, { $fallbacks ->
    [one] awaryjne: { $fallbacks }
   *[other] awaryjne: { $fallbacks }
}
cli-replay-compare-cache = { $agent }: { $share } % wejścia odczytano z pamięci podręcznej promptu
cli-replay-compare-cache-unknown = { $agent }: udział odczytu z pamięci podręcznej nieznany (krok bez liczników pamięci podręcznej)
cli-replay-compared = Porównanie zapisane w { $path }
cli-replay-agent-failed = { $agent } zakończył się błędem: { $error }
cli-replay-error-compare-too-few = Do porównania potrzeba co najmniej dwóch przebiegów
cli-replay-error-compare-mismatch = Tych przebiegów nie można porównać: różnią się w polu { $field }
replay-report-started = rozpoczęty { $at }
replay-report-judge = sędzia { $model } · rubryka { $rubric }
replay-report-not-judged = nieoceniony
replay-report-resumed = Wznowiono od kroku { $step } z punktu kontrolnego { $checkpoint } przebiegu { $run }
replay-report-totals = Sumy
replay-report-cost = koszt { $cost } USD
replay-report-unknown-turns = { $unknown } ocen o nieznanym koszcie
replay-report-duration-flagged = czas { $seconds } s · oznaczone odpowiedzi: { $flagged }
replay-report-seconds = { $seconds } s
replay-report-cache = odczyt z pamięci podręcznej { $share } %
replay-report-fulfilment = { $agent }: sędzia realizacji, koszt { $cost } USD ({ $share } % kosztu agenta i sędziego, { $unknown } o nieznanym koszcie), znaleziono braki { $found }, nic { $nothing }, niepowodzenia { $failed }, nierozpoznane { $other }
replay-report-step = Krok { $id }
replay-report-skipped = pominięty
replay-report-manual-edit = ręczna edycja
replay-report-step-unknown = (krok spoza scenariusza)
replay-report-reference-text = Tekst odniesienia
replay-report-reference = Odniesienie
replay-report-substitutions = Podstawienia
replay-report-slides = Slajdy
replay-report-judge-title = Sędzia
replay-report-answers = Odpowiedzi
replay-report-warning = ostrzeżenie: { $text }
replay-report-stopped = zatrzymano: { $reason }
replay-report-error = błąd: { $text }
replay-report-deck = Prezentacja
replay-report-final-deck = Prezentacja końcowa
replay-report-verdict = ocena { $headline }/5 · rozrzut { $spread } · próbki { $samples }
replay-report-sample = Próbka { $n }
replay-report-slide-comment = slajd { $slide }: { $comment }
replay-report-unjudged = nieoceniony: { $reason }
replay-report-raw-output = Surowe dane wyjściowe sędziego
replay-report-layout-richness = bogactwo układów
replay-report-widget-craft = jakość widżetów
replay-report-hierarchy-polish = dopracowanie hierarchii
replay-report-defects = wady
replay-report-instruction-fidelity = zgodność z instrukcjami
replay-report-fact-fidelity = zgodność z faktami
replay-report-picture-unavailable = { $caption } (obraz niedostępny)
replay-report-flagged = oznaczona (domyślna)
replay-report-comparison = Porównanie
replay-report-comparison-title = Porównanie - { $scenario }
replay-report-vs-first = Oceny względem pierwszego przebiegu
replay-report-col-agent = agent
replay-report-col-headline = ocena
replay-report-col-steps-mean = średnia kroków
replay-report-col-cost = koszt (USD)
replay-report-col-duration = czas
replay-report-col-flagged = oznaczone odpowiedzi
replay-report-col-routes = trasy
replay-report-routes = prosty { $simple }/{ $routed }, { $fallbacks ->
    [one] awaryjne: { $fallbacks }
   *[other] awaryjne: { $fallbacks }
}
replay-report-col-lint = lint slajdów
replay-report-col-cache = odczyt z pamięci podręcznej
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] lint slajdów: brak uwag
   *[other] lint slajdów: { $counts }
}
replay-report-lint-blocking = { $errors } blokujące
replay-report-step-missing = kroku nie ma w tym przebiegu
replay-report-final-decks = Prezentacje końcowe
replay-report-cost-unknown = { $cost } (+{ $unknown } ocen o nieznanym koszcie)
replay-report-train-title = Trening
replay-report-train-best = najlepszy wariant { $path }
replay-report-train-curve = Wynik treningowy na iterację
replay-report-train-iterations = Iteracje
replay-report-train-col-train = { $agent } trening
replay-report-train-col-holdout = { $agent } kontrola
replay-report-train-col-kept = zachowany
replay-report-train-col-reason = powód
replay-report-train-col-rationale = uzasadnienie
replay-report-train-diff = Najlepszy wariant w porównaniu z wariantem startowym
replay-report-train-binary = Plik binarny, nie pokazano
replay-report-train-unchanged = Najlepszy wariant to wariant startowy
cli-replay-error-variant-layout = Wariant { $path } odrzucony: { $reason }
cli-replay-error-bad-train-config = Nieprawidłowa opcja treningu: { $reason }
cli-replay-error-baseline-failed = Odtworzenie bazowe nie dało żadnej oceny: { $reason }
cli-replay-error-train-not-resumable = Nie można wznowić treningu: { $reason ->
       [no-setup] plik train.json pochodzi sprzed --resume i nie zawiera konfiguracji
       [older-format] plik train.json zapisała starsza wersja, której wyników ta nie potrafi odczytać
       [scenario-differs] scenariusz różni się od scenariusza treningu
       [train-range-differs] zakres treningowy różni się od zapisanego
       [holdout-range-differs] zakres kontrolny różni się od zakresu treningu
       [start-variant-differs] wariant początkowy różni się od wariantu treningu
       [judge-differs] sędzia różni się od sędziego treningu
       [judge-samples-differ] liczba próbek sędziego różni się od liczby w treningu
       [final-judge-samples-differ] liczba próbek sędziego dla końcowej prezentacji różni się od liczby w treningu
       [rubric-differs] rubryka różni się od rubryki treningu
       [pins-frozen-in-training] trening zamroził swoje piny: wznów go z --keep-pins
       [pins-adopted-in-training] trening przyjął piny biblioteki: wznów go bez --keep-pins
       [train-base-differs] punkt kontrolny, od którego zaczyna się zakres treningowy, różni się od zapisanego
       [holdout-base-differs] punkt kontrolny, od którego zaczyna się zakres kontrolny, różni się od punktu treningu
       [agents-differ] agenci różnią się od agentów treningu
       [baseline-scores-missing] brakuje wyników bazowych treningu
       [scores-mismatch] wyniki treningu nie odpowiadają jego agentom
       [note-missing] brakuje notatki { $path }
      *[best-variant-changed] najlepszy wariant { $path } zmienił się, odkąd został zachowany
    }
cli-replay-error-unknown-cost = { $turns } tur lub wywołań ma nieznany koszt: podaj --allow-unknown-cost, aby kontynuować trening
cli-replay-error-optimizer-wrote-outside = Optymalizator zmienił { $path } poza swoim folderem wariantu: trening zatrzymany
cli-replay-error-optimizer-failed = Optymalizator zawiódł: { $message }
cli-replay-error-child-io = Nie można odczytać wyjścia { $program }: { $message }
cli-replay-error-guard-too-many-files = { $root } zawiera ponad { $limit } wpisów do pilnowania podczas treningu
cli-replay-error-judge-samples-too-few = Trening wymaga co najmniej 2 próbek sędziego dla końcowej prezentacji, nie { $samples }
cli-replay-error-base-step-failed = Krok { $step } przebiegu bazowego { $path } nie powiódł się: nie można od niego wznowić
cli-cmd-replay-train = Trenuj warianty instrukcji i pakietów: optymalizator je proponuje, odtworzenia i sędzia je oceniają
cli-arg-replay-train-base = Folder agenta wcześniejszego przebiegu, z którego punktów kontrolnych wznawiają oba zakresy
cli-arg-replay-train-train = Kroki, na których trenowane są warianty: 23..60, 23 lub 23..
cli-arg-replay-train-holdout = Kroki odłożone, by sprawdzić, że wariant się nie pogarsza
cli-arg-replay-train-iterations = Największa liczba iteracji po punkcie odniesienia
cli-arg-replay-train-max-cost = Limit kosztu w USD: po jego osiągnięciu żadna iteracja nie rusza
cli-arg-replay-train-out = Folder treningu; domyślnie: train/ obok scenariusza
cli-arg-replay-train-variant = Folder wariantu startowego (instructions/ i packs/); domyślnie: wbudowane instrukcje
cli-arg-replay-train-optimizer = Polecenie optymalizatora, dzielone jak wiersz powłoki, ale nigdy nie uruchamiane przez powłokę; domyślnie: claude -p
cli-arg-replay-train-optimizer-timeout = Czas dla optymalizatora na każdą propozycję, w sekundach
cli-arg-replay-train-final-judge-samples = Wywołania sędziego dla końcowej prezentacji każdego zakresu, uśrednione (co najmniej 2)
cli-arg-replay-train-allow-unknown-cost = Kontynuuj trening, gdy niektóre wywołania nie podają kosztu
cli-arg-replay-train-resume = Wznów trening z folderu wyjściowego, używając ponownie jego ukończonych i ocenionych przebiegów
cli-replay-train-done = Trening zapisano w { $dir }. Iteracje: { $iterations }, najlepszy wariant: { $best }, znany koszt: { $cost } USD, wywołania o nieznanym koszcie: { $unknown }
cli-replay-error-bad-optimizer-command = Nieprawidłowe polecenie optymalizatora „{ $text }”: { $message }
cli-replay-error-optimizer-not-found = Nie znaleziono programu optymalizatora { $program }
