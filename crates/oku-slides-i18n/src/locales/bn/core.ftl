op-slide-not-found = স্লাইড পাওয়া যায়নি: { $subject }
op-element-not-found = উপাদান পাওয়া যায়নি: { $subject }
op-duplicate-id = শনাক্তকারী ইতিমধ্যে ব্যবহৃত: { $subject }
op-index-out-of-range = অবস্থান সীমার বাইরে
op-invalid-value = { $subject }-এর জন্য অবৈধ মান
op-invalid-value-because = { $subject }-এর জন্য অবৈধ মান: { $reason }
op-value-no-value = প্যারামিটারের কোনো মান নেই
op-value-grid-tracks = গ্রিডে 1 থেকে 24টি কলাম ও সারি থাকে
op-value-bad-item-id = আইটেমের আইডি হলো “/” ছাড়া একটি অ-খালি টেক্সট
op-value-missing-item-id = প্রতিটি আইটেমের একটি আইডি দরকার
op-value-too-deep = উপাদানগুলো খুব গভীরে নেস্ট করা
op-value-empty-path = পথ খালি
op-value-not-text = টেক্সট বা null প্রত্যাশিত
op-value-empty-frame = প্রস্থ ও উচ্চতা 0-এর চেয়ে বড় হতে হবে
op-value-blocks-off-grid = ফ্লো স্লটগুলো স্লাইড সাজায় এবং গ্রিড সেগুলো লুকিয়ে ফেলে; আগে প্রতিটি উপাদান একটি খালি স্লটে সরান
op-value-outside-grid = ঘরটি গ্রিডের বাইরে
op-value-not-tokens = অবজেক্ট বা null প্রত্যাশিত
op-value-not-a-slot = এই প্যারামিটারটি স্লট নয়
op-value-out-of-bounds = সংখ্যাটি অনুমোদিত সীমার বাইরে
op-value-unreadable = মানটি প্রত্যাশিত গঠনে নেই
op-value-valign = top, middle অথবা bottom প্রত্যাশিত
op-value-weight = 100 থেকে 900 পর্যন্ত একটি পূর্ণসংখ্যা প্রত্যাশিত
op-value-path = পথটি M, L, C, Q ও Z কমান্ড ও তাদের সংখ্যা দিয়ে গঠিত, শুরু হয় M দিয়ে
knowledge-path-empty = পথটি খালি
knowledge-path-not-absolute = পথ অবশ্যই / দিয়ে শুরু হতে হবে
knowledge-path-bad-segment = কোনো অংশ খালি, বিন্দুতে শেষ হয়, বা a-z, 0-9, বিন্দু, আন্ডারস্কোর ও হাইফেন ছাড়া অন্য অক্ষর ব্যবহার করে
knowledge-path-dot-segment = কোনো অংশ বিন্দু দিয়ে শুরু হতে পারবে না
knowledge-path-reserved = কোনো অংশ সিস্টেমের সংরক্ষিত নাম
knowledge-path-too-deep = পথে অংশ অনেক বেশি
knowledge-path-too-long = পথটি অনেক দীর্ঘ
knowledge-path-not-markdown = ফাইলের নাম অবশ্যই .md দিয়ে শেষ হতে হবে
knowledge-frontmatter-missing = ফাইলটি --- দিয়ে ঘেরা একটি হেডার ব্লক দিয়ে শুরু হতে হবে
knowledge-frontmatter-unterminated = হেডার ব্লকে শেষের --- নেই
knowledge-frontmatter-too-large = হেডার ব্লক খুব বড়
knowledge-frontmatter-not-yaml = হেডারটি বৈধ YAML নয়
knowledge-frontmatter-not-mapping = হেডার অবশ্যই টেক্সট কী সহ একটি ম্যাপিং হতে হবে
knowledge-frontmatter-duplicate-key = হেডারে "{ $key }" কী দুইবার এসেছে
knowledge-frontmatter-alias = হেডারে YAML অ্যাঙ্কর বা অ্যালিয়াস ব্যবহার করা যাবে না
knowledge-frontmatter-tag = হেডারে YAML ট্যাগ ব্যবহার করা যাবে না
knowledge-frontmatter-too-deep = হেডার খুব গভীরভাবে নেস্ট করা
knowledge-frontmatter-after-document-end = হেডারে ... নথি-সমাপ্তির পরে লেখা আছে
knowledge-frontmatter-flow-mapping = হেডার একটি ব্লক ম্যাপিং হতে হবে, প্রতি লাইনে একটি কী, `...` সমাপ্তি ছাড়া
knowledge-frontmatter-type-missing = হেডারে ফাঁকা নয় এমন একটি type লাগবে
knowledge-frontmatter-bad-timestamp = হেডারের "{ $key }" মান সময়ক্ষেত্রের অফসেট সহ একটি RFC 3339 তারিখ-সময় হতে হবে
knowledge-frontmatter-not-allowed = এই ফাইলের হেডারে "{ $key }" কী অনুমোদিত নয়
knowledge-reason-not-found = এই পাথে কোনো ফাইল নেই
knowledge-reason-exists = এই পাথে আগে থেকেই একটি ফাইল আছে
knowledge-reason-id-missing = নতুন ফাইলের জন্য একটি আইডি লাগবে
knowledge-reason-id-invalid = ফাইলের আইডি হলো ছোট হাতের ৩২টি হেক্সাডেসিমাল অঙ্ক
knowledge-reason-id-taken = অন্য একটি ফাইল ইতিমধ্যে এই আইডি ব্যবহার করছে
knowledge-reason-id-mismatch = এই পাথের ফাইলের আইডি অন্য
knowledge-reason-edit-empty-old = যে লেখা বদলানো হবে তা খালি হতে পারবে না
knowledge-reason-edit-no-match = যে লেখা বদলানো হবে তা ফাইলে নেই
knowledge-reason-edit-ambiguous = যে লেখা বদলানো হবে তা ফাইলে একাধিকবার আছে
knowledge-reason-too-many-files = বান্ডেলে অনেক বেশি ফাইল আছে
knowledge-reason-file-too-large = ফাইলটি অনেক বড়
knowledge-reason-total-too-large = বান্ডেলটি অনেক বড়
knowledge-reason-over-limit = জ্ঞানভান্ডার তার সীমা ছাড়িয়ে গেছে: শুধু ফাইল মুছলেই এটি আবার সীমার নিচে আসে
knowledge-no-text-layer = এই PDF-এ কোনো টেক্সট স্তর নেই (এটি স্ক্যান): টেক্সটসহ এক্সপোর্ট করুন বা এর টেক্সট পেস্ট করুন
knowledge-legacy-format = এই পুরোনো Office ফরম্যাট পড়া যায় না: এটি .pptx, .docx বা .xlsx হিসেবে সংরক্ষণ করুন
knowledge-document-encrypted = এই নথিটি পাসওয়ার্ড দিয়ে সুরক্ষিত: একটি অসুরক্ষিত কপি সংরক্ষণ করুন
knowledge-unsupported-document = এই ধরনের নথি আমদানি করা যায় না: PDF, DOCX, PPTX, XLSX, ODS, Markdown বা টেক্সট
knowledge-document-damaged = এই নথিটি ক্ষতিগ্রস্ত এবং পড়া যায় না
knowledge-document-type-mismatch = এই ফাইলের বিষয়বস্তু এর নামের সঙ্গে মেলে না
knowledge-document-too-large = এই নথিটি আমদানির জন্য অনেক বড়
op-knowledge = জ্ঞান ফাইল { $path }: { $reason }
op-unknown-widget = অজানা উইজেট: { $subject }
op-unknown-namespace = এই ডেকে { $pack } প্যাক নেই।
op-pack-required = { $pack } প্যাকটি { $by }-এর প্রয়োজন; আগে সেটি সরান।
op-pack-in-use = { $pack } প্যাকটি এখনও { $count }টি আইটেমে ব্যবহৃত হচ্ছে।
op-pack-requirement-missing = { $pack } প্যাকের { $required } প্রয়োজন, যা এই ডেকে নেই।
op-base-required = প্রতিটি ডেক মূল উইজেট প্যাক রাখে।
op-pack-kind-conflict = এই ডেকে ইতিমধ্যে অন্য ধরনের (উইজেট বা লেআউট) একটি { $pack } প্যাক আছে।
op-theme-cycle = থিমগুলো একটি লুপে একে অপরকে প্রসারিত করে: { $chain }।
op-theme-closure = এই ডেকে পিন করা থিমগুলো ঠিক এর থিম ও তার প্যারেন্ট নয় ({ $namespace })।
op-unknown-param = অজানা প্যারামিটার: { $subject }
op-param-type-because = { $subject }-এর জন্য অবৈধ মান: { $reason }
op-param-shape-text = { $nullable ->
    [yes] একটি টেক্সট বা null প্রত্যাশিত
   *[no] একটি টেক্সট প্রত্যাশিত
}
op-param-shape-choice = { $nullable ->
    [yes] এর মানগুলোর একটি বা null প্রত্যাশিত
   *[no] এর মানগুলোর একটি প্রত্যাশিত
}
op-param-shape-paragraphs = { $nullable ->
    [yes] অনুচ্ছেদের তালিকা বা null প্রত্যাশিত
   *[no] অনুচ্ছেদের তালিকা প্রত্যাশিত
}
op-param-shape-elements = { $nullable ->
    [yes] উপাদানের তালিকা বা null প্রত্যাশিত
   *[no] উপাদানের তালিকা প্রত্যাশিত
}
op-param-shape-flag = { $nullable ->
    [yes] একটি বুলিয়ান বা null প্রত্যাশিত
   *[no] একটি বুলিয়ান প্রত্যাশিত
}
op-param-shape-number = { $nullable ->
    [yes] একটি সংখ্যা বা null প্রত্যাশিত
   *[no] একটি সংখ্যা প্রত্যাশিত
}
op-param-shape-bounded-number = { $nullable ->
    [yes] সীমার মধ্যে একটি সংখ্যা বা null প্রত্যাশিত
   *[no] সীমার মধ্যে একটি সংখ্যা প্রত্যাশিত
}
op-param-shape-grid = { $nullable ->
    [yes] একটি গ্রিড বা null প্রত্যাশিত
   *[no] একটি গ্রিড প্রত্যাশিত
}
op-param-shape-chart-option = { $nullable ->
    [yes] একটি চার্ট বিকল্প বা null প্রত্যাশিত
   *[no] একটি চার্ট বিকল্প প্রত্যাশিত
}
op-param-shape-table-option = { $nullable ->
    [yes] একটি টেবিল বিকল্প বা null প্রত্যাশিত
   *[no] একটি টেবিল বিকল্প প্রত্যাশিত
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] একটি চার্ট বা টেবিল বিকল্প বা null প্রত্যাশিত
   *[no] একটি চার্ট বা টেবিল বিকল্প প্রত্যাশিত
}
op-param-shape-items = { $nullable ->
    [yes] আইটেমের তালিকা বা null প্রত্যাশিত
   *[no] আইটেমের তালিকা প্রত্যাশিত
}
op-param-shape-list = { $nullable ->
    [yes] একটি তালিকা বা null প্রত্যাশিত
   *[no] একটি তালিকা প্রত্যাশিত
}
op-param-shape-add-element-only = { $nullable ->
    [yes] উপাদান add_element দিয়ে যোগ করা হয়, বা null
   *[no] উপাদান add_element দিয়ে যোগ করা হয়
}
op-param-shape-set-param-only = { $nullable ->
    [yes] মান set_param দিয়ে সেট করা হয়, বা null
   *[no] মান set_param দিয়ে সেট করা হয়
}
op-param-shape-path-option = { $nullable ->
    [yes] একটি আকৃতির পথ (d কী-সহ অবজেক্ট) অথবা null প্রত্যাশিত
   *[no] একটি আকৃতির পথ (d কী-সহ অবজেক্ট) প্রত্যাশিত
}
op-item-not-found = { $subject } নামে কোনো আইটেম নেই
op-list-full = { $subject } তালিকা পূর্ণ (সর্বোচ্চ { $max }টি আইটেম)
op-list-minimum = { $subject } তালিকায় কমপক্ষে { $min }টি আইটেম থাকতে হবে
op-list-cell-too-long = { $subject } তালিকার একটি ঘর খুব দীর্ঘ (কলাম { $column })
op-list-id-too-long = { $subject } তালিকার একটি আইটেমের আইডি খুব দীর্ঘ
op-list-too-many-items = { $subject } তালিকায় অনেক বেশি আইটেম (সর্বোচ্চ { $max }টি)
op-list-too-many-fields = { $subject } তালিকার আইটেমগুলোতে অনেক বেশি ফিল্ড আছে (সর্বোচ্চ { $max }টি)
op-list-field-name-invalid = { $subject } তালিকার একটি আইটেমের একটি ফিল্ডের নাম অবৈধ
op-slot-rejects = { $subject } এখানে গ্রহণযোগ্য নয়
op-wrong-category = { $subject } এখানে ব্যবহার করা যায় না
op-choice-out-of-range = { $subject }-এর জন্য মানটি অনুমোদিত নয়
transaction-refused = অপারেশন { $index } প্রত্যাখ্যাত: { $reason }

sources-unreadable = উৎস পড়া যাচ্ছে না
deck-inline-data = উপাদান { $element } তার ডেটা তার বিকল্পে রাখে: এই ডেক ফাইলটি বর্তমান ফরম্যাটে নেই
sources-not-sources = এটি কোনো Oku Slides উৎস আর্কাইভ নয়
sources-unsupported-version = এই উৎসগুলো Oku Slides-এর নতুন সংস্করণে লেখা হয়েছে: খুলতে অ্যাপটি আপডেট করুন
sources-bad-name = উৎসে প্রত্যাখ্যাত ফাইলের নাম
sources-missing-deck = উৎসে প্রেজেন্টেশনটি নেই
sources-too-large = এই ফাইলের উৎসগুলি খোলার জন্য খুব বড়
sources-too-deep = এই ডেকে উপাদানগুলি খুব গভীরভাবে নেস্ট করা আছে
sources-base-refused = এই ডেকের একটি ডেটা ফাইল ক্ষতিগ্রস্ত বা সংরক্ষণ করা যায়নি

issue-empty-slide-id = খালি স্লাইড শনাক্তকারী
issue-duplicate-slide-id = স্লাইড শনাক্তকারী পুনরাবৃত্ত
issue-duplicate-element-id = উপাদান শনাক্তকারী পুনরাবৃত্ত
issue-empty-element-id = খালি শনাক্তকারী
issue-cell-outside-grid = ঘর গ্রিডের বাইরে
issue-empty-frame = শূন্য আকারের ফ্রেম
issue-free-without-frame = ফ্রেম ছাড়া মুক্ত উপাদান
issue-unknown-widget = অজানা উইজেট: { $kind }
issue-wrong-category = { $kind } এখানে ব্যবহার করা যায় না
issue-unknown-param = অজানা প্যারামিটার: { $param }
issue-param-type = { $param } এর জন্য অবৈধ মান
issue-choice-out-of-range = { $param } এর জন্য অনুমোদিত নয় এমন মান
issue-slot-rejects = { $kind } এখানে গ্রহণযোগ্য নয়
issue-placed-in-flow = সাজানো তালিকায় ফ্রেমসহ রাখা উপাদান
issue-unknown-bind = { $param } একটি অজানা ডেক সেটিংয়ের সাথে যুক্ত
issue-slot-too-deep = উপাদানগুলি খুব গভীরে নেস্টেড
issue-invalid-style = অবৈধ স্টাইল মান: { $field } ({ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    })
issue-missing-asset = অ্যাসেট অনুপস্থিত: { $asset }
issue-pack-version-mismatch = পরিবর্তিত প্যাক সংস্করণ বাদ দেওয়া হয়েছে: { $version }
issue-pack-version-missing = উৎসে প্যাক সংস্করণ অনুপস্থিত: { $version }
issue-pack-pin-mismatch = এমবেড করা প্যাক { $pack } ডেক যা আশা করে তার সাথে মেলে না।
issue-pack-tokens-invalid = এমবেড করা প্যাক { $pack }-এ একটি অবৈধ কম্পোনেন্ট টোকেন আছে: { $reason }
issue-pack-kind-mismatch = এমবেড করা প্যাক { $pack } ডেক যে ধরন আশা করে (উইজেট বা লেআউট) সেই ধরনের নয়।
issue-pack-kind-conflict = নেমস্পেস { $pack } একই সঙ্গে উইজেট প্যাক ও লেআউট প্যাক হিসেবে পিন করা আছে: কেবল একটিই ব্যবহার করা যায়।
issue-pack-requirement-missing = { $pack } প্যাকের { $required } প্রয়োজন, যা এই ডেকে নেই।
issue-theme-version-mismatch = পরিবর্তিত থিম সংস্করণ বাদ দেওয়া হয়েছে: { $version }
issue-theme-version-missing = উৎসে থিম সংস্করণ অনুপস্থিত: { $version }
issue-theme-pin-mismatch = এমবেড করা থিম { $namespace } ডেক যা আশা করে তার সাথে মেলে না।
issue-theme-closure = এই ডেকে পিন করা থিমগুলো ঠিক এর থিম ও তার প্যারেন্ট নয় ({ $namespace })।
issue-usage-line-invalid = ব্যবহার লগের { $line } নম্বর লাইন পড়া যায়নি, বাদ দেওয়া হয়েছে
issue-usage-line-forged = ব্যবহারের টার্ন { $turn } ভিন্ন বিষয়বস্তু নিয়ে দুবার নথিভুক্ত হয়েছে, একটি বাদ দেওয়া হয়েছে
issue-usage-too-large = ব্যবহার লগ খুব বড়, বাদ দেওয়া হয়েছে
issue-usage-unreadable = ব্যবহার লগ পড়া যায়নি, বাদ দেওয়া হয়েছে
issue-usage-lines-dropped = { $count ->
    [one] ব্যবহার লগের আরও { $count }টি লাইন বাদ দেওয়া হয়েছে
   *[other] ব্যবহার লগের আরও { $count }টি লাইন বাদ দেওয়া হয়েছে
}
usage-range-bad-date = “{ $date }” কোনো তারিখ নয়: YYYY-MM-DD ব্যবহার করুন।
usage-range-reversed = শুরুর তারিখ { $since } শেষের তারিখ { $until } এর পরে।
pack-token-entry-invalid = প্যাক ম্যানিফেস্টে অবৈধ কম্পোনেন্ট টোকেন “{ $path }”।
pack-manifest-json = প্যাক ম্যানিফেস্ট পড়া যাচ্ছে না: { $reason }
pack-manifest-order = প্যাকের আইটেমের ক্রম “{ $name }” এ অবৈধ।
pack-manifest-data-count = প্যাকে { $count }টি ডেটা আছে, সর্বোচ্চ { $max }।
pack-manifest-data-base = প্যাকের ডেটা “{ $data }” একটি বাহ্যিক ফাইল নির্দেশ করে; প্যাকের ডেটা নিজস্ব সেল ধারণ করে।
pack-manifest-data-cells = প্যাকের ডেটায় { $count }টি সেল আছে, সর্বোচ্চ { $max }।
issue-unsupported-link = অসমর্থিত লিঙ্ক: { $link }
issue-highlight-zero = হাইলাইট রঙের নম্বর 1 থেকে শুরু
-figure-advice = কোনো শব্দ বা ক্রমের জন্য টেক্সটসহ শিরোনাম, কার্ড বা তুলনা ব্যবহার করুন
issue-key-figure-not-number = মূল সংখ্যা { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (ডেটা টেবিল: { $item } / { $column })
   *[param] { $param }
  }: “{ $value }” কোনো সংখ্যা নয়; { -figure-advice }
issue-key-figure-not-number-more = মূল সংখ্যা { $param }: { $count ->
   *[other] আরও { $count }টি মান সংখ্যা নয়, তালিকাভুক্ত নয়
}
issue-unreadable-element = অপাঠযোগ্য উপাদান, আলাদা রাখা হয়েছে
issue-slot-repaired = পরিচিত স্লট ছাড়া উপাদান, { $slot }-এ রাখা হয়েছে
issue-unreadable-item = অপাঠযোগ্য তালিকার আইটেম, আলাদা রাখা হয়েছে
issue-unreadable-row = অপাঠযোগ্য টেবিলের সারি, আলাদা রাখা হয়েছে
issue-data-truncated = ডেটা “{ $data }” খুব বড়, পড়ার সময় ছেঁটে শুধু-পঠনযোগ্য রাখা হয়েছে
issue-data-name-taken = ডেটার নাম “{ $data }” আগে থেকেই ব্যবহৃত
issue-data-cell-type = ডেটা “{ $data }”: কলাম “{ $column }”-এ এমন মান আছে যা { $type } ধরনের নয়
issue-data-too-many = ডেকে অনেক বেশি ডেটা ({ $count }); পড়া হয়নি: { $dropped }
issue-data-base-missing = ডেটা “{ $data }”: এর মূল ফাইল নেই, শুধু-পঠনযোগ্য রাখা হয়েছে
issue-data-edits-lost = ডেটা “{ $data }”: প্রতিস্থাপিত টেবিলের সম্পাদনা একত্রীকরণে হারিয়ে গেছে
issue-data-inline-dropped = উপাদান { $element }: একটি পুরোনো সংস্করণ এর চার্ট বা টেবিলের ডেটা এর বিকল্পে রেখেছিল; সেগুলি সরানো হয়েছে
issue-data-kind-unknown = ডেটা “{ $data }”: অজানা ধরন “{ $kind }”, হয়তো নতুন সংস্করণের; পড়া হয়নি
issue-data-query-cycle = ডেটা “{ $data }”: এর কোয়েরি নিজেকেই পড়ে, সরাসরি বা অন্য কোয়েরির মাধ্যমে; গণনা হয়নি
issue-data-query-missing-input = ডেটা “{ $data }”: এর কোয়েরি “{ $input }” পড়ে, যা ডেকে নেই; গণনা হয়নি
issue-data-query-invalid = ডেটা “{ $data }”: এর কোয়েরি বৈধ নয় ({ $reason }); গণনা হয়নি
issue-data-query-failed = ডেটা “{ $data }”: এর কোয়েরি ব্যর্থ হয়েছে ({ $reason }); কোনো ফলাফল নেই
issue-more = আরও সমস্যা দেখানো হয়নি: { $count }
op-data-deck-full = ডেকের ডেটা তার সীমা ছাড়িয়ে যাবে: সর্বোচ্চ { $max } { $what ->
    [row-ids] সারি আইডি
    [overlay] সম্পাদিত ঘর
    [text] বাইট লেখা
   *[data] ডেটা
}
op-data-missing = ডেটা “{ $data }” পাওয়া যায়নি
op-data-name-taken = ডেটার নাম “{ $name }” আগে থেকেই ব্যবহৃত
op-data-column-in-use = কলাম “{ $column }” দেখায় { $views }; আগে সেগুলোকে অন্য কলামে যুক্ত করুন (columns সহ bind_data)
op-data-in-use = এই ডেটা দেখায় { $views }{ $more ->
    [0] {""}
   *[other] {" "}এবং আরও { $more }টি ভিউ
}; আগে সেগুলো সরান বা অন্য ডেটার সঙ্গে যুক্ত করুন
op-data-column-missing = ডেটা “{ $data }”-তে কলাম “{ $column }” নেই
op-data-not-view = প্যারামিটার “{ $param }” ডেটা দেখাতে পারে না: শুধু চার্ট বা টেবিলের অপশন, অথবা একটি তালিকা, পারে
op-data-list-nested = তালিকার “{ $column }” কলামটি নিজেই একটি তালিকা: নেস্টেড তালিকাসহ তালিকা ডেটা দেখাতে পারে না এবং নিজের জায়গাতেই সম্পাদিত হয়
op-data-list-column = ডেটায় উপযুক্ত ধরনের “{ $column }” কলাম নেই (প্রত্যাশিত: { $expected ->
    [text-or-date] লেখা বা তারিখ
    [bool] সত্য/মিথ্যা
    [number] সংখ্যা
   *[text] লেখা
})
op-data-list-inline = তালিকা “{ $param }” ইনলাইন আইটেম রাখে না: একে ডেটার সাথে যুক্ত করুন, তারপর edit_list দিয়ে সম্পাদনা করুন
op-data-list-too-large = ইনলাইন তালিকাটি { $max }টি আইটেম ছাড়িয়ে গেছে
op-data-truncated = ডেটা “{ $data }” পড়ার সময় ছেঁটে ফেলা হয়েছে এবং শুধু পড়ার জন্য; সম্পাদনা করতে পুরো টেবিলটি বদলান
op-data-rebind = উপাদান { $subject } ইতিমধ্যে অন্য ডেটা দেখাচ্ছে; বদলাতে bind_data ব্যবহার করুন
op-data-internal = একটি ব্যাচ কোনো টেবিলের ভিত্তি বা ওভারলে সেট করতে পারে না
op-data-batch-too-large = ব্যাচটি খুব বড়: সেলের সংখ্যা { $count }, সর্বোচ্চ { $max }
op-data-inline = উপাদান { $subject } তার ডেটা তার বিকল্পে বহন করে; add_data দিয়ে সেগুলি ডেকের ডেটা হিসেবে যোগ করুন এবং bind_data দিয়ে যুক্ত করুন
op-data-derived = ডেটা “{ $data }” একটি কোয়েরি থেকে তৈরি: সারি নয়, তার কোয়েরি সম্পাদনা করুন
op-data-source = একটি ডেটা হয় একটি টেবিল, নয় একটি কোয়েরি (sql) নেয়, ঠিক একটি
op-data-cycle = ডেটা “{ $data }” তার কোয়েরির মাধ্যমে নিজেকেই আবার পড়বে; লুপটি সরান
op-data-unknown-input = কোয়েরিটি “{ $name }” পড়ে, যা ডেকের কোনো ডেটা নয়
op-data-not-query = ডেটা “{ $data }” কোনো কোয়েরি নয়; edit_data দিয়ে তার টেবিল সম্পাদনা করুন
op-data-read-by-queries = এই ডেটা কোয়েরি { $queries } পড়ে{ $shown ->
    [0] {""}
   *[other] {" "}এবং { $views } দেখায়
}{ $more ->
    [0] {""}
   *[other] {" "}এবং আরও { $more }টি
}; আগে সেগুলি সম্পাদনা করুন বা সরান
op-data-rename-captured = “{ $reader }”-এর কোয়েরি ইতিমধ্যে তার নিজের একটি টেবিলের নাম “{ $name }” দিয়েছে; কোয়েরিতে সেই টেবিলের নাম বদলান (set_query) বা অন্য নাম বেছে নিন
op-data-name-ambiguous = একাধিক ডেটার নাম “{ $name }” এবং কোয়েরিগুলো এই নাম পড়ে, কোনটি তা স্পষ্ট নয়; আগে ওই কোয়েরিগুলো সম্পাদনা করুন (set_query)
rich-markdown-invalid = অবৈধ রিচ টেক্সট: { $reason ->
    [link] লিংকের ঠিকানা এনকোড করে লেখা হয় (%20, %28, %29, %5C, %3C)
    [highlight] হাইলাইটের রং ০ থেকে ২৫৫ পর্যন্ত একটি সংখ্যা
   *[size] টেক্সট খুব দীর্ঘ
}
issue-tag-malformed = অপাঠযোগ্য ট্যাগ { $tag }, আলাদা রাখা হয়েছে
issue-tag-unreadable = ট্যাগ { $tag } এমন একটি সংস্করণ নির্দেশ করে যা ডেকের এই কপিতে নেই
issue-tag-duplicate = একাধিক ট্যাগের নাম “{ $tag }”
issue-tags-dropped = না পড়ে বাদ দেওয়া ট্যাগ: { $count }
op-not-a-figure = মূল সংখ্যা { $subject }: “{ $value }” কোনো সংখ্যা নয়; { -figure-advice }
op-tag-name = ট্যাগের নামে 1 থেকে 100টি অক্ষর থাকে, কোনো নিয়ন্ত্রণ অক্ষর ছাড়া
op-tag-duplicate = “{ $name }” নামে একটি ট্যাগ আগে থেকেই আছে; অন্য নাম বেছে নিন
op-tag-too-many = ডেকে ইতিমধ্যে { $max }টি ট্যাগ আছে, যা সর্বোচ্চ; আগে একটি সরান (remove_tag)
op-tag-not-alone = tag_version তার ব্যাচের একমাত্র অপ হতে হবে
op-tag-in-use = ট্যাগ “{ $tag }” পড়ে কোয়েরি { $data }{ $more ->
    [0] {""}
   *[other] {" "}এবং আরও { $more }টি
}; আগে সেগুলো বদলান (set_query)
op-tag-stamp-external = tag_version অপ নিজের স্ট্যাম্প দিতে পারে না; অ্যাপ সেটি বসায়
op-tag-unstamped = এই tag_version অপটি অ্যাপ প্রস্তুত করেনি, তাই এর কোনো স্ট্যাম্প নেই
op-tag-too-large = ডেকের ইতিহাস ট্যাগ করার জন্য খুব বড়
op-tag-missing = ডেকে “{ $tag }” ট্যাগ নেই
op-data-query-unknown-tag = কোয়েরিটি ট্যাগ “{ $tag }”-এ পড়ে, যে নামে ডেকের কোনো ট্যাগ নেই
op-data-query-ambiguous-tag = কোয়েরিটি ট্যাগ “{ $tag }”-এ পড়ে, এবং একাধিক ট্যাগের এই নাম
op-data-query-no-previous = কোয়েরিটি PREVIOUS-এ পড়ে, কিন্তু ডেকে এখনো কোনো ট্যাগ নেই
issue-data-query-unknown-tag = ডেটা “{ $data }”: এর কোয়েরি ট্যাগ “{ $tag }”-এ পড়ে, যা ডেকে নেই; গণনা হয়নি
issue-data-query-ambiguous-tag = ডেটা “{ $data }”: এর কোয়েরি ট্যাগ “{ $tag }”-এ পড়ে, যে নাম একাধিক ট্যাগের; গণনা হয়নি
issue-data-query-no-previous = ডেটা “{ $data }”: এর কোয়েরি PREVIOUS-এ পড়ে, কিন্তু ডেকে কোনো ট্যাগ নেই; গণনা হয়নি
issue-unreadable-slide = অপাঠযোগ্য স্লাইড, আলাদা রাখা হয়েছে
issue-unreadable-field = উপস্থাপনার অপাঠযোগ্য ক্ষেত্র { $field }, পুনরায় সেট করা হয়েছে
issue-knowledge-unreadable = অপাঠযোগ্য জ্ঞান এন্ট্রি { $id }, আলাদা রাখা হয়েছে
issue-knowledge-entries-dropped = না পড়ে বাদ দেওয়া জ্ঞান এন্ট্রি: { $count } ({ $cause ->
        [files] পড়ার জন্য অত্যধিক ফাইল
        [file-bytes] পড়ার জন্য ফাইলটি অত্যধিক বড়
        [total-bytes] পড়ার জন্য সংগ্রহটি অত্যধিক বড়
       *[unreadable] আরও অপাঠযোগ্য এন্ট্রি
    })
issue-knowledge-over-limit = জ্ঞান সংগ্রহ একটি সীমা ছাড়িয়েছে: { $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    } (প্রভাবিত ফাইল: { $count }, প্রথমটি { $id }); সব ফাইল রাখা হয়েছে; শুধু ফাইল মুছলেই বান্ডেলটি আবার সীমার নিচে আসে (ততক্ষণ লেখা ও সম্পাদনা প্রত্যাখ্যান করা হয়)
issue-knowledge-path-invalid = জ্ঞান ফাইল { $id } /recovered-এ সরানো হয়েছে: { $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = { $path }-এ একাধিক জ্ঞান ফাইল ছিল: বাকিগুলোর নাম বদলানো হয়েছে
issue-knowledge-invalid = জ্ঞান ফাইল { $path } অবৈধ: { $reason ->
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
issue-knowledge-link-broken = জ্ঞান ফাইল { $path } { $target }-এ লিঙ্ক করে, যা বান্ডলে নেই{ $reason ->
        [not-image] {" "}(ছবি নয়)
        [asset-missing] {" "}(অ্যাসেট ডেকে নেই)
       *[missing] {""}
    }
op-invalid-chart = চার্ট { $subject }: { $reason }
op-invalid-table = টেবিল { $subject }: { $reason }

replica-corrupted = এই ফাইলে উপস্থাপনার ইতিহাস ক্ষতিগ্রস্ত
replica-too-large = এই ফাইলে উপস্থাপনার ইতিহাস খোলার জন্য খুব বড়
replica-write = উপস্থাপনার ইতিহাস হালনাগাদ করা যায়নি
replica-unrelated = এই দুটি উপস্থাপনার কোনো সাধারণ উৎস নেই
replica-unsupported-version = এই উপস্থাপনাটি এমন একটি ফরম্যাট ব্যবহার করে যা Oku Slides-এর এই সংস্করণ পড়তে পারে না
replica-newer-version = এই উপস্থাপনাটি Oku Slides-এর নতুন সংস্করণে তৈরি: খুলতে অ্যাপটি আপডেট করুন।
replica-too-deep = এই উপস্থাপনাটি সংরক্ষণ করা যাচ্ছে না: এর ইতিহাসে মুছে ফেলা উপাদানগুলো খুব গভীরে নেস্ট করা আছে। আপনার শেষ সরানোগুলো পূর্বাবস্থায় ফেরান, তারপর আবার সংরক্ষণ করুন।

widget-unreadable = উইজেট ঘোষণাগুলি পড়া যায়নি
widget-fault-empty-name = উইজেট { $widget }: একটি উইজেট বা প্যারামিটারের কোনো নাম নেই
widget-fault-duplicate-widget = উইজেট { $widget } দুবার ঘোষণা করা হয়েছে
widget-fault-duplicate-param = উইজেট { $widget } একই প্যারামিটার দুবার ঘোষণা করে
widget-fault-empty-choice = উইজেট { $widget }: একটি চয়েসের কোনো মান নেই
widget-fault-default-not-in-choice = উইজেট { $widget }: চয়েসের ডিফল্ট মান তার মানগুলির মধ্যে নেই
widget-fault-default-wrong-type = উইজেট { $widget }: ডিফল্ট মান তার প্যারামিটারের ধরনের সাথে মেলে না
widget-fault-bind-not-plain = উইজেট { $widget }: শুধুমাত্র সাধারণ টেক্সট প্যারামিটার প্রেজেন্টেশনের সাথে যুক্ত করা যায়
widget-fault-unknown-slot-kind = উইজেট { $widget }: একটি স্লট অজানা এলিমেন্ট উইজেট গ্রহণ করে
widget-fault-empty-list = উইজেট { $widget }: একটি তালিকায় অন্তত একটি কলাম লাগে
widget-fault-column-type = উইজেট { $widget }: তালিকার কলাম plain, rich, number, flag, choice বা asset (অথবা একটি নেস্টেড p.list, এক স্তর) হতে পারে; প্রতিটি আইটেমের মুক্ত কনটেন্টের জন্য চাইল্ড উইজেটসহ p.slot ব্যবহার করুন
widget-fault-reserved-name = উইজেট { $widget }: সংরক্ষিত নাম: id, kind, অথবা / আছে এমন নাম
widget-fault-list-bounds = উইজেট { $widget }: তালিকার সর্বোচ্চ মান তার সর্বনিম্ন মানের নিচে
widget-fault-list-default-too-large = উইজেট { $widget }: একটি তালিকার ডিফল্ট মান তালিকার আকারের সীমা ছাড়িয়ে যায়
widget-fault-list-depth = উইজেট { $widget }: একটি নেস্টেড তালিকায় তালিকা কলাম থাকতে পারে না; তালিকা কেবল এক স্তর পর্যন্ত নেস্ট করা যায়
widget-fault-list-default-below-min = উইজেট { $widget }: একটি নেস্টেড তালিকার ডিফল্টে তার ন্যূনতমের চেয়ে কম আইটেম আছে
widget-fault-slide-sizing = উইজেট { $widget } একটি স্লাইড: grow বা typography শুধু এলিমেন্ট উইজেট ঘোষণা করে
widget-fault-pack-category = উইজেট { $widget } তার প্যাকের সঙ্গে মেলে না: লেআউট প্যাকে স্লাইড উইজেট থাকে, উইজেট প্যাকে এলিমেন্ট উইজেট থাকে
widget-fault-unqualified = উইজেট { $widget }-এর কোনো প্যাক নেমস্পেস নেই
widget-fault-too-long = উইজেট { $widget }: কোনো নাম, লেবেল, মান, বিবরণ বা তালিকা সীমা ছাড়িয়ে গেছে
widget-fault-figure-not-plain = উইজেট { $widget }: শুধু আবদ্ধ নয় এমন সাধারণ টেক্সট প্যারামিটার, শীর্ষ স্তরের বা নেস্টেড নয় এমন তালিকার কলাম, মূল সংখ্যা হতে পারে
widget-fault-figure-default = উইজেট { $widget }: মূল সংখ্যার ডিফল্ট মান একটি সংখ্যা হতে হবে
issue-empty-item-id = { $param } তালিকার একটি আইটেমের শনাক্তকারী নেই
issue-duplicate-item-id = { $param } তালিকায় একটি আইটেমের শনাক্তকারী পুনরাবৃত্ত হয়েছে
issue-invalid-item-id = তালিকা { $param }-এ স্ল্যাশযুক্ত একটি আইটেম শনাক্তকারী আছে
issue-list-bounds = { $param } তালিকায় আইটেম খুব কম বা খুব বেশি
issue-view-truncated = { $element } তার ডেটার শুধু একটি অংশ দেখায় ({ $what ->
    [rows] সারি
   *[columns] কলাম
}: { $total }টির মধ্যে { $shown }টি)
issue-render-budget = { $element } আঁকা হয়নি: ডেকের ভিউগুলো একটি রেন্ডারের অনুমতির চেয়ে বেশি ডেটা পড়ে
issue-data-missing = { $element } “{ $data }” ডেটার নাম দেয়, যা ডেকে নেই
issue-view-column-missing = { $element } “{ $column }” কলাম পড়ে, যা এর ডেটায় নেই
issue-view-unreadable = { $element } আঁকা হয়নি: এর অপশনগুলো পড়া যায় না
issue-chart-row-color-stale = { $element } আঁকা যাচ্ছে না: এর সিরিজের rowColors “{ $id }” সারির নাম দেয়, যা এর ডেটায় আর নেই (পুরোনো কী: { $count }); সেগুলো rowColors থেকে সরান, অথবা data_read দিয়ে সারির id পড়ুন
issue-list-cut = { $element } তালিকায় তার ডেটার কেবল একটি অংশ দেখায় (সারি: { $rows }-এর মধ্যে { $shown })
issue-list-cell-invalid = { $element } { $count }টি সারিতে “{ $column }” ফিল্ড বাদ দেয় (প্রথমটি: { $row }): এর সেলগুলি এই ফিল্ডের সাথে মেলে না
issue-list-pending = { $element } তার ডেটা পড়ার অপেক্ষায় আছে: পরবর্তী রেন্ডারের পরে এর আইটেমগুলি দেখা যাবে
issue-list-inline-kept = তালিকা “{ $param }”-কে ডেটায় রূপান্তর করা যায়নি: এটি নিজের আইটেমগুলি রাখে, যা কেবল পড়ার জন্য দেখানো হয়
issue-list-lift-column-kept = তালিকা “{ $param }”-এ “{ $column }” কলাম আছে যা এর উইজেটে আর নেই: এটি এর ডেটায় রাখা হয়েছে
issue-list-lift-column-text = তালিকা “{ $param }”: “{ $column }”-এর যে মানগুলি ফিল্ডে খাপ খায় না, সেগুলি “{ $kept }”-এ টেক্সট হিসেবে রাখা হয়েছে
issue-list-lift-ids-redrawn = তালিকা “{ $param }”: { $count ->
    [one] { $count }টি আইটেম আইডি বদলানো হয়েছে
   *[other] { $count }টি আইটেম আইডি বদলানো হয়েছে
}
op-replica-full = উপস্থাপনার ইতিহাস প্রায় { $max } MiB, যা আবার খোলার সর্বোচ্চ সীমা: আরও যোগ করার আগে বিষয়বস্তু সরান।
issue-chart-annotation-stale = { $element } আঁকা যাচ্ছে না: তার সিরিজের টীকা সারি “{ $id }” নাম দিচ্ছে, যা তার ডেটায় আর নেই (পুরোনো কী: { $count }); সেগুলো সরান, বা data_read দিয়ে সারির আইডি পড়ুন
