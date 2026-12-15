pdf-unreadable = PDF পড়া যাচ্ছে না
pdf-unsupported-version = এই PDF Oku Slides-এর নতুন সংস্করণে লেখা হয়েছে
pdf-corrupted = এই PDF-এর উৎসগুলো ক্ষতিগ্রস্ত
pdf-write = PDF লেখা যায়নি

render-compile = প্রেজেন্টেশন রেন্ডার করা যায়নি
render-pdf = PDF এক্সপোর্ট ব্যর্থ হয়েছে
render-no-page = এই পৃষ্ঠাটি নেই
render-image = স্লাইডের ছবি তৈরি করতে পারা যায়নি

render-setup = রেন্ডারার চালু করা যায়নি
render-missing-image = ছবি অনুপস্থিত
diagnostic-error = ত্রুটি
diagnostic-warning = সতর্কতা
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = ইঙ্গিত: { $hint }
diagnostic-unknown-color = থিমে “{ $name }” রং নেই: এটি ink-muted রঙে আঁকা হয়েছে
diagnostic-recolor-failed = ছবির রং বদলানো যায়নি ({ $mode }): ছবিটি যেমন আছে তেমনই আঁকা হয়েছে
render-chart-failed = চার্ট আঁকা যায়নি

registry-bad-pack-id = অবৈধ প্যাক শনাক্তকারী: { $id }
registry-base-pack-broken = অন্তর্নির্মিত প্যাকটি ক্ষতিগ্রস্ত ({ $file }); অ্যাপটি আবার ইনস্টল করুন।
registry-duplicate-pack = প্রেজেন্টেশনের দুটি প্যাক { $pack } ভাগ করে।
registry-compile = প্যাকের উইজেটগুলি কম্পাইল করা যায়নি
registry-missing = প্যাক তার উইজেটগুলি ঘোষণা করে না
render-timeout = রেন্ডারিং { $seconds } সেকেন্ডের বেশি সময় নিয়েছে এবং থামিয়ে দেওয়া হয়েছে
render-out-of-memory = রেন্ডারিংয়ে { $mib } MiB-এর বেশি মেমরি লেগেছে এবং থামিয়ে দেওয়া হয়েছে
render-worker-lost = রেন্ডারিং প্রসেস থেমে গেছে: { $reason }
render-frame = রেন্ডারিং প্রসেসের বার্তা পড়া যাচ্ছে না: { $reason }
render-page-too-large = এই স্লাইডটি প্রিভিউয়ের জন্য খুব বড় ({ $mib } MiB-এর বেশি, প্রায়ই খুব বড় কোনো ছবির কারণে)। তবু এটি PDF বা PNG হিসেবে এক্সপোর্ট করা যায়।
render-stale = রেন্ডারিং বদলে গেছে; আবার চেষ্টা করুন
render-pack-disabled = “{ $pack }” প্যাকের উইজেট এই সেশনে নিষ্ক্রিয়
render-protocol = রেন্ডারিং প্রক্রিয়াটি Oku Slides-এর অন্য সংস্করণের; অ্যাপ্লিকেশনটি আবার চালু করুন
render-chart-ink = এই গাঢ় থিমে ব্যবহারযোগ্য রং “{ $color }” নেই, তাই এর চার্ট পড়া যাবে না
render-remote = রেন্ডারিং প্রক্রিয়াটি অনুরোধটি সম্পূর্ণ করতে পারেনি: { $reason }
registry-schema-remote = উইজেট রেজিস্ট্রি অবৈধ: { $message }
probe-not-probed = এখনও যাচাই করা হয়নি: প্যাকের উইজেটগুলোর জন্য নির্ধারিত সময় শেষ। পরের রেন্ডারে যাচাই করা হবে।
probe-too-many-files = প্যাকে { $max }টির বেশি উইজেট ফাইল আছে: এটি লোড করা হয়নি।
probe-too-large = { $max } KiB-এর চেয়ে বড়: লোড করা হয়নি।

import-unreadable = এই উপস্থাপনাটি পড়া যায়নি
import-not-a-presentation = এই ফাইলটি PowerPoint উপস্থাপনা নয়
import-protected = এই উপস্থাপনাটি এনক্রিপ্ট করা বা পুরোনো .ppt ফরম্যাটে: আগে এটি .pptx হিসেবে সংরক্ষণ করুন
import-too-large = এই উপস্থাপনাটি ইমপোর্ট করার জন্য খুব বড়
import-output-too-large = ফলাফল উপস্থাপনাটি ইমপোর্টের জন্য অনুমোদিত আকার ছাড়িয়ে যাবে
import-no-profiles = বেছে নেওয়া লেআউট প্যাকগুলো কোনো প্রোফাইল প্রস্তাব করে না।
import-generated-registry = এই ইমপোর্টের জন্য তৈরি লেআউটগুলো বৈধ নয়।
import-generated-pack = এই ইমপোর্টের জন্য তৈরি লেআউটগুলোর ম্যানিফেস্ট লেখা যাচ্ছে না।
import-plan-refused = এই ইমপোর্টের জন্য তৈরি ডেকটি বৈধ নয়।
import-loss-list-levels = তালিকার স্তরগুলো একটি স্তরে নামানো হয়েছে
import-loss-merged-cells = একত্রিত ঘরগুলো আলাদা করা হয়েছে
import-loss-percent-stacked = ১০০% স্তূপীকৃত চার্ট স্তূপীকৃত হিসেবে দেখানো হয়েছে
import-loss-chart-format = চার্টের সংখ্যা ফরম্যাট { $format } রাখা হয়নি
import-loss-run-style = { $effect ->
    [underline] আন্ডারলাইন হারিয়েছে
    [strike] কাটা দাগ হারিয়েছে
    [baseline] সুপারস্ক্রিপ্ট বা সাবস্ক্রিপ্ট হারিয়েছে
    [caps] বড় হাতের অক্ষর হারিয়েছে
    [font] একটি অংশের ফন্ট বাক্সের ফন্টে বদলানো হয়েছে
    [tracking] একটি অংশের অক্ষর-ব্যবধান বাক্সের ব্যবধানে বদলানো হয়েছে
    [weight] সাধারণ অংশ বাক্সের মতো বোল্ড দেখানো হয়েছে
    [slant] সোজা অংশ বাক্সের মতো ইটালিক দেখানো হয়েছে
   *[highlight] হাইলাইট হারিয়েছে
}
import-loss-transform = ঘোরানো, উল্টানো বা ক্রপ হারিয়েছে
import-loss-color-dropped = { $color } রঙের কাছাকাছি কোনো থিম রঙ নেই: থিমের রঙ ব্যবহার করা হয়েছে
import-loss-text-truncated = সীমার মধ্যে রাখতে লেখা ছোট করা হয়েছে
import-loss-table-truncated = সীমার মধ্যে রাখতে টেবিল ছোট করা হয়েছে
import-loss-chart-truncated = সীমার মধ্যে রাখতে চার্টের ডেটা ছোট করা হয়েছে
import-loss-opaque = { $reason ->
    [media] ভিডিও বা শব্দ ইমপোর্ট করা হয়নি (বিকল্প ছবি নেই)
    [ole] এমবেড করা অবজেক্ট ইমপোর্ট করা হয়নি (বিকল্প ছবি নেই)
    [math] সমীকরণ ইমপোর্ট করা হয়নি (বিকল্প ছবি নেই)
    [smartart] SmartArt ইমপোর্ট করা হয়নি (বিকল্প ছবি নেই)
   *[unknown] অসমর্থিত অবজেক্ট ইমপোর্ট করা হয়নি (বিকল্প ছবি নেই)
}
import-loss-smartart-layout = ড্রয়িং ছাড়া SmartArt: এর লেখা কার্ড হিসেবে সাজানো হয়েছে, ডায়াগ্রামের লেআউট হারিয়ে গেছে
import-loss-unsupported-image = { $format } ফরম্যাটের ছবি ইমপোর্ট করা হয়নি
import-loss-hidden-slide = লুকানো স্লাইড দৃশ্যমান হিসেবে ইমপোর্ট করা হয়েছে
import-loss-effects = ছায়া, প্রতিফলন ও 3D প্রভাব হারিয়েছে
import-loss-series-dropped = পাই চার্ট শুধু একটি সিরিজ দেখায়: { $kept }টি রাখা হয়েছে, { $dropped }টি বাদ দেওয়া হয়েছে
import-loss-repeated-decor = { $slides ->
   [one] { $slides }টি স্লাইডে পুনরাবৃত্ত হেডার বা ফুটার “{ $text }” বাদ দেওয়া হয়েছে: থিম নিজেরটি আঁকে
  *[other] { $slides }টি স্লাইডে পুনরাবৃত্ত হেডার বা ফুটার “{ $text }” বাদ দেওয়া হয়েছে: থিম নিজেরটি আঁকে
}
import-loss-no-slot = বিষয়বস্তু বাদ দেওয়া হয়েছে: বেছে নেওয়া লেআউটে এর জায়গা নেই
import-loss-moved-to-notes = লেখা বক্তার নোটে সরানো হয়েছে: প্রচ্ছদে এর জায়গা নেই
import-loss-items-dropped = স্লাইডে অনেক বেশি উপাদান: বাদ পড়া উপাদান: { $dropped }
import-loss-page-fitted = উৎস পৃষ্ঠা { $width } × { $height } pt, 16:9 নয়: বিষয়বস্তু মাপে বদলে মাঝখানে রাখা হয়েছে
import-loss-paragraph-style = অনুচ্ছেদের সারিবদ্ধতা, লাইন ব্যবধান, অনুচ্ছেদ ব্যবধান বা ইন্ডেন্ট বাক্সের মতো করা হয়েছে
import-loss-shape-style = { $effect ->
    [gradient] গ্রেডিয়েন্ট একক রঙে দেখানো হয়েছে
    [picture] পূরণের ছবি আকৃতির ফ্রেমে টেনে বড় করা হয়েছে
    [dash] ড্যাশ রেখা অবিচ্ছিন্ন দেখানো হয়েছে
    [arrow] রেখার তীরের মাথা আঁকা হয়নি
   *[geometry] অজানা আকৃতি আয়তক্ষেত্র হিসেবে দেখানো হয়েছে
}
import-loss-layout-dropped = একটি প্যাকের জন্য অনেক বেশি লেআউট: “{ $layout }”-এর কোনো উইজেট নেই; এর স্লাইডগুলো ফাঁকা উইজেট নেয় এবং এর সজ্জা উপাদান হিসেবে পায়
import-loss-decor-truncated = প্যাক ফাইলের আকারে আঁটাতে সজ্জা ছাঁটা হয়েছে: বাদ পড়া উপাদান: { $omitted }
import-loss-table-style = টেবিলের শৈলী আনুমানিক: এর নিজস্ব ঘরের পটভূমি, সীমানা, কলামের প্রস্থ, সারির উচ্চতা বা লেখার আকার হারিয়েছে
import-loss-overflow = উপাদান “{ $element }” স্লাইডের প্রান্ত ছাড়িয়ে যায়
import-loss-empty-data = ডেটাবিহীন টেবিল বা চার্ট: কিছুই বসানো হয়নি
import-reference-unavailable = কোনো দৃশ্যমান স্কোর নেই: { $cause ->
    [timeout] রেফারেন্স রেন্ডারে খুব বেশি সময় লেগেছে
    [memory] রেফারেন্স রেন্ডার খুব বেশি মেমরি নিয়েছে
    [pages] রেফারেন্স রেন্ডারে উপস্থাপনার { $deck }টির বদলে { $reference }টি পাতা আছে
    [missing] LibreOffice (soffice) পাওয়া যায়নি; import.soffice-এ এর পাথ দিন
    [refused] LibreOffice পাওয়া গেছে কিন্তু এখানে চলতে পারে না; import.soffice-এ স্ক্রিপ্ট নয়, এর বাইনারি দিন (…/LibreOffice.app/Contents/MacOS/soffice)
   *[failed] রেফারেন্স রেন্ডারার উপস্থাপনাটি পড়তে পারেনি
}
import-region-suspect = পার্থক্যটি সরিয়ে রাখা হয়েছে, রেফারেন্স রেন্ডারারের একটি জানা ত্রুটি: { $limit ->
    [autofit] PowerPoint কোনো স্কেল সংরক্ষণ না করলে এটি বাক্সে মানানো লেখা ছোট করে
    [tracking] এটি অক্ষর-ব্যবধানযুক্ত লেখা বেশি চওড়া আঁকে
    [chart] এটি চার্ট কেবল আনুমানিকভাবে আঁকে
    [default_font] যে লেখার ফন্ট কেবল প্রেজেন্টেশনের ডিফল্টে দেওয়া, এটি তা নিজের বিকল্প ফন্টে আঁকে
    [no_substitute] এই ফন্টের কোনো বিকল্প এর নেই, তাই এটি অন্য ফন্টে আঁকে
    [smart_art_style] এটি SmartArt-এর লেখা নিজের শৈলীতে আঁকে
   *[smart_art] এটি SmartArt-এর লেখা খুব ছোট আঁকে
}
import-font-substituted = { $family } মিলযুক্ত মাপের { $by } দিয়ে বদলানো হয়েছে
import-font-missing = { $family } পাওয়া যায়নি: লেখা { $by } ব্যবহার করে
import-font-restricted = { $family }: এর লাইসেন্স কিছু শৈলী প্রেজেন্টেশনে এমবেড করতে দেয় না; সেই শৈলীর লেখা এর অন্য শৈলী ব্যবহার করে
import-font-restricted-substituted = { $family } প্রেজেন্টেশনে এমবেড করা যাবে না (লাইসেন্স): মিলযুক্ত মাপের { $by } দিয়ে বদলানো হয়েছে
import-font-restricted-missing = { $family } প্রেজেন্টেশনে এমবেড করা যাবে না (লাইসেন্স): লেখা { $by } ব্যবহার করে
import-font-too-large = { $family }: ফাইলগুলো ডেকে এমবেড করার জন্য খুব বড়; লেখা { $by } ব্যবহার করে
import-font-missing-no-fallback = { $family } পাওয়া যায়নি, থিমের মূল ফন্টও নয়: লেখা ইঞ্জিনের ডিফল্ট ফন্টে দেখানো হয়
import-font-too-large-no-fallback = { $family }: ফাইলগুলো ডেকে এমবেড করার জন্য খুব বড়, আর থিমের মূল ফন্টও পাওয়া যায় না: লেখা ইঞ্জিনের ডিফল্ট ফন্টে দেখানো হয়
import-font-restricted-no-fallback = { $family } প্রেজেন্টেশনে এমবেড করা যাবে না (লাইসেন্স), আর থিমের মূল ফন্টও পাওয়া যায় না: লেখা ইঞ্জিনের ডিফল্ট ফন্টে দেখানো হয়
import-warning-effect-ignored = ইফেক্ট ইমপোর্ট করা হয়নি: { $detail }
import-warning-approximated = আনুমানিকভাবে দেখানো হয়েছে: { $detail }
import-warning-unreadable-item = অপাঠযোগ্য আইটেম বাদ দেওয়া হয়েছে: { $detail }
import-warning-unreadable-part = অপাঠযোগ্য অংশ: { $detail }
import-warning-missing-part = অনুপস্থিত অংশ: { $detail }
import-warning-unsupported-chart = অসমর্থিত চার্ট: { $detail }
import-warning-unsupported-image = অসমর্থিত ছবির ফরম্যাট: { $detail }
import-warning-oversized-image = ছবিটি আমদানির জন্য অনেক বড় (পিক্সেল সংখ্যা): { $detail }
import-warning-external-image = ফাইলের বাইরে লিঙ্ক করা ছবি, আমদানি করা হয়নি: { $detail }
import-warning-unsafe-svg = SVG ছবি থেকে অনিরাপদ বিষয়বস্তু সরানো হয়েছে, অথবা ছবিটি বাদ দেওয়া হয়েছে: { $detail }
import-warning-unknown-table-style = অজানা টেবিল স্টাইল: { $detail }
import-warning-unsafe-link = লিঙ্ক প্রত্যাখ্যান করা হয়েছে: { $detail }
import-warning-nesting-too-deep = নেস্টিং খুব গভীর, কেটে দেওয়া হয়েছে: { $detail }
import-warning-font-embedded-unreadable = এমবেড করা ফন্ট পড়া যায়নি: { $detail }
import-warning-truncated = অনেক বেশি সতর্কবার্তা: বাকিগুলো বাদ দেওয়া হয়েছে
render-chart-too-many-values = আঁকার জন্য অনেক বেশি মান ({ $count }, সর্বোচ্চ { $max })

lint-at-slide = স্লাইড { $number } ({ $slide })
lint-at-element = স্লাইড { $number } ({ $slide }), উপাদান { $element }
lint-underfilled = { $at }: বিষয়বস্তু মূল অংশের মাত্র { $fill }% ভরায়; বিষয়বস্তু যোগ করুন, বড় করুন বা হালকা লেআউট নিন
lint-empty-body = { $at }: { $kind ->
    [headings] মূল অংশে শুধু শিরোনামের লাইন আছে, কোনো বিষয়বস্তু নেই; সেগুলোর নিচে বিষয়বস্তু লিখুন, অথবা স্লাইডটি সরান
   *[empty] শিরোনামের নিচে মূল অংশ ফাঁকা; শিরোনাম যে বিষয়বস্তুর কথা বলে তা লিখুন, অথবা স্লাইডটি সরান
}
lint-overflow = { $at }: { $side ->
    [page] অন্য পৃষ্ঠায় উপচে পড়ে; লেখা ছোট করুন বা স্লাইড ভাগ করুন
    [right] ডান প্রান্ত { $pt } pt ছাড়িয়ে যায়; ছোট বা সরু করুন
   *[bottom] নিচের প্রান্ত { $pt } pt ছাড়িয়ে যায়; লেখা ছোট করুন বা স্লাইড ভাগ করুন
}
lint-overlap = { $at }: এর লেখা { $with }-এর উপরে আঁকা হয় (ছোটটির { $pct }%); একটিকে সরান বা আকার বদলান
lint-placeholder = { $at }: { $field }-এ এখনও প্লেসহোল্ডার “{ $text }” আছে; আসল লেখা লিখুন
lint-title-count = { $at }: এর শিরোনাম { $said } ঘোষণা করে, কিন্তু এর বিষয়বস্তুর কোনো গোষ্ঠীতে ততগুলো নেই (সবচেয়ে বড়টিতে { $shown }টি); শিরোনাম ও স্লাইড মিলিয়ে নিন
lint-param-weights-count = { $at }: এর { $param } অনুপাতে { $columns }টি কলামের জন্য { $parts }টি অংশ আছে, তাই কলামগুলো সমান আঁকা হয়েছে; { $columns } অংশের একটি অনুপাত বা equal বেছে নিন
lint-param-zero-total = { $at }: { $param }-এর মানগুলোর যোগফল শূন্য, তাই উপাদানটি ফাঁকা আঁকা হয়; অন্তত একটি অংশকে শূন্যের চেয়ে বড় মান দিন
lint-param-negative-value = { $at }: { $param }-এর একটি মান শূন্যের চেয়ে কম, তাই উপাদানটি ফাঁকা আঁকা হয়; শূন্য বা তার বেশি ব্যবহার করুন
lint-param-missing-target = { $at }: অগ্রগতি মোডে { $param } নেই, তাই বারটি ফাঁকা আঁকা হয়; যে মানে বারটি ভরে তা দিন
lint-param-target-not-positive = { $at }: { $param } শূন্যের চেয়ে বড় নয়, তাই বারটি ফাঁকা আঁকা হয়; শূন্যের চেয়ে বড় লক্ষ্য দিন
lint-param-unknown-endpoint = { $at }: { $param }-এর একটি সংযোগ “{ $from }” থেকে “{ $to }” পর্যন্ত যায়, কিন্তু এই কীগুলোর একটি কোনো আইটেমের নয়, তাই এটি আঁকা হয় না; বিদ্যমান আইটেমের কী ব্যবহার করুন
lint-param-self-link = { $at }: { $param }-এর একটি সংযোগ “{ $key }”-কে নিজের সাথেই যুক্ত করে, তাই এটি আঁকা হয় না; দুটি ভিন্ন আইটেম যুক্ত করুন
lint-param-duplicate-link = { $at }: { $param }-এর “{ $from }” থেকে “{ $to }” সংযোগটি দুবার দেওয়া আছে, তাই এটি একবার আঁকা হয়; কপিটি সরান
lint-param-cycle = { $at }: { $param }-এর “{ $from }” থেকে “{ $to }” সংযোগটি একটি লুপ বন্ধ করে, তাই এটি আঁকা হয় না; সংযোগগুলো এক দিকে চালান
lint-param-duplicate-key = { $at }: { $param }-এর একাধিক আইটেমের কী “{ $key }”, তাই শুধু প্রথমটি আঁকা হয়; প্রতিটি আইটেমকে নিজস্ব কী দিন
lint-param-missing-cells = { $at }: { $param }-এর একটি সারিতে { $expected }টি কলামের জন্য { $found }টি মান আছে, তাই অনুপস্থিত ঘরগুলো ফাঁকা আঁকা হয়; অনুপস্থিত মানগুলো যোগ করুন
lint-param-extra-cells = { $at }: { $param }-এর একটি সারিতে { $expected }টি কলামের জন্য { $found }টি মান আছে, তাই বাড়তি মানগুলো আঁকা হয় না; সেগুলো সরান
lint-param-several-recommended = { $at }: { $param }-এর { $count }টি আইটেম সুপারিশকৃত হিসেবে চিহ্নিত, তাই শুধু প্রথমটি উজ্জ্বল করা হয়; মাত্র একটি রাখুন
lint-param-span-columns = { $at }: এর { $param } { $span }টি কলাম জুড়ে থাকে কিন্তু কলাম মাত্র { $columns }টি, তাই প্রথম ঘরটি একক আকারে আঁকা হয়েছে; কলাম যোগ করুন, বা এক কলাম জোড়া একটি মান বেছে নিন
lint-unchanged-slides = { $slides }: রেন্ডার বদলায়নি, তাই ব্যবহারকারী যা দেখেন তার কিছুই বদলায়নি; এটিকে সম্পন্ন বলে জানাবেন না; যাচাই করুন লেআউট বা উইজেট সেট করা মান পড়ে কি না (ফ্লো স্লটে একটি ফ্রেম, এমন প্যারামিটার যা তার মোড উপেক্ষা করে)
lint-unchanged-deck = উপস্থাপনার চেহারা বদলেছে কিন্তু কোনো স্লাইডের রেন্ডার বদলায়নি, তাই ব্যবহারকারী যা দেখেন তার কিছুই বদলায়নি; এটিকে সম্পন্ন বলে জানাবেন না; যাচাই করুন কোনো স্লাইড সেট করা মান পড়ে কি না (এমন টোকেন যা কোনো উইজেট ব্যবহার করে না, ইতিমধ্যে চালু থিম)
lint-unavailable = লেখা সম্পন্ন হয়েছে, কিন্তু স্লাইড লিন্ট চালানো যায়নি ({ $reason }), তাই কোনো ফলাফল জানানো হচ্ছে না: পরিষ্কার বলার আগে deck_outline দিয়ে ডেক যাচাই করুন।
lint-reason-stale = ডেকের শেষ রেন্ডার সম্পূর্ণ হয়নি
lint-review-unavailable = ডেকের পর্যালোচনা চালানো যায়নি ({ $reason }), তাই এর সতর্কতা সম্পর্কে কিছুই জানা নেই: পরিষ্কার বলার আগে deck_outline দিয়ে ডেক যাচাই করুন।
review-text-gone = অনুরোধ ছাড়াই উপস্থাপনা থেকে সরানো হয়েছে: { $tokens }। এটি ইচ্ছাকৃত কি না যাচাই করুন।
review-text-gone-more = অনুরোধ ছাড়াই উপস্থাপনা থেকে সরানো হয়েছে: { $tokens } এবং আরও { $more }টি। এটি ইচ্ছাকৃত কি না যাচাই করুন।
review-text-stale = { $done }-এ “{ $old }” বদলে “{ $new }” হয়েছে, কিন্তু পুরনো শব্দবিন্যাস এখনও { $left }-এ আছে। অনুরোধে থাকলে সেখানেও পরিবর্তনটি প্রয়োগ করুন।
review-list-more = { $list } এবং আরও { $more }টি
lint-count-2 = দুই, দুটি, দুটো
lint-count-3 = তিন, তিনটি, তিনটে
lint-count-4 = চার, চারটি
lint-count-5 = পাঁচ, পাঁচটি
lint-count-6 = ছয়, ছয়টি
lint-count-7 = সাত, সাতটি
lint-count-8 = আট, আটটি
lint-count-9 = নয়টি
lint-count-10 = দশ, দশটি
lint-count-measures = বছর, বছরের, মাস, সপ্তাহ, দিন, ঘণ্টা, মিনিট, সেকেন্ড, লাখ, কোটি, হাজার, মিলিয়ন, বিলিয়ন, বার, শতাংশ, কেজি, কিমি, টাকা, ডলার, usd, bdt, জানুয়ারি, ফেব্রুয়ারি, মার্চ, এপ্রিল, মে, জুন, জুলাই, আগস্ট, সেপ্টেম্বর, অক্টোবর, নভেম্বর, ডিসেম্বর
lint-count-labels = ধাপ, পর্ব, পর্যায়, অংশ, অধ্যায়, পৃষ্ঠা, স্লাইড, বিভাগ, স্তর, রাউন্ড, সংস্করণ, দিন, সপ্তাহ, বছর, ত্রৈমাসিক, নং, নম্বর, মডিউল, পাঠ, পরিশিষ্ট, চিত্র, সারণি, বিন্দু
lint-count-ranks = শীর্ষ, টপ, সেরা
lint-param-short-trend = { $at }: { $param }-এর প্রবণতায় মাত্র একটি সংখ্যা, তাই স্পার্কলাইন আঁকা হয় না; অন্তত দুটি সংখ্যা দিন, বা এটি সরান
lint-param-gauge-range = { $at }: { $param }-এর গেজের সর্বোচ্চ তার সর্বনিম্নের উপরে নয়, তাই শুধু তার ট্র্যাক আঁকা হয়; সর্বনিম্নের উপরে একটি সর্বোচ্চ দিন
