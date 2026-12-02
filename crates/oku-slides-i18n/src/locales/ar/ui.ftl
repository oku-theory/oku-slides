# واجهة التطبيق (React). يحمّلها ui/src/i18n.ts عبر الطلب «messages».
ui-loading = جارٍ التحميل…

## المستند

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · حزمة تخطيطات
   *[other] { $name } · حزمة أدوات
}
ui-title-rename = إعادة تسمية العرض التقديمي
ui-title-field = عنوان العرض التقديمي
ui-status-unsaved = تغييرات غير محفوظة
ui-status-saved = محفوظ
ui-status-never-saved = لم يُحفظ بعد
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [zero] لا تخطيطات
        [one] تخطيط واحد
        [two] تخطيطان
        [few] { $count } تخطيطات
        [many] { $count } تخطيطًا
       *[other] { $count } تخطيط
    }
   *[other] { $count ->
        [zero] لا أدوات
        [one] أداة واحدة
        [two] أداتان
        [few] { $count } أدوات
        [many] { $count } أداةً
       *[other] { $count } أداة
    }
} · { $status }
ui-caption-slides = { $count ->
    [zero] لا شرائح
    [one] شريحة واحدة
    [two] شريحتان
    [few] { $count } شرائح
    [many] { $count } شريحة
   *[other] { $count } شريحة
} · { $status }
ui-warnings-count = { $count ->
    [zero] { $count } تحذير
    [one] { $count } تحذير
    [two] { $count } تحذيران
    [few] { $count } تحذيرات
    [many] { $count } تحذيرًا
   *[other] { $count } تحذير
}
ui-warnings-more = { $count ->
    [zero] { $count } تحذير آخر
    [one] { $count } تحذير آخر
    [two] { $count } تحذيران آخران
    [few] { $count } تحذيرات أخرى
    [many] { $count } تحذيرًا آخر
   *[other] { $count } تحذير آخر
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = العرض التقديمي: { $text }
ui-confirm-quit-pack = هل تريد الخروج دون حفظ الحزمة المعدّلة؟
ui-confirm-quit-theme = هل تريد الخروج دون حفظ السمة المعدّلة؟
ui-confirm-quit-read-only-theme = لا يمكن حفظ { $theme } هنا. هل تريد إغلاق هذا التبويب وفقدان تعديلاته؟
ui-confirm-update-opener = هل تريد تحديث «{ $deck }» إلى هذا الإصدار من الحزمة «{ $pack }»؟
ui-confirm-update-opener-copy = هل تريد تبديل «{ $deck }» إلى النسخة «{ $pack }»؟
ui-confirm-update-opener-theme = هل تريد تحديث «{ $deck }» إلى هذا الإصدار من السمة «{ $pack }»؟
ui-close-writes-pending = لا يزال هذا التبويب يحفظ: أغلقه مرة أخرى بعد لحظة.
ui-confirm-close-writes-pending = لا يزال هذا التبويب يحفظ. هل تريد إغلاقه على أي حال وفقدان ما لم يُحفظ؟
ui-confirm-close-writes-pending-linked = لا يزال هذا التبويب يحفظ، وتبويبات الحزم هذه تُغلق معه دون حفظ: { $tabs }. هل تريد إغلاقها على أي حال وفقدان ما لم يُحفظ؟
ui-confirm-close-tab-writes-pending = لا يزال التبويب «{ $tab }» يحفظ. هل تريد إغلاقه على أي حال وفقدان ما لم يُحفظ؟
ui-confirm-quit-read-only-pack = لا يمكن حفظ { $pack } هنا. هل تريد إغلاق هذا التبويب وفقدان تعديلاته؟ للاحتفاظ بها، اطلب من الوكيل حفظها كحزمة جديدة.
ui-confirm-discard-ok = إغلاق دون حفظ
ui-confirm-update-ok = تحديث
ui-confirm-update-later = ليس الآن

## الإشعارات

ui-toast-copied = تم حفظ نسخة
ui-toast-field-gone = الحقل الذي كنت تعدّله لم يعد موجودًا: فُقد ما أدخلته.
ui-toast-edit-replaced = تغيّر هذا النص أثناء تعديلك له: حلّت نسختك محله. يعيد «تراجع» النسخة الأخرى.

## شريط الأدوات

ui-toolbar-undo = تراجع
ui-toolbar-undo-label = تراجع: { $label }
ui-toolbar-redo = إعادة
ui-toolbar-redo-label = إعادة: { $label }
ui-divider-pile = عرض كومة الشرائح
ui-divider-notes = عرض سلسلة الوكيل
ui-toolbar-theme = السمة
ui-toolbar-finish = تم
ui-pack-deck-only = محفوظة في هذا العرض التقديمي فقط
ui-toolbar-open = فتح
ui-menu = القائمة
ui-menu-new-widget-pack = حزمة ودجات جديدة
ui-menu-new-layout-pack = حزمة تخطيطات جديدة
ui-menu-new-theme = سمة جديدة
ui-toolbar-add-label = إضافة إلى الشريحة
ui-side-packs = حزم العرض التقديمي
ui-side-packs-update = حزم العرض التقديمي — تتوفر تحديثات
ui-side-panel = اللوحة الجانبية
ui-side-fold = طي اللوحة الجانبية
ui-side-unfold = توسيع اللوحة الجانبية
ui-toolbar-history = إظهار السجل
ui-toolbar-thumbs-show = إظهار المصغرات
ui-toolbar-thumbs-hide = إخفاء المصغرات
ui-toolbar-remove-slide = حذف الشريحة
ui-toolbar-remove-hint = الشريحة { $n } · تراجع باستخدام ⌘Z

## تسميات التراجع

ui-undo-add-widget = إضافة «{ $name }»
ui-undo-new-slide = شريحة جديدة: { $name }
ui-undo-move-slide = نقل الشريحة
ui-undo-remove-slide = حذف الشريحة
ui-undo-remove = حذف
ui-undo-paste = لصق
ui-undo-place-on-grid = وضع على الشبكة
ui-undo-move-on-grid = نقل على الشبكة
ui-undo-resize-on-grid = تغيير الحجم على الشبكة
ui-undo-change-anchor = تغيير التثبيت
ui-undo-move = نقل
ui-undo-resize = تغيير الحجم
ui-undo-edit-slide = تعديل الشريحة
ui-undo-rename-pack = إعادة تسمية الحزمة
ui-undo-rename-deck = إعادة تسمية العرض التقديمي

## كومة الشرائح

ui-pile-slides = الشرائح
ui-pile-layouts = التخطيطات
ui-pile-add-slide = شريحة جديدة
ui-pile-drag-hint = اسحب للنقل · ⌥↑ ⌥↓
ui-slide-alt = الشريحة { $n }

## المسرح

ui-stage-rendering = جارٍ العرض…
ui-stage-elements = عناصر الشريحة
ui-stage-fields = حقول الشريحة
ui-stage-edit-text = تعديل النص
ui-stage-hint-plain = Enter أو Tab للانتقال إلى التالي · Esc للإلغاء
ui-stage-hint-rich = Tab للانتقال إلى التالي · ⌘ Enter للتأكيد · «- » لنقطة تعداد · «# » لعنوان · ⌘B عريض، ⌘I مائل، ⌘K رابط
ui-field = { $kind ->
    [title] العنوان
    [subtitle] العنوان الفرعي
    [kicker] العنوان التمهيدي
    [text] النص
    [body] المتن
    [author] المؤلف
    [date] التاريخ
    [organization] المؤسسة
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] نص
    [card] بطاقة
    [image] صورة
    [shape] شكل
    [chart] مخطط
    [table] جدول
    [stack] مكدس
   *[other] { $kind }
}
ui-grid-cell = عمود { $cols } · صف { $rows }
ui-ghost-zone = المنطقة

## ملاحظات الشريحة

ui-notes = أدوات الشريحة
ui-stepper-less = { $label }: واحد أقل
ui-stepper-more = { $label }: واحد أكثر
ui-list-item = عنصر
ui-list-add = إضافة { $item }
ui-list-remove = إزالة { $item }
ui-list-move = نقل { $item }
ui-list-full = القائمة ممتلئة ({ $max })
ui-list-data-header = بيانات القائمة
ui-list-data-shared = مشتركة بين { $count ->
    [zero] { $count } عرض
    [one] { $count } عرض
    [two] { $count } عرضين
    [few] { $count } عروض
    [many] { $count } عرضًا
   *[other] { $count } عرض
}
ui-list-data-bind = البيانات
ui-list-data-read-only = من استعلام: للقراءة فقط
ui-list-cell-refused = هذه القيمة لا تناسب هذا الحقل، لذا لا تعرض الشريحة شيئًا هنا. عدّلها لإصلاح ذلك.
ui-list-cell-refused-query = هذه القيمة لا تناسب هذا الحقل، لذا لا تعرض الشريحة شيئًا هنا. الاستعلام هو الذي يحددها.
ui-list-cell-refused-unread = هذه القيمة لا تناسب هذا الحقل وهي أطول من أن تُعرض هنا.
ui-list-cell-refused-empty = (قيمة مرفوضة)
ui-list-cell-refused-asset = هذا الملف لا يناسب هذا الحقل، لذا لا تعرض الشريحة شيئًا هنا.
ui-list-cells-refused-more = { $count ->
    [zero] { $count } خلية أخرى غير مناسبة
    [one] { $count } خلية أخرى غير مناسبة
    [two] { $count } خلية أخرى غير مناسبة
    [few] { $count } خلايا أخرى غير مناسبة
    [many] { $count } خلية أخرى غير مناسبة
   *[other] { $count } خلية أخرى غير مناسبة
}
ui-undo-list-move = نقل { $item }
ui-agent-color-other = لون آخر
ui-agent-thread = الوكيل
ui-agent-new-conversation = محادثة جديدة
ui-agent-undo-turn = تراجع عن هذا الدور
ui-agent-detach = فتح الوكيل في نافذة منفصلة
ui-agent-attach = إعادة الوكيل إلى النافذة الرئيسية
ui-agent-window-empty = لا يوجد وكيل لهذا التبويب
ui-agent-kept-in-draft = لا يوجد مكان للكتابة: تم الاحتفاظ بالنص في المسودة
ui-agent-panel-missing = الوكيل غير جاهز: تم الاحتفاظ بالنص في المسودة
ui-agent-md-table = جدول قابل للتمرير
ui-draft = مسودة
ui-draft-send = إرسال إلى الوكيل
ui-draft-send-title = إرسال إلى الوكيل (⌘↩)
ui-draft-discard = تجاهل
ui-pasted-image = { $type } { $size }
ui-draft-attachments = المرفقات
ui-draft-remove-image = إزالة هذه الصورة
ui-attachment-remove = إزالة { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } م.ب
   *[kb] { NUMBER($size) } ك.ب
}
ui-attach-empty = { $name } فارغ.
ui-attach-too-large = يتجاوز { $name } الحد البالغ { NUMBER($mb) } م.ب.
ui-attach-too-many-images = تحتوي المسودة بالفعل على أقصى عدد من الصور ({ $max }).
ui-attach-too-many-documents = تحتوي المسودة بالفعل على أقصى عدد من المستندات ({ $max }).
ui-attach-not-ready = المرفقات ليست جاهزة بعد: أعد المحاولة بعد لحظة.
ui-attach-too-many-files = ملفات كثيرة جدًا دفعة واحدة: الحد هو { $max }.
ui-image-drop-insecure = لا يمكن لهذه الصفحة وضع الصور: افتحها في التطبيق أو من عنوان محلي.
ui-image-drop-too-large = تتجاوز هذه الصور معًا الحد البالغ { NUMBER($mb) } م.ب.
ui-image-drop-no-room = لا توجد مساحة لصورة في هذه الشريحة.
ui-image-drop-not-image = يمكن إفلات صور PNG وJPEG وGIF وWebP فقط على الشريحة.
ui-image-drop-shrunk = { $count ->
    [one] صُغّرت صورة واحدة لتناسب حد الحجم.
    [two] صُغّرت صورتان لتناسبا حد الحجم.
    [few] صُغّرت { $count } صور لتناسب حد الحجم.
   *[other] صُغّرت { $count } صورة لتناسب حد الحجم.
}
ui-image-drop-animated = { $name } متحركة وتتجاوز الحد البالغ { NUMBER($mb) } م.ب: تصغيرها لن يُبقي إلا إطارها الأول.
ui-image-drop-unreadable = تعذّرت قراءة { $name } كصورة.
ui-attach-files = إرفاق ملفات
ui-draft-send-needs-text = قل ما يجب فعله بها
ui-agent-state-idle = الوكيل
ui-agent-state-starting = الوكيل يبدأ…
ui-agent-state-working = الوكيل يعمل…
ui-agent-dock = قيد التنفيذ
ui-agent-jump = ↓ الدور الحالي
ui-agent-tool-input = الوسائط
ui-agent-tool-output = النتيجة
ui-agent-sheet = سؤال الوكيل
ui-agent-sheet-keys = 1–4 اختيار · Enter تأكيد · E تعديل · Esc إلغاء
ui-agent-variants = البدائل
ui-agent-drawer-keys = انقر أو 1–4 · Esc يغلق
ui-agent-confirm = تأكيد الوكيل

## الإملاء

ui-dictation = الإملاء
ui-dictation-start = إملاء
ui-dictation-start-title = إملاء (⌘D)
ui-dictation-type = اكتب إلى الوكيل
ui-dictation-type-title = اكتب إلى الوكيل (⌘K)
ui-dictation-agent-stop = أوقف الوكيل (⌘⇧D أو Esc)
ui-dictation-agent-working = الوكيل يعمل…
ui-dictation-agent-working-hint = ⌘⇧D أو Esc يوقفه
ui-dictation-finish = إنهاء الإملاء
ui-dictation-finish-title = إنهاء (⌘D)
ui-dictation-finish-send-title = إنهاء وإرسال (⌘D)
ui-dictation-cancel = إلغاء
ui-dictation-preparing = جارٍ تجهيز الإملاء…
ui-dictation-heard-nothing = لم يُسمع شيء: تحدّث أقرب قليلًا إلى الميكروفون
ui-dictation-to-cursor = عند المؤشر
ui-dictation-to-draft = في المسودة
ui-dictation-downloading = جارٍ تنزيل النموذج { $name }
ui-dictation-download-progress = { $percent }% · { $received } من { $total } · مرة واحدة فقط
ui-dictation-listening = جارٍ الاستماع · { $time }
ui-dictation-transcribing = جارٍ تفريغ الجملة الأخيرة…
ui-dictation-stop-in = التوقف خلال { $duration }
ui-dictation-speak = تحدّث، وسيظهر النص هنا…
ui-dictation-auto-stop = يتوقف بعد { $duration } من الصمت
ui-dictation-to-download = { $size } للتنزيل
ui-dictation-settings = الإعدادات
ui-dictation-language-auto = اكتشاف تلقائي
ui-dictation-model-unavailable = اللغة غير مدعومة
ui-dictation-api-key-missing = المتغير { $var } غير معيّن
ui-hands-free-on = الاستماع دون استخدام اليدين يعمل
ui-hands-free-pause = إيقاف الاستماع دون استخدام اليدين مؤقتًا أو استئنافه (⌘D)
ui-hands-free-paused = الاستماع دون استخدام اليدين متوقف مؤقتًا
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } ث
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } غيغابايت
ui-size-mb = { $value } ميغابايت

## منتقي القوالب

ui-picker-new-slide = شريحة جديدة
ui-picker-set-mine = { $name } · خاصتي
ui-picker-set-received = { $name } · مُستلَمة
ui-picker-keys = ← → للتصفح · Enter للإضافة · Esc للإغلاق
ui-picker-close = إغلاق
ui-picker-list = التخطيطات
ui-widget-picker-filter = التصفية حسب الاسم أو التسمية أو الوصف
ui-widget-picker-empty = لا توجد أداة تطابق «{ $query }».
ui-widget-picker-list = الأدوات
ui-widget-picker-keys = الأسهم للتصفح · Enter للإضافة · Esc للإغلاق

## المخطط

ui-chart-panel = المخطط
ui-chart-kinds = نوع المخطط
ui-chart-kind = { $kind ->
    [line] خطوط
    [pie] دائري
    [scatter] نقاط
    [radar] رادار
    [waterfall] شلال
   *[bar] أعمدة
}
ui-chart-no-data = لا يحتوي هذا المخطط على جدول بيانات.
ui-chart-options = خيارات المخطط
ui-chart-stack = مكدّس
ui-chart-waterfall-hint = حدّد «الإجمالي» لعرض شريط المجموع.
ui-chart-waterfall-hint-colors = اختر لون الشريط في نهاية صفّه.
ui-chart-colors = ألوان السلاسل
ui-chart-color-of = لون { $name }
ui-chart-color-auto = تلقائي
ui-chart-color-pick = اللون { $n }
ui-chart-row-color-header = لون الشريط
ui-chart-row-color-of = لون شريط الصف { $row }
ui-chart-column-name = اسم العمود { $col }
ui-chart-remove-column = حذف العمود
ui-chart-cell = الصف { $row }، العمود { $col }
ui-chart-remove-row = حذف الصف
ui-chart-add-row = صف
ui-chart-add-column = عمود
ui-chart-series = السلسلة { $n }

## جدول

ui-table-panel = جدول
ui-table-options = خيارات الجدول
ui-table-header-row = صف العنوان
ui-table-header-column = العمود الأول كعنوان
ui-table-striped = صفوف مخططة
ui-table-alignment = محاذاة الأعمدة
ui-table-align-of = محاذاة { $name }
ui-table-align = { $align ->
    [start] البداية
    [center] المنتصف
    [end] النهاية
   *[auto] تلقائي
}
ui-table-column = العمود { $n }
ui-table-no-data = لا توجد بيانات في هذا الجدول.
ui-show-as = عرض على شكل
ui-show-as-table = عرض على شكل جدول
ui-show-as-chart = عرض على شكل رسم بياني

## الملفات

ui-file-open-prompt = مسار الملف المراد فتحه (.oku-slides.pdf، .json أو .pptx)
ui-file-filter-presentations = العروض التقديمية
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = حفظ باسم (المسار الكامل)

## علامات التبويب

ui-tabs = العروض المفتوحة
ui-tab-new = علامة تبويب جديدة
ui-tab-close = إغلاق علامة التبويب
ui-tab-unsaved = تغييرات غير محفوظة
ui-tab-kind-pack = { $title }, الحزمة{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, السمة{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = السمة
ui-preview-theme = سمة المعاينة
ui-preview-label = المعاينة:
ui-preview-span = خانة المعاينة
ui-preview-span-full = العرض الكامل
ui-preview-span-half = النصف
ui-preview-span-third = الثلث
ui-tab-move-new-window = نقل إلى نافذة جديدة
ui-tab-move-to = نقل إلى النافذة { $n }
ui-tab-close-others = إغلاق علامات التبويب الأخرى
ui-close-cancel = إلغاء
ui-disk-replaced-question = تم استبدال { $file } على القرص بعرض تقديمي آخر.
ui-disk-replaced-overwrite = استبدال
ui-disk-replaced-save-as = حفظ باسم…
ui-same-deck-question = { $file } نسخة من العرض التقديمي المفتوح في علامة التبويب «{ $title }».
ui-same-deck-merge = الدمج في علامة التبويب تلك
ui-same-deck-apart = فتح بشكل منفصل
ui-history = السجل
ui-history-version = نسخة { $date }
ui-history-restore = استعادة
ui-history-close = إغلاق السجل
ui-history-anonymous = مجهول
ui-history-slider = نسخ العرض التقديمي
ui-history-removed-since = حُذفت منذ ذلك الحين
ui-history-changed-since = عُدّلت منذ ذلك الحين
ui-history-added-since = الشرائح المضافة منذ ذلك الحين: { $count }
ui-help = مساعدة
ui-help-caption = الشريحة { $index } من { $count } · للقراءة فقط
ui-slide-previous = الشريحة السابقة
ui-slide-next = الشريحة التالية
ui-present = العرض التقديمي
ui-present-slide = الشريحة { $index } من { $count }
ui-present-screen = العرض بملء الشاشة
ui-help-close = إغلاق المساعدة
ui-help-search = البحث في التعليمات
ui-help-search-placeholder = ابحث…
ui-help-search-empty = لا توجد نتائج
ui-help-search-count = { $count } نتيجة
ui-widgets-common = مشترك
ui-widgets-new = ودجة جديدة
ui-widgets-name = اسم عنصر الواجهة (أحرف صغيرة وأرقام وشرطات)
ui-layouts-name = اسم التخطيط (أحرف صغيرة وأرقام وشرطات)
ui-widgets-name-taken = هذا الاسم مستخدم بالفعل
ui-widgets-name-letter = يجب أن يبدأ الاسم بحرف
ui-widgets-empty = لا تحتوي هذه الحزمة على أي عنصر واجهة بعد.
ui-layouts-new = تخطيط جديد
ui-layouts-empty = لا تحتوي هذه الحزمة على أي تخطيط بعد.
ui-confirm-delete-ok = حذف
ui-widgets-preview = معاينة عنصر الواجهة
ui-widgets-no-preview = لا توجد معاينة
ui-widgets-field-bound = مرتبط بالعرض: للقراءة فقط هنا
ui-widgets-source = الشيفرة المصدرية
ui-widgets-settings-tab = الإعدادات
ui-widgets-unsaved = غير محفوظ
ui-widgets-in-error = الودجات التي بها أخطاء
ui-widgets-none-in-error = لا توجد ودجات بها أخطاء
ui-widgets-open = فتح الودجة { $name }
ui-widgets-delete-named = حذف { $name }
ui-widgets-confirm-delete = هل تريد حذف الودجة «{ $name }»؟
ui-layouts-confirm-delete = هل تريد حذف التخطيط «{ $name }»؟
ui-pile-menu = إجراءات { $name }
ui-pile-menu-rename = إعادة التسمية
ui-pile-menu-delete = حذف
ui-pile-menu-duplicate = تكرار
ui-pack-pile-hint = اسحب للنقل · ⌥↑ ⌥↓ · انقر نقرًا مزدوجًا أو اضغط F2 لإعادة التسمية
ui-theme-name = اسم السمة
ui-theme-unsaved = تغييرات السمة غير محفوظة
ui-widgets-removed-by-agent = حذف الوكيل الودجة { $name }.
ui-layouts-removed-by-agent = حذف الوكيل التخطيط { $name }.

## استيراد

ui-import-title = استيراد عرض تقديمي من PowerPoint
ui-import-mode = وضع الاستيراد
ui-import-hifi = نسخة مطابقة
ui-import-hifi-note = يحتفظ بمظهر الأصل، مع سمة وتخطيطات مصنوعة لهذا العرض التقديمي.
ui-import-retrofit = استخدام تخطيطاتي
ui-import-retrofit-note = يعيد بناء الشرائح بحزم تخطيطات وسمة من المكتبة.
ui-import-layout-packs = حزم التخطيطات
ui-import-theme-default = السمة الافتراضية
ui-import-no-packs = لا توجد حزمة تخطيطات في المكتبة.
ui-import-tune = الضبط الدقيق مع الوكيل
ui-import-tune-note = يقارن الوكيل كل شريحة بالأصل ويصحّح الفروق.
ui-import-tune-note-retrofit = يقارن الوكيل كل شريحة بالأصل ويصمّم عناصر للأشكال التي لا تعرضها تخطيطاتك.
ui-import-tune-unavailable = لا يوجد وكيل قابل للاستخدام: { $reason }
ui-import-submit = استيراد
ui-import-busy = جارٍ الاستيراد…
ui-import-dismiss-waiting = تخطي الملفات المنتظرة ({ $count })
ui-update-available = Oku Slides { $version } متاح الآن.
ui-update-install = التثبيت وإعادة التشغيل
ui-update-see-release = عرض الإصدار
ui-update-later = لاحقًا
ui-update-notice-close = إغلاق
ui-update-installing = جارٍ تنزيل التحديث… { $percent }%
ui-update-downloading = جارٍ تنزيل التحديث…
ui-update-up-to-date = Oku Slides محدَّث.
ui-update-check = البحث عن تحديثات…
ui-about = حول Oku Slides
ui-about-version = الإصدار { $version }
ui-about-changelog = الجديد
ui-about-breaking = غير متوافق
ui-about-close = إغلاق

ui-shortcut-theme = سمة, السمة, ثيم, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = أدلة للوكلاء
ui-guides-edit = طريقة التعديل
ui-guides-use = طريقة الاستخدام
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = مدمج
ui-guides-origin-local = خاص بك
ui-guides-origin-received = مستلم
ui-guides-approve = الموافقة على هذا الدليل
ui-guides-awaiting = لا يُرسل إلى الوكيل حتى توافق عليه.
ui-guides-awaiting-mixed = للموافقة عليه، تراجع عن تعديلاتك على هذه الأدلة، أو أعد كتابة الدليل الذي ما زال بانتظار الموافقة أو امسحه.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = يأتي هذا العرض بحزم أو سمات
ui-received-intro = تحقق مما يحتويه كل منها. لا يدخل شيء إلى مكتبتك ولا يصل أي دليل إلى الوكيل قبل موافقتك.
ui-received-offline = لا يمكن للحزم والسمات قراءة ملفاتك أو الوصول إلى الشبكة.
ui-received-add = إضافة إلى مكتبتي
ui-received-approve = الموافقة على الأدلة
ui-received-dismiss = حسنًا
ui-received-later = لاحقًا
ui-received-install = ستُضاف إلى مكتبتك
ui-received-kind-widgets = الأدوات
ui-received-kind-layouts = التخطيطات
ui-received-kind-theme = السمة
ui-received-relation-new-pack = حزمة جديدة
ui-received-relation-new-version = إصدار جديد
ui-received-relation-held = موجودة في مكتبتك
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = مساحة الأسماء: { $namespace }
ui-received-items = المحتوى: { $names }
ui-received-more = { $names } و{ $count } أخرى
ui-received-requires = يتطلب: { $names }
ui-received-tokens = الرموز: { $names }
ui-received-fonts = الخطوط: { $names }
ui-received-profiles = { $count ->
    [one] { $count } ملف تخطيط
   *[other] { $count } ملفات تخطيط
  }
ui-received-code = شيفرة Typst: { NUMBER($kb) } ك.ب
ui-trace-gone = لم يعد هذا العنصر موجودًا
ui-inspector = المفتّش
ui-inspector-data = البيانات
ui-inspector-no-theme = بلا سمة
ui-inspector-offer = مقترح من الوكيل
ui-data-pane = البيانات
ui-data-pane-close = إغلاق البيانات
ui-data-pane-resize = تغيير حجم البيانات
ui-data-pane-maximize = تكبير البيانات
ui-data-pane-restore = تصغير البيانات
ui-data-shared-by = بيانات مشتركة · { $count ->
    [zero] { $count } عرض
    [one] { $count } عرض
    [two] { $count } عرضان
    [few] { $count } عروض
    [many] { $count } عرضًا
   *[other] { $count } عرض
}
ui-data-tab = البيانات
ui-data-add = إضافة بيانات
ui-data-rename = إعادة التسمية
ui-data-remove = إزالة
ui-data-column-type = نوع العمود
ui-data-type-text = نص
ui-data-type-number = رقم
ui-data-type-integer = عدد صحيح
ui-data-type-bool = نعم/لا
ui-data-type-date = تاريخ
ui-data-views = { $count ->
    [zero] { $count } عروض
    [one] عرض واحد
    [two] عرضان
    [few] { $count } عروض
    [many] { $count } عرضًا
   *[other] { $count } عرض
}
ui-data-unused = غير مستخدمة
ui-data-size = الأعمدة: { $columns } · الصفوف: { $rows }
ui-data-page = الصفوف { $first }–{ $last } من { $total }
ui-data-previous = الصفوف السابقة
ui-data-next = الصفوف التالية
ui-data-open = فتح البيانات
ui-data-add-query = إضافة استعلام
ui-data-kind-manual = مُدخلة يدويًا
ui-data-kind-query = استعلام
ui-data-state-pending = جارٍ الحساب…
ui-data-state-ready = جاهز
ui-data-state-failed = فشل
ui-data-query-sql = استعلام SQL
ui-data-query-apply = تطبيق
ui-data-query-inputs = يقرأ:
ui-data-query-edit = تعديل الاستعلام
ui-data-tags-title = الوسوم
ui-data-tags-add = وسم هذا الإصدار
ui-data-tags-name = اسم الوسم
ui-data-tags-remove = إزالة الوسم «{ $name }»
ui-data-tags-previous = يقرؤه PREVIOUS
ui-data-tags-unreadable = السجل غير موجود هنا
ui-themes = السمات
ui-offer-open = فتح: { $title }
ui-offer-settings = إعدادات مقترحة: { $title }
ui-knowledge-awaiting = { $count ->
    [zero] يحتوي هذا العرض على { $count } ملف معرفة لم توافق عليه
    [one] يحتوي هذا العرض على ملف معرفة واحد لم توافق عليه
    [two] يحتوي هذا العرض على ملفَّي معرفة لم توافق عليهما
    [few] يحتوي هذا العرض على { $count } ملفات معرفة لم توافق عليها
    [many] يحتوي هذا العرض على { $count } ملف معرفة لم توافق عليها
   *[other] يحتوي هذا العرض على { $count } ملف معرفة لم توافق عليها
  }: لا يستطيع الوكيل قراءتها.
ui-knowledge-review = مراجعة…
ui-knowledge-over-limit = تجاوزت قاعدة المعرفة حدودها ({ $limits }). حذف الملفات وحده يعيدها تحتها: اطلب من الوكيل حذف بعضها.
ui-knowledge-limit-too-many-files = ملفات كثيرة جدًا
ui-knowledge-limit-file-too-large = ملف كبير جدًا
ui-knowledge-limit-total-too-large = حجم إجمالي كبير جدًا
ui-knowledge-dialog-title = المعرفة المستلمة
ui-knowledge-size = { NUMBER($kb) } ك.ب
ui-knowledge-show = عرض
ui-knowledge-hide = إخفاء
ui-knowledge-hidden-chars = { $count ->
    [one] يُعرض حرف مخفي واحد بالشكل ⟨U+…⟩.
    [two] يُعرض حرفان مخفيان بالشكل ⟨U+…⟩.
    [few] تُعرض { $count } أحرف مخفية بالشكل ⟨U+…⟩.
   *[other] يُعرض { $count } حرفًا مخفيًا بالشكل ⟨U+…⟩.
  }
ui-knowledge-approve = موافقة
ui-knowledge-too-large = هذا الملف أكبر من أن تتم الموافقة عليه: احذفه.
ui-knowledge-more = { $count ->
    [one] ملف واحد آخر غير مدرج.
    [two] ملفان آخران غير مدرجين.
    [few] { $count } ملفات أخرى غير مدرجة.
   *[other] { $count } ملفًا آخر غير مدرج.
  }
ui-knowledge-close = إغلاق
ui-knowledge-link-broken = هذا الملف غير موجود في قاعدة المعرفة.
ui-knowledge-tree-label = ملفات المعرفة
ui-knowledge-empty = لا تحتوي هذه العروض التقديمية على معرفة بعد.
ui-knowledge-awaiting-badge = بانتظار الموافقة
ui-knowledge-file-gone = أُزيل { $path } من قاعدة المعرفة.
ui-knowledge-trace-gone = لم يعد هذا الملف في قاعدة المعرفة
ui-knowledge-truncated = لا يُعرض باقي هذا الملف ({ NUMBER($kb) } ك.ب).
ui-knowledge-in-history = قاعدة المعرفة غير متاحة أثناء تصفح السجل.
ui-knowledge-header-invalid = تعذّرت قراءة البيانات التمهيدية (frontmatter) لهذا الملف: يُعرض نصه الخام.
ui-markdown-failed = تعذّر عرض هذا النص.
ui-markdown-link-blocked = لا يمكن فتح هذا الرابط من هنا.
ui-knowledge-close-file = إغلاق الملف
ui-knowledge-open-files = الملفات المفتوحة
ui-knowledge-header-type = النوع
ui-knowledge-header-status = الحالة
ui-knowledge-header-tags = الوسوم
ui-knowledge-header-generated = أُنشئ
ui-knowledge-header-verified = تم التحقق
ui-knowledge-header-stale = قديم
ui-knowledge-header-sources = المصادر
ui-knowledge-tab-title = { $name } — المعرفة
ui-data-canvas-tab-title = { $name } — البيانات
ui-knowledge-open = قاعدة المعرفة
ui-knowledge-open-failed = تعذّر عرض قاعدة المعرفة.
ui-tab-open-data-canvas = لوحة البيانات
ui-data-canvas-in-history = يعرض العرض سجلّه: تعود لوحة البيانات عند إغلاق السجل.
ui-data-canvas-graph-failed = تعذّرت قراءة مخطط البيانات.
ui-data-canvas-reveal-failed = تعذّر عرض الشريحة.
ui-data-canvas-previous = الإصدار السابق
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = مخطط البيانات
ui-data-canvas-aria-node = اضغط Enter أو المسافة لتحديد عقدة.
ui-data-canvas-aria-edge = اضغط Enter أو المسافة لتحديد رابط.
ui-data-canvas-controls = عناصر التحكم في اللوحة
ui-data-canvas-zoom-in = تكبير
ui-data-canvas-zoom-out = تصغير
ui-data-canvas-fit = ملاءمة العرض
ui-data-canvas-minimap = خريطة عامة
ui-data-canvas-derive = بيانات مشتقة جديدة
ui-data-canvas-derive-more = محدد أيضًا: { $count }
ui-data-canvas-expand = إظهار الشبكة دائمًا
ui-data-canvas-columns = الأعمدة
ui-data-picker-title = أي بيانات؟
ui-data-picker-keys = ↑ ↓ للتنقل · Enter للاختيار · Esc للإلغاء
ui-data-picker-list = بيانات العرض
ui-data-picker-new = بيانات جديدة
ui-data-picker-failed = تعذّرت قراءة بيانات العرض.
ui-data-picker-old-chart = حزمة Base في هذا العرض التقديمي أقدم من البيانات: حدّثها في حزم العرض التقديمي لاختيار بيانات هذا المخطط.
