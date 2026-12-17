cli-reading = { $path } পড়া হচ্ছে
cli-invalid-deck = অবৈধ প্রেজেন্টেশন: { $path }
cli-deck-valid = বৈধ প্রেজেন্টেশন: { $slides }টি স্লাইড
cli-deck-issue = সমস্যা { $code }: { $issue }
cli-rendered = { $pages } পৃষ্ঠা → { $out } (কম্পাইলেশন { $compile }, SVG { $svg })
cli-asset-added = অ্যাসেট { $path } → { $id }
cli-saved = { $path }: { $pages } পৃষ্ঠা, PDF { $pdf } KB, উৎস { $sources } KB
cli-opened = { $path }: { $slides }টি স্লাইড, { $assets }টি অ্যাসেট, { $fonts }টি ফন্ট
cli-extracted = { $dir }-এ বের করা হয়েছে
cli-knowledge-extracted = জ্ঞান: { $dir }-এ { $files }টি ফাইল, { $images }টি ছবি
cli-stripped = { $path }: উৎস ছাড়া কপি
cli-pdf-modified = Oku Slides-এর পরে অন্য একটি টুল PDF পরিবর্তন করেছে
cli-tag-bases-unsaved = { $path }: ট্যাগ করা সংস্করণ { $tags }-এর ডেটা ছাড়াই সংরক্ষিত হয়েছে: এই ফাইলে ওই ট্যাগগুলিতে সেগুলি পড়া ব্যর্থ হবে
cli-iterations = --iterations অবশ্যই 0-এর বেশি হতে হবে
cli-no-block = প্রেজেন্টেশনে সম্পাদনা করার মতো কোনো ব্লক নেই
cli-blob-missing = উৎস ব্লব পাওয়া যায়নি
cli-roundtrip-mismatch = পুনরায় পড়া প্রেজেন্টেশন সংরক্ষিতটির থেকে আলাদা
cli-bench-world = পরিবেশ তৈরি (ফন্ট)               { $time }
cli-bench-first = প্রথম কম্পাইলেশন                 { $time }  ({ $pages } পৃষ্ঠা)
cli-bench-same = পরিবর্তন ছাড়া পুনঃকম্পাইলেশন     { $time }
cli-bench-edited-text = সম্পাদিত টেক্সট { $n }
cli-bench-edit = set_text-এর পরে পুনঃকম্পাইলেশন    { $time }
cli-bench-svg = প্রতিটি স্লাইডের SVG               { $time }  ({ $each } প্রতি স্লাইড)
cli-bench-pdf = PDF এক্সপোর্ট                      { $time }  ({ $size } KB)
cli-bench-embed = উৎস ব্লব এম্বেড করা               { $time }
cli-bench-extract = ব্লব আবার পড়া                    { $time }
cli-bench-roundtrip = প্রেজেন্টেশনের রাউন্ড ট্রিপ        অভিন্ন
cli-bench-history = ইতিহাসের ধাপ                    গড়ে { $mean } ms, p50 { $p50 } ms
cli-serving = Oku Slides (dev) চলছে http://{ $host }:{ $port }-এ
cli-serving-token = { $url } খুলুন (সার্ভার বন্ধ না হওয়া পর্যন্ত টোকেনটি বৈধ)
cli-models-dir = ডিক্টেশন মডেল: { $dir }
cli-stopped = সার্ভার বন্ধ হয়েছে
cli-not-found = পাওয়া যায়নি
cli-bad-request = অবৈধ অনুরোধ: { $reason }
cli-sse-full = ইতিমধ্যে অনেক বেশি ইভেন্ট স্ট্রিম খোলা আছে
cli-forbidden = অনুরোধ প্রত্যাখ্যাত: এটি স্থানীয় ইন্টারফেস থেকে আসেনি
cli-unauthorized = অনুরোধ প্রত্যাখ্যাত: অ্যাক্সেস টোকেন নেই বা ভুল
cli-exposed = { $host }-এ শুনছে: সার্ভারটি নেটওয়ার্ক থেকে পৌঁছানো যায়; শুধু যে ক্লায়েন্টরা এই চালুর টোকেন দেখায় তারাই পরিষেবা পায়। নেটওয়ার্ক দরকার না হলে [serve] host 127.0.0.1-এ রাখুন
cli-imported = { $path }: { $slides ->
       [one] { $slides }টি স্লাইড
      *[other] { $slides }টি স্লাইড
    }, { $pages ->
       [one] { $pages } পৃষ্ঠা
      *[other] { $pages } পৃষ্ঠা
    }, { $losses ->
       [one] { $losses }টি ক্ষতি
      *[other] { $losses }টি ক্ষতি
    }, { $requests ->
       [one] { $requests }টি উইজেট অনুরোধ
      *[other] { $requests }টি উইজেট অনুরোধ
    }
cli-import-write-failed = ইমপোর্ট করা ডেক { $path } লেখা যায়নি
cli-import-hifi-no-target = --pack ও --theme শুধু retrofit মোডের জন্য: উচ্চ বিশ্বস্ততার ইমপোর্ট (--mode hifi) নিজের প্যাক ও থিম তৈরি করে
cli-import-reference-hifi-only = --reference hifi মোডের অংশ: retrofit আমদানি রেফারেন্স রেন্ডারের সঙ্গে তুলনা করা হয় না
cli-import-scored = { $witness }-এর সঙ্গে দৃশ্যমান পার্থক্য: গড়ে { $mean }, { $threshold }-এর উপরে { $above ->
    [0] কোনো স্লাইড নেই
    [one] { $above }টি স্লাইড
   *[other] { $above }টি স্লাইড
}
cli-import-unscored = { $reason }

cli-about = Oku Slides প্রেজেন্টেশন রেন্ডার ও সংরক্ষণ করুন
cli-arg-fonts = অতিরিক্ত ফন্ট ফোল্ডার (TTF/OTF); ডিফল্ট: সেটিংসে paths.fonts
cli-cmd-check = একটি প্রেজেন্টেশন ও তার জ্ঞানভান্ডার যাচাই করুন
cli-arg-deck = প্রেজেন্টেশন (JSON বা .oku-slides.pdf)
cli-cmd-render = প্রতিটি স্লাইড উপাদান বক্সসহ SVG-তে রেন্ডার করুন
cli-arg-input = deck.json বা .oku-slides.pdf ফাইল
cli-arg-out = আউটপুট ফোল্ডার
cli-arg-theme = প্রেজেন্টেশনের থিম প্রতিস্থাপন করুন: অন্তর্নির্মিত বা লাইব্রেরির থিম, নেমস্পেস, আইডি বা নাম দিয়ে
cli-cmd-save = প্রেজেন্টেশন .oku-slides.pdf হিসেবে সংরক্ষণ করুন (PDF + উৎস ব্লব)
cli-arg-output = যে ফাইলে লেখা হবে
cli-arg-assets = অ্যাসেট ফোল্ডার: প্রতিটি ফাইল একটি sha256:… অ্যাসেট হয়
cli-arg-embed-fonts = --fonts-এর ফন্টগুলোও উৎসে এম্বেড করুন
cli-cmd-open = একটি .oku-slides.pdf আবার খুলুন: প্রেজেন্টেশন, এর অ্যাসেট ও জ্ঞানভান্ডার বের করুন
cli-arg-extract = যে ফোল্ডারে deck.json, assets/, fonts/ ও জ্ঞানভান্ডার (knowledge/) লেখা হবে; বিদ্যমান ফাইল ওভাররাইট হয়, কোনোটি মুছে যায় না
cli-cmd-strip = উৎস ব্লব ছাড়া একটি .oku-slides.pdf কপি করুন
cli-cmd-bench = কম্পাইলেশন ও এক্সপোর্টের সময় মাপুন
cli-arg-iterations = প্রতি ধাপে পরিমাপের সংখ্যা
cli-cmd-schema = অপারেশনগুলোর JSON স্কিমা প্রিন্ট করুন
cli-cmd-serve = ডেভেলপমেন্ট সার্ভার: ব্রাউজারে ইন্টারফেস, Tauri ছাড়া
cli-arg-serve-input = যে প্রেজেন্টেশন খোলা হবে (.oku-slides.pdf বা .json)
cli-arg-port = পোর্ট; ডিফল্ট: সেটিংসে serve.port
cli-arg-ui = বিল্ড করা ইন্টারফেসের ফোল্ডার (ui/dist)
cli-cmd-usage = উপস্থাপনায় নথিভুক্ত এজেন্ট ব্যবহার যোগ করে
cli-arg-usage-decks = উপস্থাপনা (.oku-slides.pdf বা JSON); একাধিকে থাকা একটি পালা একবার গণনা হয়
cli-arg-usage-by = দিন, মাস, মডেল, এজেন্ট, ট্যাব বা উপস্থাপনা অনুযায়ী সারি সাজায় (UTC দিন)
cli-arg-usage-since = রাখা প্রথম UTC দিন (YYYY-MM-DD)
cli-arg-usage-until = রাখা শেষ UTC দিন (YYYY-MM-DD)
cli-arg-usage-json = রিপোর্ট JSON হিসেবে প্রিন্ট করে
cli-cmd-import = একটি PowerPoint প্রেজেন্টেশন (.pptx) .oku-slides.pdf হিসেবে ইমপোর্ট করুন
cli-arg-pptx = PowerPoint প্রেজেন্টেশন (.pptx)
cli-arg-mode = retrofit: বিদ্যমান টেমপ্লেট প্যাক ও থিমে বিষয়বস্তু; hifi: হুবহু কপি, এর জন্য তৈরি প্যাক ও থিমে
cli-arg-pack = retrofit-এর লেআউট প্যাক (নেমস্পেস, আইডি বা ফোল্ডার); একাধিকবার দেওয়া যায়, ডিফল্ট essentiel
cli-arg-import-theme = লক্ষ্য থিম: অন্তর্নির্মিত বা লাইব্রেরির থিম, নেমস্পেস, আইডি বা নাম দিয়ে; ডিফল্ট: ডিফল্ট থিম
cli-arg-report = ইমপোর্ট রিপোর্টও (JSON) লিখুন: ক্ষতি, বিকল্প, কভারেজ
cli-arg-no-system-fonts = hifi মোডে, উপস্থাপনার ফন্ট সিস্টেম ফন্টে খুঁজবেন না
cli-arg-reference = hifi মোডে, প্রতিটি স্লাইডকে উপস্থাপনার রেফারেন্স রেন্ডারের সঙ্গে তুলনা করুন: auto (ডিফল্ট: [import] witness, না থাকলে office2pdf), office2pdf, soffice (LibreOffice) বা না (none)

cli-cmd-replay = একটি দৃশ্যপটের প্রম্পট একজন এজেন্টের সাথে ধাপে ধাপে আবার চালায়
cli-cmd-replay-run = দৃশ্যপটের ধাপগুলো একজন এজেন্টের সাথে আবার চালায়: প্রতিটি ধাপের স্লাইডের ছবি, চেকপয়েন্ট, উত্তর ও খরচ
cli-arg-replay-scenario = দৃশ্যপট ফাইল (scenario.toml)
cli-arg-replay-agent = সেটিংসের এজেন্ট প্রিসেট, ঐচ্ছিক মডেলসহ (প্রিসেট:মডেল); + দিয়ে যুক্ত দুটি (সরল+জটিল) হলে টার্ন রাউটার তাদের মধ্যে বেছে নেয়; ডিফল্ট: সেটিংসের লক্ষ্য
cli-arg-replay-steps = আবার চালানোর ধাপ: 23..60, 23 বা 23..
cli-arg-replay-from = এই ধাপ থেকে শেষ পর্যন্ত চালায়, --base-এর চেকপয়েন্ট থেকে আবার শুরু করে
cli-arg-replay-base = আগের একটি রানের এজেন্ট ফোল্ডার, যার চেকপয়েন্ট থেকে আবার শুরু হয়
cli-arg-replay-variant = যে ফোল্ডারের instructions/ ও packs/ রানের জন্য ইনস্টল হয়
cli-arg-replay-keep-pins = শুরুর ডেক বা চেকপয়েন্টের পিন করা প্যাক ও থিম রাখুন, প্রথম ধাপের আগে লাইব্রেরির বর্তমান সংস্করণে না নিয়ে
cli-arg-replay-fulfilment-judge = রানের পূরণ-বিচারক, preset বা preset:model আকারে; তার preset-কে confine ঘোষণা করতে হবে; না দিলে বন্ধ, অ্যাপের সেটিং থেকে কখনও নেওয়া হয় না
cli-arg-replay-out = রানগুলোর ফোল্ডার; ডিফল্ট: দৃশ্যপটের পাশে runs/
cli-arg-replay-step-timeout = প্রতিটি ধাপের জন্য সময়, মিলিসেকেন্ডে
cli-cmd-replay-judge = একটি রান ফোল্ডার জায়গাতেই, রুব্রিক অনুযায়ী আবার মূল্যায়ন করুন
cli-arg-replay-run-dir = মূল্যায়নের রানের এজেন্ট ফোল্ডার
cli-arg-replay-judge-final-only = শুধু চূড়ান্ত ডেক বিচার করুন; ধাপগুলোর পুরনো রায় মুছে ফেলা হয়
cli-arg-replay-judge = বিচারকের কমান্ড, শেল লাইনের মতো ভাগ করা হয় কিন্তু কখনো শেল দিয়ে চালানো হয় না; ডিফল্ট: claude -p
cli-arg-replay-judge-model = ডিফল্ট বিচারক কমান্ডের মডেল
cli-arg-replay-judge-samples = প্রতি পাসে বিচারকের কল, গড় করা হয় (অন্তত 1)
cli-arg-replay-final-judge-samples = চূড়ান্ত ডেকে বিচারকের কল, গড় করা (ডিফল্ট: --judge-samples)
cli-arg-replay-judge-timeout = প্রতিটি ধাপের জন্য বিচারককে দেওয়া সময়, সেকেন্ডে
cli-arg-replay-final-judge-timeout = চূড়ান্ত ডেকের জন্য বিচারককে দেওয়া সময়, সেকেন্ডে
cli-arg-replay-no-judge = রানটি মূল্যায়ন করবেন না
cli-replay-step = ধাপ { $step } { $seconds } সেকেন্ডে শেষ, পরিবর্তিত স্লাইড: { $changed }
cli-replay-packs-updated = শুরুতে প্যাক ও থিমের আপডেট গ্রহণ করা হয়েছে, সরানো পিন: { $count }
cli-replay-model-not-used = { $used ->
    [none] এজেন্ট মডেল বাছাইয়ের সুযোগ দেয় না: মডেল { $asked } ব্যবহার হয়নি।
   *[other] এজেন্ট { $asked } নয়, মডেল { $used }-এ চলেছে: এজেন্ট যে মডেল id দেয় তা দিন।
}
cli-replay-done = রান { $dir }-এ লেখা হয়েছে। ধাপ: { $steps }, জানা খরচ: { $cost } USD, অজানা খরচের ধাপ: { $unknown }, চিহ্নিত উত্তর: { $flagged }
cli-replay-judge-step = ধাপ { $step } মূল্যায়িত: { $headline }/5
cli-replay-judge-step-unjudged = ধাপ { $step } মূল্যায়িত হয়নি: { $reason }
cli-replay-judge-final = চূড়ান্ত ডেক মূল্যায়িত: { $headline }/5
cli-replay-judge-final-unjudged = চূড়ান্ত ডেক মূল্যায়িত হয়নি: { $reason }
cli-replay-judged = রান { $dir } আবার মূল্যায়িত। জানা খরচ: { $cost } USD, অজানা খরচের পাস: { $unknown }
cli-replay-no-manifest = প্যাক ফোল্ডারে manifest.json নেই
cli-replay-stack-closed = পালা শেষ হওয়ার আগে এজেন্ট ইভেন্ট পাঠানো বন্ধ করেছে
cli-replay-no-tab = আবার চালানোর ওয়ার্কস্পেসে কোনো ট্যাব নেই
cli-replay-error-read = { $path } পড়া যাচ্ছে না: { $message }
cli-replay-error-toml = { $path } বৈধ দৃশ্যপট নয়: { $message }
cli-replay-error-missing-file = ধাপ { $step }-এর ফাইল { $path } পাওয়া যায়নি
cli-replay-error-path-outside-scenario = ধাপ { $step }-এর পথ { $path } দৃশ্যপট ফোল্ডারের বাইরে
cli-replay-error-unsorted-steps = ধাপ { $step } ক্রমের বাইরে: ধাপের নম্বর বাড়তে হবে
cli-replay-error-empty-scenario = দৃশ্যপট { $path }-এ কোনো ধাপ নেই
cli-replay-error-bad-range = অবৈধ ধাপের পরিসর “{ $text }”: প্রত্যাশিত 23..60, 23 বা 23..
cli-replay-error-bad-weights = অবৈধ স্কোর ওজন: { $reason }
cli-replay-error-unanswered-ask = কোনো নিয়ম বা ডিফল্ট এজেন্টের প্রশ্ন “{ $question }”-এর উত্তর দেয় না
cli-replay-error-choice-not-offered = “{ $question }”-এর উত্তর তার বিকল্পগুলোর মধ্যে নেই: { $labels }
cli-replay-error-rule-kind-mismatch = “{ $question }”-এর জন্য নিয়ম { $rule } { $field } নির্ধারণ করে, যা { $ask } ধরনের প্রশ্ন গ্রহণ করে না
cli-replay-error-bad-agent = অবৈধ এজেন্ট “{ $text }”: প্রত্যাশিত প্রিসেট, প্রিসেট:মডেল, বা + দিয়ে যুক্ত দুটি
cli-replay-error-run-record-invalid = অবৈধ রান রেকর্ড { $path }: { $message }
cli-replay-error-write = { $path }-এ লেখা যাচ্ছে না: { $message }
cli-replay-error-unknown-preset = কোনো এজেন্ট প্রিসেট “{ $preset }” নেই; পরিচিত প্রিসেট: { $known }
cli-replay-error-pack-refused = প্যাক { $pack } প্রত্যাখ্যাত: { $diagnostics }
cli-replay-error-out-dir-tracked = আউটপুট ফোল্ডার { $path } একটি git রিপোজিটরিতে আছে এবং উপেক্ষিত নয়: এটি .gitignore-এ যোগ করুন বা অন্য ফোল্ডার বেছে নিন
cli-replay-error-out-dir-check = git আউটপুট ফোল্ডার { $path } ট্র্যাক করে কিনা জানা যাচ্ছে না: { $message }
cli-replay-error-missing-checkpoint = আবার শুরু করা যাচ্ছে না: ধাপ { $step }-এর চেকপয়েন্ট নেই ({ $path })
cli-replay-error-step-failed = ধাপ { $step } ব্যর্থ: { $error }; run.json সম্পন্ন ধাপগুলো রাখে
cli-replay-error-theme-refused = থিম “{ $theme }” প্রয়োগ করা যাচ্ছে না: { $message }
cli-replay-error-pack-update-refused = শুরুর ডেক একটি প্যাক বা থিম আপডেট প্রত্যাখ্যান করেছে: { $message }
cli-replay-error-no-step-in-range = { $range }-এ দৃশ্যপটের কোনো ধাপ নেই
cli-replay-error-run-exists = রান ফোল্ডার { $path } আগে থেকেই আছে
cli-replay-error-verdict-parse = বিচারকের উত্তর বৈধ রায় নয়: { $message }
cli-replay-error-judge-error = বিচারক ব্যর্থ হয়েছে: { $message }
cli-replay-error-judge-timeout = বিচারক { $seconds } s এর মধ্যে উত্তর দেয়নি
cli-replay-error-child-timeout = কমান্ড { $seconds } s এর মধ্যে শেষ হয়নি
cli-replay-error-child-failed = কমান্ড ব্যর্থ হয়েছে ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = কমান্ড { $limit } বাইটের বেশি লিখেছে
cli-replay-error-child-spawn = { $program } চালু করা যাচ্ছে না: { $message }
cli-replay-error-bad-judge-command = অবৈধ বিচারক কমান্ড “{ $text }”: { $message }
cli-replay-error-judge-not-found = বিচারক প্রোগ্রাম { $program } পাওয়া যায়নি
cli-replay-error-scenario-mismatch = রান { $run } দৃশ্যপট { $scenario } এর রান নয়: { $reason }
cli-replay-error-duplicate-agent = এজেন্ট { $agent } দুইবার দেওয়া হয়েছে: প্রতিটি এজেন্টের নিজস্ব রান ফোল্ডার দরকার
cli-replay-error-agents-failed = ব্যর্থ এজেন্ট: { $agents }
cli-replay-error-router-unavailable = টার্ন রাউটার চালানো যাচ্ছে না: { $message }
cli-cmd-replay-compare = রানগুলো একটি HTML পৃষ্ঠায় পাশাপাশি তুলনা করুন: স্কোর, প্রথম রানের সঙ্গে পার্থক্য, খরচ ও স্লাইডের ছবি
cli-arg-replay-compare-runs = তুলনার রানগুলোর এজেন্ট ফোল্ডার (অন্তত দুটি); প্রথমটি পার্থক্যের মানদণ্ড
cli-arg-replay-compare-out = যে HTML ফাইল লেখা হবে; ডিফল্ট: প্রথম রানের ফোল্ডারের পাশে compare.html
cli-replay-compare-row = { $agent }: সামগ্রিক স্কোর { $headline } (প্রথমটির তুলনায় { $delta }), ধাপের গড় { $steps }, খরচ { $cost } USD, অজানা খরচের পাস: { $unknown }, চিহ্নিত উত্তর: { $flagged }
cli-replay-compare-routes = { $agent }: সরল { $simple }/{ $routed }, { $fallbacks ->
    [one] ফলব্যাক { $fallbacks }টি
   *[other] ফলব্যাক { $fallbacks }টি
}
cli-replay-compare-cache = { $agent }: ইনপুটের { $share } % প্রম্পট ক্যাশ থেকে পড়া হয়েছে
cli-replay-compare-cache-unknown = { $agent }: ক্যাশ থেকে পড়ার অংশ অজানা (ক্যাশ গণনা ছাড়া একটি ধাপ)
cli-replay-compared = তুলনা { $path }-এ লেখা হয়েছে
cli-replay-agent-failed = { $agent } ব্যর্থ হয়েছে: { $error }
cli-replay-error-compare-too-few = তুলনা করতে অন্তত দুটি রান দরকার
cli-replay-error-compare-mismatch = এই রানগুলো তুলনা করা যাবে না: এগুলো { $field }-এ আলাদা
replay-report-started = শুরু { $at }
replay-report-judge = মূল্যায়নকারী { $model } · রুব্রিক { $rubric }
replay-report-not-judged = মূল্যায়ন হয়নি
replay-report-resumed = ধাপ { $step } থেকে পুনরায় শুরু, চেকপয়েন্ট { $checkpoint }, রান { $run }
replay-report-totals = মোট
replay-report-cost = খরচ { $cost } USD
replay-report-unknown-turns = অজানা খরচের { $unknown } পাস
replay-report-duration-flagged = সময় { $seconds } সে · চিহ্নিত উত্তর: { $flagged }
replay-report-seconds = { $seconds } সে
replay-report-cache = ক্যাশ থেকে পড়া { $share } %
replay-report-fulfilment = { $agent }: পূরণ-বিচারকের খরচ { $cost } USD (এজেন্ট ও বিচারকের খরচের { $share } %, { $unknown }টির খরচ অজানা), ঘাটতি পাওয়া গেছে { $found }, কিছু নয় { $nothing }, ব্যর্থ { $failed }, অচেনা { $other }
replay-report-step = ধাপ { $id }
replay-report-skipped = বাদ দেওয়া
replay-report-manual-edit = হাতে সম্পাদনা
replay-report-step-unknown = (ধাপটি দৃশ্যকল্পে নেই)
replay-report-reference-text = রেফারেন্স লেখা
replay-report-reference = রেফারেন্স
replay-report-substitutions = প্রতিস্থাপন
replay-report-slides = স্লাইড
replay-report-judge-title = মূল্যায়ন
replay-report-answers = উত্তর
replay-report-warning = সতর্কতা: { $text }
replay-report-stopped = থামানো হয়েছে: { $reason }
replay-report-error = ত্রুটি: { $text }
replay-report-deck = ডেক
replay-report-final-deck = চূড়ান্ত ডেক
replay-report-verdict = স্কোর { $headline }/5 · বিস্তার { $spread } · নমুনা { $samples }
replay-report-sample = নমুনা { $n }
replay-report-slide-comment = স্লাইড { $slide }: { $comment }
replay-report-unjudged = মূল্যায়ন হয়নি: { $reason }
replay-report-raw-output = মূল্যায়নকারীর কাঁচা আউটপুট
replay-report-layout-richness = লেআউটের সমৃদ্ধি
replay-report-widget-craft = উইজেটের মান
replay-report-hierarchy-polish = শ্রেণিক্রমের পরিমার্জন
replay-report-defects = ত্রুটি
replay-report-instruction-fidelity = নির্দেশ মানা
replay-report-fact-fidelity = তথ্যের নির্ভুলতা
replay-report-picture-unavailable = { $caption } (ছবি নেই)
replay-report-flagged = চিহ্নিত (ডিফল্ট)
replay-report-comparison = তুলনা
replay-report-comparison-title = তুলনা - { $scenario }
replay-report-vs-first = প্রথম রানের তুলনায় স্কোর
replay-report-col-agent = এজেন্ট
replay-report-col-headline = স্কোর
replay-report-col-steps-mean = ধাপের গড়
replay-report-col-cost = খরচ (USD)
replay-report-col-duration = সময়
replay-report-col-flagged = চিহ্নিত উত্তর
replay-report-col-routes = রুট
replay-report-routes = সরল { $simple }/{ $routed }, { $fallbacks ->
    [one] ফলব্যাক { $fallbacks }টি
   *[other] ফলব্যাক { $fallbacks }টি
}
replay-report-col-lint = স্লাইড যাচাই
replay-report-col-cache = ক্যাশ থেকে পড়া
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] স্লাইড যাচাই: কোনো সমস্যা নেই
   *[other] স্লাইড যাচাই: { $counts }
}
replay-report-lint-blocking = { $errors } বাধাদায়ক
replay-report-step-missing = এই রানে ধাপটি নেই
replay-report-final-decks = চূড়ান্ত ডেক
replay-report-cost-unknown = { $cost } (+অজানা খরচের { $unknown } পাস)
replay-report-train-title = প্রশিক্ষণ
replay-report-train-best = সেরা ভ্যারিয়েন্ট { $path }
replay-report-train-curve = প্রতি পুনরাবৃত্তিতে প্রশিক্ষণ স্কোর
replay-report-train-iterations = পুনরাবৃত্তি
replay-report-train-col-train = { $agent } প্রশিক্ষণ
replay-report-train-col-holdout = { $agent } যাচাই
replay-report-train-col-kept = রাখা হয়েছে
replay-report-train-col-reason = কারণ
replay-report-train-col-rationale = যুক্তি
replay-report-train-diff = শুরুর ভ্যারিয়েন্টের তুলনায় সেরা ভ্যারিয়েন্ট
replay-report-train-binary = বাইনারি ফাইল, দেখানো হয়নি
replay-report-train-unchanged = সেরা ভ্যারিয়েন্টই শুরুর ভ্যারিয়েন্ট
cli-replay-error-variant-layout = ভ্যারিয়েন্ট { $path } প্রত্যাখ্যাত: { $reason }
cli-replay-error-bad-train-config = অবৈধ প্রশিক্ষণ বিকল্প: { $reason }
cli-replay-error-baseline-failed = ভিত্তি রিপ্লে কোনো স্কোর দেয়নি: { $reason }
cli-replay-error-train-not-resumable = প্রশিক্ষণ আবার শুরু করা যাচ্ছে না: { $reason ->
       [no-setup] train.json ফাইলটি --resume-এর আগের এবং এতে কোনো সেটআপ লেখা নেই
       [older-format] train.json ফাইলটি একটি পুরোনো সংস্করণ লিখেছে, যার স্কোর এই সংস্করণ পড়তে পারে না
       [scenario-differs] দৃশ্যপটটি প্রশিক্ষণেরটি থেকে আলাদা
       [train-range-differs] প্রশিক্ষণ পরিসরটি লেখা পরিসর থেকে আলাদা
       [holdout-range-differs] যাচাই পরিসরটি প্রশিক্ষণেরটি থেকে আলাদা
       [start-variant-differs] শুরুর ভ্যারিয়েন্টটি প্রশিক্ষণেরটি থেকে আলাদা
       [judge-differs] মূল্যায়নকারী প্রশিক্ষণেরটি থেকে আলাদা
       [judge-samples-differ] মূল্যায়নকারীর নমুনার সংখ্যা প্রশিক্ষণেরটি থেকে আলাদা
       [final-judge-samples-differ] চূড়ান্ত উপস্থাপনায় মূল্যায়নকারীর নমুনার সংখ্যা প্রশিক্ষণেরটি থেকে আলাদা
       [rubric-differs] রুব্রিকটি প্রশিক্ষণেরটি থেকে আলাদা
       [pins-frozen-in-training] প্রশিক্ষণ তার পিন স্থির রেখেছিল: --keep-pins দিয়ে আবার চালু করুন
       [pins-adopted-in-training] প্রশিক্ষণ লাইব্রেরির পিন নিয়েছিল: --keep-pins ছাড়া আবার চালু করুন
       [train-base-differs] যে চেকপয়েন্ট থেকে প্রশিক্ষণ পরিসর শুরু হয় তা লেখা চেকপয়েন্ট থেকে আলাদা
       [holdout-base-differs] যে চেকপয়েন্ট থেকে যাচাই পরিসর শুরু হয় তা প্রশিক্ষণেরটি থেকে আলাদা
       [agents-differ] এজেন্টরা প্রশিক্ষণের এজেন্টদের থেকে আলাদা
       [baseline-scores-missing] প্রশিক্ষণের ভিত্তি স্কোর নেই
       [scores-mismatch] প্রশিক্ষণের স্কোর তার এজেন্টদের সঙ্গে মেলে না
       [note-missing] নোট { $path } নেই
      *[best-variant-changed] সেরা ভ্যারিয়েন্ট { $path } রাখার পর বদলে গেছে
    }
cli-replay-error-unknown-cost = { $turns }টি টার্ন বা কলের খরচ অজানা: প্রশিক্ষণ চালিয়ে যেতে --allow-unknown-cost দিন
cli-replay-error-optimizer-wrote-outside = অপ্টিমাইজার তার ভ্যারিয়েন্ট ফোল্ডারের বাইরে { $path } বদলেছে: প্রশিক্ষণ থামানো হয়েছে
cli-replay-error-optimizer-failed = অপ্টিমাইজার ব্যর্থ: { $message }
cli-replay-error-child-io = { $program }-এর আউটপুট পড়া যাচ্ছে না: { $message }
cli-replay-error-guard-too-many-files = প্রশিক্ষণের সময় নজরে রাখার জন্য { $root }-এ { $limit }টির বেশি এন্ট্রি আছে
cli-replay-error-judge-samples-too-few = প্রশিক্ষণে চূড়ান্ত ডেকের কমপক্ষে 2টি বিচারক নমুনা লাগে, { $samples }টি নয়
cli-replay-error-base-step-failed = ভিত্তি রান { $path }-এর ধাপ { $step } ব্যর্থ: সেখান থেকে আবার শুরু করা যায় না
cli-cmd-replay-train = নির্দেশনা ও প্যাক ভ্যারিয়েন্ট প্রশিক্ষণ দিন: অপ্টিমাইজার প্রস্তাব করে, রিপ্লে ও বিচারক নম্বর দেয়
cli-arg-replay-train-base = আগের এক রানের এজেন্ট ফোল্ডার, যার চেকপয়েন্ট থেকে দুই পরিসরই আবার শুরু হয়
cli-arg-replay-train-train = যে ধাপগুলোতে ভ্যারিয়েন্ট প্রশিক্ষিত হয়: 23..60, 23 বা 23..
cli-arg-replay-train-holdout = আলাদা রাখা ধাপ, ভ্যারিয়েন্ট পিছিয়ে যায় না তা যাচাই করতে
cli-arg-replay-train-iterations = ভিত্তির পরে সর্বোচ্চ পুনরাবৃত্তি
cli-arg-replay-train-max-cost = USD-তে খরচের সীমা: পৌঁছালে আর কোনো পুনরাবৃত্তি শুরু হয় না
cli-arg-replay-train-out = প্রশিক্ষণের ফোল্ডার; ডিফল্ট: পরিস্থিতির পাশে train/
cli-arg-replay-train-variant = শুরুর ভ্যারিয়েন্ট ফোল্ডার (instructions/ ও packs/); ডিফল্ট: অন্তর্নির্মিত নির্দেশনা
cli-arg-replay-train-optimizer = অপ্টিমাইজার কমান্ড, শেল লাইনের মতো ভাগ করা কিন্তু কখনো শেলে চালানো হয় না; ডিফল্ট: claude -p
cli-arg-replay-train-optimizer-timeout = প্রতিটি প্রস্তাবের জন্য অপ্টিমাইজারকে দেওয়া সময়, সেকেন্ডে
cli-arg-replay-train-final-judge-samples = প্রতিটি পরিসরের চূড়ান্ত ডেকে বিচারকের কল, গড় করা (কমপক্ষে 2)
cli-arg-replay-train-allow-unknown-cost = কিছু কল খরচ না জানালেও প্রশিক্ষণ চালিয়ে যান
cli-arg-replay-train-resume = আউটপুট ফোল্ডারে থাকা প্রশিক্ষণ আবার শুরু করুন, এর সম্পূর্ণ ও মূল্যায়িত রানগুলো পুনরায় ব্যবহার করে
cli-replay-train-done = প্রশিক্ষণ { $dir }-এ লেখা হয়েছে। পুনরাবৃত্তি: { $iterations }, সেরা ভ্যারিয়েন্ট: { $best }, জানা খরচ: { $cost } USD, অজানা খরচের কল: { $unknown }
cli-replay-error-bad-optimizer-command = অবৈধ অপটিমাইজার কমান্ড “{ $text }”: { $message }
cli-replay-error-optimizer-not-found = অপটিমাইজার প্রোগ্রাম { $program } পাওয়া যায়নি
