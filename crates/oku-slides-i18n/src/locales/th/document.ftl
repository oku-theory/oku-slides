pdf-unreadable = อ่าน PDF ไม่ได้
pdf-unsupported-version = PDF นี้สร้างด้วย Oku Slides เวอร์ชันที่ใหม่กว่า
pdf-corrupted = ซอร์สใน PDF นี้เสียหาย
pdf-write = เขียน PDF ไม่ได้

render-compile = เรนเดอร์งานนำเสนอไม่ได้
render-pdf = ส่งออก PDF ไม่สำเร็จ
render-no-page = ไม่มีหน้านี้
render-image = ไม่สามารถสร้างภาพของสไลด์ได้

render-setup = เริ่มตัวเรนเดอร์ไม่ได้
render-missing-image = ไม่มีรูปภาพ
diagnostic-error = ข้อผิดพลาด
diagnostic-warning = คำเตือน
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = คำแนะนำ: { $hint }
diagnostic-unknown-color = ธีมไม่มีสี “{ $name }”: จึงวาดด้วย ink-muted แทน
render-chart-failed = วาดแผนภูมิไม่ได้

registry-bad-pack-id = รหัสแพ็กไม่ถูกต้อง: { $id }
registry-base-pack-broken = แพ็กในตัวเสียหาย ({ $file }) โปรดติดตั้งแอปใหม่
registry-duplicate-pack = สองแพ็กของงานนำเสนอใช้ { $pack } ร่วมกัน
registry-compile = คอมไพล์วิดเจ็ตของแพ็กไม่ได้
registry-missing = แพ็กไม่ได้ประกาศวิดเจ็ตของตน
render-timeout = การเรนเดอร์ใช้เวลานานเกิน { $seconds } วินาทีและถูกหยุด
render-out-of-memory = การเรนเดอร์ต้องใช้หน่วยความจำเกิน { $mib } MiB และถูกหยุด
render-worker-lost = กระบวนการเรนเดอร์หยุดทำงาน
render-frame = ข้อความจากกระบวนการเรนเดอร์อ่านไม่ได้
render-page-too-large = สไลด์นี้ใหญ่เกินกว่าจะแสดงตัวอย่างได้ (เกิน { $mib } MiB มักเป็นเพราะรูปภาพขนาดใหญ่มาก) แต่ยังส่งออกเป็น PDF หรือ PNG ได้
render-stale = การเรนเดอร์ถูกแทนที่ โปรดลองอีกครั้ง
render-pack-disabled = วิดเจ็ตของแพ็ก “{ $pack }” ถูกปิดใช้งานในเซสชันนี้
render-protocol = กระบวนการเรนเดอร์เป็นของ Oku Slides เวอร์ชันอื่น โปรดเริ่มแอปพลิเคชันใหม่
render-remote = กระบวนการเรนเดอร์ไม่สามารถดำเนินการตามคำขอได้
registry-schema-remote = ทะเบียนวิดเจ็ตไม่ถูกต้อง: { $message }
probe-not-probed = ยังไม่ได้ตรวจสอบ: เวลาที่กำหนดให้วิดเจ็ตของแพ็กหมดแล้ว จะตรวจสอบในการเรนเดอร์ครั้งถัดไป
probe-too-many-files = แพ็กมีไฟล์วิดเจ็ตเกิน { $max } ไฟล์: ไม่ได้โหลดไฟล์นี้
probe-too-large = เกิน { $max } KiB: ไม่ได้โหลด

import-unreadable = ไม่สามารถอ่านงานนำเสนอนี้ได้
import-not-a-presentation = ไฟล์นี้ไม่ใช่งานนำเสนอ PowerPoint
import-protected = งานนำเสนอนี้ถูกเข้ารหัสหรือเป็นรูปแบบ .ppt แบบเก่า: โปรดบันทึกเป็น .pptx ก่อน
import-too-large = งานนำเสนอนี้ใหญ่เกินกว่าจะนำเข้าได้
import-output-too-large = งานนำเสนอที่ได้จะมีขนาดเกินกว่าที่อนุญาตสำหรับการนำเข้า
import-no-profiles = แพ็กเลย์เอาต์ที่เลือกไม่มีโปรไฟล์ให้ใช้
import-generated-registry = เลย์เอาต์ที่สร้างสำหรับการนำเข้านี้ไม่ถูกต้อง
import-generated-pack = เขียนไฟล์กำกับของเลย์เอาต์ที่สร้างสำหรับการนำเข้านี้ไม่ได้
import-plan-refused = เด็คที่สร้างสำหรับการนำเข้านี้ไม่ถูกต้อง
import-loss-list-levels = ลดระดับรายการเหลือระดับเดียว
import-loss-merged-cells = แยกเซลล์ที่ผสานไว้
import-loss-percent-stacked = แสดงแผนภูมิแบบเรียงซ้อน 100% เป็นแบบเรียงซ้อน
import-loss-chart-format = ไม่ได้คงรูปแบบตัวเลข { $format } ของแผนภูมิ
import-loss-run-style = { $effect ->
    [underline] ขีดเส้นใต้หายไป
    [strike] ขีดทับหายไป
    [baseline] ตัวยกหรือตัวห้อยหายไป
    [caps] ตัวพิมพ์ใหญ่หายไป
    [font] แบบอักษรของข้อความบางส่วนถูกแทนด้วยแบบอักษรของกล่อง
    [tracking] ระยะห่างตัวอักษรของข้อความบางส่วนถูกแทนด้วยระยะของกล่อง
    [weight] ข้อความปกติแสดงเป็นตัวหนาตามกล่อง
    [slant] ข้อความตัวตรงแสดงเป็นตัวเอียงตามกล่อง
   *[highlight] การไฮไลต์หายไป
}
import-loss-transform = การหมุน การพลิก หรือการครอบตัดหายไป
import-loss-color-dropped = สี { $color } ไม่มีสีใกล้เคียงในธีม: ใช้สีของธีมแทน
import-loss-text-truncated = ย่อข้อความให้อยู่ในขีดจำกัด
import-loss-table-truncated = ย่อตารางให้อยู่ในขีดจำกัด
import-loss-chart-truncated = ย่อข้อมูลแผนภูมิให้อยู่ในขีดจำกัด
import-loss-opaque = { $reason ->
    [media] ไม่ได้นำเข้าวิดีโอหรือเสียง (ไม่มีภาพสำรอง)
    [ole] ไม่ได้นำเข้าวัตถุที่ฝังไว้ (ไม่มีภาพสำรอง)
    [math] ไม่ได้นำเข้าสมการ (ไม่มีภาพสำรอง)
    [smartart] ไม่ได้นำเข้า SmartArt (ไม่มีภาพสำรอง)
   *[unknown] ไม่ได้นำเข้าวัตถุที่ไม่รองรับ (ไม่มีภาพสำรอง)
}
import-loss-smartart-layout = SmartArt ที่ไม่มีภาพวาด: จัดข้อความเป็นการ์ด และเค้าโครงของไดอะแกรมสูญหาย
import-loss-unsupported-image = ไม่ได้นำเข้าภาพรูปแบบ { $format }
import-loss-hidden-slide = นำเข้าสไลด์ที่ซ่อนไว้เป็นสไลด์ที่มองเห็น
import-loss-effects = เงา การสะท้อน และเอฟเฟกต์ 3 มิติหายไป
import-loss-series-dropped = แผนภูมิวงกลมแสดงได้เพียงชุดข้อมูลเดียว: เก็บไว้ { $kept } ตัดออก { $dropped }
import-loss-repeated-decor = ละส่วนหัวหรือท้ายกระดาษ “{ $text }” ที่ซ้ำใน { $slides } สไลด์: ธีมวาดของตัวเอง
import-loss-no-slot = ละเนื้อหา: เลย์เอาต์ที่เลือกไม่มีที่สำหรับเนื้อหานี้
import-loss-moved-to-notes = ย้ายข้อความไปที่บันทึกของผู้บรรยาย: หน้าปกไม่มีที่สำหรับข้อความนี้
import-loss-items-dropped = สไลด์มีองค์ประกอบมากเกินไป: ละองค์ประกอบ { $dropped } รายการ
import-loss-page-fitted = หน้าต้นฉบับ { $width } × { $height } pt ไม่ใช่ 16:9: ปรับขนาดเนื้อหาและจัดกึ่งกลางแล้ว
import-loss-paragraph-style = การจัดแนว ระยะบรรทัด ระยะย่อหน้า หรือการเยื้องของย่อหน้าถูกปรับตามกล่อง
import-loss-shape-style = { $effect ->
    [gradient] การไล่ระดับสีแสดงเป็นสีทึบ
    [picture] รูปภาพเติมถูกยืดตามกรอบของรูปร่าง
    [dash] เส้นประแสดงเป็นเส้นทึบ
    [arrow] ไม่ได้วาดหัวลูกศรของเส้น
   *[geometry] รูปร่างที่ไม่รู้จักแสดงเป็นสี่เหลี่ยมผืนผ้า
}
import-loss-layout-dropped = เลย์เอาต์มากเกินไปสำหรับแพ็กเดียว: “{ $layout }” ไม่มีวิดเจ็ต สไลด์ของมันใช้วิดเจ็ตว่างและได้รับการตกแต่งเป็นองค์ประกอบ
import-loss-decor-truncated = ตัดการตกแต่งให้พอดีกับขนาดไฟล์แพ็ก: ละองค์ประกอบ { $omitted } รายการ
import-loss-table-style = รูปแบบตารางเป็นค่าประมาณ: พื้นหลังเซลล์ เส้นขอบ ความกว้างคอลัมน์ ความสูงแถว หรือขนาดข้อความเฉพาะของตารางหายไป
import-loss-overflow = องค์ประกอบ “{ $element }” เกินขอบสไลด์
import-loss-empty-data = ตารางหรือแผนภูมิที่ไม่มีข้อมูล: ไม่ได้วางสิ่งใด
import-reference-unavailable = ไม่มีคะแนนภาพ: { $cause ->
    [timeout] การเรนเดอร์อ้างอิงใช้เวลานานเกินไป
    [memory] การเรนเดอร์อ้างอิงใช้หน่วยความจำมากเกินไป
    [pages] การเรนเดอร์อ้างอิงมี { $reference } หน้า แต่เด็คมี { $deck } หน้า
    [missing] ไม่พบ LibreOffice (soffice) โปรดระบุพาธใน import.soffice
    [refused] พบ LibreOffice แต่ทำงานที่นี่ไม่ได้ โปรดระบุไฟล์ไบนารีใน import.soffice (…/LibreOffice.app/Contents/MacOS/soffice) ไม่ใช่สคริปต์
   *[failed] ตัวเรนเดอร์อ้างอิงอ่านงานนำเสนอไม่ได้
}
import-region-suspect = ส่วนต่างที่พักไว้ ซึ่งเป็นข้อผิดพลาดที่ทราบของตัวเรนเดอร์อ้างอิง: { $limit ->
    [autofit] มันย่อข้อความที่ปรับให้พอดีกล่องเมื่อ PowerPoint ไม่ได้บันทึกมาตราส่วนไว้
    [tracking] มันวาดข้อความที่เว้นระยะตัวอักษรกว้างกว่าจริง
    [chart] มันวาดแผนภูมิได้เพียงคร่าว ๆ
    [default_font] มันวาดข้อความที่มีเพียงค่าเริ่มต้นของงานนำเสนอระบุฟอนต์ ด้วยฟอนต์สำรองของมันเอง
    [no_substitute] มันไม่มีฟอนต์ทดแทนสำหรับฟอนต์นี้ จึงวาดด้วยฟอนต์อื่น
    [smart_art_style] มันวาดข้อความ SmartArt ด้วยสไตล์ของมันเอง
   *[smart_art] มันวาดข้อความ SmartArt เล็กเกินไป
}
import-font-substituted = แทนที่ { $family } ด้วย { $by } ที่มีเมตริกเข้ากันได้
import-font-missing = ไม่พบ { $family }: ข้อความใช้ฟอนต์ { $by }
import-font-restricted = { $family }: สัญญาอนุญาตห้ามฝังบางสไตล์ลงในงานนำเสนอ ข้อความในสไตล์เหล่านั้นใช้สไตล์อื่นของฟอนต์
import-font-restricted-substituted = ฝัง { $family } ลงในงานนำเสนอไม่ได้ (สัญญาอนุญาต): แทนที่ด้วย { $by } ที่มีเมตริกเข้ากันได้
import-font-restricted-missing = ฝัง { $family } ลงในงานนำเสนอไม่ได้ (สัญญาอนุญาต): ข้อความใช้ฟอนต์ { $by }
import-font-too-large = { $family }: ไฟล์ใหญ่เกินกว่าจะฝังในเด็ค ข้อความใช้ฟอนต์ { $by }
import-font-missing-no-fallback = ไม่พบ { $family } และฟอนต์เนื้อหาของธีม: ข้อความแสดงด้วยฟอนต์เริ่มต้นของเอนจิน
import-font-too-large-no-fallback = { $family }: ไฟล์ใหญ่เกินกว่าจะฝังในเด็ค และไม่มีฟอนต์เนื้อหาของธีมด้วย: ข้อความแสดงด้วยฟอนต์เริ่มต้นของเอนจิน
import-font-restricted-no-fallback = ฝัง { $family } ลงในงานนำเสนอไม่ได้ (สัญญาอนุญาต) และไม่มีฟอนต์เนื้อหาของธีมด้วย: ข้อความแสดงด้วยฟอนต์เริ่มต้นของเอนจิน
import-warning-effect-ignored = ไม่ได้นำเข้าเอฟเฟกต์: { $detail }
import-warning-approximated = แสดงผลแบบประมาณ: { $detail }
import-warning-unreadable-item = ข้ามรายการที่อ่านไม่ได้: { $detail }
import-warning-unreadable-part = ส่วนที่อ่านไม่ได้: { $detail }
import-warning-missing-part = ส่วนที่ขาดหายไป: { $detail }
import-warning-unsupported-chart = แผนภูมิที่ไม่รองรับ: { $detail }
import-warning-unsupported-image = รูปแบบรูปภาพที่ไม่รองรับ: { $detail }
import-warning-oversized-image = รูปภาพใหญ่เกินกว่าจะนำเข้าได้ (จำนวนพิกเซล): { $detail }
import-warning-external-image = รูปภาพที่ลิงก์อยู่นอกไฟล์ ไม่ได้นำเข้า: { $detail }
import-warning-unsafe-svg = ล้างเนื้อหาที่ไม่ปลอดภัยออกจากรูปภาพ SVG หรือตัดรูปภาพทิ้ง: { $detail }
import-warning-unknown-table-style = สไตล์ตารางที่ไม่รู้จัก: { $detail }
import-warning-unsafe-link = ปฏิเสธลิงก์: { $detail }
import-warning-nesting-too-deep = การซ้อนลึกเกินไป ถูกตัด: { $detail }
import-warning-font-embedded-unreadable = อ่านฟอนต์ที่ฝังไว้ไม่ได้: { $detail }
import-warning-truncated = คำเตือนมากเกินไป: ละคำเตือนที่เหลือ
render-chart-too-many-values = มีค่าที่จะวาดมากเกินไป ({ $count } สูงสุด { $max })

lint-at-slide = สไลด์ { $number } ({ $slide })
lint-at-element = สไลด์ { $number } ({ $slide }) องค์ประกอบ { $element }
lint-underfilled = { $at }: เนื้อหาเต็มเพียง { $fill }% ของพื้นที่เนื้อหา เพิ่มเนื้อหา ขยาย หรือใช้เลย์เอาต์ที่โปร่งกว่า
lint-overflow = { $at }: { $side ->
    [page] ล้นไปอีกหน้า ย่อข้อความหรือแบ่งสไลด์
    [right] เกินขอบขวา { $pt } pt ย่อหรือทำให้แคบลง
   *[bottom] เกินขอบล่าง { $pt } pt ย่อข้อความหรือแบ่งสไลด์
}
lint-overlap = { $at }: ข้อความทับ { $with } ({ $pct }% ของอันที่เล็กกว่า) ย้ายหรือปรับขนาดอันใดอันหนึ่ง
lint-placeholder = { $at }: { $field } ยังมีข้อความตัวยึด “{ $text }” เขียนข้อความจริง
lint-title-count = { $at }: ชื่อสไลด์ระบุ { $said } แต่ไม่มีกลุ่มใดในเนื้อหาที่มีจำนวนเท่านั้น (กลุ่มใหญ่สุดมี { $shown }) โปรดทำให้ชื่อและสไลด์ตรงกัน
lint-count-2 = สองข้อ, สองประการ, สองขั้นตอน, สองแนวทาง, สองเรื่อง, สองด้าน, สองส่วน, สองวิธี, สองเหตุผล, สองกลยุทธ์
lint-count-3 = สามข้อ, สามประการ, สามขั้นตอน, สามแนวทาง, สามเรื่อง, สามด้าน, สามส่วน, สามวิธี, สามเหตุผล, สามกลยุทธ์
lint-count-4 = สี่ข้อ, สี่ประการ, สี่ขั้นตอน, สี่แนวทาง, สี่เรื่อง, สี่ด้าน, สี่ส่วน, สี่วิธี, สี่เหตุผล, สี่กลยุทธ์
lint-count-5 = ห้าข้อ, ห้าประการ, ห้าขั้นตอน, ห้าแนวทาง, ห้าเรื่อง, ห้าด้าน, ห้าส่วน, ห้าวิธี, ห้าเหตุผล, ห้ากลยุทธ์
lint-count-6 = หกข้อ, หกประการ, หกขั้นตอน, หกแนวทาง, หกเรื่อง, หกด้าน, หกส่วน, หกวิธี, หกเหตุผล, หกกลยุทธ์
lint-count-7 = เจ็ดข้อ, เจ็ดประการ, เจ็ดขั้นตอน, เจ็ดแนวทาง, เจ็ดเรื่อง, เจ็ดด้าน, เจ็ดส่วน, เจ็ดวิธี, เจ็ดเหตุผล, เจ็ดกลยุทธ์
lint-count-8 = แปดข้อ, แปดประการ, แปดขั้นตอน, แปดแนวทาง, แปดเรื่อง, แปดด้าน, แปดส่วน, แปดวิธี, แปดเหตุผล, แปดกลยุทธ์
lint-count-9 = เก้าข้อ, เก้าประการ, เก้าขั้นตอน, เก้าแนวทาง, เก้าเรื่อง, เก้าด้าน, เก้าส่วน, เก้าวิธี, เก้าเหตุผล, เก้ากลยุทธ์
lint-count-10 = สิบข้อ, สิบประการ, สิบขั้นตอน, สิบแนวทาง, สิบเรื่อง, สิบด้าน, สิบส่วน, สิบวิธี, สิบเหตุผล, สิบกลยุทธ์
lint-count-measures = ปี, เดือน, สัปดาห์, วัน, ชั่วโมง, นาที, วินาที, ล้าน, พัน, หมื่น, แสน, เท่า, เปอร์เซ็นต์, %, บาท, ดอลลาร์
lint-count-labels = ที่, ยี่, บทที่, ขั้นที่, ระยะที่, หน้า
