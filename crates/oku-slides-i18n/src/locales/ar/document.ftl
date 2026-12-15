pdf-unreadable = تعذّرت قراءة ملف PDF
pdf-unsupported-version = كُتب ملف PDF هذا بإصدار أحدث من Oku Slides
pdf-corrupted = المصادر في ملف PDF هذا تالفة
pdf-write = تعذّرت كتابة ملف PDF

render-compile = تعذّر عرض العرض التقديمي
render-pdf = فشل التصدير إلى PDF
render-no-page = هذه الصفحة غير موجودة
render-image = صورة الشريحة لم تتمكن من الإنتاج

render-setup = تعذّر تشغيل محرك العرض
render-missing-image = صورة مفقودة
diagnostic-error = خطأ
diagnostic-warning = تحذير
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = تلميح: { $hint }
diagnostic-unknown-color = لا تحتوي السمة على اللون «{ $name }»: يُرسم بلون ink-muted
diagnostic-recolor-failed = تعذّر تلوين الصورة من جديد ({ $mode }): تُرسم كما هي
render-chart-failed = تعذّر رسم المخطط

registry-bad-pack-id = معرّف الحزمة غير صالح: { $id }
registry-base-pack-broken = الحزمة المدمجة تالفة ({ $file })؛ أعد تثبيت التطبيق.
registry-duplicate-pack = تشترك حزمتان في العرض التقديمي في { $pack }.
registry-compile = تعذّر ترجمة عناصر واجهة الحزمة
registry-missing = الحزمة لا تُعلن عن عناصر واجهتها
render-timeout = استغرق العرض أكثر من { $seconds } ثانية وتم إيقافه
render-out-of-memory = احتاج العرض إلى أكثر من { $mib } ميبيبايت من الذاكرة وتم إيقافه
render-worker-lost = توقفت عملية العرض: { $reason }
render-frame = رسالة غير مقروءة من عملية العرض: { $reason }
render-page-too-large = هذه الشريحة أكبر من أن تُعرض معاينتها (أكثر من { $mib } ميبيبايت، غالبًا بسبب صورة كبيرة جدًا). لا يزال بالإمكان تصديرها بصيغة PDF أو PNG.
render-stale = تم استبدال العرض؛ حاول مرة أخرى
render-pack-disabled = عناصر واجهة الحزمة «{ $pack }» معطّلة في هذه الجلسة
render-protocol = عملية العرض تابعة لإصدار آخر من Oku Slides؛ أعد تشغيل التطبيق
render-chart-ink = لا يحدد هذا المظهر الداكن لونًا صالحًا «{ $color }»، لذا ستكون رسومه البيانية غير مقروءة
render-remote = تعذّر على عملية العرض إتمام الطلب: { $reason }
registry-schema-remote = سجل عناصر الواجهة غير صالح: { $message }
probe-not-probed = لم يُفحص بعد: انتهى الوقت المخصص لعناصر واجهة الحزمة. سيُفحص عند العرض التالي.
probe-too-many-files = تحتوي الحزمة على أكثر من { $max } ملفًا لعناصر الواجهة: لم يُحمَّل هذا الملف.
probe-too-large = أكبر من { $max } كيلوبايت: لم يُحمَّل.

import-unreadable = تعذّرت قراءة هذا العرض التقديمي
import-not-a-presentation = هذا الملف ليس عرضًا تقديميًا من PowerPoint
import-protected = هذا العرض التقديمي مشفّر أو بتنسيق .ppt القديم: احفظه أولًا بتنسيق .pptx
import-too-large = هذا العرض التقديمي أكبر من أن يُستورد
import-output-too-large = سيتجاوز العرض الناتج الحجم المسموح به للاستيراد
import-no-profiles = لا تقترح حزم التخطيطات المختارة أي ملف تعريف.
import-generated-registry = التخطيطات المُنشأة لهذا الاستيراد غير صالحة.
import-generated-pack = تعذّرت كتابة بيان التخطيطات المُنشأة لهذا الاستيراد.
import-plan-refused = العرض الذي أُنشئ لهذا الاستيراد غير صالح.
import-loss-list-levels = تم دمج مستويات القائمة في مستوى واحد
import-loss-merged-cells = تم فصل الخلايا المدمجة
import-loss-percent-stacked = عُرض المخطط المكدس بنسبة 100% كمخطط مكدس
import-loss-chart-format = لم يُحتفظ بتنسيق الأرقام { $format } للمخطط
import-loss-run-style = { $effect ->
    [underline] فُقد التسطير
    [strike] فُقد الشطب
    [baseline] فُقد النص المرتفع أو المنخفض
    [caps] فُقدت الأحرف الكبيرة
    [font] استُبدل خط مقطع بخط المربع
    [tracking] تباعد أحرف مقطع استُبدل بتباعد المربع
    [weight] عُرض مقطع عادي بخط عريض مثل المربع
    [slant] عُرض مقطع مستقيم بخط مائل مثل المربع
   *[highlight] فُقد التمييز
}
import-loss-transform = فُقد التدوير أو القلب أو الاقتصاص
import-loss-color-dropped = لا يوجد للون { $color } لون قريب في السمة: استُخدم لون السمة
import-loss-text-truncated = اختُصر النص ليبقى ضمن الحدود
import-loss-table-truncated = اختُصر الجدول ليبقى ضمن الحدود
import-loss-chart-truncated = اختُصرت بيانات الرسم البياني لتبقى ضمن الحدود
import-loss-opaque = { $reason ->
    [media] لم يُستورد الفيديو أو الصوت (لا توجد صورة بديلة)
    [ole] لم يُستورد الكائن المضمّن (لا توجد صورة بديلة)
    [math] لم تُستورد المعادلة (لا توجد صورة بديلة)
    [smartart] لم يُستورد SmartArt (لا توجد صورة بديلة)
   *[unknown] لم يُستورد الكائن غير المدعوم (لا توجد صورة بديلة)
}
import-loss-smartart-layout = SmartArt بلا رسم: وُضع نصه في بطاقات وفُقد تخطيط المخطط
import-loss-unsupported-image = لم تُستورد الصورة بتنسيق { $format }
import-loss-hidden-slide = استُوردت الشريحة المخفية كشريحة ظاهرة
import-loss-effects = فُقدت الظلال والانعكاسات والتأثيرات ثلاثية الأبعاد
import-loss-series-dropped = يعرض المخطط الدائري سلسلة واحدة: تم الاحتفاظ بـ { $kept } واستبعاد { $dropped }
import-loss-repeated-decor = { $slides ->
   [zero] حُذف الرأس أو التذييل «{ $text }» المكرر في { $slides } شريحة: يرسم النسق رأسه وتذييله
   [one] حُذف الرأس أو التذييل «{ $text }» المكرر في شريحة واحدة: يرسم النسق رأسه وتذييله
   [two] حُذف الرأس أو التذييل «{ $text }» المكرر في شريحتين: يرسم النسق رأسه وتذييله
   [few] حُذف الرأس أو التذييل «{ $text }» المكرر في { $slides } شرائح: يرسم النسق رأسه وتذييله
   [many] حُذف الرأس أو التذييل «{ $text }» المكرر في { $slides } شريحة: يرسم النسق رأسه وتذييله
  *[other] حُذف الرأس أو التذييل «{ $text }» المكرر في { $slides } شريحة: يرسم النسق رأسه وتذييله
}
import-loss-no-slot = حُذف المحتوى: لا مكان له في التخطيط المختار
import-loss-moved-to-notes = نُقل النص إلى ملاحظات المتحدث: لا مكان له في الغلاف
import-loss-items-dropped = عناصر كثيرة جدًا في الشريحة: عناصر محذوفة: { $dropped }
import-loss-page-fitted = صفحة المصدر { $width } × { $height } نقطة ليست بنسبة 16:9: غُيّر حجم المحتوى ووُسِّط
import-loss-paragraph-style = وُحّدت محاذاة فقرة أو تباعد أسطرها أو تباعد الفقرات أو مسافتها البادئة مع المربع
import-loss-shape-style = { $effect ->
    [gradient] عُرض التدرج بلون واحد
    [picture] مُدّت صورة التعبئة على إطار الشكل
    [dash] عُرض الخط المتقطع متصلاً
    [arrow] لم تُرسم رؤوس أسهم الخط
   *[geometry] عُرض شكل غير معروف كمستطيل
}
import-loss-layout-dropped = تخطيطات كثيرة جدًا لحزمة واحدة: «{ $layout }» بلا أداة؛ تستخدم شرائحه الأداة الفارغة وتتلقى زخرفته كعناصر
import-loss-decor-truncated = قُصّت الزخرفة لتلائم حجم ملف الحزمة: عناصر محذوفة: { $omitted }
import-loss-table-style = قُرّب نمط الجدول: خلفيات الخلايا أو الحدود أو عروض الأعمدة أو ارتفاعات الصفوف أو أحجام النص الخاصة به فُقدت
import-loss-overflow = العنصر «{ $element }» يتجاوز حافة الشريحة
import-loss-empty-data = جدول أو مخطط بلا بيانات: لم يُوضع شيء
import-reference-unavailable = لا توجد درجة مرئية: { $cause ->
    [timeout] استغرق العرض المرجعي وقتًا طويلًا
    [memory] استهلك العرض المرجعي ذاكرة كبيرة
    [pages] يحتوي العرض المرجعي على { $reference ->
        [zero] { $reference } صفحة
        [one] صفحة واحدة
        [two] صفحتين
        [few] { $reference } صفحات
        [many] { $reference } صفحة
       *[other] { $reference } صفحة
    } مقابل { $deck } في العرض التقديمي
    [missing] لم يُعثر على LibreOffice (soffice)؛ حدّد مساره في import.soffice
    [refused] عُثر على LibreOffice لكنه لا يعمل هنا؛ حدّد ملفه التنفيذي في import.soffice (…/LibreOffice.app/Contents/MacOS/soffice) لا نصًا برمجيًا
   *[failed] تعذّر على أداة العرض المرجعي قراءة العرض التقديمي
}
import-region-suspect = فرق مُستبعد، وهو خطأ معروف في أداة العرض المرجعي: { $limit ->
    [autofit] تصغّر النص المضبوط على مربعه عندما لا يحفظ PowerPoint أي مقياس
    [tracking] ترسم النص المتباعد الأحرف أعرض
    [chart] ترسم المخططات بشكل تقريبي فقط
    [default_font] يرسم النص الذي لا تسمّي خطَّه إلا الإعدادات الافتراضية للعرض بخطه الاحتياطي
    [no_substitute] لا يملك بديلًا لهذا الخط فيرسمه بخط آخر
    [smart_art_style] يرسم نص SmartArt بنمطه الخاص
   *[smart_art] ترسم نص SmartArt صغيرًا جدًا
}
import-font-substituted = استُبدل { $family } بـ { $by } ذي المقاييس المتوافقة
import-font-missing = لم يُعثر على { $family }: يستخدم النص { $by }
import-font-restricted = { $family }: يمنع ترخيصه تضمين بعض أنماطه في العرض التقديمي؛ يستخدم النص بهذه الأنماط أنماطه الأخرى
import-font-restricted-substituted = لا يمكن تضمين { $family } في العرض التقديمي (الترخيص): استُبدل بـ { $by } ذي المقاييس المتوافقة
import-font-restricted-missing = لا يمكن تضمين { $family } في العرض التقديمي (الترخيص): يستخدم النص { $by }
import-font-too-large = { $family }: الملفات أكبر من أن تُضمَّن في العرض؛ يستخدم النص { $by }
import-font-missing-no-fallback = لم يُعثر على { $family } ولا على خط متن السمة: يُعرض النص بالخط الافتراضي للمحرك
import-font-too-large-no-fallback = { $family }: الملفات أكبر من أن تُضمَّن في العرض، وخط متن السمة غير متوفر أيضًا: يُعرض النص بالخط الافتراضي للمحرك
import-font-restricted-no-fallback = لا يمكن تضمين { $family } في العرض التقديمي (الترخيص)، وخط متن السمة غير متوفر أيضًا: يُعرض النص بالخط الافتراضي للمحرك
import-warning-effect-ignored = لم يُستورد التأثير: { $detail }
import-warning-approximated = عرض تقريبي: { $detail }
import-warning-unreadable-item = تم تخطي عنصر غير مقروء: { $detail }
import-warning-unreadable-part = جزء غير مقروء: { $detail }
import-warning-missing-part = جزء مفقود: { $detail }
import-warning-unsupported-chart = مخطط غير مدعوم: { $detail }
import-warning-unsupported-image = تنسيق صورة غير مدعوم: { $detail }
import-warning-oversized-image = الصورة أكبر من أن تُستورد (عدد البكسلات): { $detail }
import-warning-external-image = صورة مرتبطة خارج الملف، لم تُستورد: { $detail }
import-warning-unsafe-svg = صورة SVG نُظّفت من المحتوى غير الآمن، أو استُبعدت: { $detail }
import-warning-unknown-table-style = نمط جدول غير معروف: { $detail }
import-warning-unsafe-link = تم رفض الرابط: { $detail }
import-warning-nesting-too-deep = تداخل عميق جدًا، تم قطعه: { $detail }
import-warning-font-embedded-unreadable = خط مضمَّن غير مقروء: { $detail }
import-warning-truncated = تحذيرات كثيرة جدًا: تم حذف التحذيرات التالية
render-chart-too-many-values = قيم كثيرة جدًا للرسم ({ $count }، الحد الأقصى { $max })

lint-at-slide = الشريحة { $number } ({ $slide })
lint-at-element = الشريحة { $number } ({ $slide })، العنصر { $element }
lint-underfilled = { $at }: لا يملأ المحتوى سوى { $fill }% من منطقة المتن؛ أضف محتوى أو كبّره أو اختر تخطيطًا أخف
lint-empty-body = { $at }: { $kind ->
    [headings] المتن يحوي أسطر عناوين فقط دون محتوى؛ اكتب المحتوى تحتها أو احذف الشريحة
   *[empty] المتن فارغ تحت العنوان؛ اكتب المحتوى الذي يعلنه العنوان أو احذف الشريحة
}
lint-overflow = { $at }: { $side ->
    [page] يفيض إلى صفحة أخرى؛ اختصر النص أو قسّم الشريحة
    [right] يتجاوز الحافة اليمنى بمقدار { $pt } pt؛ اختصره أو ضيّقه
   *[bottom] يتجاوز الحافة السفلى بمقدار { $pt } pt؛ اختصر النص أو قسّم الشريحة
}
lint-overlap = { $at }: يُرسم نصه فوق { $with } ({ $pct }% من الأصغر)؛ انقل أحدهما أو غيّر حجمه
lint-placeholder = { $at }: لا يزال { $field } يحتوي على النص المؤقت «{ $text }»؛ اكتب النص الحقيقي
lint-title-count = { $at }: يعلن عنوانها { $said }، لكن لا توجد مجموعة في محتواها بهذا العدد (أكبرها فيها { $shown })؛ اجعل العنوان والشريحة متطابقين
lint-param-weights-count = { $at }: النسبة { $param } فيها { $parts ->
    [zero] { $parts } جزء
    [one] جزء واحد
    [two] جزءان
    [few] { $parts } أجزاء
    [many] { $parts } جزءًا
   *[other] { $parts } جزء
    } لـ { $columns ->
    [zero] { $columns } عمود
    [one] عمود واحد
    [two] عمودين
    [few] { $columns } أعمدة
    [many] { $columns } عمودًا
   *[other] { $columns } عمود
    }، لذا تُرسم الأعمدة متساوية؛ اختر نسبة من { $columns ->
    [zero] { $columns } جزء
    [one] جزء واحد
    [two] جزأين
    [few] { $columns } أجزاء
    [many] { $columns } جزءًا
   *[other] { $columns } جزء
    }، أو equal
lint-param-zero-total = { $at }: مجموع قيم { $param } يساوي صفرًا، لذا يُرسم العنصر فارغًا؛ أعطِ جزءًا واحدًا على الأقل قيمة أكبر من صفر
lint-param-negative-value = { $at }: إحدى قيم { $param } أقل من صفر، لذا يُرسم العنصر فارغًا؛ استخدم صفرًا أو أكثر
lint-param-missing-target = { $at }: وضع التقدم بلا { $param }، لذا يُرسم الشريط فارغًا؛ حدّد القيمة التي تملؤه
lint-param-target-not-positive = { $at }: قيمة { $param } ليست أكبر من صفر، لذا يُرسم الشريط فارغًا؛ حدّد هدفًا أكبر من صفر
lint-param-unknown-endpoint = { $at }: رابط في { $param } يمتد من «{ $from }» إلى «{ $to }»، لكن أحد هذين المفتاحين لا ينتمي إلى أي عنصر، لذا لا يُرسم؛ استخدم مفتاح عنصر موجود
lint-param-self-link = { $at }: رابط في { $param } يصل «{ $key }» بنفسه، لذا لا يُرسم؛ اربط عنصرين مختلفين
lint-param-duplicate-link = { $at }: الرابط في { $param } من «{ $from }» إلى «{ $to }» مذكور مرتين، لذا يُرسم مرة واحدة؛ احذف النسخة
lint-param-cycle = { $at }: الرابط في { $param } من «{ $from }» إلى «{ $to }» يُغلق حلقة، لذا لا يُرسم؛ اجعل الروابط في اتجاه واحد
lint-param-duplicate-key = { $at }: عدة عناصر في { $param } لها المفتاح «{ $key }»، لذا يُرسم الأول فقط؛ أعطِ كل عنصر مفتاحه الخاص
lint-param-missing-cells = { $at }: في أحد صفوف { $param } { $found ->
    [zero] { $found } قيمة
    [one] قيمة واحدة
    [two] قيمتان
    [few] { $found } قيم
    [many] { $found } قيمة
   *[other] { $found } قيمة
    } لـ { $expected ->
    [zero] { $expected } عمود
    [one] عمود واحد
    [two] عمودين
    [few] { $expected } أعمدة
    [many] { $expected } عمودًا
   *[other] { $expected } عمود
    }، لذا تُرسم الخلايا الناقصة فارغة؛ أضف القيم الناقصة
lint-param-extra-cells = { $at }: في أحد صفوف { $param } { $found ->
    [zero] { $found } قيمة
    [one] قيمة واحدة
    [two] قيمتان
    [few] { $found } قيم
    [many] { $found } قيمة
   *[other] { $found } قيمة
    } لـ { $expected ->
    [zero] { $expected } عمود
    [one] عمود واحد
    [two] عمودين
    [few] { $expected } أعمدة
    [many] { $expected } عمودًا
   *[other] { $expected } عمود
    }، لذا لا تُرسم القيم الزائدة؛ احذفها
lint-param-several-recommended = { $at }: { $count ->
    [zero] { $count } من عناصر { $param } معلَّمة كموصى بها
    [one] عنصر واحد من عناصر { $param } معلَّم كموصى به
    [two] عنصران من عناصر { $param } معلَّمان كموصى بهما
    [few] { $count } من عناصر { $param } معلَّمة كموصى بها
    [many] { $count } من عناصر { $param } معلَّمة كموصى بها
   *[other] { $count } من عناصر { $param } معلَّمة كموصى بها
    }، لذا يُبرز العنصر الأول فقط؛ أبقِ عنصرًا واحدًا
lint-param-span-columns = { $at }: يمتد { $param } على { $span ->
    [zero] { $span } عمود
    [one] عمود واحد
    [two] عمودين
    [few] { $span } أعمدة
    [many] { $span } عمودًا
   *[other] { $span } عمود
    } لكن لا يوجد إلا { $columns ->
    [zero] { $columns } عمود
    [one] عمود واحد
    [two] عمودان
    [few] { $columns } أعمدة
    [many] { $columns } عمودًا
   *[other] { $columns } عمود
    }، لذا تُرسم الخلية الأولى بحجم مفرد؛ أضف أعمدة، أو اختر قيمة تمتد على عمود واحد
lint-unchanged-slides = { $slides }: لم يتغير ناتج العرض، فلم يتغير شيء مما يراه المستخدم؛ لا تُعلن أن التعديل أُنجز؛ تحقق من أن التخطيط أو عنصر الواجهة يقرأ القيمة المضبوطة (إطار في خانة تدفق، معامل يتجاهله وضعه)
lint-unchanged-deck = تغير مظهر العرض التقديمي لكن ناتج العرض لم يتغير في أي شريحة، فلم يتغير شيء مما يراه المستخدم؛ لا تُعلن أن التعديل أُنجز؛ تحقق من أن شريحة ما تقرأ القيمة المضبوطة (رمز تصميم لا يستخدمه أي عنصر واجهة، سمة مطبّقة من قبل)
lint-unavailable = تمت الكتابة، لكن تعذر تشغيل فحص الشرائح ({ $reason })، فلا يُبلَّغ عن أي ملاحظة: تحقق من العرض بـ deck_outline قبل أن تقول إنه سليم.
lint-reason-stale = لم يكتمل آخر عرض للعرض التقديمي
lint-review-unavailable = تعذر تشغيل مراجعة العرض التقديمي ({ $reason })، فلا يُعرف شيء عن تحذيراته: تحقق من العرض بـ deck_outline قبل أن تقول إنه سليم.
review-text-gone = حُذف من العرض دون طلب: { $tokens }. تحقق من أن ذلك مقصود.
review-text-gone-more = حُذف من العرض دون طلب: { $tokens } و{ $more } أخرى. تحقق من أن ذلك مقصود.
review-text-stale = تحوّلت «{ $old }» إلى «{ $new }» في { $done }، لكن الصياغة القديمة ما زالت في { $left }. طبّق التغيير هناك أيضًا إذا كان الطلب يشملها.
review-list-more = { $list } و{ $more } أخرى
lint-count-2 = اثنان, اثنين, اثنتان, اثنتين
lint-count-3 = ثلاثة, ثلاث
lint-count-4 = أربعة, أربع, اربعة, اربع
lint-count-5 = خمسة, خمس
lint-count-6 = ستة
lint-count-7 = سبعة, سبع
lint-count-8 = ثمانية, ثماني, ثمان
lint-count-9 = تسعة, تسع
# Left empty on purpose: "عشرة" also ends the teens (ثلاثة عشر), so it would raise false counts.
lint-count-10 = { "" }
lint-count-measures = سنوات, سنة, عام, أعوام, أشهر, شهور, شهر, أسابيع, أسبوع, أيام, يوم, ساعات, ساعة, دقائق, دقيقة, ثوان, ملايين, مليون, مليار, مليارات, آلاف, ألف, مرات, مرة, بالمئة, بالمائة, كغ, كم, دولار, دولارات, يورو, ريال, درهم, جنيه, usd, eur, يناير, فبراير, مارس, أبريل, مايو, يونيو, يوليو, أغسطس, سبتمبر, أكتوبر, نوفمبر, ديسمبر, كانون, شباط, آذار, نيسان, أيار, حزيران, تموز, آب, أيلول, تشرين
lint-count-labels = الخطوة, خطوة, المرحلة, مرحلة, الجزء, جزء, الفصل, فصل, الصفحة, صفحة, الشريحة, شريحة, القسم, قسم, المستوى, مستوى, الجولة, الإصدار, اليوم, الأسبوع, السنة, الربع, رقم, من, الوحدة, الدرس, الملحق, الشكل, الجدول, البند
lint-count-ranks = أفضل, أسوأ, أهم, أعلى
lint-param-short-trend = { $at }: الاتجاه في { $param } فيه رقم واحد فقط، فلا يُرسم مخطط مصغر؛ أعطِ رقمين على الأقل أو احذفه
lint-param-gauge-range = { $at }: الحد الأقصى لمقياس في { $param } ليس أعلى من حده الأدنى، فيُرسم مساره فقط؛ اضبط حدًا أقصى أعلى من الحد الأدنى
