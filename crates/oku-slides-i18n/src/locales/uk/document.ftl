pdf-unreadable = PDF не читається
pdf-unsupported-version = Цей PDF створено новішою версією Oku Slides
pdf-corrupted = Вихідні дані в цьому PDF пошкоджено
pdf-write = Не вдалося записати PDF

render-compile = Не вдалося відтворити презентацію
render-pdf = Не вдалося експортувати PDF
render-no-page = Такої сторінки немає
render-image = Неможливо створити зображення слайда

render-setup = Не вдалося запустити відтворення
render-missing-image = зображення відсутнє
diagnostic-error = помилка
diagnostic-warning = попередження
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = підказка: { $hint }
diagnostic-unknown-color = у темі немає кольору «{ $name }»: його намальовано як ink-muted
render-chart-failed = не вдалося побудувати діаграму

registry-bad-pack-id = Недійсний ідентифікатор пакета: { $id }
registry-base-pack-broken = Вбудований пакет пошкоджено ({ $file }); перевстановіть застосунок.
registry-duplicate-pack = Два пакети презентації мають спільне: { $pack }.
registry-compile = Не вдалося скомпілювати віджети пакета
registry-missing = Пакет не оголошує своїх віджетів
render-timeout = Відтворення тривало понад { $seconds } с і було перервано
render-out-of-memory = Для відтворення знадобилося понад { $mib } МіБ пам’яті, його було перервано
render-worker-lost = Процес відтворення зупинився
render-frame = Нечитабельне повідомлення від процесу відтворення
render-page-too-large = Цей слайд завеликий для попереднього перегляду (понад { $mib } МіБ, часто через дуже велике зображення). Його все ще можна експортувати в PDF або PNG.
render-stale = Відтворення було замінено; спробуйте ще раз
render-pack-disabled = Віджети пакета «{ $pack }» вимкнено для цього сеансу
render-protocol = Процес відтворення належить до іншої версії Oku Slides; перезапустіть застосунок
render-remote = Процесу відтворення не вдалося виконати запит
registry-schema-remote = Недійсний реєстр віджетів: { $message }
probe-not-probed = Ще не перевірено: час, відведений на віджети пакета, вичерпано. Перевірку буде виконано під час наступного рендерингу.
probe-too-many-files = У пакеті понад { $max } файлів віджетів: цей файл не завантажено.
probe-too-large = Понад { $max } КіБ: не завантажено.

import-unreadable = Не вдається прочитати цю презентацію
import-not-a-presentation = Цей файл не є презентацією PowerPoint
import-protected = Ця презентація зашифрована або має старий формат .ppt: спершу збережіть її як .pptx
import-too-large = Ця презентація завелика для імпорту
import-output-too-large = Отримана презентація перевищила б допустимий для імпорту розмір
import-no-profiles = Вибрані пакети макетів не пропонують жодного профілю.
import-generated-registry = Макети, створені для цього імпорту, неприпустимі.
import-generated-pack = Не вдається записати маніфест макетів, створених для цього імпорту.
import-plan-refused = Презентація, зібрана для цього імпорту, неприпустима.
import-loss-list-levels = Рівні списку зведено до одного
import-loss-merged-cells = Об'єднані клітинки розділено
import-loss-percent-stacked = Нормовану діаграму з накопиченням показано як діаграму з накопиченням
import-loss-chart-format = Числовий формат { $format } діаграми не збережено
import-loss-run-style = { $effect ->
    [underline] Підкреслення втрачено
    [strike] Закреслення втрачено
    [baseline] Надрядковий або підрядковий індекс втрачено
    [caps] Великі літери втрачено
    [font] Шрифт фрагмента замінено шрифтом напису
    [tracking] Міжлітерний інтервал фрагмента замінено інтервалом напису
    [weight] Звичайний фрагмент показано жирним, як блок
    [slant] Прямий фрагмент показано курсивом, як блок
   *[highlight] Виділення кольором втрачено
}
import-loss-transform = Поворот, віддзеркалення або обрізання втрачено
import-loss-color-dropped = Для кольору { $color } немає близького кольору теми: використано колір теми
import-loss-text-truncated = Текст скорочено, щоб вкластися в обмеження
import-loss-table-truncated = Таблицю скорочено, щоб вкластися в обмеження
import-loss-chart-truncated = Дані діаграми скорочено, щоб вкластися в обмеження
import-loss-opaque = { $reason ->
    [media] Відео або звук не імпортовано (немає запасного зображення)
    [ole] Вбудований об'єкт не імпортовано (немає запасного зображення)
    [math] Формулу не імпортовано (немає запасного зображення)
    [smartart] SmartArt не імпортовано (немає запасного зображення)
   *[unknown] Непідтримуваний об'єкт не імпортовано (немає запасного зображення)
}
import-loss-smartart-layout = SmartArt без малюнка: текст розміщено в картках, макет діаграми втрачено
import-loss-unsupported-image = Зображення у форматі { $format } не імпортовано
import-loss-hidden-slide = Прихований слайд імпортовано як видимий
import-loss-effects = Тіні, відображення та 3D-ефекти втрачено
import-loss-series-dropped = Кругова діаграма показує один ряд: збережено { $kept }, відкинуто { $dropped }
import-loss-repeated-decor = { $slides ->
   [one] Колонтитул «{ $text }», повторений на { $slides } слайді, пропущено: тема малює власний
   [few] Колонтитул «{ $text }», повторений на { $slides } слайдах, пропущено: тема малює власний
   [many] Колонтитул «{ $text }», повторений на { $slides } слайдах, пропущено: тема малює власний
  *[other] Колонтитул «{ $text }», повторений на { $slides } слайда, пропущено: тема малює власний
}
import-loss-no-slot = Вміст пропущено: у вибраному макеті для нього немає місця
import-loss-moved-to-notes = Текст перенесено до нотаток доповідача: на обкладинці для нього немає місця
import-loss-items-dropped = Забагато елементів на слайді: пропущено елементів: { $dropped }
import-loss-page-fitted = Вихідна сторінка { $width } × { $height } pt не у форматі 16:9: вміст масштабовано й вирівняно по центру
import-loss-paragraph-style = Вирівнювання, міжрядковий інтервал, інтервал між абзацами або відступ приведено до напису
import-loss-shape-style = { $effect ->
    [gradient] Градієнт показано суцільним кольором
    [picture] Малюнок заливки розтягнуто по рамці фігури
    [dash] Пунктирну лінію показано суцільною
    [arrow] Наконечники стрілок лінії не намальовано
   *[geometry] Невідому фігуру показано прямокутником
}
import-loss-layout-dropped = Забагато макетів для одного пакета: у «{ $layout }» немає віджета; його слайди використовують порожній віджет і отримують його оформлення як елементи
import-loss-decor-truncated = Оформлення скорочено, щоб вміститися в розмір файлу пакета: пропущено елементів: { $omitted }
import-loss-table-style = Стиль таблиці наближено: власні тла клітинок, межі, ширина стовпців, висота рядків або розміри тексту втрачено
import-loss-overflow = Елемент «{ $element }» виходить за край слайда
import-loss-empty-data = Таблиця або діаграма без даних: нічого не розміщено
import-reference-unavailable = Немає візуальної оцінки: { $cause ->
    [timeout] еталонний рендеринг тривав надто довго
    [memory] еталонний рендеринг використав надто багато пам’яті
    [pages] в еталонному рендерингу { $reference ->
        [one] { $reference } сторінка
        [few] { $reference } сторінки
        [many] { $reference } сторінок
       *[other] { $reference } сторінки
    } при { $deck } у презентації
    [missing] LibreOffice (soffice) не знайдено; вкажіть шлях до нього в import.soffice
    [refused] LibreOffice знайдено, але він не може тут запуститися; вкажіть в import.soffice його виконуваний файл (…/LibreOffice.app/Contents/MacOS/soffice), а не скрипт
   *[failed] еталонний рендерер не зміг прочитати презентацію
}
import-region-suspect = Розбіжність відкладено, відома помилка еталонного рендерера: { $limit ->
    [autofit] він зменшує текст, припасований до рамки, коли PowerPoint не зберіг масштаб
    [tracking] він малює текст із розрядкою ширшим
    [chart] він малює діаграми лише приблизно
    [default_font] він малює своїм запасним шрифтом текст, шрифт якого задають лише типові налаштування презентації
    [no_substitute] він не має заміни для цього шрифту й малює його іншим
    [smart_art_style] він малює текст SmartArt у власному стилі
   *[smart_art] він малює текст SmartArt надто дрібним
}
import-font-substituted = { $family } замінено на { $by } із сумісними метриками
import-font-missing = { $family } не знайдено: текст використовує шрифт { $by }
import-font-restricted = { $family }: ліцензія забороняє вбудовувати деякі накреслення у презентацію; текст цих стилів використовує інші накреслення
import-font-restricted-substituted = { $family } не можна вбудувати у презентацію (ліцензія): замінено на { $by } із сумісними метриками
import-font-restricted-missing = { $family } не можна вбудувати у презентацію (ліцензія): текст використовує шрифт { $by }
import-font-too-large = { $family }: файли завеликі для вбудовування в презентацію; текст використовує шрифт { $by }
import-font-missing-no-fallback = { $family } не знайдено, як і шрифт основного тексту теми: текст відображається типовим шрифтом рушія
import-font-too-large-no-fallback = { $family }: файли завеликі для вбудовування в презентацію, а шрифт основного тексту теми теж недоступний: текст відображається типовим шрифтом рушія
import-font-restricted-no-fallback = { $family } не можна вбудувати у презентацію (ліцензія), а шрифт основного тексту теми теж недоступний: текст відображається типовим шрифтом рушія
import-warning-effect-ignored = Ефект не імпортовано: { $detail }
import-warning-approximated = Наближене відображення: { $detail }
import-warning-unreadable-item = Нечитабельний елемент пропущено: { $detail }
import-warning-unreadable-part = Нечитабельна частина: { $detail }
import-warning-missing-part = Відсутня частина: { $detail }
import-warning-unsupported-chart = Непідтримувана діаграма: { $detail }
import-warning-unsupported-image = Непідтримуваний формат зображення: { $detail }
import-warning-oversized-image = Зображення завелике для імпорту (кількість пікселів): { $detail }
import-warning-external-image = Зв’язане зображення поза файлом не імпортовано: { $detail }
import-warning-unsafe-svg = Зображення SVG очищено від небезпечного вмісту або відкинуто: { $detail }
import-warning-unknown-table-style = Невідомий стиль таблиці: { $detail }
import-warning-unsafe-link = Посилання відхилено: { $detail }
import-warning-nesting-too-deep = Надто глибоке вкладення, обрізано: { $detail }
import-warning-font-embedded-unreadable = Нечитабельний вбудований шрифт: { $detail }
import-warning-truncated = Забагато попереджень: решту пропущено
render-chart-too-many-values = забагато значень для малювання ({ $count }, щонайбільше { $max })

lint-at-slide = слайд { $number } ({ $slide })
lint-at-element = слайд { $number } ({ $slide }), елемент { $element }
lint-underfilled = { $at }: вміст заповнює лише { $fill }% області вмісту; додайте вміст, збільште його або виберіть просторіший макет
lint-overflow = { $at }: { $side ->
    [page] переходить на іншу сторінку; скоротіть текст або розділіть слайд
    [right] виходить за правий край на { $pt } pt; скоротіть або звузьте його
   *[bottom] виходить за нижній край на { $pt } pt; скоротіть текст або розділіть слайд
}
lint-overlap = { $at }: його текст накладено на { $with } ({ $pct }% меншого); перемістіть або змініть розмір одного з них
lint-placeholder = { $at }: у { $field } досі заповнювач «{ $text }»; напишіть справжній текст
