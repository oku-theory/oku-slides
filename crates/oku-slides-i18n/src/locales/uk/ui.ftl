# Інтерфейс застосунку (React). Завантажується ui/src/i18n.ts через запит «messages».
ui-loading = Завантаження…

## Документ

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · набір макетів
   *[other] { $name } · набір віджетів
}
ui-title-rename = Перейменувати презентацію
ui-title-field = Назва презентації
ui-status-unsaved = є незбережені зміни
ui-status-saved = збережено
ui-status-never-saved = ще не збережено
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } макет
        [few] { $count } макети
        [many] { $count } макетів
       *[other] { $count } макета
    }
   *[other] { $count ->
        [one] { $count } віджет
        [few] { $count } віджети
        [many] { $count } віджетів
       *[other] { $count } віджета
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } слайд
    [few] { $count } слайди
    [many] { $count } слайдів
   *[other] { $count } слайда
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } попередження
    [few] { $count } попередження
    [many] { $count } попереджень
   *[other] { $count } попередження
}
ui-warnings-more = { $count ->
    [one] ще { $count } попередження
    [few] ще { $count } попередження
    [many] ще { $count } попереджень
   *[other] ще { $count } попередження
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Презентація: { $text }
ui-confirm-quit-pack = Вийти, не зберігши змінений набір?
ui-confirm-quit-theme = Вийти, не зберігши змінену тему?
ui-confirm-quit-read-only-theme = { $theme } не можна зберегти тут. Закрити цю вкладку і втратити її зміни?
ui-confirm-update-opener = Оновити «{ $deck }» до цієї версії набору «{ $pack }»?
ui-confirm-update-opener-copy = Перевести «{ $deck }» на копію «{ $pack }»?
ui-confirm-update-opener-theme = Оновити «{ $deck }» до цієї версії теми «{ $pack }»?
ui-close-writes-pending = Ця вкладка ще зберігає: закрийте її знову за мить.
ui-confirm-close-writes-pending = Ця вкладка ще зберігає. Усе одно закрити її і втратити те, що не збережено?
ui-confirm-close-writes-pending-linked = Ця вкладка ще зберігає, і ці вкладки наборів закриються разом із нею без збереження: { $tabs }. Усе одно закрити їх і втратити те, що не збережено?
ui-confirm-close-tab-writes-pending = Вкладка «{ $tab }» ще зберігає. Усе одно закрити її і втратити те, що не збережено?
ui-confirm-quit-read-only-pack = { $pack } не можна зберегти тут. Закрити цю вкладку і втратити її зміни? Щоб зберегти їх, попросіть агента зберегти його як новий набір.
ui-confirm-discard-ok = Закрити без збереження
ui-confirm-update-ok = Оновити
ui-confirm-update-later = Не зараз

## Сповіщення

ui-toast-copied = Копію збережено
ui-toast-field-gone = Поля, яке ви редагували, більше немає: введений текст втрачено.
ui-toast-edit-replaced = Цей текст змінився, поки ви його редагували: ваша версія його замінила. «Скасувати» поверне іншу.

## Панель інструментів

ui-toolbar-undo = Скасувати
ui-toolbar-undo-label = Скасувати: { $label }
ui-toolbar-redo = Повторити
ui-toolbar-redo-label = Повторити: { $label }
ui-divider-pile = Ширина стосу слайдів
ui-divider-notes = Ширина стрічки агента
ui-toolbar-theme = Тема
ui-toolbar-finish = Готово
ui-pack-deck-only = Зберігається лише в цій презентації
ui-toolbar-open = Відкрити
ui-menu = Меню
ui-menu-new-widget-pack = Новий пакет віджетів
ui-menu-new-layout-pack = Новий пакет макетів
ui-menu-new-theme = Нова тема
ui-toolbar-add-label = Додати на слайд
ui-side-packs = Пакети презентації
ui-side-packs-update = Пакети презентації — доступні оновлення
ui-side-panel = Бічна панель
ui-side-fold = Згорнути бічну панель
ui-side-unfold = Розгорнути бічну панель
ui-toolbar-history = Показати історію
ui-toolbar-thumbs-show = Показати мініатюри
ui-toolbar-thumbs-hide = Сховати мініатюри
ui-toolbar-remove-slide = Видалити слайд
ui-toolbar-remove-hint = Слайд { $n } · скасувати: ⌘Z

## Підписи скасування

ui-undo-add-widget = Додати «{ $name }»
ui-undo-new-slide = Новий слайд: { $name }
ui-undo-move-slide = Перемістити слайд
ui-undo-remove-slide = Видалити слайд
ui-undo-remove = Видалити
ui-undo-paste = Вставити
ui-undo-place-on-grid = Розмістити на сітці
ui-undo-move-on-grid = Перемістити по сітці
ui-undo-resize-on-grid = Змінити розмір по сітці
ui-undo-change-anchor = Змінити прив’язку
ui-undo-move = Перемістити
ui-undo-resize = Змінити розмір
ui-undo-edit-slide = Змінити слайд
ui-undo-rename-pack = Перейменувати набір
ui-undo-rename-deck = Перейменувати презентацію

## Стос слайдів

ui-pile-slides = Слайди
ui-pile-layouts = Макети
ui-pile-add-slide = Новий слайд
ui-pile-drag-hint = Перетягніть, щоб перемістити · ⌥↑ ⌥↓
ui-slide-alt = Слайд { $n }

## Сцена

ui-stage-rendering = Відтворення…
ui-stage-elements = Елементи слайда
ui-stage-fields = Поля слайда
ui-stage-edit-text = Змінити текст
ui-stage-hint-plain = Enter або Tab — до наступного · Esc — скасувати
ui-stage-hint-rich = Tab — до наступного · ⌘ Enter — підтвердити · «- » для пункту списку · «# » для заголовка · ⌘B жирний, ⌘I курсив, ⌘K посилання
ui-field = { $kind ->
    [title] Заголовок
    [subtitle] Підзаголовок
    [kicker] Надзаголовок
    [text] Текст
    [body] Основний текст
    [author] Автор
    [date] Дата
    [organization] Організація
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Текст
    [card] Картка
    [image] Зображення
    [shape] Фігура
    [chart] Діаграма
    [table] Таблиця
    [stack] Стос
   *[other] { $kind }
}
ui-grid-cell = стовп. { $cols } · рядок { $rows }
ui-ghost-zone = Зона

## Нотатки до слайда

ui-notes = Інструменти слайда
ui-stepper-less = { $label }: на один менше
ui-stepper-more = { $label }: на один більше
ui-list-item = елемент
ui-list-add = Додати { $item }
ui-list-remove = Видалити { $item }
ui-list-move = Перемістити { $item }
ui-list-full = Список заповнено ({ $max })
ui-list-data-header = Дані списку
ui-list-data-shared = Використовуються в { $count ->
    [one] { $count } поданні
    [few] { $count } поданнях
    [many] { $count } поданнях
   *[other] { $count } подання
}
ui-list-data-bind = Дані
ui-list-data-read-only = Із запиту: лише читання
ui-list-cell-refused = Це значення не підходить для поля, тому слайд тут нічого не показує. Змініть його, щоб виправити.
ui-list-cell-refused-query = Це значення не підходить для поля, тому слайд тут нічого не показує. Його визначає запит.
ui-list-cell-refused-unread = Це значення не підходить для поля і задовге, щоб показати його тут.
ui-list-cell-refused-empty = (відхилене значення)
ui-list-cell-refused-asset = Цей файл не підходить для поля, тому слайд тут нічого не показує.
ui-list-cells-refused-more = { $count ->
    [one] Ще { $count } клітинка не підходить
    [few] Ще { $count } клітинки не підходять
    [many] Ще { $count } клітинок не підходять
   *[other] Ще { $count } клітинки не підходять
}
ui-undo-list-move = Перемістити { $item }
ui-agent-color-other = Інший колір
ui-agent-thread = Агент
ui-agent-new-conversation = Нова розмова
ui-agent-undo-turn = Скасувати цей хід
ui-agent-detach = Відкрити агента в окремому вікні
ui-agent-attach = Повернути агента в головне вікно
ui-agent-window-empty = Для цієї вкладки немає агента
ui-agent-kept-in-draft = Нікуди вставити: текст збережено в чернетці
ui-agent-panel-missing = Агент не готовий: текст збережено в чернетці
ui-agent-md-table = Прокручувана таблиця
ui-draft = Чернетка
ui-draft-send = Надіслати агенту
ui-draft-send-title = Надіслати агенту (⌘↩)
ui-draft-discard = Видалити
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Вкладення
ui-draft-remove-image = Прибрати це зображення
ui-attachment-remove = Прибрати { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } МБ
   *[kb] { NUMBER($size) } КБ
}
ui-attach-empty = { $name } порожній.
ui-attach-too-large = { $name } перевищує обмеження в { NUMBER($mb) } МБ.
ui-attach-too-many-images = У чернетці вже максимум зображень ({ $max }).
ui-attach-too-many-documents = У чернетці вже максимум документів ({ $max }).
ui-attach-not-ready = Вкладення ще не готові: спробуйте трохи пізніше.
ui-attach-too-many-files = Забагато файлів одразу: межа — { $max }.
ui-image-drop-insecure = Ця сторінка не може розміщувати зображення: відкрийте її в застосунку або за локальною адресою.
ui-image-drop-too-large = Разом ці зображення перевищують обмеження в { NUMBER($mb) } МБ.
ui-image-drop-no-room = На цьому слайді немає місця для зображення.
ui-image-drop-not-image = На слайд можна перетягнути лише зображення PNG, JPEG, GIF і WebP.
ui-image-drop-shrunk = { $count ->
    [one] { $count } зображення зменшено, щоб вкластися в обмеження розміру.
    [few] { $count } зображення зменшено, щоб вкластися в обмеження розміру.
   *[other] { $count } зображень зменшено, щоб вкластися в обмеження розміру.
}
ui-image-drop-animated = { $name } анімоване й перевищує обмеження в { NUMBER($mb) } МБ: після зменшення лишився б тільки перший кадр.
ui-image-drop-unreadable = Не вдається прочитати { $name } як зображення.
ui-attach-files = Прикріпити файли
ui-draft-send-needs-text = Скажіть, що з ним зробити
ui-agent-state-idle = Агент
ui-agent-state-starting = Агент запускається…
ui-agent-state-working = Агент працює…
ui-agent-dock = Триває
ui-agent-jump = ↓ Поточний хід
ui-agent-tool-input = Аргументи
ui-agent-tool-output = Результат
ui-agent-sheet = Запитання агента
ui-agent-sheet-keys = 1–4 вибрати · Enter підтвердити · E змінити · Esc скасувати
ui-agent-variants = Варіанти
ui-agent-drawer-keys = Клацання або 1–4 · Esc закриває
ui-agent-confirm = Підтвердження агента

## Диктування

ui-dictation = Диктування
ui-dictation-start = Диктувати
ui-dictation-start-title = Диктувати (⌘D)
ui-dictation-type = Написати агентові
ui-dictation-type-title = Написати агентові (⌘K)
ui-dictation-agent-stop = Зупинити агента (⌘⇧D або Esc)
ui-dictation-agent-working = Агент працює…
ui-dictation-agent-working-hint = ⌘⇧D або Esc зупиняє його
ui-dictation-finish = Завершити диктування
ui-dictation-finish-title = Завершити (⌘D)
ui-dictation-finish-send-title = Завершити й надіслати (⌘D)
ui-dictation-cancel = Скасувати
ui-dictation-preparing = Підготовка диктування…
ui-dictation-heard-nothing = Нічого не чути: говоріть трохи ближче до мікрофона
ui-dictation-to-cursor = у позицію курсора
ui-dictation-to-draft = у чернетку
ui-dictation-downloading = Завантаження моделі { $name }
ui-dictation-download-progress = { $percent }% · { $received } з { $total } · лише один раз
ui-dictation-listening = Слухаю · { $time }
ui-dictation-transcribing = Розпізнаю останню фразу…
ui-dictation-stop-in = Зупинка через { $duration }
ui-dictation-speak = Говоріть, текст з’явиться тут…
ui-dictation-auto-stop = зупиниться після { $duration } тиші
ui-dictation-to-download = { $size } для завантаження
ui-dictation-settings = Налаштування
ui-dictation-language-auto = Автовизначення
ui-dictation-model-unavailable = Мова не підтримується
ui-dictation-api-key-missing = { $var } не задано
ui-hands-free-on = Прослуховування без рук увімкнено
ui-hands-free-pause = Призупинити або відновити прослуховування без рук (⌘D)
ui-hands-free-paused = Прослуховування без рук призупинено
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } с
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } ГБ
ui-size-mb = { $value } МБ

## Вибір шаблону

ui-picker-new-slide = Новий слайд
ui-picker-set-mine = { $name } · мої
ui-picker-set-received = { $name } · отримані
ui-picker-keys = ← → — гортати · Enter — додати · Esc — закрити
ui-picker-close = Закрити
ui-picker-list = Макети
ui-widget-picker-filter = Фільтр за назвою, підписом або описом
ui-widget-picker-empty = Жоден віджет не відповідає «{ $query }».
ui-widget-picker-list = Віджети
ui-widget-picker-keys = Стрілки — перегляд · Enter — додати · Esc — закрити

## Діаграма

ui-chart-panel = Діаграма
ui-chart-kinds = Тип діаграми
ui-chart-kind = { $kind ->
    [line] Лінії
    [pie] Кругова
    [scatter] Точкова
    [radar] Пелюсткова
    [waterfall] Каскад
   *[bar] Стовпці
}
ui-chart-no-data = Ця діаграма не має таблиці даних.
ui-chart-options = Параметри діаграми
ui-chart-stack = З накопиченням
ui-chart-waterfall-hint = Позначте «Разом» для стовпця підсумку.
ui-chart-waterfall-hint-colors = Колір стовпця обирається в кінці його рядка.
ui-chart-colors = Кольори рядів
ui-chart-color-of = Колір ряду { $name }
ui-chart-color-auto = Автоматично
ui-chart-color-pick = Колір { $n }
ui-chart-row-color-header = Колір стовпця
ui-chart-row-color-of = Колір стовпця рядка { $row }
ui-chart-column-name = Назва стовпця { $col }
ui-chart-remove-column = Видалити стовпець
ui-chart-cell = Рядок { $row }, стовпець { $col }
ui-chart-remove-row = Видалити рядок
ui-chart-add-row = Рядок
ui-chart-add-column = Стовпець
ui-chart-series = Ряд { $n }

## Таблиця

ui-table-panel = Таблиця
ui-table-options = Параметри таблиці
ui-table-header-row = Рядок заголовків
ui-table-header-column = Перший стовпець як заголовок
ui-table-striped = Смугасті рядки
ui-table-alignment = Вирівнювання стовпців
ui-table-align-of = Вирівнювання: { $name }
ui-table-align = { $align ->
    [start] За початком
    [center] По центру
    [end] За кінцем
   *[auto] Автоматично
}
ui-table-column = Стовпець { $n }
ui-table-no-data = У цій таблиці немає даних.
ui-show-as = Показати як
ui-show-as-table = Показати у вигляді таблиці
ui-show-as-chart = Показати у вигляді діаграми

## Файли

ui-file-open-prompt = Шлях до файлу для відкриття (.oku-slides.pdf, .json або .pptx)
ui-file-filter-presentations = Презентації
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Зберегти як (повний шлях)

## Вкладки

ui-tabs = Відкриті презентації
ui-tab-new = Нова вкладка
ui-tab-close = Закрити вкладку
ui-tab-unsaved = Незбережені зміни
ui-tab-kind-pack = { $title }, набір{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, тема{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Тема
ui-preview-theme = Тема попереднього перегляду
ui-preview-label = Попередній перегляд:
ui-preview-span = Комірка попереднього перегляду
ui-preview-span-full = Вся ширина
ui-preview-span-half = Половина
ui-preview-span-third = Третина
ui-tab-move-new-window = Перемістити в нове вікно
ui-tab-move-to = Перемістити у вікно { $n }
ui-tab-close-others = Закрити інші вкладки
ui-close-cancel = Скасувати
ui-disk-replaced-question = { $file } на диску замінено іншою презентацією.
ui-disk-replaced-overwrite = Перезаписати
ui-disk-replaced-save-as = Зберегти як…
ui-same-deck-question = { $file } — версія презентації, відкритої у вкладці «{ $title }».
ui-same-deck-merge = Об’єднати в цій вкладці
ui-same-deck-apart = Відкрити окремо
ui-history = Історія
ui-history-version = Версія від { $date }
ui-history-restore = Відновити
ui-history-close = Закрити історію
ui-history-anonymous = Анонім
ui-history-slider = Версії презентації
ui-history-removed-since = видалено відтоді
ui-history-changed-since = змінено відтоді
ui-history-added-since = слайдів додано відтоді: { $count }
ui-help = Довідка
ui-help-caption = Слайд { $index } з { $count } · лише читання
ui-slide-previous = Попередній слайд
ui-slide-next = Наступний слайд
ui-present = Презентація
ui-present-slide = Слайд { $index } з { $count }
ui-present-screen = Показати на весь екран
ui-help-close = Закрити довідку
ui-help-search = Пошук у довідці
ui-help-search-placeholder = Пошук…
ui-help-search-empty = Нічого не знайдено
ui-help-search-count = Результатів: { $count }
ui-widgets-common = Спільне
ui-widgets-new = Новий віджет
ui-widgets-name = Назва віджета (малі літери, цифри та дефіси)
ui-layouts-name = Назва макета (малі літери, цифри та дефіси)
ui-widgets-name-taken = Ця назва вже зайнята
ui-widgets-name-letter = Назва має починатися з літери
ui-widgets-empty = У цьому пакеті ще немає віджетів.
ui-layouts-new = Новий макет
ui-layouts-empty = У цьому пакеті ще немає макетів.
ui-confirm-delete-ok = Видалити
ui-widgets-preview = Попередній перегляд віджета
ui-widgets-no-preview = Немає попереднього перегляду
ui-widgets-field-bound = Пов’язано з презентацією: тут лише для читання
ui-widgets-source = Вихідний код
ui-widgets-settings-tab = Параметри
ui-widgets-unsaved = Не збережено
ui-widgets-in-error = Віджети з помилками
ui-widgets-none-in-error = Жоден віджет не має помилок
ui-widgets-open = Відкрити віджет { $name }
ui-widgets-delete-named = Видалити { $name }
ui-widgets-confirm-delete = Видалити віджет «{ $name }»?
ui-layouts-confirm-delete = Видалити макет «{ $name }»?
ui-pile-menu = Дії для { $name }
ui-pile-menu-rename = Перейменувати
ui-pile-menu-delete = Видалити
ui-pile-menu-duplicate = Дублювати
ui-pack-pile-hint = Перетягніть, щоб перемістити · ⌥↑ ⌥↓ · Двічі клацніть або натисніть F2, щоб перейменувати
ui-theme-name = Назва теми
ui-theme-unsaved = Зміни теми не збережено
ui-widgets-removed-by-agent = Агент видалив віджет { $name }.
ui-layouts-removed-by-agent = Агент видалив макет { $name }.

## Імпортувати

ui-import-title = Імпорт презентації PowerPoint
ui-import-mode = Режим імпорту
ui-import-hifi = Точна копія
ui-import-hifi-note = Зберігає вигляд оригіналу з темою та макетами, створеними для цієї презентації.
ui-import-retrofit = Використати мої макети
ui-import-retrofit-note = Перебудовує слайди на наборах макетів і темі з бібліотеки.
ui-import-layout-packs = Набори макетів
ui-import-theme-default = Тема за замовчуванням
ui-import-no-packs = У бібліотеці немає набору макетів.
ui-import-tune = Доопрацювати з агентом
ui-import-tune-note = Агент порівнює кожен слайд з оригіналом і виправляє розбіжності.
ui-import-tune-note-retrofit = Агент порівнює кожен слайд з оригіналом і створює віджети для фігур, яких ваші макети не показують.
ui-import-tune-unavailable = Немає доступного агента: { $reason }
ui-import-submit = Імпортувати
ui-import-busy = Імпорт…
ui-import-dismiss-waiting = Пропустити файли в черзі ({ $count })
ui-update-available = Доступна версія Oku Slides { $version }.
ui-update-install = Установити й перезапустити
ui-update-see-release = Переглянути випуск
ui-update-later = Пізніше
ui-update-notice-close = Закрити
ui-update-installing = Завантаження оновлення… { $percent }%
ui-update-downloading = Завантаження оновлення…
ui-update-up-to-date = Oku Slides має найновішу версію.
ui-update-check = Перевірити оновлення…
ui-about = Про Oku Slides
ui-about-version = Версія { $version }
ui-about-changelog = Що нового
ui-about-breaking = несумісно
ui-about-close = Закрити

ui-shortcut-theme = тема, теми, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Посібники для агентів
ui-guides-edit = Як редагувати
ui-guides-use = Як користуватися
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Вбудований
ui-guides-origin-local = Ваш
ui-guides-origin-received = Отриманий
ui-guides-approve = Схвалити цей посібник
ui-guides-awaiting = Не передається агенту, доки ви його не схвалите.
ui-guides-awaiting-mixed = Щоб схвалити, скасуйте свої правки цих посібників або перепишіть чи очистьте посібник, який досі чекає.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Ця презентація містить пакети або теми
ui-received-intro = Перевірте, що містить кожен. Нічого не потрапить до бібліотеки і жоден посібник не дійде до агента без вашого підтвердження.
ui-received-offline = Пакети й теми не можуть читати ваші файли чи мережу.
ui-received-add = Додати до моєї бібліотеки
ui-received-approve = Схвалити посібники
ui-received-dismiss = Гаразд
ui-received-later = Пізніше
ui-received-install = Буде додано до вашої бібліотеки
ui-received-kind-widgets = Віджети
ui-received-kind-layouts = Макети
ui-received-kind-theme = Тема
ui-received-relation-new-pack = Новий пакет
ui-received-relation-new-version = Нова версія
ui-received-relation-held = Уже у вашій бібліотеці
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Простір імен: { $namespace }
ui-received-items = Вміст: { $names }
ui-received-more = { $names } і ще { $count }
ui-received-requires = Потрібно: { $names }
ui-received-tokens = Токени: { $names }
ui-received-fonts = Шрифти: { $names }
ui-received-profiles = { $count ->
    [one] { $count } профіль макета
    [few] { $count } профілі макета
    [many] { $count } профілів макета
   *[other] { $count } профілі макета
  }
ui-received-code = Код Typst: { NUMBER($kb) } КБ
ui-trace-gone = Цей елемент більше не існує
ui-inspector = Інспектор
ui-inspector-data = Дані
ui-inspector-no-theme = Без теми
ui-inspector-offer = Запропоновано агентом
ui-data-pane = Дані
ui-data-pane-close = Закрити дані
ui-data-pane-resize = Змінити розмір даних
ui-data-pane-maximize = Розгорнути дані
ui-data-pane-restore = Згорнути дані
ui-data-shared-by = Спільні дані · { $count ->
    [one] { $count } подання
    [few] { $count } подання
    [many] { $count } подань
   *[other] { $count } подання
}
ui-data-tab = Дані
ui-data-add = Додати дані
ui-data-rename = Перейменувати
ui-data-remove = Видалити
ui-data-column-type = Тип стовпця
ui-data-type-text = Текст
ui-data-type-number = Число
ui-data-type-integer = Ціле число
ui-data-type-bool = Так/ні
ui-data-type-date = Дата
ui-data-views = { $count ->
    [one] { $count } подання
    [few] { $count } подання
    [many] { $count } подань
   *[other] { $count } подання
}
ui-data-unused = Не використовуються
ui-data-size = Стовпці: { $columns } · Рядки: { $rows }
ui-data-page = Рядки { $first }–{ $last } з { $total }
ui-data-previous = Попередні рядки
ui-data-next = Наступні рядки
ui-data-open = Відкрити дані
ui-data-add-query = Додати запит
ui-data-kind-manual = Введено вручну
ui-data-kind-query = Запит
ui-data-state-pending = Обчислюється…
ui-data-state-ready = Готово
ui-data-state-failed = Помилка
ui-data-query-sql = SQL-запит
ui-data-query-apply = Застосувати
ui-data-query-inputs = Читає:
ui-data-query-edit = Змінити запит
ui-data-tags-title = Мітки
ui-data-tags-add = Позначити цю версію
ui-data-tags-name = Назва мітки
ui-data-tags-remove = Видалити мітку «{ $name }»
ui-data-tags-previous = Читається через PREVIOUS
ui-data-tags-unreadable = Історії тут немає
ui-themes = Теми
ui-offer-open = Відкрити: { $title }
ui-offer-settings = Запропоновані налаштування: { $title }
ui-knowledge-awaiting = { $count ->
    [one] У цій презентації { $count } файл знань, який ви не схвалили
    [few] У цій презентації { $count } файли знань, які ви не схвалили
    [many] У цій презентації { $count } файлів знань, які ви не схвалили
   *[other] У цій презентації { $count } файлу знань, які ви не схвалили
  }: агент не може їх прочитати.
ui-knowledge-review = Переглянути…
ui-knowledge-over-limit = База знань перевищує свої ліміти ({ $limits }). Повернути її в межі можна лише видаленням файлів: попросіть агента видалити деякі.
ui-knowledge-limit-too-many-files = забагато файлів
ui-knowledge-limit-file-too-large = завеликий файл
ui-knowledge-limit-total-too-large = завеликий загальний розмір
ui-knowledge-dialog-title = Отримані знання
ui-knowledge-size = { NUMBER($kb) } КБ
ui-knowledge-show = Показати
ui-knowledge-hide = Сховати
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } прихований символ показано як ⟨U+…⟩.
    [few] { $count } приховані символи показано як ⟨U+…⟩.
    [many] { $count } прихованих символів показано як ⟨U+…⟩.
   *[other] { $count } прихованого символу показано як ⟨U+…⟩.
  }
ui-knowledge-approve = Схвалити
ui-knowledge-too-large = Цей файл завеликий для схвалення: видаліть його.
ui-knowledge-more = { $count ->
    [one] Ще { $count } файл не показано у списку.
    [few] Ще { $count } файли не показано у списку.
    [many] Ще { $count } файлів не показано у списку.
   *[other] Ще { $count } файлу не показано у списку.
  }
ui-knowledge-close = Закрити
ui-knowledge-link-broken = Цього файлу немає в базі знань.
ui-knowledge-tree-label = Файли знань
ui-knowledge-empty = У цій презентації ще немає знань.
ui-knowledge-awaiting-badge = Очікує схвалення
ui-knowledge-file-gone = Файл { $path } вилучено з бази знань.
ui-knowledge-trace-gone = Цього файлу більше немає в базі знань
ui-knowledge-truncated = Решту цього файлу ({ NUMBER($kb) } КБ) не показано.
ui-knowledge-in-history = База знань недоступна під час перегляду історії.
ui-knowledge-header-invalid = Не вдається прочитати frontmatter цього файлу: показано вихідний текст.
ui-markdown-failed = Не вдалося показати цей текст.
ui-markdown-link-blocked = Це посилання не можна відкрити звідси.
ui-knowledge-close-file = Закрити файл
ui-knowledge-open-files = Відкриті файли
ui-knowledge-header-type = Тип
ui-knowledge-header-status = Статус
ui-knowledge-header-tags = Теги
ui-knowledge-header-generated = Створено
ui-knowledge-header-verified = Перевірено
ui-knowledge-header-stale = Застаріло
ui-knowledge-header-sources = Джерела
ui-knowledge-tab-title = { $name } — Знання
ui-data-canvas-tab-title = { $name } — Дані
ui-knowledge-open = База знань
ui-knowledge-open-failed = Не вдалося показати базу знань.
ui-tab-open-data-canvas = Полотно даних
ui-data-canvas-in-history = Презентація показує історію: полотно даних повернеться, коли історію закрито.
ui-data-canvas-graph-failed = Не вдалося прочитати граф даних.
ui-data-canvas-reveal-failed = Не вдалося показати слайд.
ui-data-canvas-previous = попередня версія
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Граф даних
ui-data-canvas-aria-node = Натисніть Enter або Пробіл, щоб вибрати вузол.
ui-data-canvas-aria-edge = Натисніть Enter або Пробіл, щоб вибрати зв'язок.
ui-data-canvas-controls = Керування полотном
ui-data-canvas-zoom-in = Збільшити
ui-data-canvas-zoom-out = Зменшити
ui-data-canvas-fit = Вписати у вікно
ui-data-canvas-minimap = Оглядова карта
ui-data-canvas-derive = Нові похідні дані
ui-data-canvas-derive-more = Також вибрано: { $count }
ui-data-canvas-expand = Завжди показувати таблицю
ui-data-canvas-columns = Стовпці
ui-data-picker-title = Які дані?
ui-data-picker-keys = ↑ ↓ — перегляд · Enter — вибрати · Esc — скасувати
ui-data-picker-list = Дані презентації
ui-data-picker-new = Нові дані
ui-data-picker-failed = Не вдалося прочитати дані презентації.
ui-data-picker-old-chart = Пакет Base цієї презентації старший за дані: оновіть його в розділі «Пакети презентації», щоб вибрати дані цієї діаграми.
