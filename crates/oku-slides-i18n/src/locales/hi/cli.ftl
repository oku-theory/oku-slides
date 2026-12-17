cli-reading = { $path } पढ़ा जा रहा है
cli-invalid-deck = अमान्य प्रेज़ेंटेशन: { $path }
cli-deck-valid = मान्य प्रेज़ेंटेशन: { $slides } स्लाइड
cli-deck-issue = समस्या { $code }: { $issue }
cli-rendered = { $pages } पेज → { $out } (कंपाइलेशन { $compile }, SVG { $svg })
cli-asset-added = एसेट { $path } → { $id }
cli-saved = { $path }: { $pages } पेज, PDF { $pdf } KB, स्रोत { $sources } KB
cli-opened = { $path }: { $slides } स्लाइड, { $assets } एसेट, { $fonts } फ़ॉन्ट
cli-extracted = { $dir } में निकाला गया
cli-knowledge-extracted = ज्ञान: { $dir } में { $files } फ़ाइलें, { $images } चित्र
cli-stripped = { $path }: स्रोतों के बिना कॉपी
cli-pdf-modified = Oku Slides के बाद PDF को किसी अन्य टूल ने बदला है
cli-tag-bases-unsaved = { $path }: टैग किए गए संस्करणों { $tags } के डेटा के बिना सहेजा गया: इस फ़ाइल में उन टैग पर उन्हें पढ़ना विफल होगा
cli-iterations = --iterations 0 से बड़ा होना चाहिए
cli-no-block = प्रेज़ेंटेशन में संपादित करने के लिए कोई ब्लॉक नहीं है
cli-blob-missing = स्रोत ब्लॉब नहीं मिला
cli-roundtrip-mismatch = दोबारा पढ़ा गया प्रेज़ेंटेशन सहेजे गए से अलग है
cli-bench-world = वातावरण बनाना (फ़ॉन्ट)          { $time }
cli-bench-first = पहला कंपाइलेशन                  { $time }  ({ $pages } पेज)
cli-bench-same = बिना बदलाव पुनः कंपाइलेशन       { $time }
cli-bench-edited-text = संपादित टेक्स्ट { $n }
cli-bench-edit = set_text के बाद पुनः कंपाइलेशन  { $time }
cli-bench-svg = हर स्लाइड का SVG                { $time }  ({ $each } प्रति स्लाइड)
cli-bench-pdf = PDF एक्सपोर्ट                    { $time }  ({ $size } KB)
cli-bench-embed = स्रोत ब्लॉब एम्बेड करना          { $time }
cli-bench-extract = ब्लॉब वापस पढ़ना                { $time }
cli-bench-roundtrip = प्रेज़ेंटेशन राउंड ट्रिप         समान
cli-bench-history = इतिहास का कदम                 औसतन { $mean } ms, p50 { $p50 } ms
cli-serving = Oku Slides (dev) http://{ $host }:{ $port } पर
cli-serving-token = { $url } खोलें (टोकन सर्वर रुकने तक मान्य है)
cli-models-dir = डिक्टेशन मॉडल: { $dir }
cli-stopped = सर्वर बंद हुआ
cli-not-found = नहीं मिला
cli-bad-request = अमान्य अनुरोध: { $reason }
cli-sse-full = पहले से ही बहुत सारे इवेंट स्ट्रीम खुले हैं
cli-forbidden = अनुरोध अस्वीकृत: यह स्थानीय इंटरफ़ेस से नहीं आया
cli-unauthorized = अनुरोध अस्वीकृत: एक्सेस टोकन नहीं है या गलत है
cli-exposed = { $host } पर सुन रहा है: सर्वर नेटवर्क से पहुँच योग्य है; केवल वे क्लाइंट सेवा पाते हैं जो इस बार चलाने का टोकन देते हैं। नेटवर्क की ज़रूरत न हो तो [serve] host को 127.0.0.1 पर रखें
cli-imported = { $path }: { $slides ->
       [one] { $slides } स्लाइड
      *[other] { $slides } स्लाइड
    }, { $pages ->
       [one] { $pages } पेज
      *[other] { $pages } पेज
    }, { $losses ->
       [one] { $losses } हानि
      *[other] { $losses } हानियाँ
    }, { $requests ->
       [one] { $requests } विजेट अनुरोध
      *[other] { $requests } विजेट अनुरोध
    }
cli-import-write-failed = आयात किया गया डेक { $path } लिखा नहीं जा सका
cli-import-hifi-no-target = --pack और --theme केवल retrofit मोड के लिए हैं: उच्च-निष्ठा आयात (--mode hifi) अपना पैक और थीम ख़ुद बनाता है
cli-import-reference-hifi-only = --reference hifi मोड का हिस्सा है: retrofit आयात की तुलना संदर्भ रेंडर से नहीं होती
cli-import-scored = { $witness } से दृश्य अंतर: औसत { $mean }, { $threshold } से ऊपर { $above ->
    [0] कोई स्लाइड नहीं
    [one] { $above } स्लाइड
   *[other] { $above } स्लाइड
}
cli-import-unscored = { $reason }

cli-about = Oku Slides प्रेज़ेंटेशन रेंडर और संग्रहीत करें
cli-arg-fonts = अतिरिक्त फ़ॉन्ट फ़ोल्डर (TTF/OTF); डिफ़ॉल्ट: सेटिंग्स में paths.fonts
cli-cmd-check = प्रेज़ेंटेशन और उसका ज्ञान-आधार जाँचें
cli-arg-deck = प्रेज़ेंटेशन (JSON या .oku-slides.pdf)
cli-cmd-render = हर स्लाइड को एलिमेंट बॉक्स के साथ SVG में रेंडर करें
cli-arg-input = deck.json या .oku-slides.pdf फ़ाइल
cli-arg-out = आउटपुट फ़ोल्डर
cli-arg-theme = प्रेज़ेंटेशन की थीम बदलें: बिल्ट-इन या लाइब्रेरी की थीम, नेमस्पेस, आईडी या नाम से
cli-cmd-save = प्रेज़ेंटेशन को .oku-slides.pdf (PDF + स्रोत ब्लॉब) के रूप में सहेजें
cli-arg-output = लिखी जाने वाली फ़ाइल
cli-arg-assets = एसेट फ़ोल्डर: हर फ़ाइल एक sha256:… एसेट बनती है
cli-arg-embed-fonts = --fonts के फ़ॉन्ट भी स्रोतों में एम्बेड करें
cli-cmd-open = .oku-slides.pdf फिर से खोलें: प्रेज़ेंटेशन, उसके एसेट और ज्ञान आधार निकालें
cli-arg-extract = वह फ़ोल्डर जिसमें deck.json, assets/, fonts/ और ज्ञान आधार (knowledge/) लिखे जाएँ; मौजूदा फ़ाइलें अधिलेखित होती हैं, कोई हटाई नहीं जाती
cli-cmd-strip = .oku-slides.pdf को उसके स्रोत ब्लॉब के बिना कॉपी करें
cli-cmd-bench = कंपाइलेशन और एक्सपोर्ट समय मापें
cli-arg-iterations = प्रति चरण माप
cli-cmd-schema = ऑपरेशनों का JSON स्कीमा प्रिंट करें
cli-cmd-serve = डेवलपमेंट सर्वर: ब्राउज़र में इंटरफ़ेस, Tauri के बिना
cli-arg-serve-input = खोलने के लिए प्रेज़ेंटेशन (.oku-slides.pdf या .json)
cli-arg-port = पोर्ट; डिफ़ॉल्ट: सेटिंग्स में serve.port
cli-arg-ui = बने हुए इंटरफ़ेस का फ़ोल्डर (ui/dist)
cli-cmd-usage = प्रस्तुतियों में दर्ज एजेंट उपयोग का योग करता है
cli-arg-usage-decks = प्रस्तुतियाँ (.oku-slides.pdf या JSON); कई में मिला एक टर्न एक बार गिना जाता है
cli-arg-usage-by = पंक्तियों को दिन, महीना, मॉडल, एजेंट, टैब या प्रस्तुति के अनुसार समूहित करें (UTC दिन)
cli-arg-usage-since = रखा गया पहला UTC दिन (YYYY-MM-DD)
cli-arg-usage-until = रखा गया अंतिम UTC दिन (YYYY-MM-DD)
cli-arg-usage-json = रिपोर्ट को JSON के रूप में प्रिंट करें
cli-cmd-import = PowerPoint प्रेज़ेंटेशन (.pptx) को .oku-slides.pdf के रूप में आयात करें
cli-arg-pptx = PowerPoint प्रेज़ेंटेशन (.pptx)
cli-arg-mode = retrofit: मौजूदा टेम्पलेट पैक और थीम पर सामग्री; hifi: हूबहू प्रति, उसके लिए बनाए गए पैक और थीम पर
cli-arg-pack = retrofit के लिए लेआउट पैक (नेमस्पेस, आईडी या फ़ोल्डर); दोहराया जा सकता है, डिफ़ॉल्ट essentiel
cli-arg-import-theme = लक्ष्य थीम: बिल्ट-इन या लाइब्रेरी की थीम, नेमस्पेस, आईडी या नाम से; डिफ़ॉल्ट: डिफ़ॉल्ट थीम
cli-arg-report = आयात रिपोर्ट (JSON) भी लिखें: हानियाँ, विकल्प, कवरेज
cli-arg-no-system-fonts = hifi मोड में, प्रस्तुति के फ़ॉन्ट सिस्टम फ़ॉन्ट में न खोजें
cli-arg-reference = hifi मोड में, हर स्लाइड की तुलना प्रस्तुति के संदर्भ रेंडर से करें: auto (डिफ़ॉल्ट: [import] witness, नहीं तो office2pdf), office2pdf, soffice (LibreOffice) या नहीं (none)

cli-cmd-replay = किसी परिदृश्य के प्रॉम्प्ट को एजेंट के साथ चरण-दर-चरण फिर से चलाता है
cli-cmd-replay-run = परिदृश्य के चरणों को एक एजेंट के साथ फिर से चलाता है: हर चरण की स्लाइड छवियाँ, चेकपॉइंट, उत्तर और लागत
cli-arg-replay-scenario = परिदृश्य फ़ाइल (scenario.toml)
cli-arg-replay-agent = सेटिंग्स का एजेंट प्रीसेट, वैकल्पिक मॉडल के साथ (प्रीसेट:मॉडल); + से जुड़े दो (सरल+जटिल) होने पर टर्न राउटर उनमें से चुनता है; डिफ़ॉल्ट: सेटिंग्स के लक्ष्य
cli-arg-replay-steps = फिर से चलाने वाले चरण: 23..60, 23 या 23..
cli-arg-replay-from = इस चरण से अंत तक चलाएँ, --base के चेकपॉइंट से आगे बढ़ते हुए
cli-arg-replay-base = पिछले रन का एजेंट फ़ोल्डर, जिसके चेकपॉइंट से रीप्ले आगे बढ़ता है
cli-arg-replay-variant = वह फ़ोल्डर जिसके instructions/ और packs/ रन के लिए इंस्टॉल होते हैं
cli-arg-replay-keep-pins = शुरुआती डेक या चेकपॉइंट के पिन किए पैक और थीम रखें, पहले चरण से पहले उन्हें लाइब्रेरी के मौजूदा संस्करण पर ले जाने के बजाय
cli-arg-replay-fulfilment-judge = रन का पूर्ति-निर्णायक, preset या preset:model के रूप में; उसके preset को confine घोषित करना होगा; न दिया जाए तो बंद, ऐप की सेटिंग से कभी नहीं लिया जाता
cli-arg-replay-out = रन का फ़ोल्डर; डिफ़ॉल्ट: परिदृश्य के पास runs/
cli-arg-replay-step-timeout = हर चरण को दिया गया समय, मिलीसेकंड में
cli-cmd-replay-judge = किसी रन फ़ोल्डर को उसी जगह, रूब्रिक के अनुसार फिर से आँकें
cli-arg-replay-run-dir = आँके जाने वाले रन का एजेंट फ़ोल्डर
cli-arg-replay-judge-final-only = केवल अंतिम डेक का मूल्यांकन करें; चरणों के पुराने निर्णय हटा दिए जाते हैं
cli-arg-replay-judge = जज कमांड, शेल पंक्ति की तरह बाँटी जाती है पर कभी शेल से नहीं चलती; डिफ़ॉल्ट: claude -p
cli-arg-replay-judge-model = डिफ़ॉल्ट जज कमांड का मॉडल
cli-arg-replay-judge-samples = हर पास में जज कॉल, औसत लिया जाता है (कम से कम 1)
cli-arg-replay-final-judge-samples = अंतिम डेक पर निर्णायक कॉल, औसत (डिफ़ॉल्ट: --judge-samples)
cli-arg-replay-judge-timeout = हर चरण के लिए जज को दिया गया समय, सेकंड में
cli-arg-replay-final-judge-timeout = अंतिम डेक के लिए जज को दिया गया समय, सेकंड में
cli-arg-replay-no-judge = रन को न आँकें
cli-replay-step = चरण { $step } { $seconds } सेकंड में पूरा हुआ, बदली गई स्लाइडें: { $changed }
cli-replay-packs-updated = शुरुआत में पैक और थीम अपडेट अपनाए गए, बदले गए पिन: { $count }
cli-replay-model-not-used = { $used ->
    [none] एजेंट मॉडल चुनने का विकल्प नहीं देता: मॉडल { $asked } इस्तेमाल नहीं हुआ।
   *[other] एजेंट मॉडल { $used } पर चला, { $asked } पर नहीं: ऐसा मॉडल id दें जो एजेंट देता है।
}
cli-replay-done = रन { $dir } में लिखा गया। चरण: { $steps }, ज्ञात लागत: { $cost } USD, अज्ञात लागत वाले चरण: { $unknown }, चिह्नित उत्तर: { $flagged }
cli-replay-judge-step = चरण { $step } आँका गया: { $headline }/5
cli-replay-judge-step-unjudged = चरण { $step } नहीं आँका गया: { $reason }
cli-replay-judge-final = अंतिम डेक आँका गया: { $headline }/5
cli-replay-judge-final-unjudged = अंतिम डेक नहीं आँका गया: { $reason }
cli-replay-judged = रन { $dir } फिर से आँका गया। ज्ञात लागत: { $cost } USD, अज्ञात लागत वाले पास: { $unknown }
cli-replay-no-manifest = पैक फ़ोल्डर में manifest.json नहीं है
cli-replay-stack-closed = बारी पूरी होने से पहले एजेंट ने इवेंट भेजना बंद कर दिया
cli-replay-no-tab = रीप्ले वर्कस्पेस में कोई टैब नहीं है
cli-replay-error-read = { $path } पढ़ा नहीं जा सकता: { $message }
cli-replay-error-toml = { $path } मान्य परिदृश्य नहीं है: { $message }
cli-replay-error-missing-file = चरण { $step } की फ़ाइल { $path } नहीं मिली
cli-replay-error-path-outside-scenario = चरण { $step } का पथ { $path } परिदृश्य फ़ोल्डर से बाहर है
cli-replay-error-unsorted-steps = चरण { $step } क्रम से बाहर है: चरण संख्याएँ बढ़ती होनी चाहिए
cli-replay-error-empty-scenario = परिदृश्य { $path } में कोई चरण नहीं है
cli-replay-error-bad-range = अमान्य चरण सीमा “{ $text }”: 23..60, 23 या 23.. अपेक्षित
cli-replay-error-bad-weights = अमान्य स्कोर भार: { $reason }
cli-replay-error-unanswered-ask = कोई नियम या डिफ़ॉल्ट एजेंट के प्रश्न “{ $question }” का उत्तर नहीं देता
cli-replay-error-choice-not-offered = “{ $question }” का उत्तर उसके विकल्पों में नहीं है: { $labels }
cli-replay-error-rule-kind-mismatch = “{ $question }” के लिए नियम { $rule } { $field } सेट करता है, जिसे { $ask } प्रकार का प्रश्न स्वीकार नहीं करता
cli-replay-error-bad-agent = अमान्य एजेंट “{ $text }”: प्रीसेट, प्रीसेट:मॉडल, या + से जुड़े दो अपेक्षित
cli-replay-error-run-record-invalid = अमान्य रन रिकॉर्ड { $path }: { $message }
cli-replay-error-write = { $path } में लिखा नहीं जा सकता: { $message }
cli-replay-error-unknown-preset = कोई एजेंट प्रीसेट “{ $preset }” नहीं; ज्ञात प्रीसेट: { $known }
cli-replay-error-pack-refused = पैक { $pack } अस्वीकृत: { $diagnostics }
cli-replay-error-out-dir-tracked = आउटपुट फ़ोल्डर { $path } एक git रिपॉज़िटरी में है और अनदेखा नहीं है: इसे .gitignore में जोड़ें या दूसरा फ़ोल्डर चुनें
cli-replay-error-out-dir-check = यह पता नहीं चल सका कि git आउटपुट फ़ोल्डर { $path } को ट्रैक करता है या नहीं: { $message }
cli-replay-error-missing-checkpoint = आगे नहीं बढ़ सकते: चरण { $step } का चेकपॉइंट नहीं है ({ $path })
cli-replay-error-step-failed = चरण { $step } विफल: { $error }; run.json पूरे हुए चरण रखता है
cli-replay-error-theme-refused = थीम “{ $theme }” लागू नहीं की जा सकती: { $message }
cli-replay-error-pack-update-refused = शुरुआती डेक ने पैक या थीम अपडेट अस्वीकार किया: { $message }
cli-replay-error-no-step-in-range = { $range } में परिदृश्य का कोई चरण नहीं
cli-replay-error-run-exists = रन फ़ोल्डर { $path } पहले से मौजूद है
cli-replay-error-verdict-parse = जज का उत्तर मान्य निर्णय नहीं है: { $message }
cli-replay-error-judge-error = जज विफल रहा: { $message }
cli-replay-error-judge-timeout = जज ने { $seconds } s में उत्तर नहीं दिया
cli-replay-error-child-timeout = कमांड { $seconds } s में समाप्त नहीं हुई
cli-replay-error-child-failed = कमांड विफल रही ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = कमांड ने { $limit } बाइट से अधिक लिखा
cli-replay-error-child-spawn = { $program } शुरू नहीं हो सका: { $message }
cli-replay-error-bad-judge-command = अमान्य जज कमांड “{ $text }”: { $message }
cli-replay-error-judge-not-found = जज प्रोग्राम { $program } नहीं मिला
cli-replay-error-scenario-mismatch = रन { $run } परिदृश्य { $scenario } का रन नहीं है: { $reason }
cli-replay-error-duplicate-agent = एजेंट { $agent } दो बार दिया गया है: हर एजेंट को अपना रन फ़ोल्डर चाहिए
cli-replay-error-agents-failed = विफल एजेंट: { $agents }
cli-replay-error-router-unavailable = टर्न राउटर नहीं चल सकता: { $message }
cli-cmd-replay-compare = रन को HTML पृष्ठ में अगल-बगल तुलना करें: स्कोर, पहले रन से अंतर, लागत और स्लाइड की तस्वीरें
cli-arg-replay-compare-runs = तुलना किए जाने वाले रन के एजेंट फ़ोल्डर (कम से कम दो); पहला अंतर का संदर्भ है
cli-arg-replay-compare-out = लिखी जाने वाली HTML फ़ाइल; डिफ़ॉल्ट: पहले रन के फ़ोल्डर के पास compare.html
cli-replay-compare-row = { $agent }: कुल स्कोर { $headline } (पहले की तुलना में { $delta }), चरणों का औसत { $steps }, लागत { $cost } USD, अज्ञात लागत वाले पास: { $unknown }, चिह्नित उत्तर: { $flagged }
cli-replay-compare-routes = { $agent }: सरल { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } फ़ॉलबैक
   *[other] { $fallbacks } फ़ॉलबैक
}
cli-replay-compare-cache = { $agent }: इनपुट का { $share } % प्रॉम्प्ट कैश से पढ़ा गया
cli-replay-compare-cache-unknown = { $agent }: कैश से पढ़ा गया हिस्सा अज्ञात (कैश गिनती के बिना एक चरण)
cli-replay-compared = तुलना { $path } में लिखी गई
cli-replay-agent-failed = { $agent } विफल रहा: { $error }
cli-replay-error-compare-too-few = तुलना के लिए कम से कम दो रन चाहिए
cli-replay-error-compare-mismatch = इन रन की तुलना नहीं हो सकती: ये { $field } में अलग हैं
replay-report-started = शुरू { $at }
replay-report-judge = मूल्यांकनकर्ता { $model } · रूब्रिक { $rubric }
replay-report-not-judged = आँका नहीं गया
replay-report-resumed = चरण { $step } से फिर शुरू, चेकपॉइंट { $checkpoint }, रन { $run }
replay-report-totals = कुल
replay-report-cost = लागत { $cost } USD
replay-report-unknown-turns = अज्ञात लागत वाले { $unknown } पास
replay-report-duration-flagged = अवधि { $seconds } से · चिह्नित उत्तर: { $flagged }
replay-report-seconds = { $seconds } से
replay-report-cache = कैश से पढ़ा { $share } %
replay-report-fulfilment = { $agent }: पूर्ति-निर्णायक की लागत { $cost } USD (एजेंट और निर्णायक की लागत का { $share } %, { $unknown } की लागत अज्ञात), कमी मिली { $found }, कुछ नहीं { $nothing }, विफल { $failed }, अपरिचित { $other }
replay-report-step = चरण { $id }
replay-report-skipped = छोड़ा गया
replay-report-manual-edit = हाथ से संपादन
replay-report-step-unknown = (चरण परिदृश्य में नहीं है)
replay-report-reference-text = संदर्भ पाठ
replay-report-reference = संदर्भ
replay-report-substitutions = प्रतिस्थापन
replay-report-slides = स्लाइड
replay-report-judge-title = मूल्यांकन
replay-report-answers = उत्तर
replay-report-warning = चेतावनी: { $text }
replay-report-stopped = रोका गया: { $reason }
replay-report-error = त्रुटि: { $text }
replay-report-deck = डेक
replay-report-final-deck = अंतिम डेक
replay-report-verdict = स्कोर { $headline }/5 · फैलाव { $spread } · नमूने { $samples }
replay-report-sample = नमूना { $n }
replay-report-slide-comment = स्लाइड { $slide }: { $comment }
replay-report-unjudged = आँका नहीं गया: { $reason }
replay-report-raw-output = मूल्यांकनकर्ता का कच्चा आउटपुट
replay-report-layout-richness = लेआउट की समृद्धि
replay-report-widget-craft = विजेट की गुणवत्ता
replay-report-hierarchy-polish = पदानुक्रम की सफ़ाई
replay-report-defects = दोष
replay-report-instruction-fidelity = निर्देशों का पालन
replay-report-fact-fidelity = तथ्यों की सटीकता
replay-report-picture-unavailable = { $caption } (चित्र उपलब्ध नहीं)
replay-report-flagged = चिह्नित (डिफ़ॉल्ट)
replay-report-comparison = तुलना
replay-report-comparison-title = तुलना - { $scenario }
replay-report-vs-first = पहले रन की तुलना में स्कोर
replay-report-col-agent = एजेंट
replay-report-col-headline = स्कोर
replay-report-col-steps-mean = चरणों का औसत
replay-report-col-cost = लागत (USD)
replay-report-col-duration = अवधि
replay-report-col-flagged = चिह्नित उत्तर
replay-report-col-routes = रूट
replay-report-routes = सरल { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } फ़ॉलबैक
   *[other] { $fallbacks } फ़ॉलबैक
}
replay-report-col-lint = स्लाइड जाँच
replay-report-col-cache = कैश से पढ़ा
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] स्लाइड जाँच: कोई समस्या नहीं
   *[other] स्लाइड जाँच: { $counts }
}
replay-report-lint-blocking = { $errors } अवरोधक
replay-report-step-missing = यह चरण इस रन में नहीं है
replay-report-final-decks = अंतिम डेक
replay-report-cost-unknown = { $cost } (+अज्ञात लागत वाले { $unknown } पास)
replay-report-train-title = प्रशिक्षण
replay-report-train-best = सबसे अच्छा वैरिएंट { $path }
replay-report-train-curve = प्रति पुनरावृत्ति प्रशिक्षण स्कोर
replay-report-train-iterations = पुनरावृत्तियाँ
replay-report-train-col-train = { $agent } प्रशिक्षण
replay-report-train-col-holdout = { $agent } जाँच
replay-report-train-col-kept = रखा गया
replay-report-train-col-reason = कारण
replay-report-train-col-rationale = तर्क
replay-report-train-diff = आरंभिक वैरिएंट की तुलना में सबसे अच्छा वैरिएंट
replay-report-train-binary = बाइनरी फ़ाइल, नहीं दिखाई गई
replay-report-train-unchanged = सबसे अच्छा वैरिएंट ही आरंभिक वैरिएंट है
cli-replay-error-variant-layout = वैरिएंट { $path } अस्वीकृत: { $reason }
cli-replay-error-bad-train-config = अमान्य प्रशिक्षण विकल्प: { $reason }
cli-replay-error-baseline-failed = आधार रीप्ले से कोई स्कोर नहीं मिला: { $reason }
cli-replay-error-train-not-resumable = प्रशिक्षण फिर से शुरू नहीं किया जा सकता: { $reason ->
       [no-setup] train.json फ़ाइल --resume से पुरानी है और उसमें कोई सेटअप दर्ज नहीं है
       [older-format] train.json फ़ाइल एक पुराने संस्करण ने लिखी है, जिसके अंक यह संस्करण नहीं पढ़ सकता
       [scenario-differs] परिदृश्य प्रशिक्षण वाले से अलग है
       [train-range-differs] प्रशिक्षण श्रेणी दर्ज श्रेणी से अलग है
       [holdout-range-differs] जाँच श्रेणी प्रशिक्षण वाली से अलग है
       [start-variant-differs] शुरुआती वैरिएंट प्रशिक्षण वाले से अलग है
       [judge-differs] मूल्यांकनकर्ता प्रशिक्षण वाले से अलग है
       [judge-samples-differ] मूल्यांकनकर्ता के नमूनों की संख्या प्रशिक्षण वाली से अलग है
       [final-judge-samples-differ] अंतिम प्रस्तुति पर मूल्यांकनकर्ता के नमूनों की संख्या प्रशिक्षण वाली से अलग है
       [rubric-differs] रूब्रिक प्रशिक्षण वाले से अलग है
       [pins-frozen-in-training] प्रशिक्षण ने अपने पिन स्थिर रखे थे: --keep-pins के साथ फिर शुरू करें
       [pins-adopted-in-training] प्रशिक्षण ने लाइब्रेरी के पिन अपनाए थे: --keep-pins के बिना फिर शुरू करें
       [train-base-differs] जिस चेकपॉइंट से प्रशिक्षण श्रेणी शुरू होती है, वह दर्ज चेकपॉइंट से अलग है
       [holdout-base-differs] जिस चेकपॉइंट से जाँच श्रेणी शुरू होती है, वह प्रशिक्षण वाले से अलग है
       [agents-differ] एजेंट प्रशिक्षण वालों से अलग हैं
       [baseline-scores-missing] प्रशिक्षण के आधार अंक नहीं हैं
       [scores-mismatch] प्रशिक्षण के अंक उसके एजेंटों से मेल नहीं खाते
       [note-missing] नोट { $path } नहीं है
      *[best-variant-changed] सबसे अच्छा वैरिएंट { $path } रखे जाने के बाद बदल गया है
    }
cli-replay-error-unknown-cost = { $turns } टर्न या कॉल की लागत अज्ञात है: प्रशिक्षण जारी रखने के लिए --allow-unknown-cost दें
cli-replay-error-optimizer-wrote-outside = ऑप्टिमाइज़र ने अपने वैरिएंट फ़ोल्डर के बाहर { $path } बदला: प्रशिक्षण रोका गया
cli-replay-error-optimizer-failed = ऑप्टिमाइज़र विफल रहा: { $message }
cli-replay-error-child-io = { $program } का आउटपुट नहीं पढ़ा जा सकता: { $message }
cli-replay-error-guard-too-many-files = { $root } में प्रशिक्षण के दौरान निगरानी हेतु { $limit } से अधिक प्रविष्टियाँ हैं
cli-replay-error-judge-samples-too-few = प्रशिक्षण के लिए अंतिम डेक के कम से कम 2 निर्णायक नमूने चाहिए, { $samples } नहीं
cli-replay-error-base-step-failed = आधार रन { $path } का चरण { $step } विफल रहा: वहाँ से फिर शुरू नहीं किया जा सकता
cli-cmd-replay-train = निर्देश और पैक वैरिएंट प्रशिक्षित करें: ऑप्टिमाइज़र उन्हें सुझाता है, रीप्ले और निर्णायक उन्हें अंक देते हैं
cli-arg-replay-train-base = पिछले रन का एजेंट फ़ोल्डर, जिसके चेकपॉइंट से दोनों श्रेणियाँ फिर शुरू होती हैं
cli-arg-replay-train-train = जिन चरणों पर वैरिएंट प्रशिक्षित होते हैं: 23..60, 23 या 23..
cli-arg-replay-train-holdout = अलग रखे चरण, यह जाँचने के लिए कि वैरिएंट पीछे न जाए
cli-arg-replay-train-iterations = आधार के बाद अधिकतम पुनरावृत्तियाँ
cli-arg-replay-train-max-cost = USD में लागत सीमा: पहुँचने पर कोई पुनरावृत्ति शुरू नहीं होती
cli-arg-replay-train-out = प्रशिक्षण का फ़ोल्डर; डिफ़ॉल्ट: परिदृश्य के पास train/
cli-arg-replay-train-variant = आरंभिक वैरिएंट फ़ोल्डर (instructions/ और packs/); डिफ़ॉल्ट: अंतर्निहित निर्देश
cli-arg-replay-train-optimizer = ऑप्टिमाइज़र कमांड, शेल पंक्ति की तरह विभाजित पर कभी शेल से नहीं चलाई जाती; डिफ़ॉल्ट: claude -p
cli-arg-replay-train-optimizer-timeout = हर सुझाव के लिए ऑप्टिमाइज़र को दिया गया समय, सेकंड में
cli-arg-replay-train-final-judge-samples = हर रेंज के अंतिम डेक पर निर्णायक कॉल, औसत (कम से कम 2)
cli-arg-replay-train-allow-unknown-cost = कुछ कॉल लागत न बताएँ तब भी प्रशिक्षण जारी रखें
cli-arg-replay-train-resume = आउटपुट फ़ोल्डर में पहले से मौजूद प्रशिक्षण फिर से शुरू करें, उसके पूरे और आँके गए रन दोबारा इस्तेमाल करते हुए
cli-replay-train-done = प्रशिक्षण { $dir } में लिखा गया। पुनरावृत्तियाँ: { $iterations }, सबसे अच्छा वैरिएंट: { $best }, ज्ञात लागत: { $cost } USD, अज्ञात लागत वाली कॉल: { $unknown }
cli-replay-error-bad-optimizer-command = अमान्य ऑप्टिमाइज़र कमांड “{ $text }”: { $message }
cli-replay-error-optimizer-not-found = ऑप्टिमाइज़र प्रोग्राम { $program } नहीं मिला
