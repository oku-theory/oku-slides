pdf-unreadable = Nieczytelny plik PDF
pdf-unsupported-version = Ten plik PDF został zapisany nowszą wersją Oku Slides
pdf-corrupted = Źródła w tym pliku PDF są uszkodzone
pdf-write = Nie udało się zapisać pliku PDF

render-compile = Nie udało się wyrenderować prezentacji
render-pdf = Eksport do PDF nie powiódł się
render-no-page = Ta strona nie istnieje
render-image = Nie udało się wygenerować obrazu slajdu

render-setup = Nie udało się uruchomić renderera
render-missing-image = brakujący obraz
diagnostic-error = błąd
diagnostic-warning = ostrzeżenie
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = wskazówka: { $hint }
diagnostic-unknown-color = motyw nie ma koloru „{ $name }”: jest rysowany jako ink-muted
diagnostic-recolor-failed = obrazu nie można przekolorować ({ $mode }): jest rysowany bez zmian
render-chart-failed = nie udało się narysować wykresu

registry-bad-pack-id = Nieprawidłowy identyfikator pakietu: { $id }
registry-base-pack-broken = Wbudowany pakiet jest uszkodzony ({ $file }); zainstaluj aplikację ponownie.
registry-duplicate-pack = Dwa pakiety prezentacji współdzielą { $pack }.
registry-compile = Nie udało się skompilować widżetów pakietu
registry-missing = Pakiet nie deklaruje swoich widżetów
render-timeout = Renderowanie trwało dłużej niż { $seconds } s i zostało przerwane
render-out-of-memory = Renderowanie wymagało więcej niż { $mib } MiB pamięci i zostało przerwane
render-worker-lost = Proces renderowania został zatrzymany: { $reason }
render-frame = Nieczytelny komunikat z procesu renderowania: { $reason }
render-page-too-large = Ten slajd jest za duży na podgląd (ponad { $mib } MiB, często z powodu bardzo dużego obrazu). Nadal można go wyeksportować do PDF lub PNG.
render-stale = Renderowanie zostało zastąpione; spróbuj ponownie
render-pack-disabled = Widżety pakietu „{ $pack }” są wyłączone w tej sesji
render-protocol = Proces renderowania pochodzi z innej wersji Oku Slides; uruchom aplikację ponownie
render-chart-ink = Ten ciemny motyw nie ma użytecznego koloru „{ $color }”, więc jego wykresy byłyby nieczytelne
render-remote = Proces renderowania nie mógł wykonać żądania: { $reason }
registry-schema-remote = Nieprawidłowy rejestr widżetów: { $message }
probe-not-probed = Jeszcze niesprawdzony: skończył się czas przeznaczony na widżety pakietu. Zostanie sprawdzony przy następnym renderowaniu.
probe-too-many-files = Pakiet ma więcej niż { $max } plików widżetów: ten nie jest wczytywany.
probe-too-large = Ponad { $max } KiB: nie wczytano.

import-unreadable = Nie można odczytać tej prezentacji
import-not-a-presentation = Ten plik nie jest prezentacją PowerPoint
import-protected = Ta prezentacja jest zaszyfrowana lub w starym formacie .ppt: najpierw zapisz ją jako .pptx
import-too-large = Ta prezentacja jest zbyt duża, aby ją zaimportować
import-output-too-large = Powstała prezentacja przekroczyłaby rozmiar dozwolony dla importu
import-no-profiles = Wybrane pakiety układów nie proponują żadnego profilu.
import-generated-registry = Układy wygenerowane dla tego importu są nieprawidłowe.
import-generated-pack = Nie można zapisać manifestu układów wygenerowanych dla tego importu.
import-plan-refused = Prezentacja zbudowana dla tego importu jest nieprawidłowa.
import-loss-list-levels = Poziomy listy spłaszczone do jednego
import-loss-merged-cells = Scalone komórki rozdzielone
import-loss-percent-stacked = Wykres skumulowany 100% pokazany jako skumulowany
import-loss-chart-format = Format liczb { $format } wykresu nie został zachowany
import-loss-run-style = { $effect ->
    [underline] Utracono podkreślenie
    [strike] Utracono przekreślenie
    [baseline] Utracono indeks górny lub dolny
    [caps] Utracono wielkie litery
    [font] Czcionkę fragmentu zastąpiono czcionką pola
    [tracking] Odstępy między literami fragmentu zastąpiono odstępami pola
    [weight] Zwykły fragment pogrubiony jak pole
    [slant] Prosty fragment pochylony jak pole
   *[highlight] Utracono wyróżnienie
}
import-loss-transform = Utracono obrót, odbicie lub przycięcie
import-loss-color-dropped = Kolor { $color } nie ma bliskiego koloru w motywie: użyto koloru motywu
import-loss-text-truncated = Tekst skrócony, aby zmieścić się w limitach
import-loss-table-truncated = Tabela skrócona, aby zmieścić się w limitach
import-loss-chart-truncated = Dane wykresu skrócone, aby zmieścić się w limitach
import-loss-opaque = { $reason ->
    [media] Nie zaimportowano wideo ani dźwięku (brak obrazu zastępczego)
    [ole] Nie zaimportowano osadzonego obiektu (brak obrazu zastępczego)
    [math] Nie zaimportowano równania (brak obrazu zastępczego)
    [smartart] Nie zaimportowano grafiki SmartArt (brak obrazu zastępczego)
   *[unknown] Nie zaimportowano nieobsługiwanego obiektu (brak obrazu zastępczego)
}
import-loss-smartart-layout = SmartArt bez rysunku: tekst ułożono w karty, układ diagramu został utracony
import-loss-unsupported-image = Nie zaimportowano obrazu w formacie { $format }
import-loss-hidden-slide = Ukryty slajd zaimportowany jako widoczny
import-loss-effects = Utracono cienie, odbicia i efekty 3D
import-loss-series-dropped = Wykres kołowy pokazuje jedną serię: zachowano { $kept }, pominięto { $dropped }
import-loss-repeated-decor = { $slides ->
   [one] Nagłówek lub stopka „{ $text }” powtórzone na { $slides } slajdzie pominięte: motyw rysuje własne
   [few] Nagłówek lub stopka „{ $text }” powtórzone na { $slides } slajdach pominięte: motyw rysuje własne
   [many] Nagłówek lub stopka „{ $text }” powtórzone na { $slides } slajdach pominięte: motyw rysuje własne
  *[other] Nagłówek lub stopka „{ $text }” powtórzone na { $slides } slajdu pominięte: motyw rysuje własne
}
import-loss-no-slot = Treść pominięta: wybrany układ nie ma na nią miejsca
import-loss-moved-to-notes = Tekst przeniesiony do notatek prelegenta: okładka nie ma na niego miejsca
import-loss-items-dropped = Zbyt wiele elementów na slajdzie: pominięte elementy: { $dropped }
import-loss-page-fitted = Strona źródłowa { $width } × { $height } pt nie ma proporcji 16:9: treść przeskalowana i wyśrodkowana
import-loss-paragraph-style = Wyrównanie, interlinię, odstęp między akapitami lub wcięcie dopasowano do pola
import-loss-shape-style = { $effect ->
    [gradient] Gradient pokazano jako jednolity kolor
    [picture] Obraz wypełnienia rozciągnięto do ramki kształtu
    [dash] Linię przerywaną pokazano jako ciągłą
    [arrow] Groty strzałek linii nie zostały narysowane
   *[geometry] Nieznany kształt pokazano jako prostokąt
}
import-loss-layout-dropped = Za dużo układów na jeden pakiet: „{ $layout }” nie ma widżetu; jego slajdy używają pustego widżetu i dostają jego dekorację jako elementy
import-loss-decor-truncated = Dekoracja przycięta, by zmieścić się w rozmiarze pliku pakietu: pominięte elementy: { $omitted }
import-loss-table-style = Styl tabeli przybliżony: jej własne tła komórek, obramowania, szerokości kolumn, wysokości wierszy lub rozmiary tekstu są tracone
import-loss-overflow = Element „{ $element }” wychodzi poza krawędź slajdu
import-loss-empty-data = Tabela lub wykres bez danych: nic nie wstawiono
import-reference-unavailable = Brak oceny wizualnej: { $cause ->
    [timeout] renderowanie referencyjne trwało zbyt długo
    [memory] renderowanie referencyjne zużyło zbyt dużo pamięci
    [pages] renderowanie referencyjne ma { $reference ->
        [one] { $reference } stronę
        [few] { $reference } strony
        [many] { $reference } stron
       *[other] { $reference } strony
    } na { $deck } w prezentacji
    [missing] nie znaleziono LibreOffice (soffice); podaj jego ścieżkę w import.soffice
    [refused] znaleziono LibreOffice, ale nie może tu działać; podaj jego plik binarny w import.soffice (…/LibreOffice.app/Contents/MacOS/soffice), nie skrypt
   *[failed] renderer referencyjny nie mógł odczytać prezentacji
}
import-region-suspect = Różnica pominięta, znany błąd renderera referencyjnego: { $limit ->
    [autofit] zmniejsza tekst dopasowany do pola, gdy PowerPoint nie zapisał skali
    [tracking] rysuje szerzej tekst z odstępami między znakami
    [chart] rysuje wykresy tylko w przybliżeniu
    [default_font] rysuje swoją czcionką zastępczą tekst, którego czcionkę podają tylko domyślne ustawienia prezentacji
    [no_substitute] nie ma zamiennika dla tej czcionki i rysuje ją inną
    [smart_art_style] rysuje tekst SmartArt we własnym stylu
   *[smart_art] rysuje tekst SmartArt zbyt mały
}
import-font-substituted = { $family } zastąpiona czcionką { $by } o zgodnych metrykach
import-font-missing = Nie znaleziono { $family }: tekst używa czcionki { $by }
import-font-restricted = { $family }: licencja zabrania osadzania niektórych jej odmian w prezentacji; tekst w tych stylach używa pozostałych odmian
import-font-restricted-substituted = Nie można osadzić { $family } w prezentacji (licencja): zastąpiona czcionką { $by } o zgodnych metrykach
import-font-restricted-missing = Nie można osadzić { $family } w prezentacji (licencja): tekst używa czcionki { $by }
import-font-too-large = { $family }: pliki zbyt duże, by osadzić je w prezentacji; tekst używa czcionki { $by }
import-font-missing-no-fallback = Nie znaleziono { $family } ani czcionki treści motywu: tekst jest renderowany domyślną czcionką silnika
import-font-too-large-no-fallback = { $family }: pliki zbyt duże, by osadzić je w prezentacji, a czcionka treści motywu też jest niedostępna: tekst jest renderowany domyślną czcionką silnika
import-font-restricted-no-fallback = Nie można osadzić { $family } w prezentacji (licencja), a czcionka treści motywu też jest niedostępna: tekst jest renderowany domyślną czcionką silnika
import-warning-effect-ignored = Nie zaimportowano efektu: { $detail }
import-warning-approximated = Odwzorowanie przybliżone: { $detail }
import-warning-unreadable-item = Pominięto nieczytelny element: { $detail }
import-warning-unreadable-part = Nieczytelna część: { $detail }
import-warning-missing-part = Brakująca część: { $detail }
import-warning-unsupported-chart = Nieobsługiwany wykres: { $detail }
import-warning-unsupported-image = Nieobsługiwany format obrazu: { $detail }
import-warning-oversized-image = Obraz zbyt duży do zaimportowania (liczba pikseli): { $detail }
import-warning-external-image = Obraz połączony spoza pliku, nie zaimportowano: { $detail }
import-warning-unsafe-svg = Obraz SVG oczyszczony z niebezpiecznej treści lub pominięty: { $detail }
import-warning-unknown-table-style = Nieznany styl tabeli: { $detail }
import-warning-unsafe-link = Odrzucono łącze: { $detail }
import-warning-nesting-too-deep = Zbyt głębokie zagnieżdżenie, obcięto: { $detail }
import-warning-font-embedded-unreadable = Nieczytelna osadzona czcionka: { $detail }
import-warning-truncated = Zbyt wiele ostrzeżeń: kolejne pominięto
render-chart-too-many-values = za dużo wartości do narysowania ({ $count }, najwyżej { $max })

lint-at-slide = slajd { $number } ({ $slide })
lint-at-element = slajd { $number } ({ $slide }), element { $element }
lint-underfilled = { $at }: treść wypełnia tylko { $fill }% obszaru treści; dodaj treść, powiększ ją lub wybierz luźniejszy układ
lint-empty-body = { $at }: { $kind ->
    [headings] treść zawiera tylko wiersze nagłówków, bez właściwej treści; napisz treść pod nimi albo usuń slajd
   *[empty] treść pod tytułem jest pusta; napisz treść zapowiadaną przez tytuł albo usuń slajd
}
lint-overflow = { $at }: { $side ->
    [page] wylewa się na kolejną stronę; skróć tekst lub podziel slajd
    [right] wychodzi { $pt } pt poza prawą krawędź; skróć go lub zwęź
   *[bottom] wychodzi { $pt } pt poza dolną krawędź; skróć tekst lub podziel slajd
}
lint-overlap = { $at }: jego tekst nachodzi na { $with } ({ $pct }% mniejszego); przesuń jeden z nich lub zmień rozmiar
lint-placeholder = { $at }: { $field } nadal zawiera tekst zastępczy „{ $text }”; wpisz właściwy tekst
lint-title-count = { $at }: tytuł zapowiada { $said }, ale żadna grupa treści nie ma tylu elementów (największa ma { $shown }); uzgodnij tytuł ze slajdem
lint-param-weights-count = { $at }: proporcja { $param } ma { $parts ->
    [one] { $parts } część
    [few] { $parts } części
    [many] { $parts } części
   *[other] { $parts } części
    } na { $columns ->
    [one] { $columns } kolumnę
    [few] { $columns } kolumny
    [many] { $columns } kolumn
   *[other] { $columns } kolumny
    }, więc kolumny są rysowane równe; wybierz proporcję o { $columns ->
    [one] { $columns } części
    [few] { $columns } częściach
    [many] { $columns } częściach
   *[other] { $columns } częściach
    } albo equal
lint-param-zero-total = { $at }: wartości { $param } sumują się do zera, więc element jest narysowany jako pusty; nadaj co najmniej jednemu segmentowi wartość większą od zera
lint-param-negative-value = { $at }: wartość { $param } jest mniejsza od zera, więc element jest narysowany jako pusty; użyj zera lub więcej
lint-param-missing-target = { $at }: tryb postępu nie ma { $param }, więc pasek jest narysowany jako pusty; podaj wartość, która go wypełnia
lint-param-target-not-positive = { $at }: jego { $param } nie jest większy od zera, więc pasek jest narysowany jako pusty; podaj cel większy od zera
lint-param-unknown-endpoint = { $at }: połączenie w { $param } prowadzi od „{ $from }” do „{ $to }”, ale jeden z tych kluczy nie należy do żadnego elementu, więc nie jest rysowane; użyj klucza istniejącego elementu
lint-param-self-link = { $at }: połączenie w { $param } prowadzi od „{ $key }” do niego samego, więc nie jest rysowane; połącz dwa różne elementy
lint-param-duplicate-link = { $at }: połączenie w { $param } od „{ $from }” do „{ $to }” występuje dwa razy, więc jest rysowane raz; usuń kopię
lint-param-cycle = { $at }: połączenie w { $param } od „{ $from }” do „{ $to }” zamyka pętlę, więc nie jest rysowane; poprowadź połączenia w jedną stronę
lint-param-duplicate-key = { $at }: kilka elementów w { $param } ma klucz „{ $key }”, więc rysowany jest tylko pierwszy; nadaj każdemu elementowi własny klucz
lint-param-missing-cells = { $at }: wiersz w { $param } ma { $found ->
    [one] { $found } wartość
    [few] { $found } wartości
    [many] { $found } wartości
   *[other] { $found } wartości
    } dla { $expected ->
    [one] { $expected } kolumny
    [few] { $expected } kolumn
    [many] { $expected } kolumn
   *[other] { $expected } kolumny
    }, więc brakujące są rysowane jako puste; dodaj brakujące wartości
lint-param-extra-cells = { $at }: wiersz w { $param } ma { $found ->
    [one] { $found } wartość
    [few] { $found } wartości
    [many] { $found } wartości
   *[other] { $found } wartości
    } dla { $expected ->
    [one] { $expected } kolumny
    [few] { $expected } kolumn
    [many] { $expected } kolumn
   *[other] { $expected } kolumny
    }, więc nadmiarowe nie są rysowane; usuń je
lint-param-several-recommended = { $at }: { $count ->
    [one] { $count } element w { $param } jest oznaczony jako polecany
    [few] { $count } elementy w { $param } są oznaczone jako polecane
    [many] { $count } elementów w { $param } jest oznaczonych jako polecane
   *[other] { $count } elementu w { $param } jest oznaczonego jako polecany
    }, więc wyróżniony jest tylko pierwszy; zostaw tylko jeden
lint-param-span-columns = { $at }: { $param } obejmuje { $span ->
    [one] { $span } kolumnę
    [few] { $span } kolumny
    [many] { $span } kolumn
   *[other] { $span } kolumny
    }, ale { $columns ->
    [one] jest tylko { $columns } kolumna
    [few] są tylko { $columns } kolumny
    [many] jest tylko { $columns } kolumn
   *[other] jest tylko { $columns } kolumny
    }, więc pierwsza komórka jest rysowana w pojedynczym rozmiarze; dodaj kolumny albo wybierz wartość obejmującą jedną kolumnę
lint-unchanged-slides = { $slides }: renderowanie się nie zmieniło, więc nic, co widzi użytkownik, się nie zmieniło; nie zgłaszaj tego jako wykonanego; sprawdź, czy układ lub widżet odczytuje to, co ustawiono (ramka w slocie przepływu, parametr ignorowany przez jego tryb)
lint-unchanged-deck = wygląd prezentacji się zmienił, ale renderowanie żadnego slajdu nie, więc nic, co widzi użytkownik, się nie zmieniło; nie zgłaszaj tego jako wykonanego; sprawdź, czy slajd odczytuje to, co ustawiono (token, którego nie używa żaden widżet, motyw już obowiązujący)
lint-unavailable = Zapis został wykonany, ale lint slajdów nie mógł się uruchomić ({ $reason }), więc nie zgłaszamy żadnych ustaleń: sprawdź prezentację przez deck_outline, zanim uznasz ją za czystą.
lint-reason-stale = ostatnie renderowanie prezentacji nie zakończyło się
lint-review-unavailable = Przegląd prezentacji nie mógł się uruchomić ({ $reason }), więc nic nie wiadomo o jej ostrzeżeniach: sprawdź prezentację przez deck_outline, zanim uznasz ją za czystą.
review-text-gone = Usunięto z prezentacji bez prośby: { $tokens }. Sprawdź, czy tak miało być.
review-text-gone-more = Usunięto z prezentacji bez prośby: { $tokens } oraz { $more } więcej. Sprawdź, czy tak miało być.
review-text-stale = „{ $old }” zmieniono na „{ $new }” na { $done }, ale stare sformułowanie nadal jest na { $left }. Zastosuj tam zmianę, jeśli prośba tego dotyczy.
review-list-more = { $list } i { $more } więcej
lint-count-2 = dwa, dwie, dwóch, dwóm, dwoma
lint-count-3 = trzy, trzech, trzem, trzema
lint-count-4 = cztery, czterech, czterem, czterema
lint-count-5 = pięć, pięciu
lint-count-6 = sześć, sześciu
lint-count-7 = siedem, siedmiu
lint-count-8 = osiem, ośmiu
lint-count-9 = dziewięć, dziewięciu
lint-count-10 = dziesięć, dziesięciu
lint-count-measures = lat, lata, rok, roku, miesięcy, miesiące, miesiąc, tygodni, tygodnie, tydzień, dni, dzień, godzin, godziny, minut, minuty, sekund, mln, milionów, miliony, milion, mld, miliardów, tys, tysięcy, tysiące, razy, procent, kg, km, gb, tb, mb, usd, eur, zł, pln, euro, dolarów, stycznia, lutego, marca, kwietnia, maja, czerwca, lipca, sierpnia, września, października, listopada, grudnia
lint-count-labels = krok, etap, faza, część, rozdział, strona, slajd, sekcja, poziom, runda, wersja, dzień, tydzień, rok, kwartał, nr, z, moduł, lekcja, załącznik, rysunek, tabela, punkt
lint-count-ranks = top, najlepsze, najlepszych, najgorsze
lint-param-short-trend = { $at }: trend w { $param } ma tylko jedną liczbę, więc nie rysuje się wykresu liniowego; podaj co najmniej dwie liczby lub go usuń
lint-param-gauge-range = { $at }: wskaźnik w { $param } ma maksimum nie większe od minimum, więc rysuje się tylko jego tor; ustaw maksimum powyżej minimum
