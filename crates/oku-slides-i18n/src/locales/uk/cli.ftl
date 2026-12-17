cli-reading = читання { $path }
cli-invalid-deck = недопустима презентація: { $path }
cli-deck-valid = презентація коректна: слайдів — { $slides }
cli-deck-issue = проблема { $code }: { $issue }
cli-rendered = сторінок: { $pages } → { $out } (компіляція { $compile }, SVG { $svg })
cli-asset-added = ресурс { $path } → { $id }
cli-saved = { $path }: сторінок — { $pages }, PDF { $pdf } КБ, вихідні дані { $sources } КБ
cli-opened = { $path }: слайдів — { $slides }, ресурсів — { $assets }, шрифтів — { $fonts }
cli-extracted = видобуто до { $dir }
cli-knowledge-extracted = знання: { $files } файлів, { $images } зображень у { $dir }
cli-stripped = { $path }: копія без вихідних даних
cli-pdf-modified = PDF змінено іншою програмою після Oku Slides
cli-tag-bases-unsaved = { $path }: збережено без даних позначених версій { $tags }: читання за цими мітками в цьому файлі не вдасться
cli-iterations = --iterations має бути > 0
cli-no-block = у презентації немає блоку для редагування
cli-blob-missing = блок вихідних даних не знайдено
cli-roundtrip-mismatch = перечитана презентація відрізняється від збереженої
cli-bench-world = побудова середовища (шрифти)    { $time }
cli-bench-first = перша компіляція                { $time }  (сторінок: { $pages })
cli-bench-same = перекомпіляція без змін         { $time }
cli-bench-edited-text = Змінений текст { $n }
cli-bench-edit = перекомпіляція після set_text   { $time }
cli-bench-svg = SVG усіх слайдів                { $time }  ({ $each } на слайд)
cli-bench-pdf = експорт PDF                     { $time }  ({ $size } КБ)
cli-bench-embed = вбудовування блоку даних        { $time }
cli-bench-extract = зворотне читання блоку          { $time }
cli-bench-roundtrip = повний цикл презентації         ідентично
cli-bench-history = крок історії                    { $mean } ms в середньому, p50 { $p50 } ms
cli-serving = Oku Slides (dev) на http://{ $host }:{ $port }
cli-serving-token = відкрийте { $url } (токен дійсний до зупинки сервера)
cli-models-dir = моделі диктування: { $dir }
cli-stopped = сервер зупинено
cli-not-found = не знайдено
cli-bad-request = недопустимий запит: { $reason }
cli-sse-full = забагато вже відкритих потоків подій
cli-forbidden = запит відхилено: він надійшов не з локального інтерфейсу
cli-unauthorized = запит відхилено: токен доступу відсутній або хибний
cli-exposed = прослуховування на { $host }: сервер доступний із мережі; обслуговуються лише клієнти, що пред'являють токен цього запуску. Залиште [serve] host на 127.0.0.1, якщо мережа вам не потрібна
cli-imported = { $path }: { $slides ->
       [one] { $slides } слайд
       [few] { $slides } слайди
       [many] { $slides } слайдів
      *[other] { $slides } слайда
    }, { $pages ->
       [one] { $pages } сторінка
       [few] { $pages } сторінки
       [many] { $pages } сторінок
      *[other] { $pages } сторінки
    }, { $losses ->
       [one] { $losses } втрата
       [few] { $losses } втрати
       [many] { $losses } втрат
      *[other] { $losses } втрати
    }, { $requests ->
       [one] { $requests } запит віджета
       [few] { $requests } запити віджетів
       [many] { $requests } запитів віджетів
      *[other] { $requests } запиту віджетів
    }
cli-import-write-failed = не вдалося записати імпортовану презентацію { $path }
cli-import-hifi-no-target = --pack і --theme стосуються режиму retrofit: імпорт із високою точністю (--mode hifi) створює власний пакет і тему
cli-import-reference-hifi-only = --reference належить до режиму hifi: імпорт retrofit не порівнюється з еталонним рендерингом
cli-import-scored = Візуальна відмінність від { $witness }: у середньому { $mean }, { $above ->
    [0] жодного слайда
    [one] { $above } слайд
    [few] { $above } слайди
   *[other] { $above } слайдів
} вище { $threshold }
cli-import-unscored = { $reason }

cli-about = Відтворення та зберігання презентацій Oku Slides
cli-arg-fonts = Додаткова тека шрифтів (TTF/OTF); типово: paths.fonts у налаштуваннях
cli-cmd-check = Перевірити презентацію та її базу знань
cli-arg-deck = Презентація (JSON або .oku-slides.pdf)
cli-cmd-render = Відтворити кожен слайд у SVG з рамками елементів
cli-arg-input = Файл deck.json або .oku-slides.pdf
cli-arg-out = Тека виводу
cli-arg-theme = Замінити тему презентації: вбудовану або з бібліотеки, за простором імен, ідентифікатором чи назвою
cli-cmd-save = Зберегти презентацію як .oku-slides.pdf (PDF + блок вихідних даних)
cli-arg-output = Файл для запису
cli-arg-assets = Тека ресурсів: кожен файл стає ресурсом sha256:…
cli-arg-embed-fonts = Також вбудувати шрифти з --fonts у вихідні дані
cli-cmd-open = Повторно відкрити .oku-slides.pdf: видобути презентацію, її ресурси та базу знань
cli-arg-extract = Тека, куди записати deck.json, assets/, fonts/ і базу знань (knowledge/); наявні файли перезаписуються, жоден не видаляється
cli-cmd-strip = Скопіювати .oku-slides.pdf без блоку вихідних даних
cli-cmd-bench = Виміряти час компіляції та експорту
cli-arg-iterations = Кількість вимірювань на крок
cli-cmd-schema = Вивести JSON-схему операцій
cli-cmd-serve = Сервер розробки: інтерфейс у браузері, без Tauri
cli-arg-serve-input = Презентація для відкриття (.oku-slides.pdf або .json)
cli-arg-port = Порт; типово: serve.port у налаштуваннях
cli-arg-ui = Тека зібраного інтерфейсу (ui/dist)
cli-cmd-usage = Підсумовує використання агента, записане в презентаціях
cli-arg-usage-decks = Презентації (.oku-slides.pdf або JSON); хід, знайдений у кількох, враховується один раз
cli-arg-usage-by = Групувати рядки за днем, місяцем, моделлю, агентом, вкладкою або презентацією (дні UTC)
cli-arg-usage-since = Перший врахований день UTC (РРРР-ММ-ДД)
cli-arg-usage-until = Останній врахований день UTC (РРРР-ММ-ДД)
cli-arg-usage-json = Вивести звіт у форматі JSON
cli-cmd-import = Імпортувати презентацію PowerPoint (.pptx) у .oku-slides.pdf
cli-arg-pptx = Презентація PowerPoint (.pptx)
cli-arg-mode = retrofit: вміст на наявному пакеті й темі; hifi: точна копія на створених для неї пакеті й темі
cli-arg-pack = Пакет макетів для retrofit (простір імен, ідентифікатор або тека); можна повторювати, типово essentiel
cli-arg-import-theme = Цільова тема: вбудована або з бібліотеки, за простором імен, ідентифікатором чи назвою; типово: тема за замовчуванням
cli-arg-report = Також записати звіт про імпорт (JSON): втрати, заміни, охоплення
cli-arg-no-system-fonts = У режимі hifi не шукати шрифти презентації серед системних шрифтів
cli-arg-reference = У режимі hifi порівнювати кожен слайд з еталонним рендерингом презентації: auto (типово: [import] witness, інакше office2pdf), office2pdf, soffice (LibreOffice) чи ні (none)

cli-cmd-replay = Відтворює запити сценарію з агентом, крок за кроком
cli-cmd-replay-run = Відтворює кроки сценарію з одним агентом: зображення слайдів, контрольна точка, відповіді та вартість кожного кроку
cli-arg-replay-scenario = Файл сценарію (scenario.toml)
cli-arg-replay-agent = Пресет агента з налаштувань, з необов'язковою моделлю (пресет:модель); два, з'єднані знаком + (простий+складний), запускають маршрутизатор ходів; типово: цілі з налаштувань
cli-arg-replay-steps = Кроки для відтворення: 23..60, 23 або 23..
cli-arg-replay-from = Відтворити з цього кроку до кінця, продовживши з контрольної точки з --base
cli-arg-replay-base = Тека агента попереднього прогону, з контрольної точки якого продовжується відтворення
cli-arg-replay-variant = Тека, чиї instructions/ і packs/ встановлюються для прогону
cli-arg-replay-keep-pins = Зберегти пакети й теми, закріплені стартовою колодою або контрольною точкою, замість переведення їх на поточну версію бібліотеки перед першим кроком
cli-arg-replay-fulfilment-judge = Суддя виконання запиту в прогоні, як preset або preset:model; його preset має оголошувати confine; вимкнений, якщо не вказано, ніколи не береться з налаштувань застосунку
cli-arg-replay-out = Тека прогонів; типово: runs/ поруч зі сценарієм
cli-arg-replay-step-timeout = Час на кожен крок, у мілісекундах
cli-cmd-replay-judge = Заново оцінити теку прогону на місці за критеріями
cli-arg-replay-run-dir = Тека агента прогону, який оцінюють
cli-arg-replay-judge-final-only = Оцінити лише підсумкову презентацію; попередні оцінки кроків видаляються
cli-arg-replay-judge = Команда судді, розбирається як рядок оболонки, але ніколи не запускається через оболонку; за замовчуванням: claude -p
cli-arg-replay-judge-model = Модель типової команди судді
cli-arg-replay-judge-samples = Викликів судді за прохід, з усередненням (щонайменше 1)
cli-arg-replay-final-judge-samples = Викликів судді для підсумкової презентації, з усередненням (типово: --judge-samples)
cli-arg-replay-judge-timeout = Час судді на кожен крок, у секундах
cli-arg-replay-final-judge-timeout = Час судді на підсумкову презентацію, у секундах
cli-arg-replay-no-judge = Не оцінювати прогін
cli-replay-step = Крок { $step } виконано за { $seconds } с, змінені слайди: { $changed }
cli-replay-packs-updated = Оновлення пакетів і тем прийнято на початку, переміщено закріплень: { $count }
cli-replay-model-not-used = { $used ->
    [none] Агент не пропонує вибору моделі: модель { $asked } не використано.
   *[other] Агент працював на моделі { $used }, а не { $asked }: вкажіть ідентифікатор моделі, яку пропонує агент.
}
cli-replay-done = Прогон записано в { $dir }. Кроків: { $steps }, відома вартість: { $cost } USD, кроків з невідомою вартістю: { $unknown }, позначених відповідей: { $flagged }
cli-replay-judge-step = Крок { $step } оцінено: { $headline }/5
cli-replay-judge-step-unjudged = Крок { $step } не оцінено: { $reason }
cli-replay-judge-final = Підсумкову презентацію оцінено: { $headline }/5
cli-replay-judge-final-unjudged = Підсумкову презентацію не оцінено: { $reason }
cli-replay-judged = Прогін { $dir } оцінено заново. Відома вартість: { $cost } USD, проходів з невідомою вартістю: { $unknown }
cli-replay-no-manifest = у теці пакета немає manifest.json
cli-replay-stack-closed = агент припинив надсилати події до кінця ходу
cli-replay-no-tab = робочий простір відтворення не має вкладки
cli-replay-error-read = Не вдалося прочитати { $path }: { $message }
cli-replay-error-toml = { $path } не є дійсним сценарієм: { $message }
cli-replay-error-missing-file = Файл { $path } кроку { $step } не знайдено
cli-replay-error-path-outside-scenario = Шлях { $path } кроку { $step } виходить за межі теки сценарію
cli-replay-error-unsorted-steps = Крок { $step } порушує порядок: номери кроків мають зростати
cli-replay-error-empty-scenario = Сценарій { $path } не має кроків
cli-replay-error-bad-range = Недійсний діапазон кроків «{ $text }»: очікувалося 23..60, 23 або 23..
cli-replay-error-bad-weights = Недійсні ваги оцінок: { $reason }
cli-replay-error-unanswered-ask = Жодне правило чи типове значення не відповідає на запитання агента «{ $question }»
cli-replay-error-choice-not-offered = Відповідь на «{ $question }» не входить до його варіантів: { $labels }
cli-replay-error-rule-kind-mismatch = Правило { $rule } для «{ $question }» задає { $field }, чого запитання типу { $ask } не приймає
cli-replay-error-bad-agent = Недійсний агент «{ $text }»: очікувався пресет, пресет:модель або два з них через +
cli-replay-error-run-record-invalid = Недійсний запис прогону { $path }: { $message }
cli-replay-error-write = Не вдалося записати { $path }: { $message }
cli-replay-error-unknown-preset = Немає пресета агента «{ $preset }»; відомі пресети: { $known }
cli-replay-error-pack-refused = Пакет { $pack } відхилено: { $diagnostics }
cli-replay-error-out-dir-tracked = Тека виводу { $path } у git-репозиторії й не ігнорується: додайте її до .gitignore або виберіть іншу теку
cli-replay-error-out-dir-check = Не вдається визначити, чи відстежує git вихідну теку { $path }: { $message }
cli-replay-error-missing-checkpoint = Неможливо продовжити: бракує контрольної точки кроку { $step } ({ $path })
cli-replay-error-step-failed = Крок { $step } не вдався: { $error }; run.json зберігає виконані кроки
cli-replay-error-theme-refused = Неможливо застосувати тему «{ $theme }»: { $message }
cli-replay-error-pack-update-refused = Стартова колода відхилила оновлення пакета або теми: { $message }
cli-replay-error-no-step-in-range = Немає кроків сценарію в { $range }
cli-replay-error-run-exists = Тека прогону { $path } вже існує
cli-replay-error-verdict-parse = Відповідь судді не є дійсним вердиктом: { $message }
cli-replay-error-judge-error = Помилка судді: { $message }
cli-replay-error-judge-timeout = Суддя не відповів за { $seconds } с
cli-replay-error-child-timeout = Команда не завершилася за { $seconds } с
cli-replay-error-child-failed = Команда завершилася з помилкою ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = Команда вивела понад { $limit } байтів
cli-replay-error-child-spawn = Не вдається запустити { $program }: { $message }
cli-replay-error-bad-judge-command = Недійсна команда судді «{ $text }»: { $message }
cli-replay-error-judge-not-found = Програму судді { $program } не знайдено
cli-replay-error-scenario-mismatch = Прогін { $run } не є прогоном сценарію { $scenario }: { $reason }
cli-replay-error-duplicate-agent = Агента { $agent } указано двічі: кожному агенту потрібна власна тека прогону
cli-replay-error-agents-failed = Агенти завершилися з помилкою: { $agents }
cli-replay-error-router-unavailable = Маршрутизатор ходів не може працювати: { $message }
cli-cmd-replay-compare = Порівняти прогони поруч на HTML-сторінці: оцінки, відмінності від першого прогону, вартість і зображення слайдів
cli-arg-replay-compare-runs = Теки агента порівнюваних прогонів (не менше двох); перший слугує точкою відліку для відмінностей
cli-arg-replay-compare-out = HTML-файл для запису; типово: compare.html поруч із текою першого прогону
cli-replay-compare-row = { $agent }: загальна оцінка { $headline } ({ $delta } відносно першого), середнє за кроками { $steps }, вартість { $cost } USD, проходів з невідомою вартістю: { $unknown }, позначених відповідей: { $flagged }
cli-replay-compare-routes = { $agent }: простий { $simple }/{ $routed }, { $fallbacks ->
    [one] запасних: { $fallbacks }
   *[other] запасних: { $fallbacks }
}
cli-replay-compare-cache = { $agent }: { $share } % вхідних даних прочитано з кешу промпту
cli-replay-compare-cache-unknown = { $agent }: частка читання з кешу невідома (крок без лічильників кешу)
cli-replay-compared = Порівняння записано в { $path }
cli-replay-agent-failed = { $agent } завершився з помилкою: { $error }
cli-replay-error-compare-too-few = Для порівняння потрібно щонайменше два прогони
cli-replay-error-compare-mismatch = Ці прогони не можна порівнювати: вони відрізняються параметром { $field }
replay-report-started = запущено { $at }
replay-report-judge = суддя { $model } · рубрика { $rubric }
replay-report-not-judged = не оцінено
replay-report-resumed = Відновлено з кроку { $step } від контрольної точки { $checkpoint } прогону { $run }
replay-report-totals = Підсумки
replay-report-cost = вартість { $cost } USD
replay-report-unknown-turns = { $unknown } проходів з невідомою вартістю
replay-report-duration-flagged = тривалість { $seconds } с · позначених відповідей: { $flagged }
replay-report-seconds = { $seconds } с
replay-report-cache = прочитано з кешу { $share } %
replay-report-fulfilment = { $agent }: суддя виконання, вартість { $cost } USD ({ $share } % вартості агента і судді, { $unknown } з невідомою вартістю), знайдено { $found }, нічого { $nothing }, збоїв { $failed }, нерозпізнаних { $other }
replay-report-step = Крок { $id }
replay-report-skipped = пропущено
replay-report-manual-edit = ручне редагування
replay-report-step-unknown = (кроку немає в сценарії)
replay-report-reference-text = Текст-зразок
replay-report-reference = Зразок
replay-report-substitutions = Підстановки
replay-report-slides = Слайди
replay-report-judge-title = Суддя
replay-report-answers = Відповіді
replay-report-warning = попередження: { $text }
replay-report-stopped = зупинено: { $reason }
replay-report-error = помилка: { $text }
replay-report-deck = Колода
replay-report-final-deck = Підсумкова колода
replay-report-verdict = оцінка { $headline }/5 · розкид { $spread } · вибірок { $samples }
replay-report-sample = Вибірка { $n }
replay-report-slide-comment = слайд { $slide }: { $comment }
replay-report-unjudged = не оцінено: { $reason }
replay-report-raw-output = Необроблений вивід судді
replay-report-layout-richness = багатство макетів
replay-report-widget-craft = якість віджетів
replay-report-hierarchy-polish = опрацювання ієрархії
replay-report-defects = дефекти
replay-report-instruction-fidelity = дотримання інструкцій
replay-report-fact-fidelity = точність фактів
replay-report-picture-unavailable = { $caption } (зображення недоступне)
replay-report-flagged = позначено (типово)
replay-report-comparison = Порівняння
replay-report-comparison-title = Порівняння - { $scenario }
replay-report-vs-first = Оцінки відносно першого прогону
replay-report-col-agent = агент
replay-report-col-headline = оцінка
replay-report-col-steps-mean = середнє за кроками
replay-report-col-cost = вартість (USD)
replay-report-col-duration = тривалість
replay-report-col-flagged = позначені відповіді
replay-report-col-routes = маршрути
replay-report-routes = простий { $simple }/{ $routed }, { $fallbacks ->
    [one] запасних: { $fallbacks }
   *[other] запасних: { $fallbacks }
}
replay-report-col-lint = перевірка слайдів
replay-report-col-cache = прочитано з кешу
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] перевірка слайдів: зауважень немає
   *[other] перевірка слайдів: { $counts }
}
replay-report-lint-blocking = { $errors } блокувальних
replay-report-step-missing = кроку немає в цьому прогоні
replay-report-final-decks = Підсумкові колоди
replay-report-cost-unknown = { $cost } (+{ $unknown } проходів з невідомою вартістю)
replay-report-train-title = Навчання
replay-report-train-best = найкращий варіант { $path }
replay-report-train-curve = Оцінка навчання за ітераціями
replay-report-train-iterations = Ітерації
replay-report-train-col-train = { $agent } навчання
replay-report-train-col-holdout = { $agent } контроль
replay-report-train-col-kept = збережено
replay-report-train-col-reason = причина
replay-report-train-col-rationale = обґрунтування
replay-report-train-diff = Найкращий варіант порівняно з початковим
replay-report-train-binary = Двійковий файл, не показано
replay-report-train-unchanged = Найкращий варіант збігається з початковим
cli-replay-error-variant-layout = Варіант { $path } відхилено: { $reason }
cli-replay-error-bad-train-config = Неприпустимий параметр навчання: { $reason }
cli-replay-error-baseline-failed = Базовий повтор не дав оцінки: { $reason }
cli-replay-error-train-not-resumable = Навчання не можна відновити: { $reason ->
       [no-setup] файл train.json старший за --resume і не містить налаштувань
       [older-format] файл train.json записала старіша версія, чиї оцінки ця версія не може прочитати
       [scenario-differs] сценарій відрізняється від сценарію навчання
       [train-range-differs] діапазон навчання відрізняється від записаного
       [holdout-range-differs] контрольний діапазон відрізняється від діапазону навчання
       [start-variant-differs] початковий варіант відрізняється від варіанта навчання
       [judge-differs] суддя відрізняється від судді навчання
       [judge-samples-differ] кількість вибірок судді відрізняється від кількості в навчанні
       [final-judge-samples-differ] кількість вибірок судді для підсумкової презентації відрізняється від кількості в навчанні
       [rubric-differs] рубрика відрізняється від рубрики навчання
       [pins-frozen-in-training] навчання зафіксувало свої піни: відновіть його з --keep-pins
       [pins-adopted-in-training] навчання прийняло піни бібліотеки: відновіть його без --keep-pins
       [train-base-differs] контрольна точка, з якої починається діапазон навчання, відрізняється від записаної
       [holdout-base-differs] контрольна точка, з якої починається контрольний діапазон, відрізняється від точки навчання
       [agents-differ] агенти відрізняються від агентів навчання
       [baseline-scores-missing] бракує базових оцінок навчання
       [scores-mismatch] оцінки навчання не відповідають його агентам
       [note-missing] бракує нотатки { $path }
      *[best-variant-changed] найкращий варіант { $path } змінився відтоді, як його збережено
    }
cli-replay-error-unknown-cost = { $turns } ходів або викликів мають невідому вартість: вкажіть --allow-unknown-cost, щоб продовжити навчання
cli-replay-error-optimizer-wrote-outside = Оптимізатор змінив { $path } поза своєю текою варіанта: навчання зупинено
cli-replay-error-optimizer-failed = Збій оптимізатора: { $message }
cli-replay-error-child-io = Не вдається прочитати вивід { $program }: { $message }
cli-replay-error-guard-too-many-files = У { $root } понад { $limit } записів для нагляду під час навчання
cli-replay-error-judge-samples-too-few = Для навчання потрібно щонайменше 2 вибірки судді для підсумкової презентації, а не { $samples }
cli-replay-error-base-step-failed = Крок { $step } базового прогону { $path } завершився помилкою: з нього не можна продовжити
cli-cmd-replay-train = Навчити варіанти інструкцій і пакетів: оптимізатор їх пропонує, повтори й суддя їх оцінюють
cli-arg-replay-train-base = Тека агента попереднього прогону, з контрольних точок якого продовжуються обидва діапазони
cli-arg-replay-train-train = Кроки, на яких навчаються варіанти: 23..60, 23 або 23..
cli-arg-replay-train-holdout = Відкладені кроки, щоб перевірити, що варіант не погіршується
cli-arg-replay-train-iterations = Найбільша кількість ітерацій після базової
cli-arg-replay-train-max-cost = Межа вартості в USD: після неї ітерації не запускаються
cli-arg-replay-train-out = Тека навчання; типово: train/ поруч зі сценарієм
cli-arg-replay-train-variant = Тека початкового варіанта (instructions/ і packs/); типово: вбудовані інструкції
cli-arg-replay-train-optimizer = Команда оптимізатора, розбирається як рядок оболонки, але ніколи не запускається через оболонку; типово: claude -p
cli-arg-replay-train-optimizer-timeout = Час оптимізатора на кожну пропозицію, у секундах
cli-arg-replay-train-final-judge-samples = Викликів судді для підсумкової презентації кожного діапазону, з усередненням (щонайменше 2)
cli-arg-replay-train-allow-unknown-cost = Продовжувати навчання, коли деякі виклики не повідомляють вартість
cli-arg-replay-train-resume = Відновити навчання з вихідної теки, повторно використовуючи завершені й оцінені прогони
cli-replay-train-done = Навчання записано в { $dir }. Ітерацій: { $iterations }, найкращий варіант: { $best }, відома вартість: { $cost } USD, викликів невідомої вартості: { $unknown }
cli-replay-error-bad-optimizer-command = Недійсна команда оптимізатора «{ $text }»: { $message }
cli-replay-error-optimizer-not-found = Програму оптимізатора { $program } не знайдено
