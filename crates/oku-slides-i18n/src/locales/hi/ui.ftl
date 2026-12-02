# ऐप का इंटरफ़ेस (React)। ui/src/i18n.ts इसे «messages» अनुरोध के ज़रिए लोड करता है।
ui-loading = लोड हो रहा है…

## दस्तावेज़

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · लेआउट पैक
   *[other] { $name } · विजेट पैक
}
ui-title-rename = प्रेज़ेंटेशन का नाम बदलें
ui-title-field = प्रेज़ेंटेशन का शीर्षक
ui-status-unsaved = बिना सहेजे बदलाव
ui-status-saved = सहेजा गया
ui-status-never-saved = अभी सहेजा नहीं गया
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count } लेआउट
       *[other] { $count } लेआउट
    }
   *[other] { $count ->
        [one] { $count } विजेट
       *[other] { $count } विजेट
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count } स्लाइड
   *[other] { $count } स्लाइड
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count } चेतावनी
   *[other] { $count } चेतावनियाँ
}
ui-warnings-more = { $count ->
    [one] { $count } और चेतावनी
   *[other] { $count } और चेतावनियाँ
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = प्रस्तुति: { $text }
ui-confirm-quit-pack = बदला गया पैक सहेजे बिना बाहर निकलें?
ui-confirm-quit-theme = बदली गई थीम सहेजे बिना बाहर निकलें?
ui-confirm-quit-read-only-theme = { $theme } को यहाँ सहेजा नहीं जा सकता। यह टैब बंद करें और इसके बदलाव खो दें?
ui-confirm-update-opener = “{ $deck }” को पैक “{ $pack }” के इस संस्करण पर अपडेट करें?
ui-confirm-update-opener-copy = “{ $deck }” को प्रति “{ $pack }” पर बदलें?
ui-confirm-update-opener-theme = “{ $deck }” को थीम “{ $pack }” के इस संस्करण पर अपडेट करें?
ui-close-writes-pending = यह टैब अभी भी सहेज रहा है: इसे थोड़ी देर में फिर से बंद करें।
ui-confirm-close-writes-pending = यह टैब अभी भी सहेज रहा है। फिर भी इसे बंद करें और जो सहेजा नहीं गया है उसे खो दें?
ui-confirm-close-writes-pending-linked = यह टैब अभी भी सहेज रहा है, और ये पैक टैब बिना सहेजे इसके साथ बंद होंगे: { $tabs }। फिर भी इन्हें बंद करें और जो सहेजा नहीं गया है उसे खो दें?
ui-confirm-close-tab-writes-pending = “{ $tab }” टैब अभी भी सहेज रहा है। फिर भी इसे बंद करें और जो सहेजा नहीं गया है उसे खो दें?
ui-confirm-quit-read-only-pack = { $pack } को यहाँ सहेजा नहीं जा सकता। यह टैब बंद करें और इसके बदलाव खो दें? उन्हें रखने के लिए, एजेंट से इसे नए पैक के रूप में सहेजने को कहें।
ui-confirm-discard-ok = सहेजे बिना बंद करें
ui-confirm-update-ok = अपडेट करें
ui-confirm-update-later = अभी नहीं

## सूचनाएँ

ui-toast-copied = प्रति सहेजी गई
ui-toast-field-gone = आप जिस फ़ील्ड को संपादित कर रहे थे वह अब मौजूद नहीं है: आपका लिखा खो गया।
ui-toast-edit-replaced = आपके संपादन के दौरान यह टेक्स्ट बदल गया: आपके संस्करण ने उसकी जगह ले ली। पूर्ववत करें दूसरा संस्करण वापस लाता है।

## टूलबार

ui-toolbar-undo = पूर्ववत करें
ui-toolbar-undo-label = पूर्ववत करें: { $label }
ui-toolbar-redo = फिर से करें
ui-toolbar-redo-label = फिर से करें: { $label }
ui-divider-pile = स्लाइड ढेर की चौड़ाई
ui-divider-notes = एजेंट थ्रेड की चौड़ाई
ui-toolbar-theme = थीम
ui-toolbar-finish = हो गया
ui-pack-deck-only = केवल इसी प्रस्तुति में सहेजा गया
ui-toolbar-open = खोलें
ui-menu = मेनू
ui-menu-new-widget-pack = नया विजेट पैक
ui-menu-new-layout-pack = नया लेआउट पैक
ui-menu-new-theme = नया थीम
ui-toolbar-add-label = स्लाइड में जोड़ें
ui-side-packs = प्रस्तुति के पैक
ui-side-packs-update = प्रस्तुति के पैक — अपडेट उपलब्ध हैं
ui-side-panel = साइड पैनल
ui-side-fold = साइड पैनल समेटें
ui-side-unfold = साइड पैनल फैलाएँ
ui-toolbar-history = इतिहास दिखाएँ
ui-toolbar-thumbs-show = थंबनेल दिखाएँ
ui-toolbar-thumbs-hide = थंबनेल छिपाएँ
ui-toolbar-remove-slide = स्लाइड हटाएँ
ui-toolbar-remove-hint = स्लाइड { $n } · ⌘Z से पूर्ववत करें

## पूर्ववत लेबल

ui-undo-add-widget = “{ $name }” जोड़ें
ui-undo-new-slide = नई स्लाइड: { $name }
ui-undo-move-slide = स्लाइड खिसकाएँ
ui-undo-remove-slide = स्लाइड हटाएँ
ui-undo-remove = हटाएँ
ui-undo-paste = चिपकाएँ
ui-undo-place-on-grid = ग्रिड पर रखें
ui-undo-move-on-grid = ग्रिड पर खिसकाएँ
ui-undo-resize-on-grid = ग्रिड पर आकार बदलें
ui-undo-change-anchor = एंकरिंग बदलें
ui-undo-move = खिसकाएँ
ui-undo-resize = आकार बदलें
ui-undo-edit-slide = स्लाइड संपादित करें
ui-undo-rename-pack = पैक का नाम बदलें
ui-undo-rename-deck = प्रेज़ेंटेशन का नाम बदलें

## स्लाइड सूची

ui-pile-slides = स्लाइड
ui-pile-layouts = लेआउट
ui-pile-add-slide = नई स्लाइड
ui-pile-drag-hint = खिसकाने के लिए खींचें · ⌥↑ ⌥↓
ui-slide-alt = स्लाइड { $n }

## स्टेज

ui-stage-rendering = रेंडर हो रहा है…
ui-stage-elements = स्लाइड के एलिमेंट
ui-stage-fields = स्लाइड के फ़ील्ड
ui-stage-edit-text = टेक्स्ट संपादित करें
ui-stage-hint-plain = अगले पर जाने के लिए Enter या Tab · रद्द करने के लिए Esc
ui-stage-hint-rich = अगले पर जाने के लिए Tab · पुष्टि के लिए ⌘ Enter · बुलेट के लिए “- ” · शीर्षक के लिए “# ” · ⌘B बोल्ड, ⌘I इटैलिक, ⌘K लिंक
ui-field = { $kind ->
    [title] शीर्षक
    [subtitle] उपशीर्षक
    [kicker] किकर
    [text] टेक्स्ट
    [body] मुख्य भाग
    [author] लेखक
    [date] तारीख
    [organization] संगठन
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] टेक्स्ट
    [card] कार्ड
    [image] इमेज
    [shape] आकृति
    [chart] चार्ट
    [table] तालिका
    [stack] स्टैक
   *[other] { $kind }
}
ui-grid-cell = कॉलम { $cols } · पंक्ति { $rows }
ui-ghost-zone = क्षेत्र

## स्लाइड नोट्स

ui-notes = स्लाइड टूल
ui-stepper-less = { $label }: एक कम
ui-stepper-more = { $label }: एक और
ui-list-item = आइटम
ui-list-add = { $item } जोड़ें
ui-list-remove = { $item } हटाएँ
ui-list-move = { $item } खिसकाएँ
ui-list-full = सूची भरी हुई है ({ $max })
ui-list-data-header = सूची का डेटा
ui-list-data-shared = { $count ->
    [one] { $count } दृश्य द्वारा साझा
   *[other] { $count } दृश्यों द्वारा साझा
}
ui-list-data-bind = डेटा
ui-list-data-read-only = क्वेरी से: केवल पढ़ने के लिए
ui-list-cell-refused = यह मान इस फ़ील्ड में फ़िट नहीं होता, इसलिए स्लाइड यहाँ कुछ नहीं दिखाती। ठीक करने के लिए इसे संपादित करें।
ui-list-cell-refused-query = यह मान इस फ़ील्ड में फ़िट नहीं होता, इसलिए स्लाइड यहाँ कुछ नहीं दिखाती। इसे क्वेरी तय करती है।
ui-list-cell-refused-unread = यह मान इस फ़ील्ड में फ़िट नहीं होता और यहाँ दिखाने के लिए बहुत लंबा है।
ui-list-cell-refused-empty = (अस्वीकृत मान)
ui-list-cell-refused-asset = यह फ़ाइल इस फ़ील्ड में फ़िट नहीं होती, इसलिए स्लाइड यहाँ कुछ नहीं दिखाती।
ui-list-cells-refused-more = { $count ->
    [one] { $count } और सेल फ़िट नहीं होता
   *[other] { $count } और सेल फ़िट नहीं होते
}
ui-undo-list-move = { $item } खिसकाएँ
ui-agent-color-other = अन्य रंग
ui-agent-thread = एजेंट
ui-agent-new-conversation = नई बातचीत
ui-agent-undo-turn = इस बारी को पूर्ववत करें
ui-agent-detach = एजेंट को अलग विंडो में खोलें
ui-agent-attach = एजेंट को मुख्य विंडो में वापस लाएँ
ui-agent-window-empty = इस टैब के लिए कोई एजेंट नहीं है
ui-agent-kept-in-draft = लिखने की जगह नहीं: पाठ ड्राफ़्ट में रखा गया
ui-agent-panel-missing = एजेंट तैयार नहीं है: पाठ ड्राफ़्ट में रखा गया
ui-agent-md-table = स्क्रॉल करने योग्य तालिका
ui-draft = मसौदा
ui-draft-send = एजेंट को भेजें
ui-draft-send-title = एजेंट को भेजें (⌘↩)
ui-draft-discard = हटाएँ
ui-pasted-image = { $type } { $size }
ui-draft-attachments = संलग्नक
ui-draft-remove-image = इस छवि को हटाएँ
ui-attachment-remove = { $name } हटाएँ
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } खाली है।
ui-attach-too-large = { $name } { NUMBER($mb) } MB की सीमा से बड़ा है।
ui-attach-too-many-images = ड्राफ़्ट में पहले से अधिकतम छवियाँ हैं ({ $max })।
ui-attach-too-many-documents = ड्राफ़्ट में पहले से अधिकतम दस्तावेज़ हैं ({ $max })।
ui-attach-not-ready = संलग्नक अभी तैयार नहीं हैं: थोड़ी देर में फिर से कोशिश करें।
ui-attach-too-many-files = एक साथ बहुत अधिक फ़ाइलें: सीमा { $max } है।
ui-image-drop-insecure = यह पेज छवियाँ नहीं रख सकता: इसे ऐप में या किसी स्थानीय पते से खोलें।
ui-image-drop-too-large = ये छवियाँ मिलकर { NUMBER($mb) } MB की सीमा से बड़ी हैं।
ui-image-drop-no-room = इस स्लाइड पर छवि के लिए जगह नहीं है।
ui-image-drop-not-image = स्लाइड पर केवल PNG, JPEG, GIF और WebP छवियाँ छोड़ी जा सकती हैं।
ui-image-drop-shrunk = { $count ->
    [one] { $count } छवि आकार सीमा में लाने के लिए छोटी की गई।
   *[other] { $count } छवियाँ आकार सीमा में लाने के लिए छोटी की गईं।
}
ui-image-drop-animated = { $name } एनिमेटेड है और { NUMBER($mb) } MB की सीमा से बड़ी है: छोटा करने पर केवल इसका पहला फ़्रेम बचेगा।
ui-image-drop-unreadable = { $name } को छवि के रूप में पढ़ा नहीं जा सकता।
ui-attach-files = फ़ाइलें संलग्न करें
ui-draft-send-needs-text = बताइए कि इसका क्या करना है
ui-agent-state-idle = एजेंट
ui-agent-state-starting = एजेंट शुरू हो रहा है…
ui-agent-state-working = एजेंट काम कर रहा है…
ui-agent-dock = जारी है
ui-agent-jump = ↓ मौजूदा बारी
ui-agent-tool-input = तर्क
ui-agent-tool-output = परिणाम
ui-agent-sheet = एजेंट का प्रश्न
ui-agent-sheet-keys = 1–4 चुनें · Enter पुष्टि · E संपादित करें · Esc रद्द करें
ui-agent-variants = विकल्प
ui-agent-drawer-keys = क्लिक या 1–4 · Esc बंद करता है
ui-agent-confirm = एजेंट की पुष्टि

## डिक्टेशन

ui-dictation = डिक्टेशन
ui-dictation-start = बोलकर लिखें
ui-dictation-start-title = बोलकर लिखें (⌘D)
ui-dictation-type = एजेंट को लिखें
ui-dictation-type-title = एजेंट को लिखें (⌘K)
ui-dictation-agent-stop = एजेंट रोकें (⌘⇧D या Esc)
ui-dictation-agent-working = एजेंट काम कर रहा है…
ui-dictation-agent-working-hint = ⌘⇧D या Esc उसे रोकता है
ui-dictation-finish = डिक्टेशन समाप्त करें
ui-dictation-finish-title = समाप्त करें (⌘D)
ui-dictation-finish-send-title = समाप्त करें और भेजें (⌘D)
ui-dictation-cancel = रद्द करें
ui-dictation-preparing = डिक्टेशन तैयार हो रहा है…
ui-dictation-heard-nothing = कुछ सुनाई नहीं दिया: माइक्रोफ़ोन के थोड़ा पास बोलें
ui-dictation-to-cursor = कर्सर पर
ui-dictation-to-draft = मसौदे में
ui-dictation-downloading = { $name } मॉडल डाउनलोड हो रहा है
ui-dictation-download-progress = { $percent }% · { $total } में से { $received } · सिर्फ़ एक बार
ui-dictation-listening = सुन रहा है · { $time }
ui-dictation-transcribing = आख़िरी वाक्य लिखा जा रहा है…
ui-dictation-stop-in = { $duration } में रुकेगा
ui-dictation-speak = बोलिए, टेक्स्ट यहाँ दिखेगा…
ui-dictation-auto-stop = { $duration } की चुप्पी के बाद रुकता है
ui-dictation-to-download = { $size } डाउनलोड करना है
ui-dictation-settings = सेटिंग
ui-dictation-language-auto = स्वचालित पहचान
ui-dictation-model-unavailable = भाषा समर्थित नहीं है
ui-dictation-api-key-missing = { $var } सेट नहीं है
ui-hands-free-on = हैंड्स-फ़्री सुनना चालू है
ui-hands-free-pause = हैंड्स-फ़्री सुनना रोकें या फिर से शुरू करें (⌘D)
ui-hands-free-paused = हैंड्स-फ़्री सुनना रुका हुआ है
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } सेकंड
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## टेम्पलेट चयनकर्ता

ui-picker-new-slide = नई स्लाइड
ui-picker-set-mine = { $name } · मेरे
ui-picker-set-received = { $name } · प्राप्त
ui-picker-keys = ब्राउज़ करने के लिए ← → · जोड़ने के लिए Enter · बंद करने के लिए Esc
ui-picker-close = बंद करें
ui-picker-list = लेआउट
ui-widget-picker-filter = नाम, लेबल या विवरण से फ़िल्टर करें
ui-widget-picker-empty = “{ $query }” से कोई विजेट मेल नहीं खाता।
ui-widget-picker-list = विजेट
ui-widget-picker-keys = देखने के लिए तीर · जोड़ने के लिए Enter · बंद करने के लिए Esc

## चार्ट

ui-chart-panel = चार्ट
ui-chart-kinds = चार्ट का प्रकार
ui-chart-kind = { $kind ->
    [line] लाइनें
    [pie] पाई
    [scatter] बिंदु
    [radar] रडार
    [waterfall] वॉटरफ़ॉल
   *[bar] बार
}
ui-chart-no-data = इस चार्ट में कोई डेटा तालिका नहीं है।
ui-chart-options = चार्ट विकल्प
ui-chart-stack = स्टैक्ड
ui-chart-waterfall-hint = कुल बार के लिए «कुल» पर टिक करें।
ui-chart-waterfall-hint-colors = बार का रंग उसकी पंक्ति के अंत में चुनें।
ui-chart-colors = श्रृंखलाओं के रंग
ui-chart-color-of = { $name } का रंग
ui-chart-color-auto = स्वचालित
ui-chart-color-pick = रंग { $n }
ui-chart-row-color-header = बार का रंग
ui-chart-row-color-of = पंक्ति { $row } के बार का रंग
ui-chart-column-name = कॉलम { $col } का नाम
ui-chart-remove-column = कॉलम हटाएँ
ui-chart-cell = पंक्ति { $row }, कॉलम { $col }
ui-chart-remove-row = पंक्ति हटाएँ
ui-chart-add-row = पंक्ति
ui-chart-add-column = कॉलम
ui-chart-series = सीरीज़ { $n }

## तालिका

ui-table-panel = तालिका
ui-table-options = तालिका के विकल्प
ui-table-header-row = शीर्ष पंक्ति
ui-table-header-column = पहला स्तंभ शीर्षक के रूप में
ui-table-striped = धारीदार पंक्तियाँ
ui-table-alignment = स्तंभों का संरेखण
ui-table-align-of = { $name } का संरेखण
ui-table-align = { $align ->
    [start] आरंभ
    [center] केंद्र
    [end] अंत
   *[auto] स्वचालित
}
ui-table-column = स्तंभ { $n }
ui-table-no-data = इस तालिका में कोई डेटा नहीं है।
ui-show-as = इस रूप में दिखाएँ
ui-show-as-table = तालिका के रूप में दिखाएँ
ui-show-as-chart = चार्ट के रूप में दिखाएँ

## फ़ाइलें

ui-file-open-prompt = खोलने के लिए फ़ाइल का पाथ (.oku-slides.pdf, .json या .pptx)
ui-file-filter-presentations = प्रस्तुतियाँ
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = इस रूप में सहेजें (पूरा पाथ)

## टैब

ui-tabs = खुली प्रस्तुतियाँ
ui-tab-new = नया टैब
ui-tab-close = टैब बंद करें
ui-tab-unsaved = बिना सहेजे बदलाव
ui-tab-kind-pack = { $title }, पैक{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, थीम{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = थीम
ui-preview-theme = पूर्वावलोकन थीम
ui-preview-label = पूर्वावलोकन:
ui-preview-span = पूर्वावलोकन का स्थान
ui-preview-span-full = पूरी चौड़ाई
ui-preview-span-half = आधा
ui-preview-span-third = एक तिहाई
ui-tab-move-new-window = नई विंडो में ले जाएँ
ui-tab-move-to = विंडो { $n } में ले जाएँ
ui-tab-close-others = अन्य टैब बंद करें
ui-close-cancel = रद्द करें
ui-disk-replaced-question = डिस्क पर { $file } को किसी दूसरी प्रस्तुति से बदल दिया गया है।
ui-disk-replaced-overwrite = अधिलेखित करें
ui-disk-replaced-save-as = इस रूप में सहेजें…
ui-same-deck-question = { $file } टैब “{ $title }” में खुली प्रस्तुति का एक संस्करण है।
ui-same-deck-merge = उस टैब में मिलाएँ
ui-same-deck-apart = अलग से खोलें
ui-history = इतिहास
ui-history-version = { $date } का संस्करण
ui-history-restore = पुनर्स्थापित करें
ui-history-close = इतिहास बंद करें
ui-history-anonymous = अनाम
ui-history-slider = प्रस्तुति के संस्करण
ui-history-removed-since = तब से हटाई गई
ui-history-changed-since = तब से बदली गई
ui-history-added-since = तब से जोड़ी गई स्लाइडें: { $count }
ui-help = सहायता
ui-help-caption = स्लाइड { $index } / { $count } · केवल पढ़ने के लिए
ui-slide-previous = पिछली स्लाइड
ui-slide-next = अगली स्लाइड
ui-present = प्रस्तुति
ui-present-slide = स्लाइड { $index } / { $count }
ui-present-screen = पूर्ण स्क्रीन में प्रस्तुत करें
ui-help-close = सहायता बंद करें
ui-help-search = सहायता में खोजें
ui-help-search-placeholder = खोजें…
ui-help-search-empty = कोई परिणाम नहीं
ui-help-search-count = { $count } परिणाम
ui-widgets-common = साझा
ui-widgets-new = नया विजेट
ui-widgets-name = विजेट का नाम (छोटे अक्षर, अंक और हाइफ़न)
ui-layouts-name = लेआउट का नाम (छोटे अक्षर, अंक और हाइफ़न)
ui-widgets-name-taken = यह नाम पहले से लिया गया है
ui-widgets-name-letter = नाम किसी अक्षर से शुरू होना चाहिए
ui-widgets-empty = इस पैक में अभी कोई विजेट नहीं है।
ui-layouts-new = नया लेआउट
ui-layouts-empty = इस पैक में अभी कोई लेआउट नहीं है।
ui-confirm-delete-ok = हटाएँ
ui-widgets-preview = विजेट पूर्वावलोकन
ui-widgets-no-preview = कोई पूर्वावलोकन नहीं
ui-widgets-field-bound = प्रस्तुति से जुड़ा: यहाँ केवल पढ़ने के लिए
ui-widgets-source = स्रोत कोड
ui-widgets-settings-tab = सेटिंग्स
ui-widgets-unsaved = सहेजा नहीं गया
ui-widgets-in-error = त्रुटि वाले विजेट
ui-widgets-none-in-error = किसी विजेट में त्रुटि नहीं है
ui-widgets-open = विजेट { $name } खोलें
ui-widgets-delete-named = { $name } हटाएँ
ui-widgets-confirm-delete = विजेट “{ $name }” हटाएँ?
ui-layouts-confirm-delete = लेआउट “{ $name }” हटाएँ?
ui-pile-menu = { $name } के लिए क्रियाएँ
ui-pile-menu-rename = नाम बदलें
ui-pile-menu-delete = हटाएँ
ui-pile-menu-duplicate = डुप्लिकेट करें
ui-pack-pile-hint = खिसकाने के लिए खींचें · ⌥↑ ⌥↓ · नाम बदलने के लिए डबल-क्लिक करें या F2 दबाएँ
ui-theme-name = थीम का नाम
ui-theme-unsaved = थीम के बदलाव सहेजे नहीं गए
ui-widgets-removed-by-agent = एजेंट ने विजेट { $name } हटा दिया।
ui-layouts-removed-by-agent = एजेंट ने लेआउट { $name } हटा दिया।

## आयात करें

ui-import-title = PowerPoint प्रस्तुति आयात करें
ui-import-mode = आयात मोड
ui-import-hifi = हूबहू प्रति
ui-import-hifi-note = इस प्रस्तुति के लिए बनी थीम और लेआउट के साथ मूल का रूप बनाए रखता है।
ui-import-retrofit = मेरे लेआउट इस्तेमाल करें
ui-import-retrofit-note = लाइब्रेरी के लेआउट पैक और एक थीम से स्लाइड फिर से बनाता है।
ui-import-layout-packs = लेआउट पैक
ui-import-theme-default = डिफ़ॉल्ट थीम
ui-import-no-packs = लाइब्रेरी में कोई लेआउट पैक नहीं है।
ui-import-tune = एजेंट के साथ बारीकी से सुधारें
ui-import-tune-note = एजेंट हर स्लाइड की मूल से तुलना करता है और अंतर ठीक करता है।
ui-import-tune-note-retrofit = एजेंट हर स्लाइड की मूल से तुलना करता है और उन आकृतियों के लिए विजेट बनाता है जिन्हें आपके लेआउट नहीं दिखा सकते।
ui-import-tune-unavailable = कोई उपयोग योग्य एजेंट नहीं: { $reason }
ui-import-submit = आयात करें
ui-import-busy = आयात हो रहा है…
ui-import-dismiss-waiting = प्रतीक्षारत फ़ाइलें छोड़ें ({ $count })
ui-update-available = Oku Slides { $version } उपलब्ध है।
ui-update-install = इंस्टॉल करें और पुनः आरंभ करें
ui-update-see-release = रिलीज़ देखें
ui-update-later = बाद में
ui-update-notice-close = बंद करें
ui-update-installing = अपडेट डाउनलोड हो रहा है… { $percent }%
ui-update-downloading = अपडेट डाउनलोड हो रहा है…
ui-update-up-to-date = Oku Slides अप-टू-डेट है।
ui-update-check = अपडेट खोजें…
ui-about = Oku Slides के बारे में
ui-about-version = संस्करण { $version }
ui-about-changelog = नया क्या है
ui-about-breaking = असंगत
ui-about-close = बंद करें

ui-shortcut-theme = थीम, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = एजेंट के लिए गाइड
ui-guides-edit = संपादन कैसे करें
ui-guides-use = उपयोग कैसे करें
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = अंतर्निहित
ui-guides-origin-local = आपका
ui-guides-origin-received = प्राप्त
ui-guides-approve = इस गाइड को मंज़ूर करें
ui-guides-awaiting = आपके मंज़ूर करने तक एजेंट को नहीं भेजी जाती।
ui-guides-awaiting-mixed = मंज़ूर करने के लिए इन गाइडों में अपने बदलाव पूर्ववत करें, या अभी भी प्रतीक्षारत गाइड को फिर से लिखें या खाली करें।
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = यह प्रस्तुति पैक या थीम लाती है
ui-received-intro = देखें कि हर एक में क्या है। आपकी पुष्टि से पहले न कुछ आपकी लाइब्रेरी में जाएगा, न कोई गाइड एजेंट तक पहुँचेगी।
ui-received-offline = पैक और थीम आपकी फ़ाइलें या नेटवर्क नहीं पढ़ सकते।
ui-received-add = मेरी लाइब्रेरी में जोड़ें
ui-received-approve = गाइड मंज़ूर करें
ui-received-dismiss = ठीक है
ui-received-later = बाद में
ui-received-install = आपकी लाइब्रेरी में जोड़ा जाएगा
ui-received-kind-widgets = विजेट
ui-received-kind-layouts = लेआउट
ui-received-kind-theme = थीम
ui-received-relation-new-pack = नया पैक
ui-received-relation-new-version = नया संस्करण
ui-received-relation-held = पहले से आपकी लाइब्रेरी में
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = नेमस्पेस: { $namespace }
ui-received-items = सामग्री: { $names }
ui-received-more = { $names } और { $count } अन्य
ui-received-requires = आवश्यक: { $names }
ui-received-tokens = टोकन: { $names }
ui-received-fonts = फ़ॉन्ट: { $names }
ui-received-profiles = { $count } लेआउट प्रोफ़ाइल
ui-received-code = Typst कोड: { NUMBER($kb) } KB
ui-trace-gone = यह तत्व अब मौजूद नहीं है
ui-inspector = इंस्पेक्टर
ui-inspector-data = डेटा
ui-inspector-no-theme = कोई थीम नहीं
ui-inspector-offer = एजेंट द्वारा प्रस्तावित
ui-data-pane = डेटा
ui-data-pane-close = डेटा बंद करें
ui-data-pane-resize = डेटा का आकार बदलें
ui-data-pane-maximize = डेटा बड़ा करें
ui-data-pane-restore = डेटा छोटा करें
ui-data-shared-by = { $count ->
    [one] { $count } दृश्य द्वारा साझा
   *[other] { $count } दृश्यों द्वारा साझा
}
ui-data-tab = डेटा
ui-data-add = डेटा जोड़ें
ui-data-rename = नाम बदलें
ui-data-remove = हटाएँ
ui-data-column-type = कॉलम का प्रकार
ui-data-type-text = टेक्स्ट
ui-data-type-number = संख्या
ui-data-type-integer = पूर्णांक
ui-data-type-bool = हाँ/नहीं
ui-data-type-date = तारीख
ui-data-views = { $count } व्यू
ui-data-unused = अप्रयुक्त
ui-data-size = कॉलम: { $columns } · पंक्तियाँ: { $rows }
ui-data-page = { $total } में से पंक्तियाँ { $first }–{ $last }
ui-data-previous = पिछली पंक्तियाँ
ui-data-next = अगली पंक्तियाँ
ui-data-open = डेटा खोलें
ui-data-add-query = क्वेरी जोड़ें
ui-data-kind-manual = हाथ से दर्ज
ui-data-kind-query = क्वेरी
ui-data-state-pending = गणना हो रही है…
ui-data-state-ready = तैयार
ui-data-state-failed = विफल
ui-data-query-sql = SQL क्वेरी
ui-data-query-apply = लागू करें
ui-data-query-inputs = पढ़ता है:
ui-data-query-edit = क्वेरी संपादित करें
ui-data-tags-title = टैग
ui-data-tags-add = इस संस्करण को टैग करें
ui-data-tags-name = टैग का नाम
ui-data-tags-remove = “{ $name }” टैग हटाएँ
ui-data-tags-previous = PREVIOUS इसे पढ़ता है
ui-data-tags-unreadable = इतिहास यहाँ नहीं है
ui-themes = थीम
ui-offer-open = खोलें: { $title }
ui-offer-settings = प्रस्तावित सेटिंग्स: { $title }
ui-knowledge-awaiting = { $count ->
    [one] इस प्रस्तुति में { $count } ज्ञान फ़ाइल है जिसे आपने स्वीकृत नहीं किया है
   *[other] इस प्रस्तुति में { $count } ज्ञान फ़ाइलें हैं जिन्हें आपने स्वीकृत नहीं किया है
  }: एजेंट उन्हें पढ़ नहीं सकता।
ui-knowledge-review = समीक्षा करें…
ui-knowledge-over-limit = ज्ञान आधार अपनी सीमाओं से आगे है ({ $limits })। केवल फ़ाइलें हटाने से ही यह फिर सीमा के भीतर आता है: एजेंट से कुछ फ़ाइलें हटाने को कहें।
ui-knowledge-limit-too-many-files = बहुत अधिक फ़ाइलें
ui-knowledge-limit-file-too-large = एक बहुत बड़ी फ़ाइल
ui-knowledge-limit-total-too-large = कुल आकार बहुत बड़ा
ui-knowledge-dialog-title = प्राप्त ज्ञान
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = दिखाएँ
ui-knowledge-hide = छिपाएँ
ui-knowledge-hidden-chars = { $count ->
    [one] { $count } छिपा हुआ वर्ण ⟨U+…⟩ के रूप में दिखाया गया है।
   *[other] { $count } छिपे हुए वर्ण ⟨U+…⟩ के रूप में दिखाए गए हैं।
  }
ui-knowledge-approve = स्वीकृत करें
ui-knowledge-too-large = यह फ़ाइल स्वीकृति के लिए बहुत बड़ी है: इसे हटाएँ।
ui-knowledge-more = { $count ->
    [one] { $count } और फ़ाइल सूची में नहीं है।
   *[other] { $count } और फ़ाइलें सूची में नहीं हैं।
  }
ui-knowledge-close = बंद करें
ui-knowledge-link-broken = यह फ़ाइल ज्ञानकोष में नहीं है।
ui-knowledge-tree-label = ज्ञान फ़ाइलें
ui-knowledge-empty = इस प्रस्तुति में अभी कोई ज्ञान नहीं है।
ui-knowledge-awaiting-badge = स्वीकृति की प्रतीक्षा में
ui-knowledge-file-gone = { $path } को ज्ञानकोष से हटा दिया गया।
ui-knowledge-trace-gone = यह फ़ाइल अब ज्ञानकोष में नहीं है
ui-knowledge-truncated = इस फ़ाइल का शेष भाग ({ NUMBER($kb) } KB) नहीं दिखाया गया है।
ui-knowledge-in-history = इतिहास देखते समय ज्ञानकोष उपलब्ध नहीं है।
ui-knowledge-header-invalid = इस फ़ाइल का frontmatter पढ़ा नहीं जा सकता: इसका मूल पाठ दिखाया गया है।
ui-markdown-failed = यह पाठ दिखाया नहीं जा सका।
ui-markdown-link-blocked = यह लिंक यहाँ से नहीं खोला जा सकता।
ui-knowledge-close-file = फ़ाइल बंद करें
ui-knowledge-open-files = खुली फ़ाइलें
ui-knowledge-header-type = प्रकार
ui-knowledge-header-status = स्थिति
ui-knowledge-header-tags = टैग
ui-knowledge-header-generated = जनरेट किया गया
ui-knowledge-header-verified = सत्यापित
ui-knowledge-header-stale = पुराना
ui-knowledge-header-sources = स्रोत
ui-knowledge-tab-title = { $name } — ज्ञान
ui-data-canvas-tab-title = { $name } — डेटा
ui-knowledge-open = ज्ञानकोष
ui-knowledge-open-failed = ज्ञान आधार दिखाया नहीं जा सका।
ui-tab-open-data-canvas = डेटा कैनवस
ui-data-canvas-in-history = डेक अपना इतिहास दिखा रहा है: इतिहास बंद होने पर डेटा कैनवस लौट आएगा।
ui-data-canvas-graph-failed = डेटा ग्राफ़ पढ़ा नहीं जा सका।
ui-data-canvas-reveal-failed = स्लाइड दिखाई नहीं जा सकी।
ui-data-canvas-previous = पिछला संस्करण
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = डेटा ग्राफ़
ui-data-canvas-aria-node = नोड चुनने के लिए Enter या Space दबाएँ।
ui-data-canvas-aria-edge = लिंक चुनने के लिए Enter या Space दबाएँ।
ui-data-canvas-controls = कैनवास नियंत्रण
ui-data-canvas-zoom-in = ज़ूम इन
ui-data-canvas-zoom-out = ज़ूम आउट
ui-data-canvas-fit = दृश्य में फ़िट करें
ui-data-canvas-minimap = अवलोकन मानचित्र
ui-data-canvas-derive = नया व्युत्पन्न डेटा
ui-data-canvas-derive-more = यह भी चुना गया: { $count }
ui-data-canvas-expand = ग्रिड हमेशा दिखाएँ
ui-data-canvas-columns = कॉलम
ui-data-picker-title = कौन-सा डेटा?
ui-data-picker-keys = ब्राउज़ करने के लिए ↑ ↓ · चुनने के लिए Enter · रद्द करने के लिए Esc
ui-data-picker-list = डेक का डेटा
ui-data-picker-new = नया डेटा
ui-data-picker-failed = डेक का डेटा पढ़ा नहीं जा सका।
ui-data-picker-old-chart = इस प्रस्तुति का Base पैक डेटा से पुराना है: इस चार्ट का डेटा चुनने के लिए इसे प्रस्तुति के पैक में अपडेट करें।
