op-slide-not-found = Слайд не найден: { $subject }
op-element-not-found = Элемент не найден: { $subject }
op-duplicate-id = Идентификатор уже используется: { $subject }
op-index-out-of-range = Позиция вне допустимого диапазона
op-invalid-value = Недопустимое значение для { $subject }
op-invalid-value-because = Недопустимое значение для { $subject }: { $reason }
op-value-no-value = у параметра нет значения
op-value-grid-tracks = в сетке от 1 до 24 столбцов и строк
op-value-bad-item-id = идентификатор пункта — непустой текст без «/»
op-value-missing-item-id = у каждого пункта должен быть идентификатор
op-value-too-deep = элементы вложены слишком глубоко
op-value-empty-path = путь пуст
op-value-not-text = ожидается текст или null
op-value-empty-frame = ширина и высота должны быть больше 0
op-value-blocks-off-grid = слоты потока раскладывает слайд, а сетка их скрывает; сначала переместите каждый элемент в свободный слот
op-value-outside-grid = ячейка вне сетки
op-value-not-tokens = ожидается объект или null
op-value-not-a-slot = этот параметр не является слотом
op-value-out-of-bounds = число вне допустимого диапазона
op-value-unreadable = значение имеет неожиданную форму
op-value-valign = ожидается top, middle или bottom
op-value-weight = ожидается целое число от 100 до 900
op-value-path = путь состоит из команд M, L, C, Q и Z с их числами и начинается с M
knowledge-path-empty = путь пуст
knowledge-path-not-absolute = путь должен начинаться с /
knowledge-path-bad-segment = сегмент пуст, заканчивается точкой или содержит символ, кроме a-z, 0-9, точки, подчёркивания и дефиса
knowledge-path-dot-segment = сегмент не должен начинаться с точки
knowledge-path-reserved = сегмент является зарезервированным системным именем
knowledge-path-too-deep = в пути слишком много сегментов
knowledge-path-too-long = путь слишком длинный
knowledge-path-not-markdown = имя файла должно заканчиваться на .md
knowledge-frontmatter-missing = файл должен начинаться с блока заголовка между ---
knowledge-frontmatter-unterminated = у блока заголовка нет закрывающего ---
knowledge-frontmatter-too-large = блок заголовка слишком велик
knowledge-frontmatter-not-yaml = заголовок не является корректным YAML
knowledge-frontmatter-not-mapping = заголовок должен быть отображением с текстовыми ключами
knowledge-frontmatter-duplicate-key = ключ «{ $key }» встречается в заголовке дважды
knowledge-frontmatter-alias = в заголовке нельзя использовать якоря и псевдонимы YAML
knowledge-frontmatter-tag = в заголовке нельзя использовать теги YAML
knowledge-frontmatter-too-deep = заголовок вложен слишком глубоко
knowledge-frontmatter-after-document-end = в заголовке есть текст после конца документа YAML ...
knowledge-frontmatter-flow-mapping = заголовок должен быть одним блочным отображением, по одному ключу на строку, без конца `...`
knowledge-frontmatter-type-missing = в заголовке нужен непустой тип
knowledge-frontmatter-bad-timestamp = значение «{ $key }» в заголовке должно быть датой и временем RFC 3339 со смещением часового пояса
knowledge-frontmatter-not-allowed = ключ «{ $key }» не разрешён в заголовке этого файла
knowledge-reason-not-found = по этому пути нет файла
knowledge-reason-exists = по этому пути уже есть файл
knowledge-reason-id-missing = новому файлу нужен идентификатор
knowledge-reason-id-invalid = идентификатор файла состоит из 32 шестнадцатеричных цифр в нижнем регистре
knowledge-reason-id-taken = этот идентификатор уже есть у другого файла
knowledge-reason-id-mismatch = у файла по этому пути другой идентификатор
knowledge-reason-edit-empty-old = заменяемый текст не должен быть пустым
knowledge-reason-edit-no-match = заменяемого текста нет в файле
knowledge-reason-edit-ambiguous = заменяемый текст встречается в файле более одного раза
knowledge-reason-too-many-files = в наборе слишком много файлов
knowledge-reason-file-too-large = файл слишком большой
knowledge-reason-total-too-large = набор слишком большой
knowledge-reason-over-limit = база знаний превышает свои лимиты: вернуть её в пределы можно только удалением файлов
knowledge-no-text-layer = в этом PDF нет текстового слоя (это скан): экспортируйте его с текстом или вставьте его текст
knowledge-legacy-format = этот старый формат Office не читается: сохраните файл как .pptx, .docx или .xlsx
knowledge-document-encrypted = этот документ защищён паролем: сохраните незащищённую копию
knowledge-unsupported-document = документ такого типа нельзя импортировать: PDF, DOCX, PPTX, XLSX, ODS, Markdown или текст
knowledge-document-damaged = этот документ повреждён и не читается
knowledge-document-type-mismatch = содержимое этого файла не соответствует его имени
knowledge-document-too-large = этот документ слишком велик для импорта
op-knowledge = Файл знаний { $path }: { $reason }
op-unknown-widget = Неизвестный виджет: { $subject }
op-unknown-namespace = В этой презентации нет пакета { $pack }.
op-pack-required = Пакет { $pack } нужен пакету { $by }; сначала удалите его.
op-pack-in-use = Пакет { $pack } всё ещё используется: { $count ->
    [one] { $count } объект
    [few] { $count } объекта
    [many] { $count } объектов
   *[other] { $count } объекта
}.
op-pack-requirement-missing = Пакету { $pack } нужен пакет { $required }, которого нет в этой презентации.
op-base-required = В каждой презентации остаётся базовый пакет виджетов.
op-pack-kind-conflict = В этой презентации уже есть пакет { $pack } другого вида (виджеты или макеты).
op-theme-cycle = Темы расширяют друг друга по кругу: { $chain }.
op-theme-closure = Темы, закреплённые в этой презентации, не совпадают в точности с её темой и её родителями ({ $namespace }).
op-unknown-param = Неизвестный параметр: { $subject }
op-param-type-because = Недопустимое значение для { $subject }: { $reason }
op-param-shape-text = { $nullable ->
    [yes] ожидается текст или null
   *[no] ожидается текст
}
op-param-shape-choice = { $nullable ->
    [yes] ожидается одно из его значений или null
   *[no] ожидается одно из его значений
}
op-param-shape-paragraphs = { $nullable ->
    [yes] ожидается список абзацев или null
   *[no] ожидается список абзацев
}
op-param-shape-elements = { $nullable ->
    [yes] ожидается список элементов или null
   *[no] ожидается список элементов
}
op-param-shape-flag = { $nullable ->
    [yes] ожидается логическое значение или null
   *[no] ожидается логическое значение
}
op-param-shape-number = { $nullable ->
    [yes] ожидается число или null
   *[no] ожидается число
}
op-param-shape-bounded-number = { $nullable ->
    [yes] ожидается число в допустимых границах или null
   *[no] ожидается число в допустимых границах
}
op-param-shape-grid = { $nullable ->
    [yes] ожидается сетка или null
   *[no] ожидается сетка
}
op-param-shape-chart-option = { $nullable ->
    [yes] ожидается параметр диаграммы или null
   *[no] ожидается параметр диаграммы
}
op-param-shape-table-option = { $nullable ->
    [yes] ожидается параметр таблицы или null
   *[no] ожидается параметр таблицы
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] ожидается параметр диаграммы или таблицы или null
   *[no] ожидается параметр диаграммы или таблицы
}
op-param-shape-items = { $nullable ->
    [yes] ожидается список пунктов или null
   *[no] ожидается список пунктов
}
op-param-shape-list = { $nullable ->
    [yes] ожидается список или null
   *[no] ожидается список
}
op-param-shape-add-element-only = { $nullable ->
    [yes] элементы добавляются через add_element, или null
   *[no] элементы добавляются через add_element
}
op-param-shape-set-param-only = { $nullable ->
    [yes] значение задаётся через set_param, или null
   *[no] значение задаётся через set_param
}
op-param-shape-path-option = { $nullable ->
    [yes] ожидается путь фигуры (объект с ключом d) или null
   *[no] ожидается путь фигуры (объект с ключом d)
}
op-item-not-found = Нет пункта { $subject }
op-list-full = Список { $subject } заполнен (не более { $max ->
   [one] { $max } пункта
   [few] { $max } пунктов
   [many] { $max } пунктов
  *[other] { $max } пункта
})
op-list-minimum = В списке { $subject } должно быть не менее { $min ->
   [one] { $min } пункта
   [few] { $min } пунктов
   [many] { $min } пунктов
  *[other] { $min } пункта
}
op-list-cell-too-long = Ячейка списка { $subject } слишком длинная (столбец { $column })
op-list-id-too-long = Идентификатор пункта списка { $subject } слишком длинный
op-list-too-many-items = В списке { $subject } слишком много пунктов (не более { $max })
op-list-too-many-fields = У пунктов списка { $subject } слишком много полей (не более { $max })
op-list-field-name-invalid = У пункта списка { $subject } недопустимое имя поля
op-slot-rejects = { $subject } здесь не допускается
op-wrong-category = { $subject } нельзя использовать здесь
op-choice-out-of-range = Значение не разрешено для { $subject }
transaction-refused = Операция { $index } отклонена: { $reason }

sources-unreadable = Исходники не читаются
deck-inline-data = Элемент { $element } хранит данные в своих параметрах: этот файл презентации не в текущем формате
sources-not-sources = Это не архив исходников Oku Slides
sources-unsupported-version = Эти исходники созданы более новой версией Oku Slides: обновите приложение, чтобы открыть их
sources-bad-name = Недопустимое имя файла в исходниках
sources-missing-deck = В исходниках нет презентации
sources-too-large = Исходники в этом файле слишком велики для открытия
sources-too-deep = В этой презентации элементы вложены слишком глубоко
sources-base-refused = Файл данных этой презентации повреждён или не может быть сохранён

issue-empty-slide-id = пустой идентификатор слайда
issue-duplicate-slide-id = повторяющийся идентификатор слайда
issue-duplicate-element-id = повторяющийся идентификатор элемента
issue-empty-element-id = пустой идентификатор
issue-cell-outside-grid = ячейка вне сетки
issue-empty-frame = рамка нулевого размера
issue-free-without-frame = свободный элемент без рамки
issue-unknown-widget = неизвестный виджет: { $kind }
issue-wrong-category = { $kind } нельзя использовать здесь
issue-unknown-param = неизвестный параметр: { $param }
issue-param-type = недопустимое значение для { $param }
issue-choice-out-of-range = значение не разрешено для { $param }
issue-slot-rejects = { $kind } здесь не принимается
issue-placed-in-flow = элемент с рамкой в размеченном списке
issue-unknown-bind = { $param } связан с неизвестной настройкой презентации
issue-slot-too-deep = элементы вложены слишком глубоко
issue-invalid-style = недопустимое значение стиля: { $field } ({ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    })
issue-missing-asset = отсутствует ресурс: { $asset }
issue-pack-version-mismatch = изменённая версия пакета отброшена: { $version }
issue-pack-version-missing = версия пакета отсутствует в исходниках: { $version }
issue-pack-pin-mismatch = Встроенный пакет { $pack } не соответствует тому, что ожидает презентация.
issue-pack-tokens-invalid = Во встроенном пакете { $pack } есть недопустимый токен компонента: { $reason }
issue-pack-kind-mismatch = Встроенный пакет { $pack } не того вида, который ожидает презентация (виджеты или макеты).
issue-pack-kind-conflict = Пространство имён { $pack } закреплено одновременно как пакет виджетов и как пакет макетов: использовать можно только один.
issue-pack-requirement-missing = Пакету { $pack } нужен пакет { $required }, которого нет в этой презентации.
issue-theme-version-mismatch = изменённая версия темы отброшена: { $version }
issue-theme-version-missing = версия темы отсутствует в исходниках: { $version }
issue-theme-pin-mismatch = Встроенная тема { $namespace } не соответствует тому, что ожидает презентация.
issue-theme-closure = Темы, закреплённые в этой презентации, не совпадают в точности с её темой и её родителями ({ $namespace }).
issue-usage-line-invalid = строка { $line } журнала использования нечитаема, отброшена
issue-usage-line-forged = ход использования { $turn } записан дважды с разным содержимым, один отброшен
issue-usage-too-large = журнал использования слишком большой, отброшен
issue-usage-unreadable = журнал использования нечитаем, отброшен
issue-usage-lines-dropped = { $count ->
    [one] отброшена ещё { $count } строка журнала использования
    [few] отброшены ещё { $count } строки журнала использования
    [many] отброшено ещё { $count } строк журнала использования
   *[other] отброшено ещё { $count } строки журнала использования
}
usage-range-bad-date = «{ $date }» не является датой: используйте ГГГГ-ММ-ДД.
usage-range-reversed = Начальная дата { $since } позже конечной даты { $until }.
pack-token-entry-invalid = Недопустимый токен компонента «{ $path }» в манифесте пакета.
pack-manifest-json = Не удаётся прочитать манифест пакета: { $reason }
pack-manifest-order = Порядок элементов пака недопустим в «{ $name }».
pack-manifest-data-count = Пакет содержит { $count ->
    [one] { $count } набор данных
    [few] { $count } набора данных
   *[many] { $count } наборов данных
}, не более { $max }.
pack-manifest-data-base = Данные «{ $data }» пакета ссылаются на внешний файл; данные пакета содержат собственные ячейки.
pack-manifest-data-cells = Данные пакета содержат { $count ->
    [one] { $count } ячейку
    [few] { $count } ячейки
   *[many] { $count } ячеек
}, не более { $max }.
issue-unsupported-link = неподдерживаемая ссылка: { $link }
issue-highlight-zero = цвета выделения нумеруются с 1
-figure-advice = для слова или места в рейтинге используйте заголовок с текстом, карточки или сравнение
issue-key-figure-not-number = Ключевой показатель { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (таблица данных: { $item } / { $column })
   *[param] { $param }
  }: «{ $value }» — не число; { -figure-advice }
issue-key-figure-not-number-more = Ключевой показатель { $param }: { $count ->
    [one] ещё { $count } значение не является числом, не перечислено
    [few] ещё { $count } значения не являются числами, не перечислены
    [many] ещё { $count } значений не являются числами, не перечислены
   *[other] ещё { $count } значения не являются числами, не перечислены
}
issue-unreadable-element = нечитаемый элемент, отложен
issue-slot-repaired = элемент без известного слота, помещён в { $slot }
issue-unreadable-item = нечитаемый пункт списка, отложен
issue-unreadable-row = нечитаемая строка таблицы, отложена
issue-data-truncated = данные «{ $data }» слишком велики, усечены при чтении и доступны только для чтения
issue-data-name-taken = имя данных «{ $data }» уже занято
issue-data-cell-type = данные «{ $data }»: столбец «{ $column }» содержит значения не типа { $type }
issue-data-too-many = слишком много данных в презентации ({ $count }); не прочитаны: { $dropped }
issue-data-base-missing = данные «{ $data }»: отсутствует базовый файл, доступны только для чтения
issue-data-edits-lost = данные «{ $data }»: изменения заменённой таблицы потеряны при слиянии
issue-data-inline-dropped = Элемент { $element }: старая версия сохранила данные его диаграммы или таблицы в его параметрах; они удалены
issue-data-kind-unknown = данные «{ $data }»: неизвестный вид «{ $kind }», возможно, из более новой версии; не прочитаны
issue-data-query-cycle = данные «{ $data }»: их запрос читает сам себя, напрямую или через другие запросы; не вычислены
issue-data-query-missing-input = данные «{ $data }»: их запрос читает «{ $input }», которого нет в презентации; не вычислены
issue-data-query-invalid = данные «{ $data }»: их запрос недопустим ({ $reason }); не вычислены
issue-data-query-failed = данные «{ $data }»: их запрос не выполнен ({ $reason }); нет результата
issue-more = другие непоказанные проблемы: { $count }
op-data-deck-full = Данные презентации превысили бы лимит: не более { $max } { $what ->
    [row-ids] идентификаторов строк
    [overlay] изменённых ячеек
    [text] байт текста
   *[data] данных
}
op-data-missing = Данные «{ $data }» не найдены
op-data-name-taken = Имя данных «{ $name }» уже занято
op-data-column-in-use = Столбец «{ $column }» показывают { $views }; сначала привяжите их к другим столбцам (bind_data с columns)
op-data-in-use = Эти данные показывают { $views }{ $more ->
    [0] {""}
    [one] {" "}и ещё { $more } представление
    [few] {" "}и ещё { $more } представления
    [many] {" "}и ещё { $more } представлений
   *[other] {" "}и ещё { $more } представления
}; сначала удалите их или привяжите к другим данным
op-data-column-missing = В данных «{ $data }» нет столбца «{ $column }»
op-data-not-view = Параметр «{ $param }» не может показывать данные: это умеет только параметр диаграммы или таблицы либо список
op-data-list-nested = Столбец «{ $column }» списка сам является списком: список с вложенным списком не может показывать данные и редактируется на месте
op-data-list-column = В данных нет столбца «{ $column }» подходящего типа (ожидается: { $expected ->
    [text-or-date] текст или даты
    [bool] истина/ложь
    [number] числа
   *[text] текст
})
op-data-list-inline = Список «{ $param }» не хранит встроенные элементы: привяжите его к данным, затем меняйте через edit_list
op-data-list-too-large = Встроенный список превышает { $max } элементов
op-data-truncated = Данные «{ $data }» обрезаны при чтении и доступны только для чтения; чтобы их изменить, замените всю таблицу
op-data-rebind = Элемент { $subject } уже показывает другие данные; чтобы их сменить, используйте bind_data
op-data-internal = Пакет не может задавать основу или наложение таблицы
op-data-batch-too-large = Пакет слишком велик: число ячеек { $count }, не более { $max }
op-data-inline = Элемент { $subject } содержит данные в своих параметрах; добавьте их как данные презентации через add_data и привяжите через bind_data
op-data-derived = данные «{ $data }» получены запросом: измените запрос, а не строки
op-data-source = У данных есть либо таблица, либо запрос (sql), ровно одно из двух
op-data-cycle = Данные «{ $data }» читали бы сами себя через свои запросы; уберите цикл
op-data-unknown-input = Запрос читает «{ $name }», а таких данных в презентации нет
op-data-not-query = Данные «{ $data }» не являются запросом; измените их таблицу через edit_data
op-data-read-by-queries = Эти данные читают запросы { $queries }{ $shown ->
    [0] {""}
   *[other] {" "}и показывают { $views }
}{ $more ->
    [0] {""}
   *[other] {" "}и ещё { $more }
}; сначала измените или удалите их
op-data-rename-captured = Запрос данных «{ $reader }» уже называет одну из своих таблиц «{ $name }»; переименуйте эту таблицу в запросе (set_query) или выберите другое имя
op-data-name-ambiguous = Несколько данных называются «{ $name }», и запросы читают это имя, так что неясно, какие именно; сначала измените эти запросы (set_query)
rich-markdown-invalid = Недопустимый форматированный текст: { $reason ->
    [link] адрес ссылки записывается в закодированном виде (%20, %28, %29, %5C, %3C)
    [highlight] цвет выделения — число от 0 до 255
   *[size] текст слишком длинный
}
issue-tag-malformed = нечитаемая метка { $tag }, отложена
issue-tag-unreadable = метка { $tag } указывает на версию, которой нет в этой копии дека
issue-tag-duplicate = несколько меток называются «{ $tag }»
issue-tags-dropped = метки отброшены без чтения: { $count }
op-not-a-figure = Ключевой показатель { $subject }: «{ $value }» — не число; { -figure-advice }
op-tag-name = Имя метки содержит от 1 до 100 символов, без управляющих символов
op-tag-duplicate = Метка с именем «{ $name }» уже есть; выберите другое имя
op-tag-too-many = В презентации уже { $max } меток, это максимум; сначала удалите одну (remove_tag)
op-tag-not-alone = tag_version должна быть единственной операцией в своём пакете
op-tag-in-use = Метку «{ $tag }» читают запросы { $data }{ $more ->
    [0] {""}
   *[other] {" "}и ещё { $more }
}; сначала измените их (set_query)
op-tag-stamp-external = Операция tag_version не может задавать свою отметку; её ставит приложение
op-tag-unstamped = Эта операция tag_version не подготовлена приложением, поэтому у неё нет отметки
op-tag-too-large = История презентации слишком велика, чтобы поставить метку
op-tag-missing = В презентации нет метки «{ $tag }»
op-data-query-unknown-tag = Запрос читает на метке «{ $tag }», которой нет в презентации
op-data-query-ambiguous-tag = Запрос читает на метке «{ $tag }», а это имя носят несколько меток
op-data-query-no-previous = Запрос читает на PREVIOUS, но в презентации ещё нет меток
issue-data-query-unknown-tag = данные «{ $data }»: их запрос читает на метке «{ $tag }», которой нет в презентации; не вычислены
issue-data-query-ambiguous-tag = данные «{ $data }»: их запрос читает на метке «{ $tag }», которую носят несколько меток; не вычислены
issue-data-query-no-previous = данные «{ $data }»: их запрос читает на PREVIOUS, но в презентации нет меток; не вычислены
issue-unreadable-slide = нечитаемый слайд, отложен
issue-unreadable-field = нечитаемое поле { $field } презентации, сброшено
issue-knowledge-unreadable = нечитаемая запись знаний { $id }, отложена
issue-knowledge-entries-dropped = записи знаний отброшены без чтения: { $count } ({ $cause ->
        [files] слишком много файлов для чтения
        [file-bytes] файл слишком велик для чтения
        [total-bytes] набор слишком велик для чтения
       *[unreadable] другие нечитаемые записи
    })
issue-knowledge-over-limit = набор знаний превышает ограничение: { $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    } (файлов сверх него: { $count }, первый { $id }); все файлы сохранены; вернуть набор в пределы можно только удалением файлов (до тех пор записи и правки отклоняются)
issue-knowledge-path-invalid = файл знаний { $id } перемещён в /recovered: { $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = несколько файлов знаний находились по пути { $path }: остальные переименованы
issue-knowledge-invalid = файл знаний { $path } недопустим: { $reason ->
        [knowledge-frontmatter-missing] { knowledge-frontmatter-missing }
        [knowledge-frontmatter-unterminated] { knowledge-frontmatter-unterminated }
        [knowledge-frontmatter-too-large] { knowledge-frontmatter-too-large }
        [knowledge-frontmatter-not-yaml] { knowledge-frontmatter-not-yaml }
        [knowledge-frontmatter-not-mapping] { knowledge-frontmatter-not-mapping }
        [knowledge-frontmatter-duplicate-key] { knowledge-frontmatter-duplicate-key }
        [knowledge-frontmatter-alias] { knowledge-frontmatter-alias }
        [knowledge-frontmatter-tag] { knowledge-frontmatter-tag }
        [knowledge-frontmatter-too-deep] { knowledge-frontmatter-too-deep }
        [knowledge-frontmatter-after-document-end] { knowledge-frontmatter-after-document-end }
        [knowledge-frontmatter-flow-mapping] { knowledge-frontmatter-flow-mapping }
        [knowledge-frontmatter-type-missing] { knowledge-frontmatter-type-missing }
        [knowledge-frontmatter-bad-timestamp] { knowledge-frontmatter-bad-timestamp }
       *[knowledge-frontmatter-not-allowed] { knowledge-frontmatter-not-allowed }
    }
issue-knowledge-link-broken = файл знаний { $path } ссылается на { $target }, которого нет в пакете{ $reason ->
        [not-image] {" "}(не изображение)
        [asset-missing] {" "}(ресурс отсутствует в деке)
       *[missing] {""}
    }
op-invalid-chart = Диаграмма { $subject }: { $reason }
op-invalid-table = Таблица { $subject }: { $reason }

replica-corrupted = История презентации в этом файле повреждена
replica-too-large = История презентации в этом файле слишком велика для открытия
replica-write = Не удалось обновить историю презентации
replica-unrelated = У этих двух презентаций нет общего происхождения
replica-unsupported-version = Эта презентация использует формат, который эта версия Oku Slides не может прочитать
replica-newer-version = Эта презентация создана в более новой версии Oku Slides: обновите приложение, чтобы открыть её.
replica-too-deep = Не удаётся сохранить эту презентацию: удалённые элементы вложены в её истории слишком глубоко. Отмените последние перемещения и сохраните снова.

widget-unreadable = Не удалось прочитать объявления виджетов
widget-fault-empty-name = Виджет { $widget }: у виджета или параметра нет имени
widget-fault-duplicate-widget = Виджет { $widget } объявлен дважды
widget-fault-duplicate-param = Виджет { $widget } дважды объявляет один и тот же параметр
widget-fault-empty-choice = Виджет { $widget }: у варианта выбора нет значений
widget-fault-default-not-in-choice = Виджет { $widget }: значение по умолчанию для выбора не входит в его значения
widget-fault-default-wrong-type = Виджет { $widget }: значение по умолчанию не соответствует типу своего параметра
widget-fault-bind-not-plain = Виджет { $widget }: только параметры простого текста можно привязать к презентации
widget-fault-unknown-slot-kind = Виджет { $widget }: слот принимает неизвестный виджет элемента
widget-fault-empty-list = Виджет { $widget }: списку нужна хотя бы одна колонка
widget-fault-column-type = Виджет { $widget }: колонка списка может быть plain, rich, number, flag, choice или asset (или вложенный p.list, один уровень); для произвольного содержимого пункта используйте p.slot с дочерним виджетом
widget-fault-reserved-name = Виджет { $widget }: зарезервированное имя: id, kind или имя, содержащее /
widget-fault-list-bounds = Виджет { $widget }: максимум списка меньше его минимума
widget-fault-list-default-too-large = Виджет { $widget }: значение списка по умолчанию превышает ограничения размера списков
widget-fault-list-depth = Виджет { $widget }: вложенный список не может содержать колонку-список; списки вкладываются только на один уровень
widget-fault-list-default-below-min = Виджет { $widget }: в значении вложенного списка по умолчанию меньше пунктов, чем его минимум
widget-fault-slide-sizing = Виджет { $widget } — слайд: grow и typography объявляют только виджеты элементов
widget-fault-pack-category = Виджет { $widget } не подходит своему пакету: пакеты макетов содержат виджеты слайдов, пакеты виджетов — виджеты элементов
widget-fault-unqualified = У виджета { $widget } нет пространства имён пакета
widget-fault-too-long = Виджет { $widget }: имя, подпись, значение, описание или список превышает допустимый предел
widget-fault-figure-not-plain = Виджет { $widget }: ключевым показателем может быть только несвязанный параметр простого текста верхнего уровня или столбец невложенного списка
widget-fault-figure-default = Виджет { $widget }: значение по умолчанию ключевого показателя должно быть числом
issue-empty-item-id = в списке { $param } есть пункт без идентификатора
issue-duplicate-item-id = в списке { $param } повторяется идентификатор пункта
issue-invalid-item-id = в списке { $param } есть идентификатор пункта с косой чертой
issue-list-bounds = в списке { $param } слишком мало или слишком много пунктов
issue-view-truncated = { $element } показывает лишь часть своих данных ({ $what ->
    [rows] строки
   *[columns] столбцы
}: { $shown } из { $total })
issue-render-budget = { $element } не отрисован: представления презентации читают больше данных, чем допускает отрисовка
issue-data-missing = { $element } ссылается на данные «{ $data }», которых нет в презентации
issue-view-column-missing = { $element } читает столбец «{ $column }», которого нет в его данных
issue-view-unreadable = { $element } не отрисован: его параметры не читаются
issue-chart-row-color-stale = { $element } не может быть нарисован: rowColors его серии называет строку «{ $id }», которой больше нет в его данных (устаревшие ключи: { $count }); удалите их из rowColors или прочитайте id строк через data_read
issue-list-cut = { $element } показывает в списке только часть своих данных (строки: { $shown } из { $rows })
issue-list-cell-invalid = { $element } пропускает поле «{ $column }» в { $count ->
    [one] { $count } строке
    [few] { $count } строках
    [many] { $count } строках
   *[other] { $count } строки
} (первая: { $row }): его ячейки не подходят для этого поля
issue-list-pending = { $element } ждёт чтения своих данных: элементы появятся после следующей отрисовки
issue-list-inline-kept = Список «{ $param }» не удалось преобразовать в данные: он сохраняет свои элементы, доступные только для чтения
issue-list-lift-column-kept = У списка «{ $param }» есть столбец «{ $column }», которого больше нет в его виджете: он сохранён в данных
issue-list-lift-column-text = Список «{ $param }»: значения «{ $column }», не подходящие для поля, сохранены как текст в «{ $kept }»
issue-list-lift-ids-redrawn = Список «{ $param }»: { $count ->
    [one] заменён { $count } идентификатор элемента
    [few] заменены { $count } идентификатора элементов
    [many] заменены { $count } идентификаторов элементов
   *[other] заменены { $count } идентификатора элементов
}
op-replica-full = История презентации почти достигла { $max } МиБ — максимума, при котором её можно снова открыть: удалите содержимое, прежде чем добавлять новое.
issue-chart-annotation-stale = { $element } нельзя нарисовать: аннотации его серии указывают строку «{ $id }», которой больше нет в данных (устаревших ключей: { $count }); удалите их или прочитайте идентификаторы строк через data_read
