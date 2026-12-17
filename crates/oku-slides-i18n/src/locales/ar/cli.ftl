cli-reading = قراءة { $path }
cli-invalid-deck = عرض تقديمي غير صالح: { $path }
cli-deck-valid = عرض تقديمي صالح: { $slides } شريحة
cli-deck-issue = مشكلة { $code }: { $issue }
cli-rendered = { $pages } صفحة → { $out } (الترجمة البرمجية { $compile }، SVG { $svg })
cli-asset-added = المورد { $path } → { $id }
cli-saved = { $path }: { $pages } صفحة، PDF { $pdf } كيلوبايت، المصادر { $sources } كيلوبايت
cli-opened = { $path }: { $slides } شريحة، { $assets } مورد، { $fonts } خط
cli-extracted = استُخرج إلى { $dir }
cli-knowledge-extracted = المعرفة: { $files } ملفات، { $images } صور في { $dir }
cli-stripped = { $path }: نسخة بلا مصادر
cli-pdf-modified = عدّلت أداة أخرى ملف PDF بعد Oku Slides
cli-tag-bases-unsaved = { $path }: حُفظ الملف دون بيانات النسخ الموسومة { $tags }: قراءتها عند هذه الوسوم ستفشل في هذا الملف
cli-iterations = يجب أن تكون قيمة --iterations أكبر من 0
cli-no-block = لا يحتوي العرض التقديمي على كتلة لتعديلها
cli-blob-missing = لم يُعثر على كتلة المصادر
cli-roundtrip-mismatch = العرض التقديمي المُعاد قراءته يختلف عن المحفوظ
cli-bench-world = بناء البيئة (الخطوط)              { $time }
cli-bench-first = الترجمة الأولى                    { $time }  ({ $pages } صفحة)
cli-bench-same = إعادة الترجمة دون تغيير            { $time }
cli-bench-edited-text = نص معدَّل { $n }
cli-bench-edit = إعادة الترجمة بعد set_text         { $time }
cli-bench-svg = SVG لكل شريحة                       { $time }  ({ $each } لكل شريحة)
cli-bench-pdf = التصدير إلى PDF                     { $time }  ({ $size } كيلوبايت)
cli-bench-embed = تضمين كتلة المصادر                { $time }
cli-bench-extract = إعادة قراءة الكتلة              { $time }
cli-bench-roundtrip = دورة العرض التقديمي الكاملة     مطابق
cli-bench-history = خطوة في السجل                    { $mean } ms بالمتوسط، p50 { $p50 } ms
cli-serving = Oku Slides (تطوير) على http://{ $host }:{ $port }
cli-serving-token = افتح { $url } (يبقى الرمز صالحًا حتى يتوقف الخادم)
cli-models-dir = نماذج الإملاء: { $dir }
cli-stopped = توقف الخادم
cli-not-found = غير موجود
cli-bad-request = طلب غير صالح: { $reason }
cli-sse-full = عدد كبير جدًا من تدفقات الأحداث مفتوحة بالفعل
cli-forbidden = تم رفض الطلب: لم يصدر عن الواجهة المحلية
cli-unauthorized = تم رفض الطلب: رمز الوصول مفقود أو خاطئ
cli-exposed = الاستماع على { $host }: يمكن الوصول إلى الخادم من الشبكة؛ لا يُخدَم إلا العملاء الذين يقدّمون رمز هذا التشغيل. أبقِ [serve] host على 127.0.0.1 إن لم تكن بحاجة إلى الشبكة
cli-imported = { $path }: { $slides ->
       [zero] لا شرائح
       [one] شريحة واحدة
       [two] شريحتان
       [few] { $slides } شرائح
       [many] { $slides } شريحة
      *[other] { $slides } شريحة
    }، { $pages ->
       [zero] لا صفحات
       [one] صفحة واحدة
       [two] صفحتان
       [few] { $pages } صفحات
       [many] { $pages } صفحة
      *[other] { $pages } صفحة
    }، { $losses ->
       [zero] لا فقد
       [one] فقد واحد
       [two] فقدان
       [few] { $losses } حالات فقد
       [many] { $losses } حالة فقد
      *[other] { $losses } حالة فقد
    }، { $requests ->
       [zero] لا طلبات أدوات
       [one] طلب أداة واحد
       [two] طلبا أداة
       [few] { $requests } طلبات أدوات
       [many] { $requests } طلب أداة
      *[other] { $requests } طلب أداة
    }
cli-import-write-failed = تعذّرت كتابة العرض المستورد { $path }
cli-import-hifi-no-target = --pack و--theme خاصّان بوضع retrofit: الاستيراد عالي الدقة (--mode hifi) يولّد حزمته وسمته
cli-import-reference-hifi-only = ‎--reference خاص بوضع hifi: لا يُقارَن استيراد retrofit بعرض مرجعي
cli-import-scored = الفرق المرئي عن { $witness }: { $mean } في المتوسط، { $above ->
    [0] لا توجد شرائح
    [one] { $above } شريحة
   *[other] { $above } شرائح
} فوق { $threshold }
cli-import-unscored = { $reason }

cli-about = عرض عروض Oku Slides التقديمية وحفظها
cli-arg-fonts = مجلد خطوط إضافي (TTF/OTF)؛ الافتراضي: paths.fonts في الإعدادات
cli-cmd-check = فحص عرض تقديمي وقاعدة معارفه
cli-arg-deck = العرض التقديمي (JSON أو .oku-slides.pdf)
cli-cmd-render = عرض كل شريحة بصيغة SVG مع مربعات العناصر
cli-arg-input = ملف deck.json أو .oku-slides.pdf
cli-arg-out = مجلد الإخراج
cli-arg-theme = استبدال سمة العرض التقديمي: سمة مدمجة أو من المكتبة، بمساحة الاسم أو المعرّف أو الاسم
cli-cmd-save = حفظ عرض تقديمي بصيغة .oku-slides.pdf (PDF + كتلة المصادر)
cli-arg-output = الملف المراد كتابته
cli-arg-assets = مجلد الموارد: يصبح كل ملف موردًا sha256:…
cli-arg-embed-fonts = تضمين خطوط --fonts في المصادر أيضًا
cli-cmd-open = إعادة فتح ملف .oku-slides.pdf: استخراج العرض التقديمي وموارده وقاعدة معرفته
cli-arg-extract = المجلد الذي تُكتب فيه deck.json و assets/ و fonts/ وقاعدة المعرفة (knowledge/)؛ تُستبدل الملفات الموجودة ولا يُحذف أي ملف
cli-cmd-strip = نسخ ملف .oku-slides.pdf دون كتلة مصادره
cli-cmd-bench = قياس أزمنة الترجمة والتصدير
cli-arg-iterations = عدد القياسات لكل خطوة
cli-cmd-schema = طباعة مخطط JSON للعمليات
cli-cmd-serve = خادم التطوير: الواجهة في متصفح، دون Tauri
cli-arg-serve-input = العرض التقديمي المراد فتحه (.oku-slides.pdf أو .json)
cli-arg-port = المنفذ؛ الافتراضي: serve.port في الإعدادات
cli-arg-ui = مجلد الواجهة المبنية (ui/dist)
cli-cmd-usage = يجمع استخدام الوكيل المسجّل في العروض التقديمية
cli-arg-usage-decks = العروض التقديمية (.oku-slides.pdf أو JSON)؛ الدور الموجود في عدة عروض يُحسب مرة واحدة
cli-arg-usage-by = تجميع الصفوف حسب اليوم أو الشهر أو النموذج أو الوكيل أو علامة التبويب أو العرض التقديمي (أيام UTC)
cli-arg-usage-since = أول يوم UTC يُحتفظ به (YYYY-MM-DD)
cli-arg-usage-until = آخر يوم UTC يُحتفظ به (YYYY-MM-DD)
cli-arg-usage-json = طباعة التقرير بصيغة JSON
cli-cmd-import = استيراد عرض PowerPoint (.pptx) بصيغة .oku-slides.pdf
cli-arg-pptx = عرض PowerPoint (.pptx)
cli-arg-mode = retrofit: المحتوى على حزمة قوالب وسمة موجودتين؛ hifi: نسخة مطابقة، على حزمة وسمة مولَّدتين لها
cli-arg-pack = حزمة التخطيطات للتحويل retrofit (فضاء الأسماء أو المعرّف أو المجلد)؛ قابل للتكرار، الافتراضي essentiel
cli-arg-import-theme = السمة الهدف: سمة مدمجة أو من المكتبة، بمساحة الاسم أو المعرّف أو الاسم؛ الافتراضي: السمة الافتراضية
cli-arg-report = كتابة تقرير الاستيراد (JSON) أيضًا: المفقودات والبدائل والتغطية
cli-arg-no-system-fonts = في وضع hifi، لا تبحث عن خطوط العرض بين خطوط النظام
cli-arg-reference = في وضع hifi، قارن كل شريحة بعرض مرجعي للعرض التقديمي: auto (الافتراضي: [import] witness، وإلا office2pdf) أو office2pdf أو soffice (LibreOffice) أو لا (none)

cli-cmd-replay = يعيد تشغيل مطالبات سيناريو مع وكيل، خطوة بخطوة
cli-cmd-replay-run = يعيد تشغيل خطوات السيناريو مع وكيل واحد: صور الشرائح ونقطة الاستئناف والإجابات وتكلفة كل خطوة
cli-arg-replay-scenario = ملف السيناريو (scenario.toml)
cli-arg-replay-agent = إعداد مسبق للوكيل من الإعدادات، مع نموذج اختياري (الإعداد:النموذج)؛ اثنان يربطهما + (بسيط+معقد) يشغّلان موجّه الأدوار بينهما؛ الافتراضي: أهداف الإعدادات
cli-arg-replay-steps = الخطوات المراد إعادة تشغيلها: 23..60 أو 23 أو 23..
cli-arg-replay-from = إعادة التشغيل من هذه الخطوة حتى النهاية، مع الاستئناف من نقطة الاستئناف في --base
cli-arg-replay-base = مجلد الوكيل لتشغيل سابق يُستأنف من نقطة استئنافه
cli-arg-replay-variant = مجلد تُثبَّت منه instructions/ وpacks/ لهذا التشغيل
cli-arg-replay-keep-pins = إبقاء الحزم والسمات المثبتة في عرض البداية أو نقطة الاستئناف بدلاً من نقلها إلى الإصدار الحالي في المكتبة قبل الخطوة الأولى
cli-arg-replay-fulfilment-judge = حَكَم استيفاء الطلب في التشغيل، بصيغة preset أو preset:model؛ يجب أن يعلن preset الخاص به confine؛ معطَّل ما لم يُحدَّد، ولا يؤخذ أبدًا من إعدادات التطبيق
cli-arg-replay-out = مجلد عمليات التشغيل؛ الافتراضي: runs/ بجوار السيناريو
cli-arg-replay-step-timeout = الوقت الممنوح لكل خطوة، بالمللي ثانية
cli-cmd-replay-judge = إعادة تقييم مجلد تشغيل في مكانه وفق معايير التقييم
cli-arg-replay-run-dir = مجلد الوكيل للتشغيل المراد تقييمه
cli-arg-replay-judge-final-only = تقييم العرض النهائي فقط؛ تُحذف الأحكام القديمة للخطوات
cli-arg-replay-judge = أمر المُقيِّم، يُقسَّم كسطر صدفة لكنه لا يُشغَّل أبدًا عبر الصدفة؛ الافتراضي: claude -p
cli-arg-replay-judge-model = نموذج أمر المُقيِّم الافتراضي
cli-arg-replay-judge-samples = عدد استدعاءات المُقيِّم لكل جولة، بمتوسطها (1 على الأقل)
cli-arg-replay-final-judge-samples = استدعاءات المُقيّم للعرض النهائي، بالمتوسط (الافتراضي: --judge-samples)
cli-arg-replay-judge-timeout = الوقت الممنوح للمُقيِّم لكل خطوة، بالثواني
cli-arg-replay-final-judge-timeout = الوقت الممنوح للمُقيِّم للعرض النهائي، بالثواني
cli-arg-replay-no-judge = عدم تقييم التشغيل
cli-replay-step = اكتملت الخطوة { $step } في { $seconds } ث، الشرائح المعدّلة: { $changed }
cli-replay-packs-updated = اعتُمدت تحديثات الحزم والسمات في البداية، عدد التثبيتات المنقولة: { $count }
cli-replay-model-not-used = { $used ->
    [none] لا يتيح الوكيل اختيار النموذج: لم يُستخدم النموذج { $asked }.
   *[other] عمل الوكيل على النموذج { $used } وليس { $asked }: حدِّد معرّف نموذج يتيحه الوكيل.
}
cli-replay-done = كُتب التشغيل في { $dir }. الخطوات: { $steps }، التكلفة المعروفة: { $cost } USD، خطوات بتكلفة مجهولة: { $unknown }، إجابات معلَّمة: { $flagged }
cli-replay-judge-step = قُيِّمت الخطوة { $step }: { $headline }/5
cli-replay-judge-step-unjudged = لم تُقيَّم الخطوة { $step }: { $reason }
cli-replay-judge-final = قُيِّم العرض النهائي: { $headline }/5
cli-replay-judge-final-unjudged = لم يُقيَّم العرض النهائي: { $reason }
cli-replay-judged = أُعيد تقييم التشغيل { $dir }. التكلفة المعروفة: { $cost } USD، جولات بتكلفة غير معروفة: { $unknown }
cli-replay-no-manifest = لا يوجد manifest.json في مجلد الحزمة
cli-replay-stack-closed = توقف الوكيل عن إرسال الأحداث قبل انتهاء الدور
cli-replay-no-tab = لا تحتوي مساحة عمل إعادة التشغيل على أي علامة تبويب
cli-replay-error-read = تتعذر قراءة { $path }: { $message }
cli-replay-error-toml = { $path } ليس سيناريو صالحًا: { $message }
cli-replay-error-missing-file = لم يُعثر على الملف { $path } للخطوة { $step }
cli-replay-error-path-outside-scenario = المسار { $path } للخطوة { $step } خارج مجلد السيناريو
cli-replay-error-unsorted-steps = الخطوة { $step } في غير ترتيبها: يجب أن تتزايد أرقام الخطوات
cli-replay-error-empty-scenario = السيناريو { $path } بلا خطوات
cli-replay-error-bad-range = نطاق خطوات غير صالح «{ $text }»: المتوقع 23..60 أو 23 أو 23..
cli-replay-error-bad-weights = أوزان تقييم غير صالحة: { $reason }
cli-replay-error-unanswered-ask = لا توجد قاعدة ولا قيمة افتراضية تجيب عن سؤال الوكيل «{ $question }»
cli-replay-error-choice-not-offered = الإجابة عن «{ $question }» ليست من خياراته: { $labels }
cli-replay-error-rule-kind-mismatch = القاعدة { $rule } للسؤال «{ $question }» تحدد { $field }، وهو ما لا يقبله سؤال من نوع { $ask }
cli-replay-error-bad-agent = وكيل غير صالح «{ $text }»: المتوقع إعداد أو إعداد:نموذج أو اثنان منهما مربوطان بـ +
cli-replay-error-run-record-invalid = سجل تشغيل غير صالح { $path }: { $message }
cli-replay-error-write = تتعذر الكتابة في { $path }: { $message }
cli-replay-error-unknown-preset = لا يوجد إعداد مسبق للوكيل «{ $preset }»؛ الإعدادات المعروفة: { $known }
cli-replay-error-pack-refused = رُفضت الحزمة { $pack }: { $diagnostics }
cli-replay-error-out-dir-tracked = مجلد الإخراج { $path } داخل مستودع git وغير متجاهَل: أضفه إلى .gitignore أو اختر مجلدًا آخر
cli-replay-error-out-dir-check = تعذّر معرفة ما إذا كان git يتتبّع مجلد الإخراج { $path }: { $message }
cli-replay-error-missing-checkpoint = يتعذر الاستئناف: نقطة استئناف الخطوة { $step } مفقودة ({ $path })
cli-replay-error-step-failed = فشلت الخطوة { $step }: { $error }؛ يحتفظ run.json بالخطوات المنجزة
cli-replay-error-theme-refused = يتعذر تطبيق السمة «{ $theme }»: { $message }
cli-replay-error-pack-update-refused = رفض عرض البداية تحديث حزمة أو سمة: { $message }
cli-replay-error-no-step-in-range = لا توجد خطوة من السيناريو في { $range }
cli-replay-error-run-exists = مجلد التشغيل { $path } موجود بالفعل
cli-replay-error-verdict-parse = إجابة المُقيِّم ليست حكمًا صالحًا: { $message }
cli-replay-error-judge-error = فشل المُقيِّم: { $message }
cli-replay-error-judge-timeout = لم يُجب المُقيِّم خلال { $seconds } ث
cli-replay-error-child-timeout = لم ينتهِ الأمر خلال { $seconds } ث
cli-replay-error-child-failed = فشل الأمر ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = كتب الأمر أكثر من { $limit } بايت
cli-replay-error-child-spawn = تعذّر تشغيل { $program }: { $message }
cli-replay-error-bad-judge-command = أمر مُقيِّم غير صالح «{ $text }»: { $message }
cli-replay-error-judge-not-found = لم يُعثر على برنامج المُقيِّم { $program }
cli-replay-error-scenario-mismatch = التشغيل { $run } ليس تشغيلًا للسيناريو { $scenario }: { $reason }
cli-replay-error-duplicate-agent = الوكيل { $agent } مذكور مرتين: يحتاج كل وكيل إلى مجلد تشغيل خاص به
cli-replay-error-agents-failed = فشل الوكلاء: { $agents }
cli-replay-error-router-unavailable = لا يمكن تشغيل موجّه الأدوار: { $message }
cli-cmd-replay-compare = قارن عمليات التشغيل جنبًا إلى جنب في صفحة HTML: الدرجات والفروق عن التشغيل الأول والتكلفة وصور الشرائح
cli-arg-replay-compare-runs = مجلدات الوكيل لعمليات التشغيل المراد مقارنتها (اثنتان على الأقل)؛ الأول هو مرجع الفروق
cli-arg-replay-compare-out = ملف HTML المراد كتابته؛ الافتراضي: compare.html بجوار مجلد التشغيل الأول
cli-replay-compare-row = { $agent }: الدرجة الإجمالية { $headline } ({ $delta } مقارنة بالأول)، متوسط الخطوات { $steps }، التكلفة { $cost } USD، جولات بتكلفة غير معروفة: { $unknown }، إجابات معلَّمة: { $flagged }
cli-replay-compare-routes = { $agent }: بسيط { $simple }/{ $routed }، { $fallbacks ->
    [one] رجوع احتياطي واحد
   *[other] { $fallbacks } حالات رجوع احتياطي
}
cli-replay-compare-cache = { $agent }: { $share }% من المدخلات قُرئت من الذاكرة المؤقتة للموجّه
cli-replay-compare-cache-unknown = { $agent }: نسبة القراءة من الذاكرة المؤقتة غير معروفة (خطوة بلا عدّ للذاكرة المؤقتة)
cli-replay-compared = كُتبت المقارنة في { $path }
cli-replay-agent-failed = فشل { $agent }: { $error }
cli-replay-error-compare-too-few = يلزم تشغيلان على الأقل لإجراء المقارنة
cli-replay-error-compare-mismatch = لا يمكن مقارنة عمليات التشغيل هذه: تختلف في { $field }
replay-report-started = بدأ { $at }
replay-report-judge = المُقيِّم { $model } · المعيار { $rubric }
replay-report-not-judged = لم يُقيَّم
replay-report-resumed = استُؤنف من الخطوة { $step } عند نقطة التحقق { $checkpoint } للتشغيل { $run }
replay-report-totals = الإجماليات
replay-report-cost = التكلفة { $cost } USD
replay-report-unknown-turns = { $unknown } جولات بتكلفة غير معروفة
replay-report-duration-flagged = المدة { $seconds } ث · إجابات معلَّمة: { $flagged }
replay-report-seconds = { $seconds } ث
replay-report-cache = مقروء من الذاكرة المؤقتة { $share }%
replay-report-fulfilment = { $agent }: حَكَم الاستيفاء، التكلفة { $cost } USD ({ $share }% من تكلفة الوكيل والحَكَم، { $unknown } بتكلفة غير معروفة)، وُجد نقص { $found }، لا شيء { $nothing }، فشل { $failed }، غير معروف { $other }
replay-report-step = الخطوة { $id }
replay-report-skipped = تم تخطيها
replay-report-manual-edit = تعديل يدوي
replay-report-step-unknown = (الخطوة ليست في السيناريو)
replay-report-reference-text = نص المرجع
replay-report-reference = المرجع
replay-report-substitutions = الاستبدالات
replay-report-slides = الشرائح
replay-report-judge-title = المُقيِّم
replay-report-answers = الإجابات
replay-report-warning = تحذير: { $text }
replay-report-stopped = توقفت: { $reason }
replay-report-error = خطأ: { $text }
replay-report-deck = العرض
replay-report-final-deck = العرض النهائي
replay-report-verdict = الدرجة { $headline }/5 · التشتت { $spread } · العيّنات { $samples }
replay-report-sample = العيّنة { $n }
replay-report-slide-comment = الشريحة { $slide }: { $comment }
replay-report-unjudged = لم يُقيَّم: { $reason }
replay-report-raw-output = المخرجات الخام للمُقيِّم
replay-report-layout-richness = ثراء التخطيط
replay-report-widget-craft = جودة المكوّنات
replay-report-hierarchy-polish = صقل التسلسل الهرمي
replay-report-defects = العيوب
replay-report-instruction-fidelity = الالتزام بالتعليمات
replay-report-fact-fidelity = الدقة في الوقائع
replay-report-picture-unavailable = { $caption } (الصورة غير متاحة)
replay-report-flagged = معلَّمة (افتراضية)
replay-report-comparison = المقارنة
replay-report-comparison-title = المقارنة - { $scenario }
replay-report-vs-first = الدرجات مقارنة بالتشغيل الأول
replay-report-col-agent = الوكيل
replay-report-col-headline = الدرجة
replay-report-col-steps-mean = متوسط الخطوات
replay-report-col-cost = التكلفة (USD)
replay-report-col-duration = المدة
replay-report-col-flagged = إجابات معلَّمة
replay-report-col-routes = المسارات
replay-report-routes = بسيط { $simple }/{ $routed }، { $fallbacks ->
    [one] رجوع احتياطي واحد
   *[other] { $fallbacks } حالات رجوع احتياطي
}
replay-report-col-lint = فحص الشرائح
replay-report-col-cache = مقروء من الذاكرة المؤقتة
replay-report-percent = { $share }%
replay-report-lint = { $total ->
    [0] فحص الشرائح: لا ملاحظات
   *[other] فحص الشرائح: { $counts }
}
replay-report-lint-blocking = { $errors } حاجبة
replay-report-step-missing = الخطوة غير موجودة في هذا التشغيل
replay-report-final-decks = العروض النهائية
replay-report-cost-unknown = { $cost } (+{ $unknown } جولات بتكلفة غير معروفة)
replay-report-train-title = التدريب
replay-report-train-best = أفضل متغيّر { $path }
replay-report-train-curve = درجة التدريب لكل تكرار
replay-report-train-iterations = التكرارات
replay-report-train-col-train = { $agent } تدريب
replay-report-train-col-holdout = { $agent } تحقّق
replay-report-train-col-kept = مُحتفَظ به
replay-report-train-col-reason = السبب
replay-report-train-col-rationale = التعليل
replay-report-train-diff = أفضل متغيّر مقارنةً بمتغيّر البداية
replay-report-train-binary = ملف ثنائي، غير معروض
replay-report-train-unchanged = أفضل متغيّر هو متغيّر البداية
cli-replay-error-variant-layout = رُفض المتغيّر { $path }: { $reason }
cli-replay-error-bad-train-config = خيار تدريب غير صالح: { $reason }
cli-replay-error-baseline-failed = لم تُعطِ إعادة التشغيل المرجعية أي درجة: { $reason }
cli-replay-error-train-not-resumable = لا يمكن استئناف التدريب: { $reason ->
       [no-setup] ملف train.json أقدم من --resume ولا يسجّل أي إعداد
       [older-format] كتب ملفَّ train.json إصدارٌ أقدم لا يستطيع هذا الإصدار قراءة درجاته
       [scenario-differs] السيناريو يختلف عن سيناريو التدريب
       [train-range-differs] نطاق التدريب يختلف عن النطاق المسجَّل
       [holdout-range-differs] نطاق التحقّق يختلف عن نطاق التدريب
       [start-variant-differs] المتغيّر الابتدائي يختلف عن متغيّر التدريب
       [judge-differs] المُقيِّم يختلف عن مُقيِّم التدريب
       [judge-samples-differ] عدد عيّنات المُقيِّم يختلف عن عددها في التدريب
       [final-judge-samples-differ] عدد عيّنات المُقيِّم على العرض النهائي يختلف عن عددها في التدريب
       [rubric-differs] المعيار يختلف عن معيار التدريب
       [pins-frozen-in-training] جمّد التدريب تثبيتاته: استأنفه مع --keep-pins
       [pins-adopted-in-training] تبنّى التدريب تثبيتات المكتبة: استأنفه من دون --keep-pins
       [train-base-differs] نقطة الاستئناف التي يبدأ منها نطاق التدريب تختلف عن النقطة المسجَّلة
       [holdout-base-differs] نقطة الاستئناف التي يبدأ منها نطاق التحقّق تختلف عن نقطة التدريب
       [agents-differ] الوكلاء يختلفون عن وكلاء التدريب
       [baseline-scores-missing] درجات الأساس للتدريب مفقودة
       [scores-mismatch] درجات التدريب لا تطابق وكلاءه
       [note-missing] الملاحظة { $path } مفقودة
      *[best-variant-changed] أفضل متغيّر { $path } تغيّر منذ الاحتفاظ به
    }
cli-replay-error-unknown-cost = لـ { $turns } دورات أو استدعاءات تكلفة غير معروفة: مرّر --allow-unknown-cost لمواصلة التدريب
cli-replay-error-optimizer-wrote-outside = غيّر المُحسِّن { $path } خارج مجلد متغيّره: توقّف التدريب
cli-replay-error-optimizer-failed = فشل المُحسِّن: { $message }
cli-replay-error-child-io = تعذّرت قراءة مخرجات { $program }: { $message }
cli-replay-error-guard-too-many-files = يحوي { $root } أكثر من { $limit } عنصرًا للمراقبة أثناء التدريب
cli-replay-error-judge-samples-too-few = يحتاج التدريب إلى 2 على الأقل من عينات المُقيّم للعرض النهائي، لا { $samples }
cli-replay-error-base-step-failed = فشلت الخطوة { $step } من التشغيل الأساسي { $path }: لا يمكن الاستئناف منها
cli-cmd-replay-train = درّب متغيّرات التعليمات والحزم: يقترحها مُحسِّن، وتقيّمها إعادات التشغيل والحَكَم
cli-arg-replay-train-base = مجلد الوكيل لتشغيل سابق يستأنف النطاقان من نقاط حفظه
cli-arg-replay-train-train = الخطوات التي تُدرَّب عليها المتغيّرات: 23..60 أو 23 أو 23..
cli-arg-replay-train-holdout = خطوات محجوزة للتحقق من أن المتغيّر لا يتراجع
cli-arg-replay-train-iterations = أقصى عدد من التكرارات بعد المرجع
cli-arg-replay-train-max-cost = سقف التكلفة بالدولار: لا يبدأ أي تكرار بعد بلوغه
cli-arg-replay-train-out = مجلد التدريب؛ الافتراضي: train/ بجوار السيناريو
cli-arg-replay-train-variant = مجلد متغيّر البداية (instructions/ وpacks/)؛ الافتراضي: التعليمات المدمجة
cli-arg-replay-train-optimizer = أمر المُحسِّن، يُقسَّم كسطر صدفة لكنه لا يُشغَّل عبر صدفة أبدًا؛ الافتراضي: claude -p
cli-arg-replay-train-optimizer-timeout = الوقت الممنوح للمُحسِّن لكل اقتراح، بالثواني
cli-arg-replay-train-final-judge-samples = استدعاءات المُقيّم للعرض النهائي لكل نطاق، بالمتوسط (2 على الأقل)
cli-arg-replay-train-allow-unknown-cost = واصل التدريب حين لا تُبلغ بعض الاستدعاءات عن تكلفتها
cli-arg-replay-train-resume = استئناف التدريب الموجود في مجلد الإخراج، مع إعادة استخدام عمليات التشغيل المكتملة والمقيَّمة
cli-replay-train-done = كُتب التدريب في { $dir }. التكرارات: { $iterations }، أفضل متغيّر: { $best }، التكلفة المعروفة: { $cost } دولار، استدعاءات مجهولة التكلفة: { $unknown }
cli-replay-error-bad-optimizer-command = أمر المُحسِّن غير صالح «{ $text }»: { $message }
cli-replay-error-optimizer-not-found = لم يُعثر على برنامج المُحسِّن { $program }
