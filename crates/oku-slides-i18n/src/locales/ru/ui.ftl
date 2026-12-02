# Интерфейс приложения (React). Загружается ui/src/i18n.ts через запрос «messages».
ui-loading = Загрузка…

## Документ

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · набор макетов
   *[other] { $name } · набор виджетов
}
ui-title-rename = Переименовать презентацию
ui-title-field = Название презентации
ui-status-unsaved = есть несохранённые изменения
ui-status-saved = сохранено
ui-status-never-saved = ещё не сохранено
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } макет
        [few] { $count } макета
        [many] { $count } макетов
       *[other] { $count } макета
    }
   *[other] { $count ->
        [one] { $count } виджет
        [few] { $count } виджета
        [many] { $count } виджетов
       *[other] { $count } виджета
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } слайд
    [few] { $count } слайда
    [many] { $count } слайдов
   *[other] { $count } слайда
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } предупреждение
    [few] { $count } предупреждения
    [many] { $count } предупреждений
   *[other] { $count } предупреждения
}
ui-warnings-more = { $count ->
    [one] ещё { $count } предупреждение
    [few] ещё { $count } предупреждения
    [many] ещё { $count } предупреждений
   *[other] ещё { $count } предупреждения
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Презентация: { $text }
ui-confirm-quit-pack = Выйти, не сохранив изменённый набор?
ui-confirm-quit-theme = Выйти, не сохранив изменённую тему?
ui-confirm-quit-read-only-theme = { $theme } нельзя сохранить здесь. Закрыть эту вкладку и потерять её изменения?
ui-confirm-update-opener = Обновить «{ $deck }» до этой версии набора «{ $pack }»?
ui-confirm-update-opener-copy = Перевести «{ $deck }» на копию «{ $pack }»?
ui-confirm-update-opener-theme = Обновить «{ $deck }» до этой версии темы «{ $pack }»?
ui-close-writes-pending = Эта вкладка ещё сохраняет: закройте её снова через мгновение.
ui-confirm-close-writes-pending = Эта вкладка ещё сохраняет. Всё равно закрыть её и потерять то, что не сохранено?
ui-confirm-close-writes-pending-linked = Эта вкладка ещё сохраняет, и эти вкладки наборов закроются вместе с ней без сохранения: { $tabs }. Всё равно закрыть их и потерять то, что не сохранено?
ui-confirm-close-tab-writes-pending = Вкладка «{ $tab }» ещё сохраняет. Всё равно закрыть её и потерять то, что не сохранено?
ui-confirm-quit-read-only-pack = { $pack } нельзя сохранить здесь. Закрыть эту вкладку и потерять её изменения? Чтобы сохранить их, попросите агента сохранить его как новый набор.
ui-confirm-discard-ok = Закрыть без сохранения
ui-confirm-update-ok = Обновить
ui-confirm-update-later = Не сейчас

## Уведомления

ui-toast-copied = Копия сохранена
ui-toast-field-gone = Поле, которое вы редактировали, больше не существует: введённый текст потерян.
ui-toast-edit-replaced = Этот текст изменился, пока вы его редактировали: ваша версия его заменила. «Отменить» вернёт другую.

## Панель инструментов

ui-toolbar-undo = Отменить
ui-toolbar-undo-label = Отменить: { $label }
ui-toolbar-redo = Повторить
ui-toolbar-redo-label = Повторить: { $label }
ui-divider-pile = Ширина стопки слайдов
ui-divider-notes = Ширина ленты агента
ui-toolbar-theme = Тема
ui-toolbar-finish = Готово
ui-pack-deck-only = Сохраняется только в этой презентации
ui-toolbar-open = Открыть
ui-menu = Меню
ui-menu-new-widget-pack = Новый пакет виджетов
ui-menu-new-layout-pack = Новый пакет макетов
ui-menu-new-theme = Новая тема
ui-toolbar-add-label = Добавить на слайд
ui-side-packs = Пакеты презентации
ui-side-packs-update = Пакеты презентации — доступны обновления
ui-side-panel = Боковая панель
ui-side-fold = Свернуть боковую панель
ui-side-unfold = Развернуть боковую панель
ui-toolbar-history = Показать историю
ui-toolbar-thumbs-show = Показать миниатюры
ui-toolbar-thumbs-hide = Скрыть миниатюры
ui-toolbar-remove-slide = Удалить слайд
ui-toolbar-remove-hint = Слайд { $n } · отменить: ⌘Z

## Подписи отмены

ui-undo-add-widget = Добавить «{ $name }»
ui-undo-new-slide = Новый слайд: { $name }
ui-undo-move-slide = Переместить слайд
ui-undo-remove-slide = Удалить слайд
ui-undo-remove = Удалить
ui-undo-paste = Вставить
ui-undo-place-on-grid = Разместить на сетке
ui-undo-move-on-grid = Переместить по сетке
ui-undo-resize-on-grid = Изменить размер по сетке
ui-undo-change-anchor = Изменить привязку
ui-undo-move = Переместить
ui-undo-resize = Изменить размер
ui-undo-edit-slide = Изменить слайд
ui-undo-rename-pack = Переименовать набор
ui-undo-rename-deck = Переименовать презентацию

## Стопка слайдов

ui-pile-slides = Слайды
ui-pile-layouts = Макеты
ui-pile-add-slide = Новый слайд
ui-pile-drag-hint = Перетащите для перемещения · ⌥↑ ⌥↓
ui-slide-alt = Слайд { $n }

## Сцена

ui-stage-rendering = Отрисовка…
ui-stage-elements = Элементы слайда
ui-stage-fields = Поля слайда
ui-stage-edit-text = Изменить текст
ui-stage-hint-plain = Enter или Tab — к следующему · Esc — отменить
ui-stage-hint-rich = Tab — к следующему · ⌘ Enter — подтвердить · «- » для пункта списка · «# » для заголовка · ⌘B жирный, ⌘I курсив, ⌘K ссылка
ui-field = { $kind ->
    [title] Заголовок
    [subtitle] Подзаголовок
    [kicker] Надзаголовок
    [text] Текст
    [body] Основной текст
    [author] Автор
    [date] Дата
    [organization] Организация
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Текст
    [card] Карточка
    [image] Изображение
    [shape] Фигура
    [chart] Диаграмма
    [table] Таблица
    [stack] Стопка
   *[other] { $kind }
}
ui-grid-cell = стб. { $cols } · стр. { $rows }
ui-ghost-zone = Зона

## Заметки к слайду

ui-notes = Инструменты слайда
ui-stepper-less = { $label }: на один меньше
ui-stepper-more = { $label }: на один больше
ui-list-item = элемент
ui-list-add = Добавить { $item }
ui-list-remove = Удалить { $item }
ui-list-move = Переместить { $item }
ui-list-full = Список заполнен ({ $max })
ui-list-data-header = Данные списка
ui-list-data-shared = Используются в { $count ->
    [one] { $count } представлении
    [few] { $count } представлениях
    [many] { $count } представлениях
   *[other] { $count } представления
}
ui-list-data-bind = Данные
ui-list-data-read-only = Из запроса: только чтение
ui-list-cell-refused = Это значение не подходит для поля, поэтому слайд здесь ничего не показывает. Измените его, чтобы исправить.
ui-list-cell-refused-query = Это значение не подходит для поля, поэтому слайд здесь ничего не показывает. Его определяет запрос.
ui-list-cell-refused-unread = Это значение не подходит для поля и слишком длинное, чтобы показать его здесь.
ui-list-cell-refused-empty = (отклонённое значение)
ui-list-cell-refused-asset = Этот файл не подходит для поля, поэтому слайд здесь ничего не показывает.
ui-list-cells-refused-more = { $count ->
    [one] Ещё { $count } ячейка не подходит
    [few] Ещё { $count } ячейки не подходят
    [many] Ещё { $count } ячеек не подходят
   *[other] Ещё { $count } ячейки не подходят
}
ui-undo-list-move = Переместить { $item }
ui-agent-color-other = Другой цвет
ui-agent-thread = Агент
ui-agent-new-conversation = Новый разговор
ui-agent-undo-turn = Отменить этот ход
ui-agent-detach = Открыть агента в отдельном окне
ui-agent-attach = Вернуть агента в главное окно
ui-agent-window-empty = Для этой вкладки нет агента
ui-agent-kept-in-draft = Некуда вставить: текст сохранён в черновике
ui-agent-panel-missing = Агент не готов: текст сохранён в черновике
ui-agent-md-table = Прокручиваемая таблица
ui-draft = Черновик
ui-draft-send = Отправить агенту
ui-draft-send-title = Отправить агенту (⌘↩)
ui-draft-discard = Удалить
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Вложения
ui-draft-remove-image = Убрать это изображение
ui-attachment-remove = Убрать { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } МБ
   *[kb] { NUMBER($size) } КБ
}
ui-attach-empty = { $name } пуст.
ui-attach-too-large = { $name } превышает ограничение в { NUMBER($mb) } МБ.
ui-attach-too-many-images = В черновике уже максимум изображений ({ $max }).
ui-attach-too-many-documents = В черновике уже максимум документов ({ $max }).
ui-attach-not-ready = Вложения ещё не готовы: попробуйте чуть позже.
ui-attach-too-many-files = Слишком много файлов сразу: предел — { $max }.
ui-image-drop-insecure = Эта страница не может размещать изображения: откройте её в приложении или по локальному адресу.
ui-image-drop-too-large = Вместе эти изображения превышают ограничение в { NUMBER($mb) } МБ.
ui-image-drop-no-room = На этом слайде нет места для изображения.
ui-image-drop-not-image = На слайд можно перетащить только изображения PNG, JPEG, GIF и WebP.
ui-image-drop-shrunk = { $count ->
    [one] { $count } изображение уменьшено, чтобы уложиться в ограничение размера.
    [few] { $count } изображения уменьшены, чтобы уложиться в ограничение размера.
   *[other] { $count } изображений уменьшено, чтобы уложиться в ограничение размера.
}
ui-image-drop-animated = { $name } анимировано и превышает ограничение в { NUMBER($mb) } МБ: при уменьшении останется только первый кадр.
ui-image-drop-unreadable = Не удаётся прочитать { $name } как изображение.
ui-attach-files = Прикрепить файлы
ui-draft-send-needs-text = Скажите, что с ним сделать
ui-agent-state-idle = Агент
ui-agent-state-starting = Агент запускается…
ui-agent-state-working = Агент работает…
ui-agent-dock = В процессе
ui-agent-jump = ↓ Текущий ход
ui-agent-tool-input = Аргументы
ui-agent-tool-output = Результат
ui-agent-sheet = Вопрос агента
ui-agent-sheet-keys = 1–4 выбрать · Enter подтвердить · E изменить · Esc отменить
ui-agent-variants = Варианты
ui-agent-drawer-keys = Щелчок или 1–4 · Esc закрывает
ui-agent-confirm = Подтверждение агента

## Диктовка

ui-dictation = Диктовка
ui-dictation-start = Диктовать
ui-dictation-start-title = Диктовать (⌘D)
ui-dictation-type = Написать агенту
ui-dictation-type-title = Написать агенту (⌘K)
ui-dictation-agent-stop = Остановить агента (⌘⇧D или Esc)
ui-dictation-agent-working = Агент работает…
ui-dictation-agent-working-hint = ⌘⇧D или Esc остановит его
ui-dictation-finish = Завершить диктовку
ui-dictation-finish-title = Завершить (⌘D)
ui-dictation-finish-send-title = Завершить и отправить (⌘D)
ui-dictation-cancel = Отмена
ui-dictation-preparing = Подготовка диктовки…
ui-dictation-heard-nothing = Ничего не слышно: говорите чуть ближе к микрофону
ui-dictation-to-cursor = в позицию курсора
ui-dictation-to-draft = в черновик
ui-dictation-downloading = Загрузка модели { $name }
ui-dictation-download-progress = { $percent }% · { $received } из { $total } · только один раз
ui-dictation-listening = Слушаю · { $time }
ui-dictation-transcribing = Распознаю последнюю фразу…
ui-dictation-stop-in = Остановка через { $duration }
ui-dictation-speak = Говорите, текст появится здесь…
ui-dictation-auto-stop = остановится после { $duration } тишины
ui-dictation-to-download = { $size } для загрузки
ui-dictation-settings = Настройки
ui-dictation-language-auto = Автоопределение
ui-dictation-model-unavailable = Язык не поддерживается
ui-dictation-api-key-missing = { $var } не задана
ui-hands-free-on = Прослушивание без рук включено
ui-hands-free-pause = Приостановить или возобновить прослушивание без рук (⌘D)
ui-hands-free-paused = Прослушивание без рук приостановлено
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } с
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } ГБ
ui-size-mb = { $value } МБ

## Выбор шаблона

ui-picker-new-slide = Новый слайд
ui-picker-set-mine = { $name } · мои
ui-picker-set-received = { $name } · полученные
ui-picker-keys = ← → — листать · Enter — добавить · Esc — закрыть
ui-picker-close = Закрыть
ui-picker-list = Макеты
ui-widget-picker-filter = Фильтр по имени, подписи или описанию
ui-widget-picker-empty = Нет виджетов, подходящих под «{ $query }».
ui-widget-picker-list = Виджеты
ui-widget-picker-keys = Стрелки — просмотр · Enter — добавить · Esc — закрыть

## Диаграмма

ui-chart-panel = Диаграмма
ui-chart-kinds = Тип диаграммы
ui-chart-kind = { $kind ->
    [line] Линии
    [pie] Круговая
    [scatter] Точечная
    [radar] Лепестковая
    [waterfall] Каскад
   *[bar] Столбцы
}
ui-chart-no-data = У этой диаграммы нет таблицы данных.
ui-chart-options = Параметры диаграммы
ui-chart-stack = С накоплением
ui-chart-waterfall-hint = Отметьте «Итого» для столбца итога.
ui-chart-waterfall-hint-colors = Цвет столбца выбирается в конце его строки.
ui-chart-colors = Цвета рядов
ui-chart-color-of = Цвет ряда { $name }
ui-chart-color-auto = Автоматически
ui-chart-color-pick = Цвет { $n }
ui-chart-row-color-header = Цвет столбца
ui-chart-row-color-of = Цвет столбца строки { $row }
ui-chart-column-name = Название столбца { $col }
ui-chart-remove-column = Удалить столбец
ui-chart-cell = Строка { $row }, столбец { $col }
ui-chart-remove-row = Удалить строку
ui-chart-add-row = Строка
ui-chart-add-column = Столбец
ui-chart-series = Ряд { $n }

## Таблица

ui-table-panel = Таблица
ui-table-options = Параметры таблицы
ui-table-header-row = Строка заголовков
ui-table-header-column = Первый столбец как заголовок
ui-table-striped = Полосатые строки
ui-table-alignment = Выравнивание столбцов
ui-table-align-of = Выравнивание: { $name }
ui-table-align = { $align ->
    [start] По началу
    [center] По центру
    [end] По концу
   *[auto] Автоматически
}
ui-table-column = Столбец { $n }
ui-table-no-data = В этой таблице нет данных.
ui-show-as = Показать как
ui-show-as-table = Показать в виде таблицы
ui-show-as-chart = Показать в виде диаграммы

## Файлы

ui-file-open-prompt = Путь к файлу для открытия (.oku-slides.pdf, .json или .pptx)
ui-file-filter-presentations = Презентации
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Сохранить как (полный путь)

## Вкладки

ui-tabs = Открытые презентации
ui-tab-new = Новая вкладка
ui-tab-close = Закрыть вкладку
ui-tab-unsaved = Несохранённые изменения
ui-tab-kind-pack = { $title }, набор{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, тема{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Тема
ui-preview-theme = Тема предпросмотра
ui-preview-label = Предпросмотр:
ui-preview-span = Ячейка предпросмотра
ui-preview-span-full = Вся ширина
ui-preview-span-half = Половина
ui-preview-span-third = Треть
ui-tab-move-new-window = Переместить в новое окно
ui-tab-move-to = Переместить в окно { $n }
ui-tab-close-others = Закрыть другие вкладки
ui-close-cancel = Отмена
ui-disk-replaced-question = { $file } на диске заменён другой презентацией.
ui-disk-replaced-overwrite = Перезаписать
ui-disk-replaced-save-as = Сохранить как…
ui-same-deck-question = { $file } — версия презентации, открытой во вкладке «{ $title }».
ui-same-deck-merge = Объединить в этой вкладке
ui-same-deck-apart = Открыть отдельно
ui-history = История
ui-history-version = Версия от { $date }
ui-history-restore = Восстановить
ui-history-close = Закрыть историю
ui-history-anonymous = Аноним
ui-history-slider = Версии презентации
ui-history-removed-since = удалён с тех пор
ui-history-changed-since = изменён с тех пор
ui-history-added-since = слайдов добавлено с тех пор: { $count }
ui-help = Справка
ui-help-caption = Слайд { $index } из { $count } · только чтение
ui-slide-previous = Предыдущий слайд
ui-slide-next = Следующий слайд
ui-present = Презентация
ui-present-slide = Слайд { $index } из { $count }
ui-present-screen = Показать на весь экран
ui-help-close = Закрыть справку
ui-help-search = Поиск по справке
ui-help-search-placeholder = Поиск…
ui-help-search-empty = Ничего не найдено
ui-help-search-count = Результатов: { $count }
ui-widgets-common = Общее
ui-widgets-new = Новый виджет
ui-widgets-name = Имя виджета (строчные буквы, цифры и дефисы)
ui-layouts-name = Имя макета (строчные буквы, цифры и дефисы)
ui-widgets-name-taken = Это имя уже занято
ui-widgets-name-letter = Имя должно начинаться с буквы
ui-widgets-empty = В этом пакете пока нет виджетов.
ui-layouts-new = Новый макет
ui-layouts-empty = В этом пакете пока нет макетов.
ui-confirm-delete-ok = Удалить
ui-widgets-preview = Предпросмотр виджета
ui-widgets-no-preview = Нет предпросмотра
ui-widgets-field-bound = Связано с презентацией: здесь только для чтения
ui-widgets-source = Исходный код
ui-widgets-settings-tab = Параметры
ui-widgets-unsaved = Не сохранено
ui-widgets-in-error = Виджеты с ошибками
ui-widgets-none-in-error = Нет виджетов с ошибками
ui-widgets-open = Открыть виджет { $name }
ui-widgets-delete-named = Удалить { $name }
ui-widgets-confirm-delete = Удалить виджет «{ $name }»?
ui-layouts-confirm-delete = Удалить макет «{ $name }»?
ui-pile-menu = Действия для { $name }
ui-pile-menu-rename = Переименовать
ui-pile-menu-delete = Удалить
ui-pile-menu-duplicate = Дублировать
ui-pack-pile-hint = Перетащите для перемещения · ⌥↑ ⌥↓ · Дважды щёлкните или нажмите F2, чтобы переименовать
ui-theme-name = Название темы
ui-theme-unsaved = Изменения темы не сохранены
ui-widgets-removed-by-agent = Агент удалил виджет { $name }.
ui-layouts-removed-by-agent = Агент удалил макет { $name }.

## Импортировать

ui-import-title = Импорт презентации PowerPoint
ui-import-mode = Режим импорта
ui-import-hifi = Точная копия
ui-import-hifi-note = Сохраняет вид оригинала с темой и макетами, созданными для этой презентации.
ui-import-retrofit = Использовать мои макеты
ui-import-retrofit-note = Пересобирает слайды на наборах макетов и теме из библиотеки.
ui-import-layout-packs = Наборы макетов
ui-import-theme-default = Тема по умолчанию
ui-import-no-packs = В библиотеке нет набора макетов.
ui-import-tune = Доработать с агентом
ui-import-tune-note = Агент сравнивает каждый слайд с оригиналом и исправляет расхождения.
ui-import-tune-note-retrofit = Агент сравнивает каждый слайд с оригиналом и создаёт виджеты для фигур, которые ваши макеты не показывают.
ui-import-tune-unavailable = Нет доступного агента: { $reason }
ui-import-submit = Импортировать
ui-import-busy = Импорт…
ui-import-dismiss-waiting = Пропустить ожидающие файлы ({ $count })
ui-update-available = Доступна версия Oku Slides { $version }.
ui-update-install = Установить и перезапустить
ui-update-see-release = Посмотреть релиз
ui-update-later = Позже
ui-update-notice-close = Закрыть
ui-update-installing = Загрузка обновления… { $percent }%
ui-update-downloading = Загрузка обновления…
ui-update-up-to-date = Oku Slides обновлён до последней версии.
ui-update-check = Проверить обновления…
ui-about = Об Oku Slides
ui-about-version = Версия { $version }
ui-about-changelog = Что нового
ui-about-breaking = несовместимо
ui-about-close = Закрыть

ui-shortcut-theme = тема, темы, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Руководства для агентов
ui-guides-edit = Как редактировать
ui-guides-use = Как использовать
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Встроенное
ui-guides-origin-local = Ваше
ui-guides-origin-received = Полученное
ui-guides-approve = Одобрить это руководство
ui-guides-awaiting = Не передаётся агенту, пока вы его не одобрите.
ui-guides-awaiting-mixed = Чтобы одобрить, отмените свои правки этих руководств или перепишите либо очистите руководство, которое всё ещё ждёт.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Эта презентация содержит пакеты или темы
ui-received-intro = Проверьте, что содержит каждый. Ничего не попадёт в библиотеку и ни одно руководство не дойдёт до агента без вашего подтверждения.
ui-received-offline = Пакеты и темы не могут читать ваши файлы или сеть.
ui-received-add = Добавить в мою библиотеку
ui-received-approve = Одобрить руководства
ui-received-dismiss = ОК
ui-received-later = Позже
ui-received-install = Будет добавлен в вашу библиотеку
ui-received-kind-widgets = Виджеты
ui-received-kind-layouts = Макеты
ui-received-kind-theme = Тема
ui-received-relation-new-pack = Новый пакет
ui-received-relation-new-version = Новая версия
ui-received-relation-held = Уже в вашей библиотеке
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Пространство имён: { $namespace }
ui-received-items = Содержимое: { $names }
ui-received-more = { $names } и ещё { $count }
ui-received-requires = Требуется: { $names }
ui-received-tokens = Токены: { $names }
ui-received-fonts = Шрифты: { $names }
ui-received-profiles = { $count ->
    [one] { $count } профиль макета
    [few] { $count } профиля макета
    [many] { $count } профилей макета
   *[other] { $count } профиля макета
  }
ui-received-code = Код Typst: { NUMBER($kb) } КБ
ui-trace-gone = Этот элемент больше не существует
ui-inspector = Инспектор
ui-inspector-data = Данные
ui-inspector-no-theme = Без темы
ui-inspector-offer = Предложено агентом
ui-data-pane = Данные
ui-data-pane-close = Закрыть данные
ui-data-pane-resize = Изменить размер данных
ui-data-pane-maximize = Развернуть данные
ui-data-pane-restore = Свернуть данные
ui-data-shared-by = Общие данные · { $count ->
    [one] { $count } представление
    [few] { $count } представления
    [many] { $count } представлений
   *[other] { $count } представления
}
ui-data-tab = Данные
ui-data-add = Добавить данные
ui-data-rename = Переименовать
ui-data-remove = Удалить
ui-data-column-type = Тип столбца
ui-data-type-text = Текст
ui-data-type-number = Число
ui-data-type-integer = Целое число
ui-data-type-bool = Да/нет
ui-data-type-date = Дата
ui-data-views = { $count ->
    [one] { $count } представление
    [few] { $count } представления
    [many] { $count } представлений
   *[other] { $count } представления
}
ui-data-unused = Не используются
ui-data-size = Столбцы: { $columns } · Строки: { $rows }
ui-data-page = Строки { $first }–{ $last } из { $total }
ui-data-previous = Предыдущие строки
ui-data-next = Следующие строки
ui-data-open = Открыть данные
ui-data-add-query = Добавить запрос
ui-data-kind-manual = Введены вручную
ui-data-kind-query = Запрос
ui-data-state-pending = Вычисляется…
ui-data-state-ready = Готов
ui-data-state-failed = Ошибка
ui-data-query-sql = SQL-запрос
ui-data-query-apply = Применить
ui-data-query-inputs = Читает:
ui-data-query-edit = Изменить запрос
ui-data-tags-title = Метки
ui-data-tags-add = Отметить эту версию
ui-data-tags-name = Название метки
ui-data-tags-remove = Удалить метку «{ $name }»
ui-data-tags-previous = Читается через PREVIOUS
ui-data-tags-unreadable = Истории здесь нет
ui-themes = Темы
ui-offer-open = Открыть: { $title }
ui-offer-settings = Предложенные настройки: { $title }
ui-knowledge-awaiting = { $count ->
    [one] В этой презентации { $count } файл знаний, который вы не одобрили
    [few] В этой презентации { $count } файла знаний, которые вы не одобрили
    [many] В этой презентации { $count } файлов знаний, которые вы не одобрили
   *[other] В этой презентации { $count } файла знаний, которые вы не одобрили
  }: агент не может их прочитать.
ui-knowledge-review = Просмотреть…
ui-knowledge-over-limit = База знаний превышает свои лимиты ({ $limits }). Вернуть её в пределы можно только удалением файлов: попросите агента удалить некоторые.
ui-knowledge-limit-too-many-files = слишком много файлов
ui-knowledge-limit-file-too-large = слишком большой файл
ui-knowledge-limit-total-too-large = слишком большой общий размер
ui-knowledge-dialog-title = Полученные знания
ui-knowledge-size = { NUMBER($kb) } КБ
ui-knowledge-show = Показать
ui-knowledge-hide = Скрыть
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } скрытый символ показан как ⟨U+…⟩.
    [few] { $count } скрытых символа показаны как ⟨U+…⟩.
    [many] { $count } скрытых символов показаны как ⟨U+…⟩.
   *[other] { $count } скрытого символа показаны как ⟨U+…⟩.
  }
ui-knowledge-approve = Одобрить
ui-knowledge-too-large = Этот файл слишком велик для одобрения: удалите его.
ui-knowledge-more = { $count ->
    [one] Ещё { $count } файл не показан в списке.
    [few] Ещё { $count } файла не показаны в списке.
    [many] Ещё { $count } файлов не показаны в списке.
   *[other] Ещё { $count } файла не показаны в списке.
  }
ui-knowledge-close = Закрыть
ui-knowledge-link-broken = Этого файла нет в базе знаний.
ui-knowledge-tree-label = Файлы знаний
ui-knowledge-empty = В этой презентации пока нет знаний.
ui-knowledge-awaiting-badge = Ожидает одобрения
ui-knowledge-file-gone = Файл { $path } удалён из базы знаний.
ui-knowledge-trace-gone = Этого файла больше нет в базе знаний
ui-knowledge-truncated = Остаток этого файла ({ NUMBER($kb) } КБ) не показан.
ui-knowledge-in-history = База знаний недоступна во время просмотра истории.
ui-knowledge-header-invalid = Не удаётся прочитать frontmatter этого файла: показан исходный текст.
ui-markdown-failed = Не удалось показать этот текст.
ui-markdown-link-blocked = Эту ссылку нельзя открыть отсюда.
ui-knowledge-close-file = Закрыть файл
ui-knowledge-open-files = Открытые файлы
ui-knowledge-header-type = Тип
ui-knowledge-header-status = Статус
ui-knowledge-header-tags = Теги
ui-knowledge-header-generated = Создано
ui-knowledge-header-verified = Проверено
ui-knowledge-header-stale = Устарело
ui-knowledge-header-sources = Источники
ui-knowledge-tab-title = { $name } — Знания
ui-data-canvas-tab-title = { $name } — Данные
ui-knowledge-open = База знаний
ui-knowledge-open-failed = Не удалось показать базу знаний.
ui-tab-open-data-canvas = Холст данных
ui-data-canvas-in-history = Презентация показывает историю: холст данных вернётся, когда история закроется.
ui-data-canvas-graph-failed = Не удалось прочитать граф данных.
ui-data-canvas-reveal-failed = Не удалось показать слайд.
ui-data-canvas-previous = предыдущая версия
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Граф данных
ui-data-canvas-aria-node = Нажмите Enter или Пробел, чтобы выбрать узел.
ui-data-canvas-aria-edge = Нажмите Enter или Пробел, чтобы выбрать связь.
ui-data-canvas-controls = Управление холстом
ui-data-canvas-zoom-in = Увеличить
ui-data-canvas-zoom-out = Уменьшить
ui-data-canvas-fit = Вписать в окно
ui-data-canvas-minimap = Обзорная карта
ui-data-canvas-derive = Новые производные данные
ui-data-canvas-derive-more = Также выбрано: { $count }
ui-data-canvas-expand = Всегда показывать таблицу
ui-data-canvas-columns = Столбцы
ui-data-picker-title = Какие данные?
ui-data-picker-keys = ↑ ↓ — выбор · Enter — подтвердить · Esc — отмена
ui-data-picker-list = Данные презентации
ui-data-picker-new = Новые данные
ui-data-picker-failed = Не удалось прочитать данные презентации.
ui-data-picker-old-chart = Пакет Base этой презентации старше данных: обновите его в разделе «Пакеты презентации», чтобы выбрать данные этой диаграммы.
