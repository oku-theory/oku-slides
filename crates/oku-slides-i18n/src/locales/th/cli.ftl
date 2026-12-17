cli-reading = กำลังอ่าน { $path }
cli-invalid-deck = งานนำเสนอไม่ถูกต้อง: { $path }
cli-deck-valid = งานนำเสนอถูกต้อง: สไลด์ { $slides } รายการ
cli-deck-issue = ปัญหา { $code }: { $issue }
cli-rendered = { $pages } หน้า → { $out } (คอมไพล์ { $compile }, SVG { $svg })
cli-asset-added = แอสเซ็ต { $path } → { $id }
cli-saved = { $path }: { $pages } หน้า, PDF { $pdf } KB, ซอร์ส { $sources } KB
cli-opened = { $path }: สไลด์ { $slides } รายการ, แอสเซ็ต { $assets } รายการ, ฟอนต์ { $fonts } รายการ
cli-extracted = แยกไฟล์ไปที่ { $dir }
cli-knowledge-extracted = ฐานความรู้: { $files } ไฟล์, { $images } รูปภาพ ใน { $dir }
cli-stripped = { $path }: สำเนาที่ไม่มีซอร์ส
cli-pdf-modified = PDF ถูกแก้ไขโดยเครื่องมืออื่นหลังจาก Oku Slides
cli-tag-bases-unsaved = { $path }: บันทึกโดยไม่มีข้อมูลของเวอร์ชันที่ติดแท็ก { $tags }: การอ่านที่แท็กเหล่านั้นจะล้มเหลวในไฟล์นี้
cli-iterations = --iterations ต้องมากกว่า 0
cli-no-block = งานนำเสนอไม่มีบล็อกให้แก้ไข
cli-blob-missing = ไม่พบ blob ซอร์ส
cli-roundtrip-mismatch = งานนำเสนอที่อ่านกลับมาต่างจากที่บันทึกไว้
cli-bench-world = สร้างสภาพแวดล้อม (ฟอนต์)        { $time }
cli-bench-first = คอมไพล์ครั้งแรก                  { $time }  ({ $pages } หน้า)
cli-bench-same = คอมไพล์ซ้ำโดยไม่เปลี่ยนแปลง       { $time }
cli-bench-edited-text = ข้อความที่แก้ไข { $n }
cli-bench-edit = คอมไพล์ซ้ำหลัง set_text          { $time }
cli-bench-svg = SVG ของทุกสไลด์                  { $time }  ({ $each } ต่อสไลด์)
cli-bench-pdf = ส่งออก PDF                        { $time }  ({ $size } KB)
cli-bench-embed = ฝัง blob ซอร์ส                    { $time }
cli-bench-extract = อ่าน blob กลับมา                  { $time }
cli-bench-roundtrip = วนรอบงานนำเสนอ                    เหมือนเดิม
cli-bench-history = ขั้นตอนประวัติ                  เฉลี่ย { $mean } ms, p50 { $p50 } ms
cli-serving = Oku Slides (dev) ที่ http://{ $host }:{ $port }
cli-serving-token = เปิด { $url } (โทเค็นใช้ได้จนกว่าเซิร์ฟเวอร์จะหยุด)
cli-models-dir = โมเดลการพิมพ์ด้วยเสียง: { $dir }
cli-stopped = หยุดเซิร์ฟเวอร์แล้ว
cli-not-found = ไม่พบ
cli-bad-request = คำขอไม่ถูกต้อง: { $reason }
cli-sse-full = มีสตรีมเหตุการณ์เปิดอยู่มากเกินไป
cli-forbidden = ปฏิเสธคำขอ: คำขอไม่ได้มาจากอินเทอร์เฟซภายในเครื่อง
cli-unauthorized = ปฏิเสธคำขอ: ไม่มีโทเค็นการเข้าถึงหรือโทเค็นไม่ถูกต้อง
cli-exposed = กำลังรอรับที่ { $host }: เข้าถึงเซิร์ฟเวอร์ได้จากเครือข่าย จะให้บริการเฉพาะไคลเอนต์ที่แสดงโทเค็นของการเปิดครั้งนี้เท่านั้น หากไม่ต้องใช้เครือข่าย ให้คง [serve] host ไว้ที่ 127.0.0.1
cli-imported = { $path }: สไลด์ { $slides } รายการ, { $pages } หน้า, การสูญเสีย { $losses } รายการ, คำขอวิดเจ็ต { $requests } รายการ
cli-import-write-failed = เขียนเด็คที่นำเข้า { $path } ไม่ได้
cli-import-hifi-no-target = --pack และ --theme ใช้กับโหมด retrofit เท่านั้น: การนำเข้าแบบเที่ยงตรงสูง (--mode hifi) สร้างแพ็กและธีมของตัวเอง
cli-import-reference-hifi-only = --reference เป็นของโหมด hifi: การนำเข้าแบบ retrofit ไม่ถูกเปรียบเทียบกับการเรนเดอร์อ้างอิง
cli-import-scored = ความต่างทางภาพจาก { $witness }: เฉลี่ย { $mean }, สไลด์ที่เกิน { $threshold } { $above ->
   *[other] { $above } แผ่น
}
cli-import-unscored = { $reason }

cli-about = เรนเดอร์และจัดเก็บงานนำเสนอ Oku Slides
cli-arg-fonts = โฟลเดอร์ฟอนต์เพิ่มเติม (TTF/OTF); ค่าเริ่มต้น: paths.fonts ในการตั้งค่า
cli-cmd-check = ตรวจสอบงานนำเสนอและฐานความรู้
cli-arg-deck = งานนำเสนอ (JSON หรือ .oku-slides.pdf)
cli-cmd-render = เรนเดอร์แต่ละสไลด์เป็น SVG พร้อมกรอบขององค์ประกอบ
cli-arg-input = ไฟล์ deck.json หรือ .oku-slides.pdf
cli-arg-out = โฟลเดอร์ผลลัพธ์
cli-arg-theme = แทนที่ธีมของงานนำเสนอ: ธีมในตัวหรือจากคลัง ระบุด้วยเนมสเปซ รหัส หรือชื่อ
cli-cmd-save = บันทึกงานนำเสนอเป็น .oku-slides.pdf (PDF + blob ซอร์ส)
cli-arg-output = ไฟล์ที่จะเขียน
cli-arg-assets = โฟลเดอร์แอสเซ็ต: แต่ละไฟล์จะเป็นแอสเซ็ต sha256:…
cli-arg-embed-fonts = ฝังฟอนต์จาก --fonts ลงในซอร์สด้วย
cli-cmd-open = เปิด .oku-slides.pdf อีกครั้ง: แยกงานนำเสนอ แอสเซ็ต และฐานความรู้
cli-arg-extract = โฟลเดอร์สำหรับเขียน deck.json, assets/, fonts/ และฐานความรู้ (knowledge/); ไฟล์ที่มีอยู่จะถูกเขียนทับ และไม่มีไฟล์ใดถูกลบ
cli-cmd-strip = คัดลอก .oku-slides.pdf โดยไม่มี blob ซอร์ส
cli-cmd-bench = วัดเวลาคอมไพล์และส่งออก
cli-arg-iterations = จำนวนครั้งที่วัดต่อขั้นตอน
cli-cmd-schema = พิมพ์ JSON schema ของการดำเนินการ
cli-cmd-serve = เซิร์ฟเวอร์สำหรับพัฒนา: อินเทอร์เฟซในเบราว์เซอร์ ไม่ต้องใช้ Tauri
cli-arg-serve-input = งานนำเสนอที่จะเปิด (.oku-slides.pdf หรือ .json)
cli-arg-port = พอร์ต; ค่าเริ่มต้น: serve.port ในการตั้งค่า
cli-arg-ui = โฟลเดอร์ของอินเทอร์เฟซที่บิลด์แล้ว (ui/dist)
cli-cmd-usage = รวมการใช้งานเอเจนต์ที่บันทึกไว้ในงานนำเสนอ
cli-arg-usage-decks = งานนำเสนอ (.oku-slides.pdf หรือ JSON); รอบที่พบในหลายงานนับครั้งเดียว
cli-arg-usage-by = จัดกลุ่มแถวตามวัน เดือน โมเดล เอเจนต์ แท็บ หรืองานนำเสนอ (วัน UTC)
cli-arg-usage-since = วัน UTC แรกที่เก็บไว้ (YYYY-MM-DD)
cli-arg-usage-until = วัน UTC สุดท้ายที่เก็บไว้ (YYYY-MM-DD)
cli-arg-usage-json = พิมพ์รายงานเป็น JSON
cli-cmd-import = นำเข้างานนำเสนอ PowerPoint (.pptx) เป็น .oku-slides.pdf
cli-arg-pptx = งานนำเสนอ PowerPoint (.pptx)
cli-arg-mode = retrofit: เนื้อหาบนแพ็กเทมเพลตและธีมที่มีอยู่; hifi: สำเนาที่เหมือนต้นฉบับ บนแพ็กและธีมที่สร้างขึ้นสำหรับมัน
cli-arg-pack = แพ็กเลย์เอาต์สำหรับ retrofit (เนมสเปซ รหัส หรือโฟลเดอร์) ระบุซ้ำได้ ค่าเริ่มต้น essentiel
cli-arg-import-theme = ธีมเป้าหมาย: ธีมในตัวหรือจากคลัง ระบุด้วยเนมสเปซ รหัส หรือชื่อ; ค่าเริ่มต้น: ธีมเริ่มต้น
cli-arg-report = เขียนรายงานการนำเข้า (JSON) ด้วย: การสูญเสีย ทางเลือกสำรอง ความครอบคลุม
cli-arg-no-system-fonts = ในโหมด hifi ไม่ต้องค้นหาฟอนต์ของงานนำเสนอในฟอนต์ของระบบ
cli-arg-reference = ในโหมด hifi ให้เปรียบเทียบแต่ละสไลด์กับการเรนเดอร์อ้างอิงของงานนำเสนอ: auto (ค่าเริ่มต้น: [import] witness หรือ office2pdf หากไม่ได้ตั้งค่า), office2pdf, soffice (LibreOffice) หรือไม่ (none)

cli-cmd-replay = เล่นพรอมต์ของสถานการณ์ซ้ำกับเอเจนต์ทีละขั้น
cli-cmd-replay-run = เล่นขั้นตอนของสถานการณ์ซ้ำกับเอเจนต์หนึ่งตัว: ภาพสไลด์ จุดตรวจสอบ คำตอบ และค่าใช้จ่ายของแต่ละขั้น
cli-arg-replay-scenario = ไฟล์สถานการณ์ (scenario.toml)
cli-arg-replay-agent = ค่าตั้งล่วงหน้าของเอเจนต์ในการตั้งค่า พร้อมโมเดลที่ไม่บังคับ (ค่าตั้ง:โมเดล); สองรายการที่เชื่อมด้วย + (ง่าย+ซับซ้อน) จะให้ตัวจัดเส้นทางรอบเลือกระหว่างกัน; ค่าเริ่มต้น: เป้าหมายในการตั้งค่า
cli-arg-replay-steps = ขั้นที่จะเล่นซ้ำ: 23..60, 23 หรือ 23..
cli-arg-replay-from = เล่นซ้ำจากขั้นนี้จนจบ โดยต่อจากจุดตรวจสอบของ --base
cli-arg-replay-base = โฟลเดอร์เอเจนต์ของการรันก่อนหน้าที่ใช้จุดตรวจสอบเพื่อเล่นต่อ
cli-arg-replay-variant = โฟลเดอร์ที่ติดตั้ง instructions/ และ packs/ สำหรับการรัน
cli-arg-replay-keep-pins = คงแพ็กและธีมที่เด็คเริ่มต้นหรือจุดตรวจสอบปักหมุดไว้ แทนการย้ายไปยังเวอร์ชันปัจจุบันของไลบรารีก่อนขั้นตอนแรก
cli-arg-replay-fulfilment-judge = ตัวตัดสินความครบถ้วนของการรัน ระบุเป็น preset หรือ preset:model โดย preset ต้องประกาศ confine ปิดไว้หากไม่ระบุ และไม่เคยนำมาจากการตั้งค่าของแอป
cli-arg-replay-out = โฟลเดอร์ของการรัน; ค่าเริ่มต้น: runs/ ข้างสถานการณ์
cli-arg-replay-step-timeout = เวลาที่ให้แต่ละขั้น หน่วยเป็นมิลลิวินาที
cli-cmd-replay-judge = ประเมินโฟลเดอร์การรันใหม่อีกครั้งในที่เดิมตามเกณฑ์
cli-arg-replay-run-dir = โฟลเดอร์เอเจนต์ของการรันที่จะประเมิน
cli-arg-replay-judge-final-only = ประเมินเฉพาะสไลด์สุดท้าย ผลประเมินเดิมของแต่ละขั้นจะถูกลบ
cli-arg-replay-judge = คำสั่งผู้ประเมิน แยกเหมือนบรรทัดเชลล์แต่ไม่รันผ่านเชลล์เลย ค่าเริ่มต้น: claude -p
cli-arg-replay-judge-model = โมเดลของคำสั่งผู้ประเมินเริ่มต้น
cli-arg-replay-judge-samples = จำนวนการเรียกผู้ประเมินต่อรอบ นำมาเฉลี่ย (อย่างน้อย 1)
cli-arg-replay-final-judge-samples = จำนวนการเรียกผู้ประเมินสำหรับสไลด์สุดท้าย นำมาเฉลี่ย (ค่าเริ่มต้น: --judge-samples)
cli-arg-replay-judge-timeout = เวลาที่ให้ผู้ประเมินสำหรับแต่ละขั้นตอน เป็นวินาที
cli-arg-replay-final-judge-timeout = เวลาที่ให้ผู้ประเมินสำหรับสไลด์สุดท้าย เป็นวินาที
cli-arg-replay-no-judge = ไม่ประเมินการรัน
cli-replay-step = ขั้น { $step } เสร็จใน { $seconds } วินาที สไลด์ที่เปลี่ยน: { $changed }
cli-replay-packs-updated = รับการอัปเดตแพ็กและธีมตอนเริ่มต้นแล้ว จำนวนการปักหมุดที่ย้าย: { $count }
cli-replay-model-not-used = { $used ->
    [none] เอเจนต์ไม่มีตัวเลือกโมเดล: ไม่ได้ใช้โมเดล { $asked }
   *[other] เอเจนต์ทำงานบนโมเดล { $used } ไม่ใช่ { $asked }: โปรดระบุ id โมเดลที่เอเจนต์มีให้
}
cli-replay-done = เขียนการรันไว้ที่ { $dir } แล้ว ขั้น: { $steps } ค่าใช้จ่ายที่ทราบ: { $cost } USD ขั้นที่ไม่ทราบค่าใช้จ่าย: { $unknown } คำตอบที่ถูกตั้งค่าสถานะ: { $flagged }
cli-replay-judge-step = ประเมินขั้นตอน { $step } แล้ว: { $headline }/5
cli-replay-judge-step-unjudged = ไม่ได้ประเมินขั้นตอน { $step }: { $reason }
cli-replay-judge-final = ประเมินสไลด์สุดท้ายแล้ว: { $headline }/5
cli-replay-judge-final-unjudged = ไม่ได้ประเมินสไลด์สุดท้าย: { $reason }
cli-replay-judged = ประเมินการรัน { $dir } ใหม่แล้ว ค่าใช้จ่ายที่ทราบ: { $cost } USD รอบที่ไม่ทราบค่าใช้จ่าย: { $unknown }
cli-replay-no-manifest = ไม่มี manifest.json ในโฟลเดอร์แพ็ก
cli-replay-stack-closed = เอเจนต์หยุดส่งเหตุการณ์ก่อนจบเทิร์น
cli-replay-no-tab = พื้นที่ทำงานของการเล่นซ้ำไม่มีแท็บ
cli-replay-error-read = อ่าน { $path } ไม่ได้: { $message }
cli-replay-error-toml = { $path } ไม่ใช่สถานการณ์ที่ถูกต้อง: { $message }
cli-replay-error-missing-file = ไม่พบไฟล์ { $path } ของขั้น { $step }
cli-replay-error-path-outside-scenario = พาธ { $path } ของขั้น { $step } อยู่นอกโฟลเดอร์สถานการณ์
cli-replay-error-unsorted-steps = ขั้น { $step } ผิดลำดับ: หมายเลขขั้นต้องเพิ่มขึ้น
cli-replay-error-empty-scenario = สถานการณ์ { $path } ไม่มีขั้นใดเลย
cli-replay-error-bad-range = ช่วงขั้นไม่ถูกต้อง “{ $text }”: ต้องเป็น 23..60, 23 หรือ 23..
cli-replay-error-bad-weights = น้ำหนักคะแนนไม่ถูกต้อง: { $reason }
cli-replay-error-unanswered-ask = ไม่มีกฎหรือค่าเริ่มต้นใดตอบคำถามของเอเจนต์ “{ $question }”
cli-replay-error-choice-not-offered = คำตอบของ “{ $question }” ไม่อยู่ในตัวเลือก: { $labels }
cli-replay-error-rule-kind-mismatch = กฎ { $rule } สำหรับ “{ $question }” กำหนด { $field } ซึ่งคำถามประเภท { $ask } ไม่รับ
cli-replay-error-bad-agent = เอเจนต์ไม่ถูกต้อง “{ $text }”: ต้องเป็น ค่าตั้ง, ค่าตั้ง:โมเดล หรือสองรายการที่เชื่อมด้วย +
cli-replay-error-run-record-invalid = บันทึกการรันไม่ถูกต้อง { $path }: { $message }
cli-replay-error-write = เขียน { $path } ไม่ได้: { $message }
cli-replay-error-unknown-preset = ไม่มีค่าตั้งล่วงหน้าของเอเจนต์ “{ $preset }”; ค่าตั้งที่รู้จัก: { $known }
cli-replay-error-pack-refused = แพ็ก { $pack } ถูกปฏิเสธ: { $diagnostics }
cli-replay-error-out-dir-tracked = โฟลเดอร์ผลลัพธ์ { $path } อยู่ในคลัง git และไม่ถูกละเว้น: เพิ่มลงใน .gitignore หรือเลือกโฟลเดอร์อื่น
cli-replay-error-out-dir-check = ไม่สามารถบอกได้ว่า git ติดตามโฟลเดอร์เอาต์พุต { $path } หรือไม่: { $message }
cli-replay-error-missing-checkpoint = เล่นต่อไม่ได้: ไม่มีจุดตรวจสอบของขั้น { $step } ({ $path })
cli-replay-error-step-failed = ขั้น { $step } ล้มเหลว: { $error }; run.json เก็บขั้นที่ทำเสร็จแล้ว
cli-replay-error-theme-refused = ใช้ธีม “{ $theme }” ไม่ได้: { $message }
cli-replay-error-pack-update-refused = เด็คเริ่มต้นปฏิเสธการอัปเดตแพ็กหรือธีม: { $message }
cli-replay-error-no-step-in-range = ไม่มีขั้นของสถานการณ์ใน { $range }
cli-replay-error-run-exists = โฟลเดอร์การรัน { $path } มีอยู่แล้ว
cli-replay-error-verdict-parse = คำตอบของผู้ประเมินไม่ใช่คำตัดสินที่ถูกต้อง: { $message }
cli-replay-error-judge-error = ผู้ประเมินล้มเหลว: { $message }
cli-replay-error-judge-timeout = ผู้ประเมินไม่ตอบภายใน { $seconds } วินาที
cli-replay-error-child-timeout = คำสั่งไม่จบภายใน { $seconds } วินาที
cli-replay-error-child-failed = คำสั่งล้มเหลว ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = คำสั่งเขียนเกิน { $limit } ไบต์
cli-replay-error-child-spawn = เริ่ม { $program } ไม่ได้: { $message }
cli-replay-error-bad-judge-command = คำสั่งผู้ประเมิน “{ $text }” ไม่ถูกต้อง: { $message }
cli-replay-error-judge-not-found = ไม่พบโปรแกรมผู้ประเมิน { $program }
cli-replay-error-scenario-mismatch = การรัน { $run } ไม่ใช่การรันของสถานการณ์ { $scenario }: { $reason }
cli-replay-error-duplicate-agent = ระบุเอเจนต์ { $agent } ซ้ำสองครั้ง: เอเจนต์แต่ละตัวต้องมีโฟลเดอร์การรันของตัวเอง
cli-replay-error-agents-failed = เอเจนต์ที่ล้มเหลว: { $agents }
cli-replay-error-router-unavailable = ตัวจัดเส้นทางรอบทำงานไม่ได้: { $message }
cli-cmd-replay-compare = เปรียบเทียบการรันแบบเคียงข้างกันในหน้า HTML: คะแนน ส่วนต่างจากการรันแรก ค่าใช้จ่าย และภาพสไลด์
cli-arg-replay-compare-runs = โฟลเดอร์เอเจนต์ของการรันที่จะเปรียบเทียบ (อย่างน้อยสอง); อันแรกเป็นเกณฑ์อ้างอิงของส่วนต่าง
cli-arg-replay-compare-out = ไฟล์ HTML ที่จะเขียน; ค่าเริ่มต้น: compare.html ข้างโฟลเดอร์ของการรันแรก
cli-replay-compare-row = { $agent }: คะแนนรวม { $headline } ({ $delta } เทียบกับอันแรก) ค่าเฉลี่ยของขั้น { $steps } ค่าใช้จ่าย { $cost } USD รอบที่ไม่ทราบค่าใช้จ่าย: { $unknown } คำตอบที่ถูกตั้งค่าสถานะ: { $flagged }
cli-replay-compare-routes = { $agent }: ง่าย { $simple }/{ $routed }, { $fallbacks ->
    [one] สำรอง { $fallbacks } ครั้ง
   *[other] สำรอง { $fallbacks } ครั้ง
}
cli-replay-compare-cache = { $agent }: อ่านอินพุต { $share }% จากแคชพรอมต์
cli-replay-compare-cache-unknown = { $agent }: ไม่ทราบสัดส่วนที่อ่านจากแคช (มีขั้นตอนที่ไม่มีจำนวนแคช)
cli-replay-compared = เขียนผลการเปรียบเทียบไว้ที่ { $path } แล้ว
cli-replay-agent-failed = { $agent } ล้มเหลว: { $error }
cli-replay-error-compare-too-few = ต้องมีการรันอย่างน้อยสองครั้งจึงจะเปรียบเทียบได้
cli-replay-error-compare-mismatch = เปรียบเทียบการรันเหล่านี้ไม่ได้: ต่างกันที่ { $field }
replay-report-started = เริ่ม { $at }
replay-report-judge = ผู้ประเมิน { $model } · เกณฑ์ { $rubric }
replay-report-not-judged = ยังไม่ได้ประเมิน
replay-report-resumed = กลับมาทำต่อที่ขั้น { $step } จากจุดตรวจ { $checkpoint } ของการรัน { $run }
replay-report-totals = ยอดรวม
replay-report-cost = ค่าใช้จ่าย { $cost } USD
replay-report-unknown-turns = { $unknown } รอบที่ไม่ทราบค่าใช้จ่าย
replay-report-duration-flagged = ระยะเวลา { $seconds } วินาที · คำตอบที่ถูกตั้งค่าสถานะ: { $flagged }
replay-report-seconds = { $seconds } วินาที
replay-report-cache = อ่านจากแคช { $share }%
replay-report-fulfilment = { $agent }: ตัวตัดสินความครบถ้วน ต้นทุน { $cost } USD ({ $share }% ของต้นทุนเอเจนต์และตัวตัดสิน ไม่ทราบต้นทุน { $unknown } ครั้ง) พบสิ่งที่ขาด { $found } ไม่พบ { $nothing } ล้มเหลว { $failed } ไม่รู้จัก { $other }
replay-report-step = ขั้น { $id }
replay-report-skipped = ข้ามแล้ว
replay-report-manual-edit = แก้ไขด้วยมือ
replay-report-step-unknown = (ขั้นนี้ไม่อยู่ในสถานการณ์จำลอง)
replay-report-reference-text = ข้อความอ้างอิง
replay-report-reference = อ้างอิง
replay-report-substitutions = การแทนที่
replay-report-slides = สไลด์
replay-report-judge-title = ผู้ประเมิน
replay-report-answers = คำตอบ
replay-report-warning = คำเตือน: { $text }
replay-report-stopped = หยุดแล้ว: { $reason }
replay-report-error = ข้อผิดพลาด: { $text }
replay-report-deck = เด็ค
replay-report-final-deck = เด็คสุดท้าย
replay-report-verdict = คะแนน { $headline }/5 · ความกระจาย { $spread } · ตัวอย่าง { $samples }
replay-report-sample = ตัวอย่าง { $n }
replay-report-slide-comment = สไลด์ { $slide }: { $comment }
replay-report-unjudged = ยังไม่ได้ประเมิน: { $reason }
replay-report-raw-output = ผลลัพธ์ดิบของผู้ประเมิน
replay-report-layout-richness = ความหลากหลายของเลย์เอาต์
replay-report-widget-craft = คุณภาพของวิดเจ็ต
replay-report-hierarchy-polish = ความประณีตของลำดับชั้น
replay-report-defects = ข้อบกพร่อง
replay-report-instruction-fidelity = การทำตามคำสั่ง
replay-report-fact-fidelity = ความถูกต้องของข้อเท็จจริง
replay-report-picture-unavailable = { $caption } (ไม่มีรูปภาพ)
replay-report-flagged = ถูกตั้งค่าสถานะ (ค่าเริ่มต้น)
replay-report-comparison = การเปรียบเทียบ
replay-report-comparison-title = การเปรียบเทียบ - { $scenario }
replay-report-vs-first = คะแนนเทียบกับการรันแรก
replay-report-col-agent = เอเจนต์
replay-report-col-headline = คะแนน
replay-report-col-steps-mean = ค่าเฉลี่ยของขั้น
replay-report-col-cost = ค่าใช้จ่าย (USD)
replay-report-col-duration = ระยะเวลา
replay-report-col-flagged = คำตอบที่ถูกตั้งค่าสถานะ
replay-report-col-routes = เส้นทาง
replay-report-routes = ง่าย { $simple }/{ $routed }, { $fallbacks ->
    [one] สำรอง { $fallbacks } ครั้ง
   *[other] สำรอง { $fallbacks } ครั้ง
}
replay-report-col-lint = ตรวจสไลด์
replay-report-col-cache = อ่านจากแคช
replay-report-percent = { $share }%
replay-report-lint = { $total ->
    [0] ตรวจสไลด์: ไม่พบปัญหา
   *[other] ตรวจสไลด์: { $counts }
}
replay-report-lint-blocking = { $errors } บล็อก
replay-report-step-missing = ขั้นนี้ไม่มีในการรันนี้
replay-report-final-decks = เด็คสุดท้าย
replay-report-cost-unknown = { $cost } (+{ $unknown } รอบที่ไม่ทราบค่าใช้จ่าย)
replay-report-train-title = การฝึก
replay-report-train-best = ตัวแปรที่ดีที่สุด { $path }
replay-report-train-curve = คะแนนการฝึกต่อรอบ
replay-report-train-iterations = รอบ
replay-report-train-col-train = { $agent } ฝึก
replay-report-train-col-holdout = { $agent } ตรวจสอบ
replay-report-train-col-kept = เก็บไว้
replay-report-train-col-reason = เหตุผล
replay-report-train-col-rationale = คำอธิบาย
replay-report-train-diff = ตัวแปรที่ดีที่สุดเทียบกับตัวแปรเริ่มต้น
replay-report-train-binary = ไฟล์ไบนารี ไม่แสดง
replay-report-train-unchanged = ตัวแปรที่ดีที่สุดคือตัวแปรเริ่มต้น
cli-replay-error-variant-layout = ปฏิเสธตัวแปร { $path }: { $reason }
cli-replay-error-bad-train-config = ตัวเลือกการฝึกไม่ถูกต้อง: { $reason }
cli-replay-error-baseline-failed = การเล่นซ้ำพื้นฐานไม่ได้คะแนน: { $reason }
cli-replay-error-train-not-resumable = ไม่สามารถฝึกต่อได้: { $reason ->
       [no-setup] train.json เก่ากว่า --resume และไม่ได้บันทึกการตั้งค่าใดไว้
       [older-format] train.json เขียนโดยเวอร์ชันที่เก่ากว่า ซึ่งเวอร์ชันนี้อ่านคะแนนไม่ได้
       [scenario-differs] สถานการณ์ต่างจากตอนฝึก
       [train-range-differs] ช่วงฝึกต่างจากที่บันทึกไว้
       [holdout-range-differs] ช่วงตรวจสอบต่างจากตอนฝึก
       [start-variant-differs] ตัวแปรเริ่มต้นต่างจากตอนฝึก
       [judge-differs] ผู้ประเมินต่างจากตอนฝึก
       [judge-samples-differ] จำนวนตัวอย่างของผู้ประเมินต่างจากตอนฝึก
       [final-judge-samples-differ] จำนวนตัวอย่างของผู้ประเมินบนงานนำเสนอสุดท้ายต่างจากตอนฝึก
       [rubric-differs] เกณฑ์ต่างจากตอนฝึก
       [pins-frozen-in-training] การฝึกตรึงพินไว้: ให้ทำต่อด้วย --keep-pins
       [pins-adopted-in-training] การฝึกใช้พินของไลบรารี: ให้ทำต่อโดยไม่ใช้ --keep-pins
       [train-base-differs] จุดตรวจสอบที่ช่วงฝึกเริ่มต้นต่างจากที่บันทึกไว้
       [holdout-base-differs] จุดตรวจสอบที่ช่วงตรวจสอบเริ่มต้นต่างจากตอนฝึก
       [agents-differ] เอเจนต์ต่างจากตอนฝึก
       [baseline-scores-missing] ไม่มีคะแนนพื้นฐาน
       [scores-mismatch] คะแนนไม่ตรงกับเอเจนต์
       [note-missing] ไม่มีบันทึก { $path }
      *[best-variant-changed] ตัวแปรที่ดีที่สุด { $path } เปลี่ยนไปหลังจากถูกเก็บไว้
    }
cli-replay-error-unknown-cost = มี { $turns } เทิร์นหรือการเรียกที่ไม่ทราบค่าใช้จ่าย: ใส่ --allow-unknown-cost เพื่อฝึกต่อ
cli-replay-error-optimizer-wrote-outside = ตัวปรับแต่งเปลี่ยน { $path } นอกโฟลเดอร์ตัวแปรของตน: หยุดการฝึกแล้ว
cli-replay-error-optimizer-failed = ตัวปรับแต่งล้มเหลว: { $message }
cli-replay-error-child-io = อ่านผลลัพธ์ของ { $program } ไม่ได้: { $message }
cli-replay-error-guard-too-many-files = { $root } มีรายการที่ต้องเฝ้าดูระหว่างการฝึกเกิน { $limit } รายการ
cli-replay-error-judge-samples-too-few = การฝึกต้องใช้ตัวอย่างจากผู้ตัดสินสำหรับสไลด์สุดท้ายอย่างน้อย 2 ตัวอย่าง ไม่ใช่ { $samples } ตัวอย่าง
cli-replay-error-base-step-failed = ขั้นที่ { $step } ของการรันฐาน { $path } ล้มเหลว: เริ่มต่อจากตรงนั้นไม่ได้
cli-cmd-replay-train = ฝึกตัวแปรของคำสั่งและแพ็ก: ตัวปรับแต่งเสนอ การเล่นซ้ำและผู้ตัดสินให้คะแนน
cli-arg-replay-train-base = โฟลเดอร์เอเจนต์ของการรันก่อนหน้าที่ทั้งสองช่วงเริ่มต่อจากจุดบันทึก
cli-arg-replay-train-train = ขั้นที่ใช้ฝึกตัวแปร: 23..60, 23 หรือ 23..
cli-arg-replay-train-holdout = ขั้นที่กันไว้เพื่อตรวจว่าตัวแปรไม่แย่ลง
cli-arg-replay-train-iterations = จำนวนรอบสูงสุดหลังพื้นฐาน
cli-arg-replay-train-max-cost = เพดานค่าใช้จ่ายเป็น USD: เมื่อถึงแล้วจะไม่เริ่มรอบใหม่
cli-arg-replay-train-out = โฟลเดอร์ของการฝึก; ค่าเริ่มต้น: train/ ข้างสถานการณ์
cli-arg-replay-train-variant = โฟลเดอร์ตัวแปรเริ่มต้น (instructions/ และ packs/); ค่าเริ่มต้น: คำสั่งในตัว
cli-arg-replay-train-optimizer = คำสั่งของตัวปรับแต่ง แยกแบบบรรทัดเชลล์แต่ไม่รันผ่านเชลล์; ค่าเริ่มต้น: claude -p
cli-arg-replay-train-optimizer-timeout = เวลาที่ให้ตัวปรับแต่งต่อข้อเสนอ เป็นวินาที
cli-arg-replay-train-final-judge-samples = จำนวนการเรียกผู้ตัดสินสำหรับสไลด์สุดท้ายของแต่ละช่วง เฉลี่ย (อย่างน้อย 2 ครั้ง)
cli-arg-replay-train-allow-unknown-cost = ฝึกต่อเมื่อการเรียกบางครั้งไม่รายงานค่าใช้จ่าย
cli-arg-replay-train-resume = ฝึกต่อจากการฝึกที่อยู่ในโฟลเดอร์ผลลัพธ์ โดยใช้รอบที่เสร็จและให้คะแนนแล้วซ้ำ
cli-replay-train-done = เขียนการฝึกไว้ที่ { $dir } แล้ว รอบ: { $iterations }, ตัวแปรที่ดีที่สุด: { $best }, ค่าใช้จ่ายที่ทราบ: { $cost } USD, การเรียกที่ไม่ทราบค่าใช้จ่าย: { $unknown }
cli-replay-error-bad-optimizer-command = คำสั่งตัวปรับให้เหมาะสม “{ $text }” ไม่ถูกต้อง: { $message }
cli-replay-error-optimizer-not-found = ไม่พบโปรแกรมตัวปรับให้เหมาะสม { $program }
