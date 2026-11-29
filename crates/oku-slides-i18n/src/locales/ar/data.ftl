data-cell-type = قيمة لا تناسب العمود «{ $column }» الذي يحتوي على { $type ->
    [number] أرقام
    [integer] أعداد صحيحة
    [bool] صواب أو خطأ
    [date] تواريخ (YYYY-MM-DD)
   *[text] نص لا يتجاوز 16 KB
}
data-column-type = لا يمكن تحويل العمود «{ $column }» إلى { $type ->
    [number] عمود أرقام
    [integer] عمود أعداد صحيحة
    [bool] عمود صواب/خطأ
    [date] عمود تواريخ
   *[text] عمود نص
} دون فقدان، راجع الصفوف { $rows }{ $more ->
    [0] {""}
   *[other] {" "}وغيرها (العدد: { $more })
}
data-no-row = الصف { $row } غير موجود
data-no-column = العمود { $column } غير موجود
data-id-taken = المعرّف { $id } مستخدم بالفعل في هذا الجدول
data-id-invalid = المعرّف «{ $id }» غير صالح: استخدم من 1 إلى 64 حرفًا لاتينيًا أو رقمًا أو - أو _
data-id-missing = صف أو عمود أو جدول جديد بلا معرّف
data-too-large = { $what ->
    [rows] ستتجاوز البيانات حدّ الصفوف (الحد: { $max })
    [columns] ستتجاوز البيانات حدّ الأعمدة (الحد: { $max })
    [text] ستتجاوز خلية نصية حدّها بالبايت (الحد: { $max })
   *[overlay] ستتجاوز البيانات حدّ الخلايا المعدّلة (الحد: { $max })
}
data-invalid-name = «{ $name }» ليس اسم بيانات صالحًا: استخدم أحرفًا لاتينية صغيرة وأرقامًا و_ دون البدء برقم
data-non-finite = أرقام غير منتهية (NaN أو لانهاية)، العدد: { $count }
data-columns-invalid = قائمة الأعمدة فارغة أو تذكر عمودًا مرتين
data-row-width = يحتوي صف على خلايا أكثر من أعمدة الجدول (العدد: { $max })
data-needs-base = تحفظ هذه البيانات صفوفها في ملف أساسي لا يستطيع هذا التعديل قراءته بعد
data-base-row-cells = الجدول الذي له ملف أساسي يعطي معرّفات صفوفه فقط، دون خلايا
data-row-cut = صفوف فيها خلايا أكثر من الترويسة، وحُذفت الخلايا الزائدة، العدد: { $count }
data-base-invalid = الملف الأساسي للبيانات تالف أو لا يطابق جدولها
data-source-mismatch = مصدر البيانات لا يطابق نوعها: البيانات اليدوية تحمل جدولًا، وبيانات الاستعلام تحمل استعلامًا
data-inline-query = لا يمكن أن تكون بيانات الاستعلام مضمّنة: البيانات المضمّنة تأتي دائمًا من جدول
data-query-parse = تعذّرت قراءة الاستعلام: تحقق من السطر { $line }، العمود { $column }
data-query-construct = يستخدم الاستعلام «{ $construct }»، وهو غير مدعوم في استعلامات البيانات
data-query-too-long = الاستعلام أطول من الحد بالبايت (الحد: { $max })
data-query-too-deep = الاستعلام متداخل بعمق زائد
data-query-rewrite = تعذّر تجهيز الاستعلام للمحرك؛ هذا خلل في Oku Slides
data-query-unknown-function = يستدعي الاستعلام «{ $function }»، وهي غير مدعومة في استعلامات البيانات
data-query-run = فشل الاستعلام: { $reason }
data-query-input-failed = فشل مُدخله «{ $input }»
data-query-version-arg = تُكتب نسخة الجدول بالشكل VERSION => 'اسم الوسم' أو VERSION => PREVIOUS
data-query-version-cte = «{ $name }» جدول WITH في الاستعلام: لا تُقرأ في نسخة إلا بيانات العرض
data-query-missing-at-tag = «{ $data }» لم تكن موجودة عند الوسم «{ $tag }»
data-query-tag-unknown = لا يوجد وسم باسم «{ $tag }»
data-query-tag-ambiguous = عدة أوسمة تحمل الاسم «{ $tag }»: أعد تسمية أحدها
data-query-tag-unreadable = نسخة الوسم «{ $tag }» غير موجودة في هذه النسخة من العرض
data-query-no-previous = لا يشير PREVIOUS إلى أي وسم: ضع وسمًا على نسخة من العرض ثم عدّله
data-query-nested-version = «{ $data }» تقرأ جدولًا في نسخة: لا يمكن قراءتها بدورها عند وسم
data-query-base-missing = صفوف «{ $data }» عند الوسم «{ $tag }» غير موجودة في هذه النسخة من العرض
data-query-cycle-at-tag = «{ $data }» تقرأ نفسها مجددًا عبر استعلاماتها عند الوسم «{ $tag }»
data-query-invalid-at-tag = استعلام «{ $data }» عند الوسم «{ $tag }» غير صالح: { $reason }
data-query-ambiguous-at-tag = عدة بيانات تحمل الاسم «{ $name }» عند الوسم «{ $tag }»، فلا يُعرف أيها يُقرأ هناك
data-query-too-large = { $what ->
    [rows] تجاوزت نتيجة الاستعلام حدّ الصفوف (الحد: { $max })؛ ولا تُقتطع أبدًا
    [columns] تجاوزت نتيجة الاستعلام حدّ الأعمدة (الحد: { $max })؛ ولا تُقتطع أبدًا
   *[text] تجاوزت خلية نصية في نتيجة الاستعلام حدّها بالبايت (الحد: { $max })؛ ولا تُقتطع النتيجة أبدًا
}
data-query-column-type = لعمود النتيجة «{ $column }» نوع لا تستطيع البيانات حفظه: حوّله إلى نص أو رقم أو عدد صحيح أو قيمة منطقية أو تاريخ
data-query-duplicate-column = يحمل عمودان من النتيجة الاسم «{ $column }»: أعد تسمية أحدهما باستخدام AS
data-query-float-operand = لا يمكن تطبيق «{ $function }» على «{ $operand }» لأنه يحوي أعدادًا عشرية: حوّله أولًا إلى عدد صحيح
data-query-timeout = تجاوز الاستعلام حدّه الزمني بالثواني (الحد: { $seconds }) فأُوقف
