# Interface de l’app (React). Chargé par ui/src/i18n.ts via la requête « messages ».
ui-loading = Wczytywanie…

## Dokument

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · pakiet układów
   *[other] { $name } · pakiet widżetów
}
ui-title-rename = Zmień nazwę prezentacji
ui-title-field = Tytuł prezentacji
ui-status-unsaved = niezapisane zmiany
ui-status-saved = zapisano
ui-status-never-saved = jeszcze nie zapisano
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } układ
        [few] { $count } układy
        [many] { $count } układów
       *[other] { $count } układu
    }
   *[other] { $count ->
        [one] { $count } widżet
        [few] { $count } widżety
        [many] { $count } widżetów
       *[other] { $count } widżetu
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } slajd
    [few] { $count } slajdy
    [many] { $count } slajdów
   *[other] { $count } slajdu
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } ostrzeżenie
    [few] { $count } ostrzeżenia
    [many] { $count } ostrzeżeń
   *[other] { $count } ostrzeżenia
}
ui-warnings-more = { $count ->
    [one] jeszcze { $count } ostrzeżenie
    [few] jeszcze { $count } ostrzeżenia
    [many] jeszcze { $count } ostrzeżeń
   *[other] jeszcze { $count } ostrzeżenia
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Prezentacja: { $text }
ui-confirm-quit-pack = Zakończyć bez zapisywania zmienionego pakietu?
ui-confirm-quit-theme = Zakończyć bez zapisywania zmienionego motywu?
ui-confirm-quit-read-only-theme = Nie można tu zapisać { $theme }. Zamknąć tę kartę i utracić jej zmiany?
ui-confirm-update-opener = Zaktualizować „{ $deck }” do tej wersji pakietu „{ $pack }”?
ui-confirm-update-opener-copy = Przełączyć „{ $deck }” na kopię „{ $pack }”?
ui-confirm-update-opener-theme = Zaktualizować „{ $deck }” do tej wersji motywu „{ $pack }”?
ui-close-writes-pending = Ta karta wciąż zapisuje: zamknij ją ponownie za chwilę.
ui-confirm-close-writes-pending = Ta karta wciąż zapisuje. Zamknąć ją mimo to i utracić to, co nie zostało zapisane?
ui-confirm-close-writes-pending-linked = Ta karta wciąż zapisuje, a te karty pakietów zamkną się razem z nią bez zapisu: { $tabs }. Zamknąć je mimo to i utracić to, co nie zostało zapisane?
ui-confirm-close-tab-writes-pending = Karta „{ $tab }” wciąż zapisuje. Zamknąć ją mimo to i utracić to, co nie zostało zapisane?
ui-confirm-quit-read-only-pack = Nie można tu zapisać { $pack }. Zamknąć tę kartę i utracić jej zmiany? Aby je zachować, poproś agenta o zapisanie go jako nowego pakietu.
ui-confirm-discard-ok = Zamknij bez zapisywania
ui-confirm-update-ok = Aktualizuj
ui-confirm-update-later = Nie teraz

## Powiadomienia

ui-toast-copied = Kopia zapisana
ui-toast-field-gone = Edytowane pole już nie istnieje: wpisany tekst został utracony.
ui-toast-edit-replaced = Ten tekst zmienił się podczas edycji: Twoja wersja go zastąpiła. Cofnij przywraca tamtą.

## Pasek narzędzi

ui-toolbar-undo = Cofnij
ui-toolbar-undo-label = Cofnij: { $label }
ui-toolbar-redo = Ponów
ui-toolbar-redo-label = Ponów: { $label }
ui-divider-pile = Szerokość stosu slajdów
ui-divider-notes = Szerokość wątku agenta
ui-toolbar-theme = Motyw
ui-toolbar-finish = Gotowe
ui-pack-deck-only = Zapisywany tylko w tej prezentacji
ui-toolbar-open = Otwórz
ui-menu = Menu
ui-menu-new-widget-pack = Nowy pakiet widżetów
ui-menu-new-layout-pack = Nowy pakiet układów
ui-menu-new-theme = Nowy motyw
ui-toolbar-add-label = Dodaj do slajdu
ui-side-packs = Pakiety prezentacji
ui-side-packs-update = Pakiety prezentacji — dostępne aktualizacje
ui-side-panel = Panel boczny
ui-side-fold = Zwiń panel boczny
ui-side-unfold = Rozwiń panel boczny
ui-toolbar-history = Pokaż historię
ui-toolbar-thumbs-show = Pokaż miniatury
ui-toolbar-thumbs-hide = Ukryj miniatury
ui-toolbar-remove-slide = Usuń slajd
ui-toolbar-remove-hint = Slajd { $n } · cofnij za pomocą ⌘Z

## Etykiety cofania

ui-undo-add-widget = Dodaj „{ $name }”
ui-undo-new-slide = Nowy slajd: { $name }
ui-undo-move-slide = Przenieś slajd
ui-undo-remove-slide = Usuń slajd
ui-undo-remove = Usuń
ui-undo-paste = Wklej
ui-undo-place-on-grid = Umieść na siatce
ui-undo-move-on-grid = Przenieś na siatce
ui-undo-resize-on-grid = Zmień rozmiar na siatce
ui-undo-change-anchor = Zmień zakotwiczenie
ui-undo-move = Przenieś
ui-undo-resize = Zmień rozmiar
ui-undo-edit-slide = Edytuj slajd
ui-undo-rename-pack = Zmień nazwę pakietu
ui-undo-rename-deck = Zmień nazwę prezentacji

## Stos slajdów

ui-pile-slides = Slajdy
ui-pile-layouts = Układy
ui-pile-add-slide = Nowy slajd
ui-pile-drag-hint = Przeciągnij, aby przenieść · ⌥↑ ⌥↓
ui-slide-alt = Slajd { $n }

## Scena

ui-stage-rendering = Renderowanie…
ui-stage-elements = Elementy slajdu
ui-stage-fields = Pola slajdu
ui-stage-edit-text = Edytuj tekst
ui-stage-hint-plain = Enter lub Tab, aby przejść dalej · Esc, aby anulować
ui-stage-hint-rich = Tab, aby przejść dalej · ⌘ Enter, aby zatwierdzić · „- ” dla punktu listy · „# ” dla nagłówka · ⌘B pogrubienie, ⌘I kursywa, ⌘K link
ui-field = { $kind ->
    [title] Tytuł
    [subtitle] Podtytuł
    [kicker] Nadtytuł
    [text] Tekst
    [body] Treść
    [author] Autor
    [date] Data
    [organization] Organizacja
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Tekst
    [card] Karta
    [image] Obraz
    [shape] Kształt
    [chart] Wykres
    [table] Tabela
    [stack] Stos
   *[other] { $kind }
}
ui-grid-cell = kol. { $cols } · wiersz { $rows }
ui-ghost-zone = Strefa

## Notatki slajdu

ui-notes = Narzędzia slajdu
ui-stepper-less = { $label }: o jeden mniej
ui-stepper-more = { $label }: o jeden więcej
ui-list-item = element
ui-list-add = Dodaj { $item }
ui-list-remove = Usuń { $item }
ui-list-move = Przenieś { $item }
ui-list-full = Lista jest pełna ({ $max })
ui-list-data-header = Dane listy
ui-list-data-shared = Współdzielone przez { $count ->
    [one] { $count } widok
    [few] { $count } widoki
    [many] { $count } widoków
   *[other] { $count } widoku
}
ui-list-data-bind = Dane
ui-list-data-read-only = Z zapytania: tylko do odczytu
ui-list-cell-refused = Ta wartość nie pasuje do tego pola, więc slajd nic tu nie pokazuje. Zmień ją, aby to naprawić.
ui-list-cell-refused-query = Ta wartość nie pasuje do tego pola, więc slajd nic tu nie pokazuje. Decyduje o niej zapytanie.
ui-list-cell-refused-unread = Ta wartość nie pasuje do tego pola i jest za długa, by ją tu pokazać.
ui-list-cell-refused-empty = (odrzucona wartość)
ui-list-cell-refused-asset = Ten plik nie pasuje do tego pola, więc slajd nic tu nie pokazuje.
ui-list-cells-refused-more = { $count ->
    [one] Jeszcze { $count } komórka nie pasuje
    [few] Jeszcze { $count } komórki nie pasują
    [many] Jeszcze { $count } komórek nie pasuje
   *[other] Jeszcze { $count } komórki nie pasuje
}
ui-undo-list-move = Przenieś { $item }
ui-agent-color-other = Inny kolor
ui-agent-thread = Agent
ui-agent-new-conversation = Nowa rozmowa
ui-agent-undo-turn = Cofnij tę turę
ui-agent-detach = Otwórz agenta w osobnym oknie
ui-agent-attach = Przywróć agenta do głównego okna
ui-agent-window-empty = Brak agenta dla tej karty
ui-agent-kept-in-draft = Brak miejsca do wpisania: tekst zachowano w szkicu
ui-agent-panel-missing = Agent nie jest gotowy: tekst zachowano w szkicu
ui-agent-md-table = Przewijana tabela
ui-draft = Szkic
ui-draft-send = Wyślij do agenta
ui-draft-send-title = Wyślij do agenta (⌘↩)
ui-draft-discard = Odrzuć
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Załączniki
ui-draft-remove-image = Usuń ten obraz
ui-attachment-remove = Usuń { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } jest pusty.
ui-attach-too-large = { $name } przekracza limit { NUMBER($mb) } MB.
ui-attach-too-many-images = Szkic zawiera już maksymalną liczbę obrazów ({ $max }).
ui-attach-too-many-documents = Szkic zawiera już maksymalną liczbę dokumentów ({ $max }).
ui-attach-not-ready = Załączniki nie są jeszcze gotowe: spróbuj ponownie za chwilę.
ui-attach-too-many-files = Za dużo plików naraz: limit to { $max }.
ui-image-drop-insecure = Ta strona nie może umieszczać obrazów: otwórz ją w aplikacji lub z adresu lokalnego.
ui-image-drop-too-large = Razem te obrazy przekraczają limit { NUMBER($mb) } MB.
ui-image-drop-no-room = Na tym slajdzie nie ma miejsca na obraz.
ui-image-drop-not-image = Na slajd można upuścić tylko obrazy PNG, JPEG, GIF i WebP.
ui-image-drop-shrunk = { $count ->
    [one] Jeden obraz został zmniejszony, aby zmieścić się w limicie rozmiaru.
    [few] { $count } obrazy zostały zmniejszone, aby zmieścić się w limicie rozmiaru.
   *[other] { $count } obrazów zostało zmniejszonych, aby zmieścić się w limicie rozmiaru.
}
ui-image-drop-animated = { $name } jest animowany i przekracza limit { NUMBER($mb) } MB: zmniejszenie zachowałoby tylko pierwszą klatkę.
ui-image-drop-unreadable = Nie można odczytać { $name } jako obrazu.
ui-attach-files = Dołącz pliki
ui-draft-send-needs-text = Powiedz, co z nim zrobić
ui-agent-state-idle = Agent
ui-agent-state-starting = Agent się uruchamia…
ui-agent-state-working = Agent pracuje…
ui-agent-dock = W toku
ui-agent-jump = ↓ Bieżąca tura
ui-agent-tool-input = Argumenty
ui-agent-tool-output = Wynik
ui-agent-sheet = Pytanie agenta
ui-agent-sheet-keys = 1–4 wybierz · Enter zatwierdź · E popraw · Esc anuluj
ui-agent-variants = Warianty
ui-agent-drawer-keys = Kliknij lub 1–4 · Esc zamyka
ui-agent-confirm = Potwierdzenie agenta

## Dyktowanie

ui-dictation = Dyktowanie
ui-dictation-start = Dyktuj
ui-dictation-start-title = Dyktuj (⌘D)
ui-dictation-type = Napisz do agenta
ui-dictation-type-title = Napisz do agenta (⌘K)
ui-dictation-agent-stop = Zatrzymaj agenta (⌘⇧D lub Esc)
ui-dictation-agent-working = Agent pracuje…
ui-dictation-agent-working-hint = ⌘⇧D lub Esc go zatrzymuje
ui-dictation-finish = Zakończ dyktowanie
ui-dictation-finish-title = Zakończ (⌘D)
ui-dictation-finish-send-title = Zakończ i wyślij (⌘D)
ui-dictation-cancel = Anuluj
ui-dictation-preparing = Przygotowywanie dyktowania…
ui-dictation-heard-nothing = Nic nie usłyszano: mów nieco bliżej mikrofonu
ui-dictation-to-cursor = w miejscu kursora
ui-dictation-to-draft = do szkicu
ui-dictation-downloading = Pobieranie modelu { $name }
ui-dictation-download-progress = { $percent }% · { $received } z { $total } · tylko raz
ui-dictation-listening = Słuchanie · { $time }
ui-dictation-transcribing = Transkrypcja ostatniego zdania…
ui-dictation-stop-in = Zatrzymanie za { $duration }
ui-dictation-speak = Mów, tekst pojawi się tutaj…
ui-dictation-auto-stop = zatrzymuje się po { $duration } ciszy
ui-dictation-to-download = { $size } do pobrania
ui-dictation-settings = Ustawienia
ui-dictation-language-auto = Wykrywanie automatyczne
ui-dictation-model-unavailable = Język nieobsługiwany
ui-dictation-api-key-missing = Nie ustawiono { $var }
ui-hands-free-on = Słuchanie bez użycia rąk włączone
ui-hands-free-pause = Wstrzymaj lub wznów słuchanie bez użycia rąk (⌘D)
ui-hands-free-paused = Słuchanie bez użycia rąk wstrzymane
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } s
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## Wybór szablonu

ui-picker-new-slide = Nowy slajd
ui-picker-set-mine = { $name } · moje
ui-picker-set-received = { $name } · otrzymane
ui-picker-keys = ← →, aby przeglądać · Enter, aby dodać · Esc, aby zamknąć
ui-picker-close = Zamknij
ui-picker-list = Układy
ui-widget-picker-filter = Filtruj według nazwy, etykiety lub opisu
ui-widget-picker-empty = Żaden widżet nie pasuje do „{ $query }”.
ui-widget-picker-list = Widżety
ui-widget-picker-keys = Strzałki, aby przeglądać · Enter, aby dodać · Esc, aby zamknąć

## Wykres

ui-chart-panel = Wykres
ui-chart-kinds = Typ wykresu
ui-chart-kind = { $kind ->
    [line] Liniowy
    [pie] Kołowy
    [scatter] Punktowy
    [radar] Radarowy
    [waterfall] Kaskadowy
   *[bar] Słupkowy
}
ui-chart-no-data = Ten wykres nie ma tabeli danych.
ui-chart-options = Opcje wykresu
ui-chart-stack = Skumulowany
ui-chart-waterfall-hint = Zaznacz Suma, aby uzyskać słupek sumy.
ui-chart-waterfall-hint-colors = Kolor słupka wybierzesz na końcu jego wiersza.
ui-chart-colors = Kolory serii
ui-chart-color-of = Kolor serii { $name }
ui-chart-color-auto = Automatycznie
ui-chart-color-pick = Kolor { $n }
ui-chart-row-color-header = Kolor słupka
ui-chart-row-color-of = Kolor słupka z wiersza { $row }
ui-chart-column-name = Nazwa kolumny { $col }
ui-chart-remove-column = Usuń kolumnę
ui-chart-cell = Wiersz { $row }, kolumna { $col }
ui-chart-remove-row = Usuń wiersz
ui-chart-add-row = Wiersz
ui-chart-add-column = Kolumna
ui-chart-series = Seria { $n }

## Tabela

ui-table-panel = Tabela
ui-table-options = Opcje tabeli
ui-table-header-row = Wiersz nagłówka
ui-table-header-column = Pierwsza kolumna jako nagłówek
ui-table-striped = Wiersze w paski
ui-table-alignment = Wyrównanie kolumn
ui-table-align-of = Wyrównanie kolumny { $name }
ui-table-align = { $align ->
    [start] Do początku
    [center] Do środka
    [end] Do końca
   *[auto] Automatyczne
}
ui-table-column = Kolumna { $n }
ui-table-no-data = Ta tabela nie zawiera danych.
ui-show-as = Pokaż jako
ui-show-as-table = Pokaż jako tabelę
ui-show-as-chart = Pokaż jako wykres

## Pliki

ui-file-open-prompt = Ścieżka pliku do otwarcia (.oku-slides.pdf, .json lub .pptx)
ui-file-filter-presentations = Prezentacje
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Zapisz jako (pełna ścieżka)

## Karty

ui-tabs = Otwarte prezentacje
ui-tab-new = Nowa karta
ui-tab-close = Zamknij kartę
ui-tab-unsaved = Niezapisane zmiany
ui-tab-kind-pack = { $title }, pakiet{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, motyw{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Motyw
ui-preview-theme = Motyw podglądu
ui-preview-label = Podgląd:
ui-preview-span = Pole podglądu
ui-preview-span-full = Pełna szerokość
ui-preview-span-half = Połowa
ui-preview-span-third = Trzecia część
ui-tab-move-new-window = Przenieś do nowego okna
ui-tab-move-to = Przenieś do okna { $n }
ui-tab-close-others = Zamknij pozostałe karty
ui-close-cancel = Anuluj
ui-disk-replaced-question = { $file } został zastąpiony na dysku inną prezentacją.
ui-disk-replaced-overwrite = Nadpisz
ui-disk-replaced-save-as = Zapisz jako…
ui-same-deck-question = { $file } to wersja prezentacji otwartej na karcie „{ $title }”.
ui-same-deck-merge = Scal w tej karcie
ui-same-deck-apart = Otwórz osobno
ui-history = Historia
ui-history-version = Wersja z { $date }
ui-history-restore = Przywróć
ui-history-close = Zamknij historię
ui-history-anonymous = Anonim
ui-history-slider = Wersje prezentacji
ui-history-removed-since = usunięty od tego czasu
ui-history-changed-since = zmieniony od tego czasu
ui-history-added-since = slajdy dodane od tego czasu: { $count }
ui-help = Pomoc
ui-help-caption = Slajd { $index } z { $count } · tylko do odczytu
ui-slide-previous = Poprzedni slajd
ui-slide-next = Następny slajd
ui-present = Prezentacja
ui-present-slide = Slajd { $index } z { $count }
ui-present-screen = Prezentuj na pełnym ekranie
ui-help-close = Zamknij pomoc
ui-help-search = Szukaj w pomocy
ui-help-search-placeholder = Szukaj…
ui-help-search-empty = Brak wyników
ui-help-search-count = Wyniki: { $count }
ui-widgets-common = Wspólne
ui-widgets-new = Nowy widget
ui-widgets-name = Nazwa widżetu (małe litery, cyfry i łączniki)
ui-layouts-name = Nazwa układu (małe litery, cyfry i łączniki)
ui-widgets-name-taken = Ta nazwa jest już zajęta
ui-widgets-name-letter = Nazwa musi zaczynać się od litery
ui-widgets-empty = Ten pakiet nie ma jeszcze widżetów.
ui-layouts-new = Nowy układ
ui-layouts-empty = Ten pakiet nie ma jeszcze układów.
ui-confirm-delete-ok = Usuń
ui-widgets-preview = Podgląd widżetu
ui-widgets-no-preview = Brak podglądu
ui-widgets-field-bound = Powiązane z prezentacją: tu tylko do odczytu
ui-widgets-source = Kod źródłowy
ui-widgets-settings-tab = Ustawienia
ui-widgets-unsaved = Nie zapisano
ui-widgets-in-error = Widgety z błędami
ui-widgets-none-in-error = Żaden widget nie ma błędów
ui-widgets-open = Otwórz widżet { $name }
ui-widgets-delete-named = Usuń { $name }
ui-widgets-confirm-delete = Usunąć widget „{ $name }”?
ui-layouts-confirm-delete = Usunąć układ „{ $name }”?
ui-pile-menu = Działania dla { $name }
ui-pile-menu-rename = Zmień nazwę
ui-pile-menu-delete = Usuń
ui-pile-menu-duplicate = Duplikuj
ui-pack-pile-hint = Przeciągnij, aby przenieść · ⌥↑ ⌥↓ · Kliknij dwukrotnie lub naciśnij F2, aby zmienić nazwę
ui-theme-name = Nazwa motywu
ui-theme-unsaved = Niezapisane zmiany motywu
ui-widgets-removed-by-agent = Agent usunął widżet { $name }.
ui-layouts-removed-by-agent = Agent usunął układ { $name }.

## Importuj

ui-import-title = Importuj prezentację PowerPoint
ui-import-mode = Tryb importu
ui-import-hifi = Wierna kopia
ui-import-hifi-note = Zachowuje wygląd oryginału, z motywem i układami utworzonymi dla tej prezentacji.
ui-import-retrofit = Użyj moich układów
ui-import-retrofit-note = Odtwarza slajdy z pakietami układów i motywem z biblioteki.
ui-import-layout-packs = Pakiety układów
ui-import-theme-default = Motyw domyślny
ui-import-no-packs = Brak pakietu układów w bibliotece.
ui-import-tune = Dopracuj z agentem
ui-import-tune-note = Agent porównuje każdy slajd z oryginałem i poprawia różnice.
ui-import-tune-note-retrofit = Agent porównuje każdy slajd z oryginałem i projektuje widżety dla kształtów, których Twoje układy nie pokazują.
ui-import-tune-unavailable = Brak dostępnego agenta: { $reason }
ui-import-submit = Importuj
ui-import-busy = Importowanie…
ui-import-dismiss-waiting = Pomiń oczekujące pliki ({ $count })
ui-update-available = Dostępna jest wersja { $version } aplikacji Oku Slides.
ui-update-install = Zainstaluj i uruchom ponownie
ui-update-see-release = Zobacz wydanie
ui-update-later = Później
ui-update-notice-close = Zamknij
ui-update-installing = Pobieranie aktualizacji… { $percent }%
ui-update-downloading = Pobieranie aktualizacji…
ui-update-up-to-date = Oku Slides jest aktualny.
ui-update-check = Sprawdź dostępność aktualizacji…
ui-about = O programie Oku Slides
ui-about-version = Wersja { $version }
ui-about-changelog = Co nowego
ui-about-breaking = niezgodne
ui-about-close = Zamknij

ui-shortcut-theme = motyw, motywy, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Wskazówki dla agentów
ui-guides-edit = Jak edytować
ui-guides-use = Jak używać
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Wbudowane
ui-guides-origin-local = Twoje
ui-guides-origin-received = Otrzymane
ui-guides-approve = Zatwierdź tę wskazówkę
ui-guides-awaiting = Nie jest wysyłana do agenta, dopóki jej nie zatwierdzisz.
ui-guides-awaiting-mixed = Aby ją zatwierdzić, cofnij swoje zmiany w tych przewodnikach albo przepisz lub wyczyść przewodnik, który wciąż czeka.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Ta prezentacja zawiera pakiety lub motywy
ui-received-intro = Sprawdź, co zawiera każdy z nich. Nic nie trafi do biblioteki ani żadna wskazówka do agenta bez Twojego zatwierdzenia.
ui-received-offline = Pakiety i motywy nie mogą czytać Twoich plików ani sieci.
ui-received-add = Dodaj do mojej biblioteki
ui-received-approve = Zatwierdź wskazówki
ui-received-dismiss = OK
ui-received-later = Później
ui-received-install = Zostanie dodany do biblioteki
ui-received-kind-widgets = Widżety
ui-received-kind-layouts = Układy
ui-received-kind-theme = Motyw
ui-received-relation-new-pack = Nowy pakiet
ui-received-relation-new-version = Nowa wersja
ui-received-relation-held = Już w Twojej bibliotece
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Przestrzeń nazw: { $namespace }
ui-received-items = Zawartość: { $names }
ui-received-more = { $names } i { $count } więcej
ui-received-requires = Wymaga: { $names }
ui-received-tokens = Tokeny: { $names }
ui-received-fonts = Czcionki: { $names }
ui-received-profiles = { $count ->
    [one] { $count } profil układu
    [few] { $count } profile układu
    [many] { $count } profili układu
   *[other] { $count } profilu układu
  }
ui-received-code = Kod Typst: { NUMBER($kb) } KB
ui-trace-gone = Ten element już nie istnieje
ui-inspector = Inspektor
ui-inspector-data = Dane
ui-inspector-no-theme = Brak motywu
ui-inspector-offer = Zaproponowane przez agenta
ui-data-pane = Dane
ui-data-pane-close = Zamknij dane
ui-data-pane-resize = Zmień rozmiar danych
ui-data-pane-maximize = Powiększ dane
ui-data-pane-restore = Zmniejsz dane
ui-data-shared-by = Dane wspólne · { $count ->
    [one] { $count } widok
    [few] { $count } widoki
    [many] { $count } widoków
   *[other] { $count } widoku
}
ui-data-tab = Dane
ui-data-add = Dodaj dane
ui-data-rename = Zmień nazwę
ui-data-remove = Usuń
ui-data-column-type = Typ kolumny
ui-data-type-text = Tekst
ui-data-type-number = Liczba
ui-data-type-integer = Liczba całkowita
ui-data-type-bool = Tak/nie
ui-data-type-date = Data
ui-data-views = { $count ->
    [one] { $count } widok
    [few] { $count } widoki
    [many] { $count } widoków
   *[other] { $count } widoku
}
ui-data-unused = Nieużywane
ui-data-size = Kolumny: { $columns } · Wiersze: { $rows }
ui-data-page = Wiersze { $first }–{ $last } z { $total }
ui-data-previous = Poprzednie wiersze
ui-data-next = Następne wiersze
ui-data-open = Otwórz dane
ui-data-add-query = Dodaj zapytanie
ui-data-kind-manual = Wprowadzone ręcznie
ui-data-kind-query = Zapytanie
ui-data-state-pending = Obliczanie…
ui-data-state-ready = Gotowe
ui-data-state-failed = Błąd
ui-data-query-sql = Zapytanie SQL
ui-data-query-apply = Zastosuj
ui-data-query-inputs = Czyta:
ui-data-query-edit = Edytuj zapytanie
ui-data-tags-title = Tagi
ui-data-tags-add = Otaguj tę wersję
ui-data-tags-name = Nazwa tagu
ui-data-tags-remove = Usuń tag „{ $name }”
ui-data-tags-previous = Czytany przez PREVIOUS
ui-data-tags-unreadable = Brak historii w tej kopii
ui-themes = Motywy
ui-offer-open = Otwórz: { $title }
ui-offer-settings = Proponowane ustawienia: { $title }
ui-knowledge-awaiting = { $count ->
    [one] Ta prezentacja zawiera { $count } plik wiedzy, którego nie zatwierdzono
    [few] Ta prezentacja zawiera { $count } pliki wiedzy, których nie zatwierdzono
    [many] Ta prezentacja zawiera { $count } plików wiedzy, których nie zatwierdzono
   *[other] Ta prezentacja zawiera { $count } pliku wiedzy, których nie zatwierdzono
  }: agent nie może ich odczytać.
ui-knowledge-review = Przejrzyj…
ui-knowledge-over-limit = Baza wiedzy przekracza swoje limity ({ $limits }). Tylko usunięcie plików sprowadzi ją z powrotem poniżej: poproś agenta o usunięcie niektórych.
ui-knowledge-limit-too-many-files = za dużo plików
ui-knowledge-limit-file-too-large = za duży plik
ui-knowledge-limit-total-too-large = za duży łączny rozmiar
ui-knowledge-dialog-title = Otrzymana wiedza
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = Pokaż
ui-knowledge-hide = Ukryj
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } ukryty znak jest pokazany jako ⟨U+…⟩.
    [few] { $count } ukryte znaki są pokazane jako ⟨U+…⟩.
    [many] { $count } ukrytych znaków jest pokazanych jako ⟨U+…⟩.
   *[other] { $count } ukrytego znaku jest pokazane jako ⟨U+…⟩.
  }
ui-knowledge-approve = Zatwierdź
ui-knowledge-too-large = Ten plik jest za duży, by go zatwierdzić: usuń go.
ui-knowledge-more = { $count ->
    [one] { $count } kolejny plik nie jest wymieniony.
    [few] { $count } kolejne pliki nie są wymienione.
    [many] { $count } kolejnych plików nie jest wymienionych.
   *[other] { $count } kolejnego pliku nie jest wymienione.
  }
ui-knowledge-close = Zamknij
ui-knowledge-link-broken = Tego pliku nie ma w bazie wiedzy.
ui-knowledge-tree-label = Pliki wiedzy
ui-knowledge-empty = Ta prezentacja nie ma jeszcze wiedzy.
ui-knowledge-awaiting-badge = Czeka na zatwierdzenie
ui-knowledge-file-gone = Plik { $path } usunięto z bazy wiedzy.
ui-knowledge-trace-gone = Tego pliku nie ma już w bazie wiedzy
ui-knowledge-truncated = Reszta tego pliku ({ NUMBER($kb) } KB) nie jest wyświetlana.
ui-knowledge-in-history = Baza wiedzy jest niedostępna podczas przeglądania historii.
ui-knowledge-header-invalid = Nie można odczytać frontmattera tego pliku: wyświetlany jest jego surowy tekst.
ui-markdown-failed = Nie udało się wyświetlić tego tekstu.
ui-markdown-link-blocked = Tego linku nie można otworzyć z tego miejsca.
ui-knowledge-close-file = Zamknij plik
ui-knowledge-open-files = Otwarte pliki
ui-knowledge-header-type = Typ
ui-knowledge-header-status = Status
ui-knowledge-header-tags = Tagi
ui-knowledge-header-generated = Wygenerowano
ui-knowledge-header-verified = Zweryfikowano
ui-knowledge-header-stale = Nieaktualne
ui-knowledge-header-sources = Źródła
ui-knowledge-tab-title = { $name } — Wiedza
ui-data-canvas-tab-title = { $name } — Dane
ui-knowledge-open = Baza wiedzy
ui-knowledge-open-failed = Nie udało się wyświetlić bazy wiedzy.
ui-tab-open-data-canvas = Kanwa danych
ui-data-canvas-in-history = Prezentacja pokazuje historię: kanwa danych wróci po jej zamknięciu.
ui-data-canvas-graph-failed = Nie udało się odczytać grafu danych.
ui-data-canvas-reveal-failed = Nie udało się pokazać slajdu.
ui-data-canvas-previous = poprzednia wersja
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Graf danych
ui-data-canvas-aria-node = Naciśnij Enter lub Spację, aby zaznaczyć węzeł.
ui-data-canvas-aria-edge = Naciśnij Enter lub Spację, aby zaznaczyć połączenie.
ui-data-canvas-controls = Sterowanie kanwą
ui-data-canvas-zoom-in = Powiększ
ui-data-canvas-zoom-out = Pomniejsz
ui-data-canvas-fit = Dopasuj do widoku
ui-data-canvas-minimap = Mapa poglądowa
ui-data-canvas-derive = Nowe dane pochodne
ui-data-canvas-derive-more = Zaznaczone również: { $count }
ui-data-canvas-expand = Zawsze pokazuj siatkę
ui-data-canvas-columns = Kolumny
ui-data-picker-title = Które dane?
ui-data-picker-keys = ↑ ↓ – przeglądanie · Enter – wybór · Esc – anulowanie
ui-data-picker-list = Dane prezentacji
ui-data-picker-new = Nowe dane
ui-data-picker-failed = Nie udało się odczytać danych prezentacji.
ui-data-picker-old-chart = Pakiet Base tej prezentacji powstał przed danymi: zaktualizuj go w Pakiety prezentacji, aby wybrać dane tego wykresu.
