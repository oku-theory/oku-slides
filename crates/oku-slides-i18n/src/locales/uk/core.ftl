op-slide-not-found = Слайд не знайдено: { $subject }
op-element-not-found = Елемент не знайдено: { $subject }
op-duplicate-id = Ідентифікатор уже використовується: { $subject }
op-index-out-of-range = Позиція поза допустимим діапазоном
op-invalid-value = Недопустиме значення для { $subject }
op-invalid-value-because = Недопустиме значення для { $subject }: { $reason }
op-value-no-value = параметр не має значення
op-value-grid-tracks = у сітці від 1 до 24 стовпців і рядків
op-value-bad-item-id = ідентифікатор пункту — непорожній текст без «/»
op-value-missing-item-id = кожен пункт потребує ідентифікатора
op-value-too-deep = елементи вкладено надто глибоко
op-value-empty-path = шлях порожній
op-value-not-text = очікується текст або null
op-value-empty-frame = ширина й висота мають бути більшими за 0
op-value-blocks-off-grid = слоти потоку розкладає слайд, а сітка їх приховує; спершу перемістіть кожен елемент у вільний слот
op-value-outside-grid = клітинка поза сіткою
op-value-not-tokens = очікується об'єкт або null
op-value-not-a-slot = цей параметр не є слотом
op-value-out-of-bounds = число поза допустимим діапазоном
op-value-unreadable = значення має неочікувану форму
op-value-valign = очікується top, middle або bottom
op-value-weight = очікується ціле число від 100 до 900
op-value-path = шлях складається з команд M, L, C, Q і Z з їхніми числами й починається з M
knowledge-path-empty = шлях порожній
knowledge-path-not-absolute = шлях має починатися з /
knowledge-path-bad-segment = сегмент порожній, закінчується крапкою або містить символ, крім a-z, 0-9, крапки, підкреслення й дефіса
knowledge-path-dot-segment = сегмент не може починатися з крапки
knowledge-path-reserved = сегмент є зарезервованою системною назвою
knowledge-path-too-deep = у шляху забагато сегментів
knowledge-path-too-long = шлях задовгий
knowledge-path-not-markdown = назва файлу має закінчуватися на .md
knowledge-frontmatter-missing = файл має починатися з блоку заголовка між ---
knowledge-frontmatter-unterminated = у блоку заголовка немає закривального ---
knowledge-frontmatter-too-large = блок заголовка завеликий
knowledge-frontmatter-not-yaml = заголовок не є коректним YAML
knowledge-frontmatter-not-mapping = заголовок має бути відображенням із текстовими ключами
knowledge-frontmatter-duplicate-key = ключ «{ $key }» трапляється в заголовку двічі
knowledge-frontmatter-alias = у заголовку не можна використовувати якорі й псевдоніми YAML
knowledge-frontmatter-tag = у заголовку не можна використовувати теги YAML
knowledge-frontmatter-too-deep = заголовок вкладений занадто глибоко
knowledge-frontmatter-after-document-end = у заголовку є текст після кінця документа YAML ...
knowledge-frontmatter-flow-mapping = заголовок має бути одним блоковим відображенням, по одному ключу на рядок, без кінця `...`
knowledge-frontmatter-type-missing = у заголовку потрібен непорожній тип
knowledge-frontmatter-bad-timestamp = значення «{ $key }» у заголовку має бути датою й часом RFC 3339 зі зсувом часового поясу
knowledge-frontmatter-not-allowed = ключ «{ $key }» не дозволений у заголовку цього файлу
knowledge-reason-not-found = за цим шляхом немає файлу
knowledge-reason-exists = за цим шляхом уже є файл
knowledge-reason-id-missing = новому файлу потрібен ідентифікатор
knowledge-reason-id-invalid = ідентифікатор файлу складається з 32 шістнадцяткових цифр у нижньому регістрі
knowledge-reason-id-taken = цей ідентифікатор уже має інший файл
knowledge-reason-id-mismatch = файл за цим шляхом має інший ідентифікатор
knowledge-reason-edit-empty-old = текст для заміни не може бути порожнім
knowledge-reason-edit-no-match = тексту для заміни немає у файлі
knowledge-reason-edit-ambiguous = текст для заміни трапляється у файлі більше одного разу
knowledge-reason-too-many-files = у наборі забагато файлів
knowledge-reason-file-too-large = файл завеликий
knowledge-reason-total-too-large = набір завеликий
knowledge-reason-over-limit = база знань перевищує свої ліміти: повернути її в межі можна лише видаленням файлів
knowledge-no-text-layer = у цьому PDF немає текстового шару (це скан): експортуйте його з текстом або вставте його текст
knowledge-legacy-format = цей старий формат Office не читається: збережіть файл як .pptx, .docx або .xlsx
knowledge-document-encrypted = цей документ захищено паролем: збережіть незахищену копію
knowledge-unsupported-document = документ такого типу не можна імпортувати: PDF, DOCX, PPTX, XLSX, ODS, Markdown або текст
knowledge-document-damaged = цей документ пошкоджено, і його не можна прочитати
knowledge-document-type-mismatch = вміст цього файлу не відповідає його назві
knowledge-document-too-large = цей документ завеликий для імпорту
op-knowledge = Файл знань { $path }: { $reason }
op-unknown-widget = Невідомий віджет: { $subject }
op-unknown-namespace = У цій презентації немає пакета { $pack }.
op-pack-required = Пакет { $pack } потрібен пакету { $by }; спершу вилучіть його.
op-pack-in-use = Пакет { $pack } досі використовується: { $count ->
    [one] { $count } об'єкт
    [few] { $count } об'єкти
    [many] { $count } об'єктів
   *[other] { $count } об'єкта
}.
op-pack-requirement-missing = Пакету { $pack } потрібен пакет { $required }, якого немає в цій презентації.
op-base-required = У кожній презентації залишається базовий пакет віджетів.
op-pack-kind-conflict = У цій презентації вже є пакет { $pack } іншого виду (віджети або макети).
op-theme-cycle = Теми розширюють одна одну по колу: { $chain }.
op-theme-closure = Теми, закріплені в цій презентації, не збігаються точно з її темою та її батьками ({ $namespace }).
op-unknown-param = Невідомий параметр: { $subject }
op-param-type-because = Недопустиме значення для { $subject }: { $reason }
op-param-shape-text = { $nullable ->
    [yes] очікується текст або null
   *[no] очікується текст
}
op-param-shape-choice = { $nullable ->
    [yes] очікується одне з його значень або null
   *[no] очікується одне з його значень
}
op-param-shape-paragraphs = { $nullable ->
    [yes] очікується список абзаців або null
   *[no] очікується список абзаців
}
op-param-shape-elements = { $nullable ->
    [yes] очікується список елементів або null
   *[no] очікується список елементів
}
op-param-shape-flag = { $nullable ->
    [yes] очікується логічне значення або null
   *[no] очікується логічне значення
}
op-param-shape-number = { $nullable ->
    [yes] очікується число або null
   *[no] очікується число
}
op-param-shape-bounded-number = { $nullable ->
    [yes] очікується число в допустимих межах або null
   *[no] очікується число в допустимих межах
}
op-param-shape-grid = { $nullable ->
    [yes] очікується сітка або null
   *[no] очікується сітка
}
op-param-shape-chart-option = { $nullable ->
    [yes] очікується параметр діаграми або null
   *[no] очікується параметр діаграми
}
op-param-shape-table-option = { $nullable ->
    [yes] очікується параметр таблиці або null
   *[no] очікується параметр таблиці
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] очікується параметр діаграми або таблиці або null
   *[no] очікується параметр діаграми або таблиці
}
op-param-shape-items = { $nullable ->
    [yes] очікується список пунктів або null
   *[no] очікується список пунктів
}
op-param-shape-list = { $nullable ->
    [yes] очікується список або null
   *[no] очікується список
}
op-param-shape-add-element-only = { $nullable ->
    [yes] елементи додаються через add_element, або null
   *[no] елементи додаються через add_element
}
op-param-shape-set-param-only = { $nullable ->
    [yes] значення задається через set_param, або null
   *[no] значення задається через set_param
}
op-param-shape-path-option = { $nullable ->
    [yes] очікується шлях фігури (об'єкт із ключем d) або null
   *[no] очікується шлях фігури (об'єкт із ключем d)
}
op-item-not-found = Немає пункту { $subject }
op-list-full = Список { $subject } заповнено (не більше { $max ->
   [one] { $max } пункту
   [few] { $max } пунктів
   [many] { $max } пунктів
  *[other] { $max } пункту
})
op-list-minimum = У списку { $subject } має бути щонайменше { $min ->
   [one] { $min } пункт
   [few] { $min } пункти
   [many] { $min } пунктів
  *[other] { $min } пункту
}
op-list-cell-too-long = Клітинка списку { $subject } надто довга (стовпець { $column })
op-list-id-too-long = Ідентифікатор пункту списку { $subject } надто довгий
op-list-too-many-items = У списку { $subject } надто багато пунктів (не більше { $max })
op-list-too-many-fields = Пункти списку { $subject } мають надто багато полів (не більше { $max })
op-list-field-name-invalid = Пункт списку { $subject } має неприпустиму назву поля
op-slot-rejects = { $subject } тут не приймається
op-wrong-category = { $subject } не можна використати тут
op-choice-out-of-range = Значення не дозволене для { $subject }
transaction-refused = Операцію { $index } відхилено: { $reason }

sources-unreadable = Вихідні дані не читаються
deck-inline-data = Елемент { $element } зберігає дані у своїх параметрах: цей файл презентації не в поточному форматі
sources-not-sources = Це не архів вихідних даних Oku Slides
sources-unsupported-version = Ці вихідні дані створено новішою версією Oku Slides: оновіть застосунок, щоб відкрити їх
sources-bad-name = Неприпустима назва файлу у вихідних даних
sources-missing-deck = У вихідних даних немає презентації
sources-too-large = Вихідні дані в цьому файлі завеликі, щоб їх відкрити
sources-too-deep = У цій презентації елементи вкладено надто глибоко
sources-base-refused = Файл даних цієї презентації пошкоджено або його не вдалося зберегти

issue-empty-slide-id = порожній ідентифікатор слайда
issue-duplicate-slide-id = повторюваний ідентифікатор слайда
issue-duplicate-element-id = повторюваний ідентифікатор елемента
issue-empty-element-id = порожній ідентифікатор
issue-cell-outside-grid = клітинка поза сіткою
issue-empty-frame = рамка нульового розміру
issue-free-without-frame = вільний елемент без рамки
issue-unknown-widget = невідомий віджет: { $kind }
issue-wrong-category = { $kind } не можна використати тут
issue-unknown-param = невідомий параметр: { $param }
issue-param-type = недійсне значення для { $param }
issue-choice-out-of-range = значення не дозволене для { $param }
issue-slot-rejects = { $kind } тут не приймається
issue-placed-in-flow = елемент із рамкою у впорядкованому списку
issue-unknown-bind = { $param } пов'язано з невідомим налаштуванням презентації
issue-slot-too-deep = елементи вкладено надто глибоко
issue-invalid-style = неприпустиме значення стилю: { $field } ({ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    })
issue-missing-asset = бракує ресурсу: { $asset }
issue-pack-version-mismatch = змінену версію пакета відкинуто: { $version }
issue-pack-version-missing = версії пакета немає в джерелах: { $version }
issue-pack-pin-mismatch = Вбудований пакет { $pack } не відповідає тому, чого очікує презентація.
issue-pack-tokens-invalid = У вбудованому пакеті { $pack } є неприпустимий токен компонента: { $reason }
issue-pack-kind-mismatch = Вбудований пакет { $pack } не того виду, якого очікує презентація (віджети або макети).
issue-pack-kind-conflict = Простір імен { $pack } закріплено водночас як пакет віджетів і як пакет макетів: використати можна лише один.
issue-pack-requirement-missing = Пакету { $pack } потрібен пакет { $required }, якого немає в цій презентації.
issue-theme-version-mismatch = змінену версію теми відкинуто: { $version }
issue-theme-version-missing = версії теми немає в джерелах: { $version }
issue-theme-pin-mismatch = Вбудована тема { $namespace } не відповідає тому, чого очікує презентація.
issue-theme-closure = Теми, закріплені в цій презентації, не збігаються точно з її темою та її батьками ({ $namespace }).
issue-usage-line-invalid = рядок { $line } журналу використання нечитабельний, відкинуто
issue-usage-line-forged = хід використання { $turn } записано двічі з різним вмістом, один відкинуто
issue-usage-too-large = журнал використання завеликий, відкинуто
issue-usage-unreadable = журнал використання нечитабельний, відкинуто
issue-usage-lines-dropped = { $count ->
    [one] відкинуто ще { $count } рядок журналу використання
    [few] відкинуто ще { $count } рядки журналу використання
    [many] відкинуто ще { $count } рядків журналу використання
   *[other] відкинуто ще { $count } рядка журналу використання
}
usage-range-bad-date = «{ $date }» не є датою: використовуйте РРРР-ММ-ДД.
usage-range-reversed = Початкова дата { $since } пізніша за кінцеву дату { $until }.
pack-token-entry-invalid = Неприпустимий токен компонента «{ $path }» у маніфесті пакета.
pack-manifest-json = Не вдається прочитати маніфест пакета: { $reason }
pack-manifest-order = Порядок елементів пакета недійсний на «{ $name }».
pack-manifest-data-count = Пакет містить { $count ->
    [one] { $count } набір даних
    [few] { $count } набори даних
   *[many] { $count } наборів даних
}, не більше { $max }.
pack-manifest-data-base = Дані «{ $data }» пакета посилаються на зовнішній файл; дані пакета містять власні клітинки.
pack-manifest-data-cells = Дані пакета містять { $count ->
    [one] { $count } клітинку
    [few] { $count } клітинки
   *[many] { $count } клітинок
}, не більше { $max }.
issue-unsupported-link = непідтримуване посилання: { $link }
issue-highlight-zero = кольори виділення нумеруються з 1
-figure-advice = для слова чи місця в рейтингу використайте заголовок із текстом, картки або порівняння
issue-key-figure-not-number = Ключовий показник { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (таблиця даних: { $item } / { $column })
   *[param] { $param }
  }: «{ $value }» — не число; { -figure-advice }
issue-key-figure-not-number-more = Ключовий показник { $param }: { $count ->
    [one] ще { $count } значення не є числом, не перелічено
    [few] ще { $count } значення не є числами, не перелічено
    [many] ще { $count } значень не є числами, не перелічено
   *[other] ще { $count } значення не є числами, не перелічено
}
issue-unreadable-element = нечитабельний елемент, відкладено
issue-slot-repaired = елемент без відомого слота, розміщено в { $slot }
issue-unreadable-item = нечитабельний пункт списку, відкладено
issue-unreadable-row = нечитабельний рядок таблиці, відкладено
issue-data-truncated = дані «{ $data }» завеликі, обрізано під час читання й залишено лише для читання
issue-data-name-taken = назва даних «{ $data }» уже зайнята
issue-data-cell-type = дані «{ $data }»: стовпець «{ $column }» містить значення не типу { $type }
issue-data-too-many = забагато даних у презентації ({ $count }); не прочитано: { $dropped }
issue-data-base-missing = дані «{ $data }»: бракує базового файлу, залишено лише для читання
issue-data-edits-lost = дані «{ $data }»: зміни заміненої таблиці втрачено під час злиття
issue-data-inline-dropped = Елемент { $element }: стара версія зберегла дані його діаграми або таблиці в його параметрах; їх вилучено
issue-data-kind-unknown = дані «{ $data }»: невідомий вид «{ $kind }», можливо, з новішої версії; не прочитано
issue-data-query-cycle = дані «{ $data }»: їхній запит читає сам себе, напряму або через інші запити; не обчислено
issue-data-query-missing-input = дані «{ $data }»: їхній запит читає «{ $input }», якого немає в презентації; не обчислено
issue-data-query-invalid = дані «{ $data }»: їхній запит недійсний ({ $reason }); не обчислено
issue-data-query-failed = дані «{ $data }»: їхній запит не виконано ({ $reason }); немає результату
issue-more = інші непоказані проблеми: { $count }
op-data-deck-full = Дані презентації перевищили б ліміт: щонайбільше { $max } { $what ->
    [row-ids] ідентифікаторів рядків
    [overlay] змінених клітинок
    [text] байтів тексту
   *[data] даних
}
op-data-missing = Дані «{ $data }» не знайдено
op-data-name-taken = Назва даних «{ $name }» уже зайнята
op-data-column-in-use = Стовпець «{ $column }» показують { $views }; спершу прив’яжіть їх до інших стовпців (bind_data з columns)
op-data-in-use = Ці дані показують { $views }{ $more ->
    [0] {""}
    [one] {" "}і ще { $more } подання
    [few] {" "}і ще { $more } подання
    [many] {" "}і ще { $more } подань
   *[other] {" "}і ще { $more } подання
}; спочатку видаліть їх або прив’яжіть до інших даних
op-data-column-missing = У даних «{ $data }» немає стовпця «{ $column }»
op-data-not-view = Параметр «{ $param }» не може показувати дані: це вміє лише параметр діаграми чи таблиці або список
op-data-list-nested = Стовпець «{ $column }» списку сам є списком: список із вкладеним списком не може показувати дані й редагується на місці
op-data-list-column = У даних немає стовпця «{ $column }» відповідного типу (очікується: { $expected ->
    [text-or-date] текст або дати
    [bool] істина/хибність
    [number] числа
   *[text] текст
})
op-data-list-inline = Список «{ $param }» не зберігає вбудовані елементи: прив’яжіть його до даних, потім змінюйте через edit_list
op-data-list-too-large = Вбудований список перевищує { $max } елементів
op-data-truncated = Дані «{ $data }» обрізано під час читання, вони лише для читання; щоб змінити їх, замініть усю таблицю
op-data-rebind = Елемент { $subject } уже показує інші дані; щоб змінити їх, використайте bind_data
op-data-internal = Пакет не може задавати основу чи накладку таблиці
op-data-batch-too-large = Пакет завеликий: кількість клітинок { $count }, не більше { $max }
op-data-inline = Елемент { $subject } містить дані у своїх параметрах; додайте їх як дані презентації через add_data і прив’яжіть через bind_data
op-data-derived = дані «{ $data }» отримано запитом: змініть запит, а не рядки
op-data-source = Дані мають або таблицю, або запит (sql), рівно одне з двох
op-data-cycle = Дані «{ $data }» читали б самі себе через свої запити; приберіть цикл
op-data-unknown-input = Запит читає «{ $name }», а таких даних у презентації немає
op-data-not-query = Дані «{ $data }» не є запитом; змініть їхню таблицю через edit_data
op-data-read-by-queries = Ці дані читають запити { $queries }{ $shown ->
    [0] {""}
   *[other] {" "}і показують { $views }
}{ $more ->
    [0] {""}
   *[other] {" "}і ще { $more }
}; спершу змініть або видаліть їх
op-data-rename-captured = Запит даних «{ $reader }» уже називає одну зі своїх таблиць «{ $name }»; перейменуйте цю таблицю в запиті (set_query) або виберіть іншу назву
op-data-name-ambiguous = Кілька даних мають назву «{ $name }», і запити читають цю назву, тож незрозуміло, які саме; спершу змініть ці запити (set_query)
rich-markdown-invalid = Неприпустимий форматований текст: { $reason ->
    [link] адреса посилання записується в закодованому вигляді (%20, %28, %29, %5C, %3C)
    [highlight] колір виділення — число від 0 до 255
   *[size] текст задовгий
}
issue-tag-malformed = нечитабельна мітка { $tag }, відкладено
issue-tag-unreadable = мітка { $tag } вказує на версію, якої немає в цій копії дека
issue-tag-duplicate = кілька міток мають назву «{ $tag }»
issue-tags-dropped = мітки відкинуто без читання: { $count }
op-not-a-figure = Ключовий показник { $subject }: «{ $value }» — не число; { -figure-advice }
op-tag-name = Назва мітки має від 1 до 100 символів, без керівних символів
op-tag-duplicate = Мітка з назвою «{ $name }» уже є; виберіть іншу назву
op-tag-too-many = У презентації вже { $max } міток, це максимум; спершу видаліть одну (remove_tag)
op-tag-not-alone = tag_version має бути єдиною операцією у своєму пакеті
op-tag-in-use = Мітку «{ $tag }» читають запити { $data }{ $more ->
    [0] {""}
   *[other] {" "}і ще { $more }
}; спершу змініть їх (set_query)
op-tag-stamp-external = Операція tag_version не може задавати свою позначку; її ставить застосунок
op-tag-unstamped = Цю операцію tag_version не підготував застосунок, тому вона не має позначки
op-tag-too-large = Історія презентації завелика, щоб поставити мітку
op-tag-missing = У презентації немає мітки «{ $tag }»
op-data-query-unknown-tag = Запит читає на мітці «{ $tag }», якої немає в презентації
op-data-query-ambiguous-tag = Запит читає на мітці «{ $tag }», а цю назву мають кілька міток
op-data-query-no-previous = Запит читає на PREVIOUS, але в презентації ще немає міток
issue-data-query-unknown-tag = дані «{ $data }»: їхній запит читає на мітці «{ $tag }», якої немає в презентації; не обчислено
issue-data-query-ambiguous-tag = дані «{ $data }»: їхній запит читає на мітці «{ $tag }», яку мають кілька міток; не обчислено
issue-data-query-no-previous = дані «{ $data }»: їхній запит читає на PREVIOUS, але в презентації немає міток; не обчислено
issue-unreadable-slide = нечитабельний слайд, відкладено
issue-unreadable-field = нечитабельне поле { $field } презентації, скинуто
issue-knowledge-unreadable = нечитабельний запис знань { $id }, відкладено
issue-knowledge-entries-dropped = записи знань відкинуто без читання: { $count } ({ $cause ->
        [files] забагато файлів для читання
        [file-bytes] файл завеликий для читання
        [total-bytes] набір завеликий для читання
       *[unreadable] інші нечитабельні записи
    })
issue-knowledge-over-limit = набір знань перевищує обмеження: { $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    } (файлів понад нього: { $count }, перший { $id }); усі файли збережено; повернути набір у межі можна лише видаленням файлів (доти записи й правки відхиляються)
issue-knowledge-path-invalid = файл знань { $id } переміщено до /recovered: { $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = кілька файлів знань були за шляхом { $path }: інші перейменовано
issue-knowledge-invalid = файл знань { $path } недійсний: { $reason ->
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
issue-knowledge-link-broken = файл знань { $path } посилається на { $target }, якого немає в пакеті{ $reason ->
        [not-image] {" "}(не зображення)
        [asset-missing] {" "}(ресурс відсутній у деку)
       *[missing] {""}
    }
op-invalid-chart = Діаграма { $subject }: { $reason }
op-invalid-table = Таблиця { $subject }: { $reason }

replica-corrupted = Історія презентації в цьому файлі пошкоджена
replica-too-large = Історія презентації в цьому файлі завелика, щоб її відкрити
replica-write = Не вдалося оновити історію презентації
replica-unrelated = Ці дві презентації не мають спільного походження
replica-unsupported-version = Ця презентація використовує формат, який ця версія Oku Slides не може прочитати
replica-newer-version = Цю презентацію створено в новішій версії Oku Slides: оновіть застосунок, щоб відкрити її.
replica-too-deep = Не вдається зберегти цю презентацію: видалені елементи вкладено в її історії надто глибоко. Скасуйте останні переміщення, а потім збережіть знову.

widget-unreadable = Не вдалося прочитати оголошення віджетів
widget-fault-empty-name = Віджет { $widget }: у віджета або параметра немає імені
widget-fault-duplicate-widget = Віджет { $widget } оголошено двічі
widget-fault-duplicate-param = Віджет { $widget } двічі оголошує той самий параметр
widget-fault-empty-choice = Віджет { $widget }: варіант вибору не має значень
widget-fault-default-not-in-choice = Віджет { $widget }: типове значення вибору не входить до його значень
widget-fault-default-wrong-type = Віджет { $widget }: типове значення не відповідає типу свого параметра
widget-fault-bind-not-plain = Віджет { $widget }: лише параметри звичайного тексту можна прив'язати до презентації
widget-fault-unknown-slot-kind = Віджет { $widget }: слот приймає невідомий віджет елемента
widget-fault-empty-list = Віджет { $widget }: списку потрібна принаймні одна колонка
widget-fault-column-type = Віджет { $widget }: колонка списку може бути plain, rich, number, flag, choice або asset (або вкладений p.list, один рівень); для довільного вмісту пункту використовуйте p.slot із дочірнім віджетом
widget-fault-reserved-name = Віджет { $widget }: зарезервоване ім'я: id, kind або ім'я, що містить /
widget-fault-list-bounds = Віджет { $widget }: максимум списку менший за його мінімум
widget-fault-list-default-too-large = Віджет { $widget }: типове значення списку перевищує обмеження розміру списків
widget-fault-list-depth = Віджет { $widget }: вкладений список не може містити колонку-список; списки вкладаються лише на один рівень
widget-fault-list-default-below-min = Віджет { $widget }: у типовому значенні вкладеного списку менше пунктів, ніж його мінімум
widget-fault-slide-sizing = Віджет { $widget } — слайд: grow і typography оголошують лише віджети елементів
widget-fault-pack-category = Віджет { $widget } не відповідає своєму пакету: пакети макетів містять віджети слайдів, пакети віджетів — віджети елементів
widget-fault-unqualified = Віджет { $widget } не має простору імен пакета
widget-fault-too-long = Віджет { $widget }: назва, підпис, значення, опис або список перевищує допустиму межу
widget-fault-figure-not-plain = Віджет { $widget }: ключовим показником може бути лише незв'язаний параметр простого тексту верхнього рівня або стовпець невкладеного списку
widget-fault-figure-default = Віджет { $widget }: значення за замовчуванням ключового показника має бути числом
issue-empty-item-id = у списку { $param } є пункт без ідентифікатора
issue-duplicate-item-id = у списку { $param } повторюється ідентифікатор пункту
issue-invalid-item-id = у списку { $param } є ідентифікатор пункту з косою рискою
issue-list-bounds = у списку { $param } забагато або замало пунктів
issue-view-truncated = { $element } показує лише частину своїх даних ({ $what ->
    [rows] рядки
   *[columns] стовпці
}: { $shown } з { $total })
issue-render-budget = { $element } не намальовано: подання презентації читають більше даних, ніж дозволяє рендеринг
issue-data-missing = { $element } посилається на дані «{ $data }», яких немає в презентації
issue-view-column-missing = { $element } читає стовпець «{ $column }», якого немає в його даних
issue-view-unreadable = { $element } не намальовано: його параметри не читаються
issue-chart-row-color-stale = { $element } не можна намалювати: rowColors його серії називає рядок «{ $id }», якого вже немає в його даних (застарілі ключі: { $count }); вилучіть їх із rowColors або прочитайте id рядків через data_read
issue-list-cut = { $element } показує в списку лише частину своїх даних (рядки: { $shown } з { $rows })
issue-list-cell-invalid = { $element } пропускає поле «{ $column }» у { $count ->
    [one] { $count } рядку
    [few] { $count } рядках
    [many] { $count } рядках
   *[other] { $count } рядка
} (перший: { $row }): його клітинки не підходять для цього поля
issue-list-pending = { $element } чекає на читання своїх даних: елементи з’являться після наступного рендерингу
issue-list-inline-kept = Список «{ $param }» не вдалося перетворити на дані: він зберігає власні елементи, доступні лише для читання
issue-list-lift-column-kept = Список «{ $param }» має стовпець «{ $column }», якого вже немає в його віджеті: його збережено в даних
issue-list-lift-column-text = Список «{ $param }»: значення «{ $column }», що не підходять для поля, збережено як текст у «{ $kept }»
issue-list-lift-ids-redrawn = Список «{ $param }»: { $count ->
    [one] замінено { $count } ідентифікатор елемента
    [few] замінено { $count } ідентифікатори елементів
    [many] замінено { $count } ідентифікаторів елементів
   *[other] замінено { $count } ідентифікатора елементів
}
op-replica-full = Історія презентації майже досягла { $max } МіБ — максимуму, за якого її можна знову відкрити: видаліть вміст, перш ніж додавати новий.
issue-chart-annotation-stale = { $element } не можна намалювати: анотації його серії вказують рядок «{ $id }», якого більше немає в даних (застарілих ключів: { $count }); видаліть їх або прочитайте ідентифікатори рядків через data_read
