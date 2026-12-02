# অ্যাপের ইন্টারফেস (React)। ui/src/i18n.ts «messages» অনুরোধের মাধ্যমে এটি লোড করে।
ui-loading = লোড হচ্ছে…

## ডকুমেন্ট

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · লেআউট প্যাক
   *[other] { $name } · উইজেট প্যাক
}
ui-title-rename = প্রেজেন্টেশনের নাম বদলান
ui-title-field = প্রেজেন্টেশনের শিরোনাম
ui-status-unsaved = অসংরক্ষিত পরিবর্তন
ui-status-saved = সংরক্ষিত
ui-status-never-saved = এখনও সংরক্ষিত হয়নি
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count }টি লেআউট
       *[other] { $count }টি লেআউট
    }
   *[other] { $count ->
        [one] { $count }টি উইজেট
       *[other] { $count }টি উইজেট
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count }টি স্লাইড
   *[other] { $count }টি স্লাইড
} · { $status }
ui-warnings-count = { $count ->
    [one] { $count }টি সতর্কতা
   *[other] { $count }টি সতর্কতা
}
ui-warnings-more = { $count ->
    [one] আরও { $count }টি সতর্কতা
   *[other] আরও { $count }টি সতর্কতা
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = উপস্থাপনা: { $text }
ui-confirm-quit-pack = পরিবর্তিত প্যাক সংরক্ষণ না করেই বেরিয়ে যাবেন?
ui-confirm-quit-theme = পরিবর্তিত থিম সংরক্ষণ না করেই বেরিয়ে যাবেন?
ui-confirm-quit-read-only-theme = { $theme } এখানে সংরক্ষণ করা যাবে না। এই ট্যাবটি বন্ধ করে এর পরিবর্তনগুলো হারাবেন?
ui-confirm-update-opener = “{ $deck }”-কে প্যাক “{ $pack }”-এর এই সংস্করণে হালনাগাদ করবেন?
ui-confirm-update-opener-copy = “{ $deck }”-কে কপি “{ $pack }”-এ বদলাবেন?
ui-confirm-update-opener-theme = “{ $deck }”-কে থিম “{ $pack }”-এর এই সংস্করণে হালনাগাদ করবেন?
ui-close-writes-pending = এই ট্যাবটি এখনও সংরক্ষণ করছে: একটু পরে আবার বন্ধ করুন।
ui-confirm-close-writes-pending = এই ট্যাবটি এখনও সংরক্ষণ করছে। তবুও বন্ধ করে যা সংরক্ষিত হয়নি তা হারাবেন?
ui-confirm-close-writes-pending-linked = এই ট্যাবটি এখনও সংরক্ষণ করছে, আর এই প্যাক ট্যাবগুলো সংরক্ষণ ছাড়াই এর সঙ্গে বন্ধ হবে: { $tabs }। তবুও এগুলো বন্ধ করে যা সংরক্ষিত হয়নি তা হারাবেন?
ui-confirm-close-tab-writes-pending = “{ $tab }” ট্যাবটি এখনও সংরক্ষণ করছে। তবুও বন্ধ করে যা সংরক্ষিত হয়নি তা হারাবেন?
ui-confirm-quit-read-only-pack = { $pack } এখানে সংরক্ষণ করা যাবে না। এই ট্যাবটি বন্ধ করে এর পরিবর্তনগুলো হারাবেন? সেগুলো রাখতে, এজেন্টকে এটি নতুন প্যাক হিসেবে সংরক্ষণ করতে বলুন।
ui-confirm-discard-ok = সংরক্ষণ না করে বন্ধ করুন
ui-confirm-update-ok = হালনাগাদ করুন
ui-confirm-update-later = এখন নয়

## বিজ্ঞপ্তি

ui-toast-copied = অনুলিপি সংরক্ষিত
ui-toast-field-gone = আপনি যে ঘরটি সম্পাদনা করছিলেন সেটি আর নেই: আপনার লেখা হারিয়ে গেছে।
ui-toast-edit-replaced = আপনি সম্পাদনা করার সময় এই লেখাটি বদলে গেছে: আপনার সংস্করণ সেটির জায়গা নিয়েছে। পূর্বাবস্থায় ফেরান অন্যটি ফিরিয়ে আনে।

## টুলবার

ui-toolbar-undo = পূর্বাবস্থায় ফেরান
ui-toolbar-undo-label = পূর্বাবস্থায় ফেরান: { $label }
ui-toolbar-redo = আবার করুন
ui-toolbar-redo-label = আবার করুন: { $label }
ui-divider-pile = স্লাইড স্তূপের প্রস্থ
ui-divider-notes = এজেন্ট থ্রেডের প্রস্থ
ui-toolbar-theme = থিম
ui-toolbar-finish = সম্পন্ন
ui-pack-deck-only = শুধু এই উপস্থাপনায় সংরক্ষিত
ui-toolbar-open = খুলুন
ui-menu = মেনু
ui-menu-new-widget-pack = নতুন উইজেট প্যাক
ui-menu-new-layout-pack = নতুন লেআউট প্যাক
ui-menu-new-theme = নতুন থিম
ui-toolbar-add-label = স্লাইডে যোগ করুন
ui-side-packs = উপস্থাপনার প্যাক
ui-side-packs-update = উপস্থাপনার প্যাক — আপডেট উপলব্ধ
ui-side-panel = পার্শ্ব প্যানেল
ui-side-fold = পার্শ্ব প্যানেল সংকুচিত করুন
ui-side-unfold = পার্শ্ব প্যানেল প্রসারিত করুন
ui-toolbar-history = ইতিহাস দেখান
ui-toolbar-thumbs-show = থাম্বনেইল দেখান
ui-toolbar-thumbs-hide = থাম্বনেইল লুকান
ui-toolbar-remove-slide = স্লাইড মুছুন
ui-toolbar-remove-hint = স্লাইড { $n } · ⌘Z দিয়ে পূর্বাবস্থায় ফেরান

## পূর্বাবস্থার লেবেল

ui-undo-add-widget = “{ $name }” যোগ করুন
ui-undo-new-slide = নতুন স্লাইড: { $name }
ui-undo-move-slide = স্লাইড সরান
ui-undo-remove-slide = স্লাইড মুছুন
ui-undo-remove = মুছুন
ui-undo-paste = পেস্ট
ui-undo-place-on-grid = গ্রিডে বসান
ui-undo-move-on-grid = গ্রিডে সরান
ui-undo-resize-on-grid = গ্রিডে আকার বদলান
ui-undo-change-anchor = অ্যাঙ্করিং বদলান
ui-undo-move = সরান
ui-undo-resize = আকার বদলান
ui-undo-edit-slide = স্লাইড সম্পাদনা করুন
ui-undo-rename-pack = প্যাকের নাম বদলান
ui-undo-rename-deck = প্রেজেন্টেশনের নাম বদলান

## স্লাইডের তালিকা

ui-pile-slides = স্লাইড
ui-pile-layouts = লেআউট
ui-pile-add-slide = নতুন স্লাইড
ui-pile-drag-hint = সরাতে টেনে আনুন · ⌥↑ ⌥↓
ui-slide-alt = স্লাইড { $n }

## মঞ্চ

ui-stage-rendering = রেন্ডার হচ্ছে…
ui-stage-elements = স্লাইডের উপাদান
ui-stage-fields = স্লাইডের ঘর
ui-stage-edit-text = টেক্সট সম্পাদনা করুন
ui-stage-hint-plain = পরেরটিতে যেতে Enter বা Tab · বাতিল করতে Esc
ui-stage-hint-rich = পরেরটিতে যেতে Tab · নিশ্চিত করতে ⌘ Enter · বুলেটের জন্য “- ” · শিরোনামের জন্য “# ” · ⌘B বোল্ড, ⌘I ইটালিক, ⌘K লিঙ্ক
ui-field = { $kind ->
    [title] শিরোনাম
    [subtitle] উপশিরোনাম
    [kicker] কিকার
    [text] টেক্সট
    [body] মূল অংশ
    [author] লেখক
    [date] তারিখ
    [organization] প্রতিষ্ঠান
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] টেক্সট
    [card] কার্ড
    [image] ছবি
    [shape] আকৃতি
    [chart] চার্ট
    [table] টেবিল
    [stack] স্ট্যাক
   *[other] { $kind }
}
ui-grid-cell = কলাম { $cols } · সারি { $rows }
ui-ghost-zone = অঞ্চল

## স্লাইড নোট

ui-notes = স্লাইড টুল
ui-stepper-less = { $label }: একটি কম
ui-stepper-more = { $label }: একটি বেশি
ui-list-item = আইটেম
ui-list-add = { $item } যোগ করুন
ui-list-remove = { $item } সরান
ui-list-move = { $item } সরিয়ে নিন
ui-list-full = তালিকা পূর্ণ ({ $max })
ui-list-data-header = তালিকার ডেটা
ui-list-data-shared = { $count }টি ভিউ দ্বারা শেয়ার করা
ui-list-data-bind = ডেটা
ui-list-data-read-only = কোয়েরি থেকে: শুধু পড়ার জন্য
ui-list-cell-refused = এই মানটি এই ফিল্ডে খাপ খায় না, তাই স্লাইড এখানে কিছু দেখায় না। ঠিক করতে এটি সম্পাদনা করুন।
ui-list-cell-refused-query = এই মানটি এই ফিল্ডে খাপ খায় না, তাই স্লাইড এখানে কিছু দেখায় না। এটি কোয়েরি ঠিক করে।
ui-list-cell-refused-unread = এই মানটি এই ফিল্ডে খাপ খায় না এবং এখানে দেখানোর জন্য খুব লম্বা।
ui-list-cell-refused-empty = (প্রত্যাখ্যাত মান)
ui-list-cell-refused-asset = এই ফাইলটি এই ফিল্ডে খাপ খায় না, তাই স্লাইড এখানে কিছু দেখায় না।
ui-list-cells-refused-more = { $count ->
    [one] আরও { $count }টি সেল খাপ খায় না
   *[other] আরও { $count }টি সেল খাপ খায় না
}
ui-undo-list-move = { $item } সরিয়ে নিন
ui-agent-color-other = অন্য রং
ui-agent-thread = এজেন্ট
ui-agent-new-conversation = নতুন কথোপকথন
ui-agent-undo-turn = এই পালাটি পূর্বাবস্থায় ফেরান
ui-agent-detach = এজেন্টকে আলাদা উইন্ডোতে খুলুন
ui-agent-attach = এজেন্টকে মূল উইন্ডোতে ফিরিয়ে আনুন
ui-agent-window-empty = এই ট্যাবের জন্য কোনো এজেন্ট নেই
ui-agent-kept-in-draft = লেখার জায়গা নেই: লেখাটি খসড়ায় রাখা হয়েছে
ui-agent-panel-missing = এজেন্ট প্রস্তুত নয়: লেখাটি খসড়ায় রাখা হয়েছে
ui-agent-md-table = স্ক্রোলযোগ্য সারণি
ui-draft = খসড়া
ui-draft-send = এজেন্টকে পাঠান
ui-draft-send-title = এজেন্টকে পাঠান (⌘↩)
ui-draft-discard = বাতিল
ui-pasted-image = { $type } { $size }
ui-draft-attachments = সংযুক্তি
ui-draft-remove-image = এই ছবিটি সরান
ui-attachment-remove = { $name } সরান
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } খালি।
ui-attach-too-large = { $name } { NUMBER($mb) } MB সীমা ছাড়িয়ে গেছে।
ui-attach-too-many-images = খসড়ায় ইতিমধ্যে সর্বোচ্চ সংখ্যক ছবি আছে ({ $max })।
ui-attach-too-many-documents = খসড়ায় ইতিমধ্যে সর্বোচ্চ সংখ্যক নথি আছে ({ $max })।
ui-attach-not-ready = সংযুক্তি এখনও প্রস্তুত নয়: একটু পরে আবার চেষ্টা করুন।
ui-attach-too-many-files = একসাথে অনেক বেশি ফাইল: সীমা { $max }।
ui-image-drop-insecure = এই পৃষ্ঠা ছবি রাখতে পারে না: এটি অ্যাপে বা কোনো স্থানীয় ঠিকানা থেকে খুলুন।
ui-image-drop-too-large = এই ছবিগুলো একসাথে { NUMBER($mb) } MB সীমা ছাড়িয়ে গেছে।
ui-image-drop-no-room = এই স্লাইডে ছবির জন্য জায়গা নেই।
ui-image-drop-not-image = স্লাইডে শুধু PNG, JPEG, GIF ও WebP ছবি ফেলা যায়।
ui-image-drop-shrunk = { $count }টি ছবি আকারের সীমায় আঁটাতে ছোট করা হয়েছে।
ui-image-drop-animated = { $name } অ্যানিমেটেড এবং { NUMBER($mb) } MB সীমা ছাড়িয়ে গেছে: ছোট করলে শুধু এর প্রথম ফ্রেমটি থাকবে।
ui-image-drop-unreadable = { $name } ছবি হিসেবে পড়া যাচ্ছে না।
ui-attach-files = ফাইল সংযুক্ত করুন
ui-draft-send-needs-text = বলুন এটি দিয়ে কী করতে হবে
ui-agent-state-idle = এজেন্ট
ui-agent-state-starting = এজেন্ট চালু হচ্ছে…
ui-agent-state-working = এজেন্ট কাজ করছে…
ui-agent-dock = চলমান
ui-agent-jump = ↓ বর্তমান পালা
ui-agent-tool-input = আর্গুমেন্ট
ui-agent-tool-output = ফলাফল
ui-agent-sheet = এজেন্টের প্রশ্ন
ui-agent-sheet-keys = 1–4 বেছে নিন · Enter নিশ্চিত · E সম্পাদনা · Esc বাতিল
ui-agent-variants = বিকল্পগুলো
ui-agent-drawer-keys = ক্লিক বা 1–4 · Esc বন্ধ করে
ui-agent-confirm = এজেন্টের নিশ্চিতকরণ

## ডিক্টেশন

ui-dictation = ডিক্টেশন
ui-dictation-start = বলে লিখুন
ui-dictation-start-title = বলে লিখুন (⌘D)
ui-dictation-type = এজেন্টকে লিখুন
ui-dictation-type-title = এজেন্টকে লিখুন (⌘K)
ui-dictation-agent-stop = এজেন্ট থামান (⌘⇧D বা Esc)
ui-dictation-agent-working = এজেন্ট কাজ করছে…
ui-dictation-agent-working-hint = ⌘⇧D বা Esc থামায়
ui-dictation-finish = ডিক্টেশন শেষ করুন
ui-dictation-finish-title = শেষ করুন (⌘D)
ui-dictation-finish-send-title = শেষ করে পাঠান (⌘D)
ui-dictation-cancel = বাতিল
ui-dictation-preparing = ডিক্টেশন প্রস্তুত হচ্ছে…
ui-dictation-heard-nothing = কিছু শোনা যায়নি: মাইক্রোফোনের একটু কাছে এসে বলুন
ui-dictation-to-cursor = কার্সরের জায়গায়
ui-dictation-to-draft = খসড়ায়
ui-dictation-downloading = { $name } মডেল ডাউনলোড হচ্ছে
ui-dictation-download-progress = { $percent }% · { $total }-এর মধ্যে { $received } · শুধু একবার
ui-dictation-listening = শোনা হচ্ছে · { $time }
ui-dictation-transcribing = শেষ বাক্যটি লেখা হচ্ছে…
ui-dictation-stop-in = { $duration } পরে থামবে
ui-dictation-speak = বলুন, টেক্সট এখানে দেখা যাবে…
ui-dictation-auto-stop = { $duration } নীরবতার পরে থামে
ui-dictation-to-download = { $size } ডাউনলোড করতে হবে
ui-dictation-settings = সেটিংস
ui-dictation-language-auto = স্বয়ংক্রিয় শনাক্তকরণ
ui-dictation-model-unavailable = ভাষা সমর্থিত নয়
ui-dictation-api-key-missing = { $var } সেট করা নেই
ui-hands-free-on = হ্যান্ডস-ফ্রি শোনা চালু আছে
ui-hands-free-pause = হ্যান্ডস-ফ্রি শোনা থামান বা আবার শুরু করুন (⌘D)
ui-hands-free-paused = হ্যান্ডস-ফ্রি শোনা থামানো আছে
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } সে.
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## টেমপ্লেট নির্বাচক

ui-picker-new-slide = নতুন স্লাইড
ui-picker-set-mine = { $name } · আমার
ui-picker-set-received = { $name } · প্রাপ্ত
ui-picker-keys = ব্রাউজ করতে ← → · যোগ করতে Enter · বন্ধ করতে Esc
ui-picker-close = বন্ধ করুন
ui-picker-list = লেআউট
ui-widget-picker-filter = নাম, লেবেল বা বিবরণ দিয়ে ফিল্টার করুন
ui-widget-picker-empty = “{ $query }”-এর সঙ্গে কোনো উইজেট মেলে না।
ui-widget-picker-list = উইজেট
ui-widget-picker-keys = দেখতে তীরচিহ্ন · যোগ করতে Enter · বন্ধ করতে Esc

## চার্ট

ui-chart-panel = চার্ট
ui-chart-kinds = চার্টের ধরন
ui-chart-kind = { $kind ->
    [line] লাইন
    [pie] পাই
    [scatter] বিক্ষেপ
    [radar] রাডার
    [waterfall] ওয়াটারফল
   *[bar] বার
}
ui-chart-no-data = এই চার্টে কোনো ডেটা টেবিল নেই।
ui-chart-options = চার্টের বিকল্প
ui-chart-stack = স্তূপীকৃত
ui-chart-waterfall-hint = মোটের বার দেখাতে «মোট» টিক দিন।
ui-chart-waterfall-hint-colors = বারের রং তার সারির শেষে বেছে নিন।
ui-chart-colors = সিরিজের রং
ui-chart-color-of = { $name }-এর রং
ui-chart-color-auto = স্বয়ংক্রিয়
ui-chart-color-pick = রং { $n }
ui-chart-row-color-header = বারের রং
ui-chart-row-color-of = সারি { $row }-এর বারের রং
ui-chart-column-name = কলাম { $col }-এর নাম
ui-chart-remove-column = কলাম মুছুন
ui-chart-cell = সারি { $row }, কলাম { $col }
ui-chart-remove-row = সারি মুছুন
ui-chart-add-row = সারি
ui-chart-add-column = কলাম
ui-chart-series = সিরিজ { $n }

## টেবিল

ui-table-panel = টেবিল
ui-table-options = টেবিলের বিকল্প
ui-table-header-row = শিরোনাম সারি
ui-table-header-column = প্রথম কলাম শিরোনাম হিসেবে
ui-table-striped = ডোরাকাটা সারি
ui-table-alignment = কলামের বিন্যাস
ui-table-align-of = { $name }-এর বিন্যাস
ui-table-align = { $align ->
    [start] শুরু
    [center] মাঝ
    [end] শেষ
   *[auto] স্বয়ংক্রিয়
}
ui-table-column = কলাম { $n }
ui-table-no-data = এই টেবিলে কোনো ডেটা নেই।
ui-show-as = এভাবে দেখান
ui-show-as-table = টেবিল হিসেবে দেখান
ui-show-as-chart = চার্ট হিসেবে দেখান

## ফাইল

ui-file-open-prompt = যে ফাইল খুলবেন তার পাথ (.oku-slides.pdf, .json বা .pptx)
ui-file-filter-presentations = উপস্থাপনা
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = এই হিসেবে সংরক্ষণ করুন (পূর্ণ পাথ)

## ট্যাব

ui-tabs = খোলা উপস্থাপনা
ui-tab-new = নতুন ট্যাব
ui-tab-close = ট্যাব বন্ধ করুন
ui-tab-unsaved = অসংরক্ষিত পরিবর্তন
ui-tab-kind-pack = { $title }, প্যাক{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, থিম{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = থিম
ui-preview-theme = প্রিভিউ থিম
ui-preview-label = প্রিভিউ:
ui-preview-span = প্রিভিউয়ের ঘর
ui-preview-span-full = পূর্ণ প্রস্থ
ui-preview-span-half = অর্ধেক
ui-preview-span-third = এক-তৃতীয়াংশ
ui-tab-move-new-window = নতুন উইন্ডোতে সরান
ui-tab-move-to = উইন্ডো { $n }-এ সরান
ui-tab-close-others = অন্য ট্যাবগুলি বন্ধ করুন
ui-close-cancel = বাতিল
ui-disk-replaced-question = ডিস্কে { $file } অন্য একটি উপস্থাপনা দিয়ে প্রতিস্থাপিত হয়েছে।
ui-disk-replaced-overwrite = ওভাররাইট করুন
ui-disk-replaced-save-as = এভাবে সংরক্ষণ করুন…
ui-same-deck-question = { $file } হলো “{ $title }” ট্যাবে খোলা উপস্থাপনার একটি সংস্করণ।
ui-same-deck-merge = ওই ট্যাবে একত্র করুন
ui-same-deck-apart = আলাদাভাবে খুলুন
ui-history = ইতিহাস
ui-history-version = { $date }-এর সংস্করণ
ui-history-restore = পুনরুদ্ধার করুন
ui-history-close = ইতিহাস বন্ধ করুন
ui-history-anonymous = বেনামী
ui-history-slider = উপস্থাপনার সংস্করণ
ui-history-removed-since = তারপর থেকে মুছে ফেলা হয়েছে
ui-history-changed-since = তারপর থেকে পরিবর্তিত
ui-history-added-since = তারপর থেকে যোগ করা স্লাইড: { $count }
ui-help = সহায়িকা
ui-help-caption = স্লাইড { $index } / { $count } · শুধু পড়ার জন্য
ui-slide-previous = আগের স্লাইড
ui-slide-next = পরের স্লাইড
ui-present = উপস্থাপনা
ui-present-slide = স্লাইড { $index } / { $count }
ui-present-screen = পূর্ণ স্ক্রিনে উপস্থাপন করুন
ui-help-close = সহায়িকা বন্ধ করুন
ui-help-search = সহায়িকায় খুঁজুন
ui-help-search-placeholder = খুঁজুন…
ui-help-search-empty = কোনো ফল নেই
ui-help-search-count = { $count }টি ফল
ui-widgets-common = সাধারণ
ui-widgets-new = নতুন উইজেট
ui-widgets-name = উইজেটের নাম (ছোট হাতের অক্ষর, অঙ্ক ও হাইফেন)
ui-layouts-name = লেআউটের নাম (ছোট হাতের অক্ষর, অঙ্ক ও হাইফেন)
ui-widgets-name-taken = এই নামটি ইতিমধ্যে নেওয়া হয়েছে
ui-widgets-name-letter = নামটি একটি অক্ষর দিয়ে শুরু হতে হবে
ui-widgets-empty = এই প্যাকে এখনও কোনো উইজেট নেই।
ui-layouts-new = নতুন লেআউট
ui-layouts-empty = এই প্যাকে এখনও কোনো লেআউট নেই।
ui-confirm-delete-ok = মুছুন
ui-widgets-preview = উইজেটের প্রিভিউ
ui-widgets-no-preview = প্রিভিউ নেই
ui-widgets-field-bound = উপস্থাপনার সঙ্গে যুক্ত: এখানে শুধু পড়া যায়
ui-widgets-source = সোর্স কোড
ui-widgets-settings-tab = সেটিংস
ui-widgets-unsaved = সংরক্ষিত হয়নি
ui-widgets-in-error = ত্রুটিযুক্ত উইজেট
ui-widgets-none-in-error = কোনো উইজেটে ত্রুটি নেই
ui-widgets-open = উইজেট { $name } খুলুন
ui-widgets-delete-named = { $name } মুছুন
ui-widgets-confirm-delete = উইজেট “{ $name }” মুছবেন?
ui-layouts-confirm-delete = লেআউট “{ $name }” মুছবেন?
ui-pile-menu = { $name }-এর জন্য কাজ
ui-pile-menu-rename = নাম বদলান
ui-pile-menu-delete = মুছুন
ui-pile-menu-duplicate = ডুপ্লিকেট করুন
ui-pack-pile-hint = সরাতে টেনে আনুন · ⌥↑ ⌥↓ · নাম বদলাতে ডাবল-ক্লিক করুন বা F2 চাপুন
ui-theme-name = থিমের নাম
ui-theme-unsaved = থিমের পরিবর্তন সংরক্ষিত হয়নি
ui-widgets-removed-by-agent = এজেন্ট উইজেট { $name } মুছে ফেলেছে।
ui-layouts-removed-by-agent = এজেন্ট লেআউট { $name } মুছে ফেলেছে।

## আমদানি করুন

ui-import-title = PowerPoint উপস্থাপনা আমদানি করুন
ui-import-mode = আমদানির ধরন
ui-import-hifi = হুবহু অনুলিপি
ui-import-hifi-note = এই উপস্থাপনার জন্য তৈরি থিম ও লেআউট দিয়ে মূলের চেহারা বজায় রাখে।
ui-import-retrofit = আমার লেআউট ব্যবহার করুন
ui-import-retrofit-note = লাইব্রেরির লেআউট প্যাক ও একটি থিম দিয়ে স্লাইডগুলো নতুন করে গড়ে।
ui-import-layout-packs = লেআউট প্যাক
ui-import-theme-default = ডিফল্ট থিম
ui-import-no-packs = লাইব্রেরিতে কোনো লেআউট প্যাক নেই।
ui-import-tune = এজেন্টের সাহায্যে সূক্ষ্মভাবে ঠিক করুন
ui-import-tune-note = এজেন্ট প্রতিটি স্লাইড মূলের সঙ্গে মিলিয়ে পার্থক্যগুলো ঠিক করে।
ui-import-tune-note-retrofit = এজেন্ট প্রতিটি স্লাইড মূলের সঙ্গে মিলিয়ে দেখে এবং আপনার লেআউট যে আকারগুলো দেখাতে পারে না তার জন্য উইজেট বানায়।
ui-import-tune-unavailable = ব্যবহারযোগ্য কোনো এজেন্ট নেই: { $reason }
ui-import-submit = আমদানি করুন
ui-import-busy = আমদানি হচ্ছে…
ui-import-dismiss-waiting = অপেক্ষমাণ ফাইলগুলো বাদ দিন ({ $count })
ui-update-available = Oku Slides { $version } এখন উপলব্ধ।
ui-update-install = ইনস্টল করে পুনরায় চালু করুন
ui-update-see-release = রিলিজ দেখুন
ui-update-later = পরে
ui-update-notice-close = বন্ধ করুন
ui-update-installing = আপডেট ডাউনলোড হচ্ছে… { $percent }%
ui-update-downloading = আপডেট ডাউনলোড হচ্ছে…
ui-update-up-to-date = Oku Slides সর্বশেষ সংস্করণে আছে।
ui-update-check = আপডেট খুঁজুন…
ui-about = Oku Slides সম্পর্কে
ui-about-version = সংস্করণ { $version }
ui-about-changelog = নতুন কী আছে
ui-about-breaking = অসামঞ্জস্যপূর্ণ
ui-about-close = বন্ধ করুন

ui-shortcut-theme = থিম, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = এজেন্টের জন্য নির্দেশিকা
ui-guides-edit = কীভাবে সম্পাদনা করবেন
ui-guides-use = কীভাবে ব্যবহার করবেন
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = অন্তর্নির্মিত
ui-guides-origin-local = আপনার
ui-guides-origin-received = প্রাপ্ত
ui-guides-approve = এই নির্দেশিকা অনুমোদন করুন
ui-guides-awaiting = আপনি অনুমোদন না করা পর্যন্ত এজেন্টকে পাঠানো হয় না।
ui-guides-awaiting-mixed = অনুমোদন করতে এই গাইডগুলিতে আপনার সম্পাদনা পূর্বাবস্থায় ফেরান, অথবা এখনও অপেক্ষমাণ গাইডটি নতুন করে লিখুন বা খালি করুন।
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = এই উপস্থাপনা প্যাক বা থিম নিয়ে এসেছে
ui-received-intro = প্রতিটিতে কী আছে দেখে নিন। আপনি নিশ্চিত না করা পর্যন্ত কিছুই আপনার লাইব্রেরিতে যাবে না, কোনো নির্দেশিকাও এজেন্টের কাছে যাবে না।
ui-received-offline = প্যাক ও থিম আপনার ফাইল বা নেটওয়ার্ক পড়তে পারে না।
ui-received-add = আমার লাইব্রেরিতে যোগ করুন
ui-received-approve = নির্দেশিকা অনুমোদন করুন
ui-received-dismiss = ঠিক আছে
ui-received-later = পরে
ui-received-install = আপনার লাইব্রেরিতে যোগ হবে
ui-received-kind-widgets = উইজেট
ui-received-kind-layouts = লেআউট
ui-received-kind-theme = থিম
ui-received-relation-new-pack = নতুন প্যাক
ui-received-relation-new-version = নতুন সংস্করণ
ui-received-relation-held = ইতিমধ্যে আপনার লাইব্রেরিতে আছে
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = নেমস্পেস: { $namespace }
ui-received-items = বিষয়বস্তু: { $names }
ui-received-more = { $names } এবং আরও { $count }টি
ui-received-requires = প্রয়োজন: { $names }
ui-received-tokens = টোকেন: { $names }
ui-received-fonts = ফন্ট: { $names }
ui-received-profiles = { $count }টি লেআউট প্রোফাইল
ui-received-code = Typst কোড: { NUMBER($kb) } KB
ui-trace-gone = এই উপাদানটি আর নেই
ui-inspector = ইন্সপেক্টর
ui-inspector-data = ডেটা
ui-inspector-no-theme = কোনো থিম নেই
ui-inspector-offer = এজেন্টের প্রস্তাব
ui-data-pane = ডেটা
ui-data-pane-close = ডেটা বন্ধ করুন
ui-data-pane-resize = ডেটার আকার বদলান
ui-data-pane-maximize = ডেটা বড় করুন
ui-data-pane-restore = ডেটা ছোট করুন
ui-data-shared-by = { $count }টি ভিউ দ্বারা শেয়ার করা
ui-data-tab = ডেটা
ui-data-add = ডেটা যোগ করুন
ui-data-rename = নাম পরিবর্তন
ui-data-remove = সরান
ui-data-column-type = কলামের ধরন
ui-data-type-text = টেক্সট
ui-data-type-number = সংখ্যা
ui-data-type-integer = পূর্ণসংখ্যা
ui-data-type-bool = হ্যাঁ/না
ui-data-type-date = তারিখ
ui-data-views = { $count }টি ভিউ
ui-data-unused = ব্যবহৃত নয়
ui-data-size = কলাম: { $columns } · সারি: { $rows }
ui-data-page = { $total }টির মধ্যে সারি { $first }–{ $last }
ui-data-previous = আগের সারি
ui-data-next = পরের সারি
ui-data-open = ডেটা খুলুন
ui-data-add-query = কোয়েরি যোগ করুন
ui-data-kind-manual = হাতে লেখা
ui-data-kind-query = কোয়েরি
ui-data-state-pending = গণনা চলছে…
ui-data-state-ready = প্রস্তুত
ui-data-state-failed = ব্যর্থ
ui-data-query-sql = SQL কোয়েরি
ui-data-query-apply = প্রয়োগ করুন
ui-data-query-inputs = পড়ে:
ui-data-query-edit = কোয়েরি সম্পাদনা করুন
ui-data-tags-title = ট্যাগ
ui-data-tags-add = এই সংস্করণ ট্যাগ করুন
ui-data-tags-name = ট্যাগের নাম
ui-data-tags-remove = “{ $name }” ট্যাগ সরান
ui-data-tags-previous = PREVIOUS এটি পড়ে
ui-data-tags-unreadable = ইতিহাস এখানে নেই
ui-themes = থিম
ui-offer-open = খুলুন: { $title }
ui-offer-settings = প্রস্তাবিত সেটিংস: { $title }
ui-knowledge-awaiting = { $count ->
    [one] এই উপস্থাপনায় { $count }টি জ্ঞান ফাইল আছে যা আপনি অনুমোদন করেননি
   *[other] এই উপস্থাপনায় { $count }টি জ্ঞান ফাইল আছে যা আপনি অনুমোদন করেননি
  }: এজেন্ট সেগুলো পড়তে পারে না।
ui-knowledge-review = পর্যালোচনা…
ui-knowledge-over-limit = জ্ঞানভান্ডার তার সীমা ছাড়িয়ে গেছে ({ $limits })। শুধু ফাইল মুছলেই এটি আবার সীমার নিচে আসে: এজেন্টকে কিছু ফাইল মুছতে বলুন।
ui-knowledge-limit-too-many-files = অনেক বেশি ফাইল
ui-knowledge-limit-file-too-large = একটি ফাইল খুব বড়
ui-knowledge-limit-total-too-large = মোট আকার খুব বড়
ui-knowledge-dialog-title = প্রাপ্ত জ্ঞান
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = দেখান
ui-knowledge-hide = লুকান
ui-knowledge-hidden-chars = { $count ->
    [one] { $count }টি লুকানো অক্ষর ⟨U+…⟩ হিসেবে দেখানো হয়েছে।
   *[other] { $count }টি লুকানো অক্ষর ⟨U+…⟩ হিসেবে দেখানো হয়েছে।
  }
ui-knowledge-approve = অনুমোদন করুন
ui-knowledge-too-large = এই ফাইলটি অনুমোদনের জন্য খুব বড়: এটি মুছে ফেলুন।
ui-knowledge-more = { $count ->
    [one] আরও { $count }টি ফাইল তালিকায় নেই।
   *[other] আরও { $count }টি ফাইল তালিকায় নেই।
  }
ui-knowledge-close = বন্ধ করুন
ui-knowledge-link-broken = এই ফাইলটি জ্ঞানভান্ডারে নেই।
ui-knowledge-tree-label = জ্ঞান ফাইল
ui-knowledge-empty = এই উপস্থাপনায় এখনও কোনো জ্ঞান নেই।
ui-knowledge-awaiting-badge = অনুমোদনের অপেক্ষায়
ui-knowledge-file-gone = { $path } জ্ঞানভান্ডার থেকে সরানো হয়েছে।
ui-knowledge-trace-gone = এই ফাইলটি আর জ্ঞানভান্ডারে নেই
ui-knowledge-truncated = এই ফাইলের বাকি অংশ ({ NUMBER($kb) } KB) দেখানো হয়নি।
ui-knowledge-in-history = ইতিহাস দেখার সময় জ্ঞানভান্ডার পাওয়া যায় না।
ui-knowledge-header-invalid = এই ফাইলের frontmatter পড়া যাচ্ছে না: এর মূল লেখা দেখানো হচ্ছে।
ui-markdown-failed = এই লেখাটি দেখানো যায়নি।
ui-markdown-link-blocked = এই লিংকটি এখান থেকে খোলা যায় না।
ui-knowledge-close-file = ফাইল বন্ধ করুন
ui-knowledge-open-files = খোলা ফাইল
ui-knowledge-header-type = ধরন
ui-knowledge-header-status = অবস্থা
ui-knowledge-header-tags = ট্যাগ
ui-knowledge-header-generated = তৈরি
ui-knowledge-header-verified = যাচাইকৃত
ui-knowledge-header-stale = পুরোনো
ui-knowledge-header-sources = উৎস
ui-knowledge-tab-title = { $name } — জ্ঞান
ui-data-canvas-tab-title = { $name } — ডেটা
ui-knowledge-open = জ্ঞানভান্ডার
ui-knowledge-open-failed = জ্ঞানভান্ডার দেখানো যায়নি।
ui-tab-open-data-canvas = ডেটা ক্যানভাস
ui-data-canvas-in-history = ডেকটি তার ইতিহাস দেখাচ্ছে: ইতিহাস বন্ধ হলে ডেটা ক্যানভাস ফিরে আসবে।
ui-data-canvas-graph-failed = ডেটা গ্রাফ পড়া যায়নি।
ui-data-canvas-reveal-failed = স্লাইডটি দেখানো যায়নি।
ui-data-canvas-previous = আগের সংস্করণ
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = ডেটা গ্রাফ
ui-data-canvas-aria-node = একটি নোড নির্বাচন করতে Enter বা Space চাপুন।
ui-data-canvas-aria-edge = একটি লিংক নির্বাচন করতে Enter বা Space চাপুন।
ui-data-canvas-controls = ক্যানভাস নিয়ন্ত্রণ
ui-data-canvas-zoom-in = জুম ইন
ui-data-canvas-zoom-out = জুম আউট
ui-data-canvas-fit = দৃশ্যে মানিয়ে নিন
ui-data-canvas-minimap = সংক্ষিপ্ত মানচিত্র
ui-data-canvas-derive = নতুন উদ্ভূত ডেটা
ui-data-canvas-derive-more = এছাড়াও নির্বাচিত: { $count }
ui-data-canvas-expand = সবসময় গ্রিড দেখান
ui-data-canvas-columns = কলাম
ui-data-picker-title = কোন ডেটা?
ui-data-picker-keys = ব্রাউজ করতে ↑ ↓ · বেছে নিতে Enter · বাতিল করতে Esc
ui-data-picker-list = ডেকের ডেটা
ui-data-picker-new = নতুন ডেটা
ui-data-picker-failed = ডেকের ডেটা পড়া যায়নি।
ui-data-picker-old-chart = এই উপস্থাপনার Base প্যাকটি ডেটার চেয়ে পুরোনো: এই চার্টের ডেটা বেছে নিতে উপস্থাপনার প্যাক থেকে এটি হালনাগাদ করুন।
