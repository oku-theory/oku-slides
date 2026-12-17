cli-reading = чтение { $path }
cli-invalid-deck = недопустимая презентация: { $path }
cli-deck-valid = презентация корректна: слайдов — { $slides }
cli-deck-issue = проблема { $code }: { $issue }
cli-rendered = страниц: { $pages } → { $out } (компиляция { $compile }, SVG { $svg })
cli-asset-added = ресурс { $path } → { $id }
cli-saved = { $path }: страниц — { $pages }, PDF { $pdf } КБ, исходники { $sources } КБ
cli-opened = { $path }: слайдов — { $slides }, ресурсов — { $assets }, шрифтов — { $fonts }
cli-extracted = извлечено в { $dir }
cli-knowledge-extracted = знания: { $files } файлов, { $images } изображений в { $dir }
cli-stripped = { $path }: копия без исходников
cli-pdf-modified = PDF был изменён другой программой после Oku Slides
cli-tag-bases-unsaved = { $path }: сохранено без данных отмеченных версий { $tags }: чтение по этим меткам в этом файле не удастся
cli-iterations = --iterations должно быть > 0
cli-no-block = в презентации нет блока для редактирования
cli-blob-missing = блок исходников не найден
cli-roundtrip-mismatch = перечитанная презентация отличается от сохранённой
cli-bench-world = построение окружения (шрифты)   { $time }
cli-bench-first = первая компиляция               { $time }  (страниц: { $pages })
cli-bench-same = перекомпиляция без изменений    { $time }
cli-bench-edited-text = Изменённый текст { $n }
cli-bench-edit = перекомпиляция после set_text   { $time }
cli-bench-svg = SVG всех слайдов                { $time }  ({ $each } на слайд)
cli-bench-pdf = экспорт PDF                     { $time }  ({ $size } КБ)
cli-bench-embed = встраивание блока исходников    { $time }
cli-bench-extract = обратное чтение блока           { $time }
cli-bench-roundtrip = полный цикл презентации         идентично
cli-bench-history = шаг истории                     { $mean } ms в среднем, p50 { $p50 } ms
cli-serving = Oku Slides (dev) на http://{ $host }:{ $port }
cli-serving-token = откройте { $url } (токен действует до остановки сервера)
cli-models-dir = модели диктовки: { $dir }
cli-stopped = сервер остановлен
cli-not-found = не найдено
cli-bad-request = недопустимый запрос: { $reason }
cli-sse-full = слишком много уже открытых потоков событий
cli-forbidden = запрос отклонён: он поступил не из локального интерфейса
cli-unauthorized = запрос отклонён: токен доступа отсутствует или неверен
cli-exposed = прослушивание на { $host }: сервер доступен из сети; обслуживаются только клиенты, предъявившие токен этого запуска. Оставьте [serve] host на 127.0.0.1, если сеть вам не нужна
cli-imported = { $path }: { $slides ->
       [one] { $slides } слайд
       [few] { $slides } слайда
       [many] { $slides } слайдов
      *[other] { $slides } слайда
    }, { $pages ->
       [one] { $pages } страница
       [few] { $pages } страницы
       [many] { $pages } страниц
      *[other] { $pages } страницы
    }, { $losses ->
       [one] { $losses } потеря
       [few] { $losses } потери
       [many] { $losses } потерь
      *[other] { $losses } потери
    }, { $requests ->
       [one] { $requests } запрос виджета
       [few] { $requests } запроса виджетов
       [many] { $requests } запросов виджетов
      *[other] { $requests } запроса виджетов
    }
cli-import-write-failed = не удалось записать импортированную презентацию { $path }
cli-import-hifi-no-target = --pack и --theme относятся к режиму retrofit: импорт с высокой точностью (--mode hifi) создаёт собственный пакет и тему
cli-import-reference-hifi-only = --reference относится к режиму hifi: импорт retrofit не сравнивается с эталонным рендерингом
cli-import-scored = Визуальное отличие от { $witness }: в среднем { $mean }, { $above ->
    [0] ни одного слайда
    [one] { $above } слайд
    [few] { $above } слайда
   *[other] { $above } слайдов
} выше { $threshold }
cli-import-unscored = { $reason }

cli-about = Отрисовка и хранение презентаций Oku Slides
cli-arg-fonts = Дополнительная папка шрифтов (TTF/OTF); по умолчанию: paths.fonts в настройках
cli-cmd-check = Проверить презентацию и её базу знаний
cli-arg-deck = Презентация (JSON или .oku-slides.pdf)
cli-cmd-render = Отрисовать каждый слайд в SVG с рамками элементов
cli-arg-input = Файл deck.json или .oku-slides.pdf
cli-arg-out = Папка вывода
cli-arg-theme = Заменить тему презентации: встроенную или из библиотеки, по пространству имён, идентификатору или названию
cli-cmd-save = Сохранить презентацию как .oku-slides.pdf (PDF + блок исходников)
cli-arg-output = Файл для записи
cli-arg-assets = Папка ресурсов: каждый файл становится ресурсом sha256:…
cli-arg-embed-fonts = Также встроить шрифты из --fonts в исходники
cli-cmd-open = Открыть .oku-slides.pdf заново: извлечь презентацию, её ресурсы и базу знаний
cli-arg-extract = Папка, куда записать deck.json, assets/, fonts/ и базу знаний (knowledge/); существующие файлы перезаписываются, ничего не удаляется
cli-cmd-strip = Скопировать .oku-slides.pdf без блока исходников
cli-cmd-bench = Измерить время компиляции и экспорта
cli-arg-iterations = Число замеров на шаг
cli-cmd-schema = Вывести JSON-схему операций
cli-cmd-serve = Сервер разработки: интерфейс в браузере, без Tauri
cli-arg-serve-input = Презентация для открытия (.oku-slides.pdf или .json)
cli-arg-port = Порт; по умолчанию: serve.port в настройках
cli-arg-ui = Папка собранного интерфейса (ui/dist)
cli-cmd-usage = Суммирует использование агента, записанное в презентациях
cli-arg-usage-decks = Презентации (.oku-slides.pdf или JSON); ход, найденный в нескольких, считается один раз
cli-arg-usage-by = Группировать строки по дню, месяцу, модели, агенту, вкладке или презентации (дни UTC)
cli-arg-usage-since = Первый учитываемый день UTC (ГГГГ-ММ-ДД)
cli-arg-usage-until = Последний учитываемый день UTC (ГГГГ-ММ-ДД)
cli-arg-usage-json = Вывести отчёт в формате JSON
cli-cmd-import = Импортировать презентацию PowerPoint (.pptx) в .oku-slides.pdf
cli-arg-pptx = Презентация PowerPoint (.pptx)
cli-arg-mode = retrofit: содержимое на существующем пакете и теме; hifi: точная копия на созданных для неё пакете и теме
cli-arg-pack = Пакет макетов для retrofit (пространство имён, идентификатор или папка); можно повторять, по умолчанию essentiel
cli-arg-import-theme = Целевая тема: встроенная или из библиотеки, по пространству имён, идентификатору или названию; по умолчанию: тема по умолчанию
cli-arg-report = Также записать отчёт об импорте (JSON): потери, замены, охват
cli-arg-no-system-fonts = В режиме hifi не искать шрифты презентации среди системных шрифтов
cli-arg-reference = В режиме hifi сравнивать каждый слайд с эталонным рендерингом презентации: auto (по умолчанию: [import] witness, иначе office2pdf), office2pdf, soffice (LibreOffice) или нет (none)

cli-cmd-replay = Воспроизводит запросы сценария с агентом, шаг за шагом
cli-cmd-replay-run = Воспроизводит шаги сценария с одним агентом: изображения слайдов, контрольная точка, ответы и стоимость каждого шага
cli-arg-replay-scenario = Файл сценария (scenario.toml)
cli-arg-replay-agent = Пресет агента из настроек, с необязательной моделью (пресет:модель); два, соединённые знаком + (простой+сложный), запускают маршрутизатор ходов; по умолчанию: цели из настроек
cli-arg-replay-steps = Шаги для воспроизведения: 23..60, 23 или 23..
cli-arg-replay-from = Воспроизвести с этого шага до конца, продолжив с контрольной точки из --base
cli-arg-replay-base = Папка агента предыдущего прогона, с контрольной точки которого продолжается воспроизведение
cli-arg-replay-variant = Папка, чьи instructions/ и packs/ устанавливаются для прогона
cli-arg-replay-keep-pins = Сохранить пакеты и темы, закреплённые стартовой колодой или контрольной точкой, вместо перевода их на текущую версию библиотеки перед первым шагом
cli-arg-replay-fulfilment-judge = Судья выполнения запроса в прогоне, как preset или preset:model; его preset должен объявлять confine; выключен, если не указан, никогда не берётся из настроек приложения
cli-arg-replay-out = Папка прогонов; по умолчанию: runs/ рядом со сценарием
cli-arg-replay-step-timeout = Время на каждый шаг, в миллисекундах
cli-cmd-replay-judge = Заново оценить папку прогона на месте по критериям
cli-arg-replay-run-dir = Папка агента оцениваемого прогона
cli-arg-replay-judge-final-only = Оценить только итоговую презентацию; прежние оценки шагов удаляются
cli-arg-replay-judge = Команда судьи, разбирается как строка оболочки, но никогда не запускается через оболочку; по умолчанию: claude -p
cli-arg-replay-judge-model = Модель команды судьи по умолчанию
cli-arg-replay-judge-samples = Вызовов судьи за проход, с усреднением (не меньше 1)
cli-arg-replay-final-judge-samples = Вызовов судьи для итоговой презентации, с усреднением (по умолчанию: --judge-samples)
cli-arg-replay-judge-timeout = Время судьи на каждый шаг, в секундах
cli-arg-replay-final-judge-timeout = Время судьи на итоговую презентацию, в секундах
cli-arg-replay-no-judge = Не оценивать прогон
cli-replay-step = Шаг { $step } выполнен за { $seconds } с, изменённые слайды: { $changed }
cli-replay-packs-updated = Обновления пакетов и тем приняты в начале, перемещено закреплений: { $count }
cli-replay-model-not-used = { $used ->
    [none] Агент не предлагает выбор модели: модель { $asked } не использовалась.
   *[other] Агент работал на модели { $used }, а не { $asked }: укажите идентификатор модели, которую предлагает агент.
}
cli-replay-done = Прогон записан в { $dir }. Шагов: { $steps }, известная стоимость: { $cost } USD, шагов с неизвестной стоимостью: { $unknown }, отмеченных ответов: { $flagged }
cli-replay-judge-step = Шаг { $step } оценён: { $headline }/5
cli-replay-judge-step-unjudged = Шаг { $step } не оценён: { $reason }
cli-replay-judge-final = Итоговая презентация оценена: { $headline }/5
cli-replay-judge-final-unjudged = Итоговая презентация не оценена: { $reason }
cli-replay-judged = Прогон { $dir } оценён заново. Известная стоимость: { $cost } USD, проходов с неизвестной стоимостью: { $unknown }
cli-replay-no-manifest = в папке пакета нет manifest.json
cli-replay-stack-closed = агент перестал отправлять события до конца хода
cli-replay-no-tab = в рабочей области воспроизведения нет вкладки
cli-replay-error-read = Не удалось прочитать { $path }: { $message }
cli-replay-error-toml = { $path } не является допустимым сценарием: { $message }
cli-replay-error-missing-file = Файл { $path } шага { $step } не найден
cli-replay-error-path-outside-scenario = Путь { $path } шага { $step } выходит за пределы папки сценария
cli-replay-error-unsorted-steps = Шаг { $step } нарушает порядок: номера шагов должны возрастать
cli-replay-error-empty-scenario = В сценарии { $path } нет шагов
cli-replay-error-bad-range = Недопустимый диапазон шагов «{ $text }»: ожидалось 23..60, 23 или 23..
cli-replay-error-bad-weights = Недопустимые веса оценок: { $reason }
cli-replay-error-unanswered-ask = Ни одно правило и ни одно значение по умолчанию не отвечает на вопрос агента «{ $question }»
cli-replay-error-choice-not-offered = Ответ на «{ $question }» не входит в его варианты: { $labels }
cli-replay-error-rule-kind-mismatch = Правило { $rule } для «{ $question }» задаёт { $field }, что вопрос типа { $ask } не принимает
cli-replay-error-bad-agent = Недопустимый агент «{ $text }»: ожидался пресет, пресет:модель или два из них через +
cli-replay-error-run-record-invalid = Недопустимая запись прогона { $path }: { $message }
cli-replay-error-write = Не удалось записать { $path }: { $message }
cli-replay-error-unknown-preset = Нет пресета агента «{ $preset }»; известные пресеты: { $known }
cli-replay-error-pack-refused = Пакет { $pack } отклонён: { $diagnostics }
cli-replay-error-out-dir-tracked = Папка вывода { $path } находится в git-репозитории и не игнорируется: добавьте её в .gitignore или выберите другую папку
cli-replay-error-out-dir-check = Не удаётся определить, отслеживает ли git выходную папку { $path }: { $message }
cli-replay-error-missing-checkpoint = Невозможно продолжить: нет контрольной точки шага { $step } ({ $path })
cli-replay-error-step-failed = Шаг { $step } не выполнен: { $error }; run.json сохраняет выполненные шаги
cli-replay-error-theme-refused = Невозможно применить тему «{ $theme }»: { $message }
cli-replay-error-pack-update-refused = Стартовая колода отклонила обновление пакета или темы: { $message }
cli-replay-error-no-step-in-range = Нет шагов сценария в { $range }
cli-replay-error-run-exists = Папка прогона { $path } уже существует
cli-replay-error-verdict-parse = Ответ судьи не является допустимым вердиктом: { $message }
cli-replay-error-judge-error = Ошибка судьи: { $message }
cli-replay-error-judge-timeout = Судья не ответил за { $seconds } с
cli-replay-error-child-timeout = Команда не завершилась за { $seconds } с
cli-replay-error-child-failed = Команда завершилась ошибкой ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = Команда вывела больше { $limit } байт
cli-replay-error-child-spawn = Не удаётся запустить { $program }: { $message }
cli-replay-error-bad-judge-command = Недопустимая команда судьи «{ $text }»: { $message }
cli-replay-error-judge-not-found = Программа судьи { $program } не найдена
cli-replay-error-scenario-mismatch = Прогон { $run } не является прогоном сценария { $scenario }: { $reason }
cli-replay-error-duplicate-agent = Агент { $agent } указан дважды: каждому агенту нужна своя папка прогона
cli-replay-error-agents-failed = Агенты завершились с ошибкой: { $agents }
cli-replay-error-router-unavailable = Маршрутизатор ходов не может работать: { $message }
cli-cmd-replay-compare = Сравнить прогоны рядом на HTML-странице: оценки, отличия от первого прогона, стоимость и изображения слайдов
cli-arg-replay-compare-runs = Папки агента сравниваемых прогонов (не менее двух); первый служит точкой отсчёта для отличий
cli-arg-replay-compare-out = HTML-файл для записи; по умолчанию: compare.html рядом с папкой первого прогона
cli-replay-compare-row = { $agent }: общая оценка { $headline } ({ $delta } относительно первого), среднее по шагам { $steps }, стоимость { $cost } USD, проходов с неизвестной стоимостью: { $unknown }, отмеченных ответов: { $flagged }
cli-replay-compare-routes = { $agent }: простой { $simple }/{ $routed }, { $fallbacks ->
    [one] запасных: { $fallbacks }
   *[other] запасных: { $fallbacks }
}
cli-replay-compare-cache = { $agent }: { $share } % входных данных прочитано из кэша промпта
cli-replay-compare-cache-unknown = { $agent }: доля чтения из кэша неизвестна (шаг без счётчиков кэша)
cli-replay-compared = Сравнение записано в { $path }
cli-replay-agent-failed = { $agent } завершился с ошибкой: { $error }
cli-replay-error-compare-too-few = Для сравнения нужно не менее двух прогонов
cli-replay-error-compare-mismatch = Эти прогоны нельзя сравнивать: они различаются по параметру { $field }
replay-report-started = запущен { $at }
replay-report-judge = судья { $model } · рубрика { $rubric }
replay-report-not-judged = не оценён
replay-report-resumed = Возобновлён с шага { $step } от контрольной точки { $checkpoint } прогона { $run }
replay-report-totals = Итоги
replay-report-cost = стоимость { $cost } USD
replay-report-unknown-turns = { $unknown } проходов с неизвестной стоимостью
replay-report-duration-flagged = длительность { $seconds } с · отмеченных ответов: { $flagged }
replay-report-seconds = { $seconds } с
replay-report-cache = прочитано из кэша { $share } %
replay-report-fulfilment = { $agent }: судья выполнения, стоимость { $cost } USD ({ $share } % стоимости агента и судьи, { $unknown } с неизвестной стоимостью), найдено { $found }, ничего { $nothing }, сбоев { $failed }, нераспознанных { $other }
replay-report-step = Шаг { $id }
replay-report-skipped = пропущен
replay-report-manual-edit = ручная правка
replay-report-step-unknown = (шага нет в сценарии)
replay-report-reference-text = Текст-образец
replay-report-reference = Образец
replay-report-substitutions = Подстановки
replay-report-slides = Слайды
replay-report-judge-title = Судья
replay-report-answers = Ответы
replay-report-warning = предупреждение: { $text }
replay-report-stopped = остановлен: { $reason }
replay-report-error = ошибка: { $text }
replay-report-deck = Колода
replay-report-final-deck = Итоговая колода
replay-report-verdict = оценка { $headline }/5 · разброс { $spread } · выборок { $samples }
replay-report-sample = Выборка { $n }
replay-report-slide-comment = слайд { $slide }: { $comment }
replay-report-unjudged = не оценён: { $reason }
replay-report-raw-output = Необработанный вывод судьи
replay-report-layout-richness = богатство макетов
replay-report-widget-craft = качество виджетов
replay-report-hierarchy-polish = проработка иерархии
replay-report-defects = дефекты
replay-report-instruction-fidelity = следование инструкциям
replay-report-fact-fidelity = точность фактов
replay-report-picture-unavailable = { $caption } (изображение недоступно)
replay-report-flagged = отмечен (по умолчанию)
replay-report-comparison = Сравнение
replay-report-comparison-title = Сравнение - { $scenario }
replay-report-vs-first = Оценки относительно первого прогона
replay-report-col-agent = агент
replay-report-col-headline = оценка
replay-report-col-steps-mean = среднее по шагам
replay-report-col-cost = стоимость (USD)
replay-report-col-duration = длительность
replay-report-col-flagged = отмеченные ответы
replay-report-col-routes = маршруты
replay-report-routes = простой { $simple }/{ $routed }, { $fallbacks ->
    [one] запасных: { $fallbacks }
   *[other] запасных: { $fallbacks }
}
replay-report-col-lint = проверка слайдов
replay-report-col-cache = прочитано из кэша
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] проверка слайдов: замечаний нет
   *[other] проверка слайдов: { $counts }
}
replay-report-lint-blocking = { $errors } блокирующих
replay-report-step-missing = шага нет в этом прогоне
replay-report-final-decks = Итоговые колоды
replay-report-cost-unknown = { $cost } (+{ $unknown } проходов с неизвестной стоимостью)
replay-report-train-title = Обучение
replay-report-train-best = лучший вариант { $path }
replay-report-train-curve = Оценка обучения по итерациям
replay-report-train-iterations = Итерации
replay-report-train-col-train = { $agent } обучение
replay-report-train-col-holdout = { $agent } контроль
replay-report-train-col-kept = сохранён
replay-report-train-col-reason = причина
replay-report-train-col-rationale = обоснование
replay-report-train-diff = Лучший вариант по сравнению с начальным
replay-report-train-binary = Двоичный файл, не показан
replay-report-train-unchanged = Лучший вариант совпадает с начальным
cli-replay-error-variant-layout = Вариант { $path } отклонён: { $reason }
cli-replay-error-bad-train-config = Недопустимый параметр обучения: { $reason }
cli-replay-error-baseline-failed = Базовый повтор не дал оценки: { $reason }
cli-replay-error-train-not-resumable = Обучение нельзя возобновить: { $reason ->
       [no-setup] файл train.json старше --resume и не содержит настроек
       [older-format] файл train.json записан более старой версией, чьи оценки эта версия не может прочитать
       [scenario-differs] сценарий отличается от сценария обучения
       [train-range-differs] диапазон обучения отличается от записанного
       [holdout-range-differs] контрольный диапазон отличается от диапазона обучения
       [start-variant-differs] начальный вариант отличается от варианта обучения
       [judge-differs] судья отличается от судьи обучения
       [judge-samples-differ] число выборок судьи отличается от числа в обучении
       [final-judge-samples-differ] число выборок судьи для итоговой презентации отличается от числа в обучении
       [rubric-differs] рубрика отличается от рубрики обучения
       [pins-frozen-in-training] обучение зафиксировало свои пины: возобновите его с --keep-pins
       [pins-adopted-in-training] обучение приняло пины библиотеки: возобновите его без --keep-pins
       [train-base-differs] контрольная точка, с которой начинается диапазон обучения, отличается от записанной
       [holdout-base-differs] контрольная точка, с которой начинается контрольный диапазон, отличается от точки обучения
       [agents-differ] агенты отличаются от агентов обучения
       [baseline-scores-missing] нет базовых оценок обучения
       [scores-mismatch] оценки обучения не соответствуют его агентам
       [note-missing] нет заметки { $path }
      *[best-variant-changed] лучший вариант { $path } изменился с тех пор, как был сохранён
    }
cli-replay-error-unknown-cost = У { $turns } ходов или вызовов неизвестная стоимость: укажите --allow-unknown-cost, чтобы продолжить обучение
cli-replay-error-optimizer-wrote-outside = Оптимизатор изменил { $path } вне своей папки варианта: обучение остановлено
cli-replay-error-optimizer-failed = Сбой оптимизатора: { $message }
cli-replay-error-child-io = Не удаётся прочитать вывод { $program }: { $message }
cli-replay-error-guard-too-many-files = В { $root } больше { $limit } записей для наблюдения во время обучения
cli-replay-error-judge-samples-too-few = Для обучения нужно не меньше 2 выборок судьи по итоговой презентации, а не { $samples }
cli-replay-error-base-step-failed = Шаг { $step } базового прогона { $path } завершился ошибкой: с него нельзя продолжить
cli-cmd-replay-train = Обучить варианты инструкций и пакетов: оптимизатор их предлагает, повторы и судья их оценивают
cli-arg-replay-train-base = Папка агента прежнего прогона, с контрольных точек которого продолжаются оба диапазона
cli-arg-replay-train-train = Шаги, на которых обучаются варианты: 23..60, 23 или 23..
cli-arg-replay-train-holdout = Отложенные шаги для проверки, что вариант не ухудшается
cli-arg-replay-train-iterations = Наибольшее число итераций после базовой
cli-arg-replay-train-max-cost = Предел стоимости в USD: после него итерации не запускаются
cli-arg-replay-train-out = Папка обучения; по умолчанию: train/ рядом со сценарием
cli-arg-replay-train-variant = Папка начального варианта (instructions/ и packs/); по умолчанию: встроенные инструкции
cli-arg-replay-train-optimizer = Команда оптимизатора, разбирается как строка оболочки, но никогда не запускается через оболочку; по умолчанию: claude -p
cli-arg-replay-train-optimizer-timeout = Время оптимизатора на каждое предложение, в секундах
cli-arg-replay-train-final-judge-samples = Вызовов судьи для итоговой презентации каждого диапазона, с усреднением (не меньше 2)
cli-arg-replay-train-allow-unknown-cost = Продолжать обучение, если некоторые вызовы не сообщают стоимость
cli-arg-replay-train-resume = Возобновить обучение из выходной папки, повторно используя завершённые и оценённые прогоны
cli-replay-train-done = Обучение записано в { $dir }. Итераций: { $iterations }, лучший вариант: { $best }, известная стоимость: { $cost } USD, вызовов неизвестной стоимости: { $unknown }
cli-replay-error-bad-optimizer-command = Недопустимая команда оптимизатора «{ $text }»: { $message }
cli-replay-error-optimizer-not-found = Программа оптимизатора { $program } не найдена
