# อินเทอร์เฟซของแอป (React) โหลดโดย ui/src/i18n.ts ผ่านคำขอ « messages »
ui-loading = กำลังโหลด…

## เอกสาร

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · ชุดเลย์เอาต์
   *[other] { $name } · ชุดวิดเจ็ต
}
ui-title-rename = เปลี่ยนชื่องานนำเสนอ
ui-title-field = ชื่องานนำเสนอ
ui-status-unsaved = มีการเปลี่ยนแปลงที่ยังไม่บันทึก
ui-status-saved = บันทึกแล้ว
ui-status-never-saved = ยังไม่ได้บันทึก
ui-caption-pack = { $kind ->
    [layouts] { $count ->
       *[other] { $count } เลย์เอาต์
    }
   *[other] { $count ->
       *[other] { $count } วิดเจ็ต
    }
} · { $status }
ui-caption-slides = { $count ->
   *[other] { $count } สไลด์
} · { $status }
ui-warnings-count = { $count ->
   *[other] คำเตือน { $count } รายการ
}
ui-warnings-more = { $count ->
   *[other] คำเตือนอีก { $count } รายการ
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = งานนำเสนอ: { $text }
ui-confirm-quit-pack = ออกโดยไม่บันทึกชุดที่แก้ไขหรือไม่
ui-confirm-quit-theme = ออกโดยไม่บันทึกธีมที่แก้ไขหรือไม่
ui-confirm-quit-read-only-theme = ไม่สามารถบันทึก { $theme } ที่นี่ได้ ปิดแท็บนี้และทิ้งการแก้ไขหรือไม่
ui-confirm-update-opener = อัปเดต “{ $deck }” เป็นเวอร์ชันนี้ของชุด “{ $pack }” หรือไม่
ui-confirm-update-opener-copy = เปลี่ยน “{ $deck }” ไปใช้สำเนา “{ $pack }” หรือไม่
ui-confirm-update-opener-theme = อัปเดต “{ $deck }” เป็นเวอร์ชันนี้ของธีม “{ $pack }” หรือไม่
ui-close-writes-pending = แท็บนี้ยังบันทึกอยู่ โปรดปิดอีกครั้งในอีกสักครู่
ui-confirm-close-writes-pending = แท็บนี้ยังบันทึกอยู่ ปิดต่อไปและทิ้งสิ่งที่ยังไม่ได้บันทึกหรือไม่
ui-confirm-close-writes-pending-linked = แท็บนี้ยังบันทึกอยู่ และแท็บชุดเหล่านี้จะปิดไปพร้อมกันโดยไม่ได้บันทึก: { $tabs } ปิดต่อไปและทิ้งสิ่งที่ยังไม่ได้บันทึกหรือไม่
ui-confirm-close-tab-writes-pending = แท็บ “{ $tab }” ยังบันทึกอยู่ ปิดต่อไปและทิ้งสิ่งที่ยังไม่ได้บันทึกหรือไม่
ui-confirm-quit-read-only-pack = ไม่สามารถบันทึก { $pack } ที่นี่ได้ ปิดแท็บนี้และทิ้งการแก้ไขหรือไม่ หากต้องการเก็บไว้ โปรดขอให้เอเจนต์บันทึกเป็นชุดใหม่
ui-confirm-discard-ok = ปิดโดยไม่บันทึก
ui-confirm-update-ok = อัปเดต
ui-confirm-update-later = ไว้ทีหลัง

## การแจ้งเตือน

ui-toast-copied = บันทึกสำเนาแล้ว
ui-toast-field-gone = ช่องที่คุณกำลังแก้ไขไม่มีอยู่แล้ว: ข้อความที่พิมพ์สูญหาย
ui-toast-edit-replaced = ข้อความนี้เปลี่ยนไประหว่างที่คุณแก้ไข: ฉบับของคุณแทนที่แล้ว เลิกทำจะคืนอีกฉบับ

## แถบเครื่องมือ

ui-toolbar-undo = เลิกทำ
ui-toolbar-undo-label = เลิกทำ: { $label }
ui-toolbar-redo = ทำซ้ำ
ui-toolbar-redo-label = ทำซ้ำ: { $label }
ui-divider-pile = ความกว้างของกองสไลด์
ui-divider-notes = ความกว้างของเธรดเอเจนต์
ui-toolbar-theme = ธีม
ui-toolbar-finish = เสร็จสิ้น
ui-pack-deck-only = บันทึกไว้ในงานนำเสนอนี้เท่านั้น
ui-toolbar-open = เปิด
ui-menu = เมนู
ui-menu-new-widget-pack = แพ็กวิดเจ็ตใหม่
ui-menu-new-layout-pack = แพ็กเลย์เอาต์ใหม่
ui-menu-new-theme = ธีมใหม่
ui-toolbar-add-label = เพิ่มลงในสไลด์
ui-side-packs = แพ็กของงานนำเสนอ
ui-side-packs-update = แพ็กของงานนำเสนอ — มีการอัปเดต
ui-side-panel = แผงด้านข้าง
ui-side-fold = ยุบแผงด้านข้าง
ui-side-unfold = ขยายแผงด้านข้าง
ui-toolbar-history = แสดงประวัติ
ui-toolbar-thumbs-show = แสดงภาพย่อ
ui-toolbar-thumbs-hide = ซ่อนภาพย่อ
ui-toolbar-remove-slide = ลบสไลด์
ui-toolbar-remove-hint = สไลด์ { $n } · เลิกทำด้วย ⌘Z

## ป้ายกำกับการเลิกทำ

ui-undo-add-widget = เพิ่ม “{ $name }”
ui-undo-new-slide = สไลด์ใหม่: { $name }
ui-undo-move-slide = ย้ายสไลด์
ui-undo-remove-slide = ลบสไลด์
ui-undo-remove = ลบ
ui-undo-paste = วาง
ui-undo-place-on-grid = วางบนเส้นตาราง
ui-undo-move-on-grid = ย้ายบนเส้นตาราง
ui-undo-resize-on-grid = ปรับขนาดบนเส้นตาราง
ui-undo-change-anchor = เปลี่ยนจุดยึด
ui-undo-move = ย้าย
ui-undo-resize = ปรับขนาด
ui-undo-edit-slide = แก้ไขสไลด์
ui-undo-rename-pack = เปลี่ยนชื่อชุด
ui-undo-rename-deck = เปลี่ยนชื่องานนำเสนอ

## รายการสไลด์

ui-pile-slides = สไลด์
ui-pile-layouts = เลย์เอาต์
ui-pile-add-slide = สไลด์ใหม่
ui-pile-drag-hint = ลากเพื่อย้าย · ⌥↑ ⌥↓
ui-slide-alt = สไลด์ { $n }

## พื้นที่ทำงาน

ui-stage-rendering = กำลังเรนเดอร์…
ui-stage-elements = องค์ประกอบของสไลด์
ui-stage-fields = ช่องของสไลด์
ui-stage-edit-text = แก้ไขข้อความ
ui-stage-hint-plain = Enter หรือ Tab เพื่อไปช่องถัดไป · Esc เพื่อยกเลิก
ui-stage-hint-rich = Tab เพื่อไปช่องถัดไป · ⌘ Enter เพื่อยืนยัน · ใช้ “- ” สำหรับหัวข้อย่อย · ใช้ “# ” สำหรับหัวเรื่อง · ⌘B ตัวหนา ⌘I ตัวเอียง ⌘K ลิงก์
ui-field = { $kind ->
    [title] ชื่อเรื่อง
    [subtitle] ชื่อรอง
    [kicker] คำนำ
    [text] ข้อความ
    [body] เนื้อหา
    [author] ผู้เขียน
    [date] วันที่
    [organization] องค์กร
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] ข้อความ
    [card] การ์ด
    [image] รูปภาพ
    [shape] รูปร่าง
    [chart] แผนภูมิ
    [table] ตาราง
    [stack] สแตก
   *[other] { $kind }
}
ui-grid-cell = คอลัมน์ { $cols } · แถว { $rows }
ui-ghost-zone = โซน

## บันทึกของสไลด์

ui-notes = เครื่องมือสไลด์
ui-stepper-less = { $label }: ลดหนึ่ง
ui-stepper-more = { $label }: เพิ่มหนึ่ง
ui-list-item = รายการ
ui-list-add = เพิ่ม{ $item }
ui-list-remove = ลบ{ $item }
ui-list-move = ย้าย{ $item }
ui-list-full = รายการเต็มแล้ว ({ $max })
ui-list-data-header = ข้อมูลของรายการ
ui-list-data-shared = ใช้ร่วมกันโดยมุมมอง { $count } มุมมอง
ui-list-data-bind = ข้อมูล
ui-list-data-read-only = จากคิวรี: อ่านอย่างเดียว
ui-list-cell-refused = ค่านี้ไม่ตรงกับฟิลด์นี้ สไลด์จึงไม่แสดงอะไรตรงนี้ แก้ไขค่าเพื่อแก้ปัญหา
ui-list-cell-refused-query = ค่านี้ไม่ตรงกับฟิลด์นี้ สไลด์จึงไม่แสดงอะไรตรงนี้ คิวรีเป็นตัวกำหนดค่านี้
ui-list-cell-refused-unread = ค่านี้ไม่ตรงกับฟิลด์นี้และยาวเกินกว่าจะแสดงตรงนี้
ui-list-cell-refused-empty = (ค่าที่ถูกปฏิเสธ)
ui-list-cell-refused-asset = ไฟล์นี้ไม่ตรงกับฟิลด์นี้ สไลด์จึงไม่แสดงอะไรตรงนี้
ui-list-cells-refused-more = { $count ->
   *[other] อีก { $count } เซลล์ไม่ตรงกับฟิลด์
}
ui-undo-list-move = ย้าย{ $item }
ui-agent-color-other = สีอื่น
ui-agent-thread = เอเจนต์
ui-agent-new-conversation = บทสนทนาใหม่
ui-agent-undo-turn = เลิกทำรอบนี้
ui-agent-detach = เปิดเอเจนต์ในหน้าต่างแยก
ui-agent-attach = นำเอเจนต์กลับมาที่หน้าต่างหลัก
ui-agent-window-empty = ไม่มีเอเจนต์สำหรับแท็บนี้
ui-agent-kept-in-draft = ไม่มีที่ให้เขียน: เก็บข้อความไว้ในฉบับร่าง
ui-agent-panel-missing = เอเจนต์ยังไม่พร้อม: เก็บข้อความไว้ในฉบับร่าง
ui-agent-md-table = ตารางที่เลื่อนได้
ui-draft = ฉบับร่าง
ui-draft-send = ส่งถึงเอเจนต์
ui-draft-send-title = ส่งถึงเอเจนต์ (⌘↩)
ui-draft-discard = ทิ้ง
ui-pasted-image = { $type } { $size }
ui-draft-attachments = ไฟล์แนบ
ui-draft-remove-image = ลบรูปภาพนี้
ui-attachment-remove = ลบ { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } ว่างเปล่า
ui-attach-too-large = { $name } เกินขีดจำกัด { NUMBER($mb) } MB
ui-attach-too-many-images = ฉบับร่างมีรูปภาพครบจำนวนสูงสุดแล้ว ({ $max })
ui-attach-too-many-documents = ฉบับร่างมีเอกสารครบจำนวนสูงสุดแล้ว ({ $max })
ui-attach-not-ready = ไฟล์แนบยังไม่พร้อม: โปรดลองอีกครั้งในอีกสักครู่
ui-attach-too-many-files = ไฟล์มากเกินไปในครั้งเดียว: จำกัดที่ { $max } ไฟล์
ui-image-drop-insecure = หน้านี้วางรูปภาพไม่ได้: เปิดในแอปหรือจากที่อยู่ภายในเครื่อง
ui-image-drop-too-large = รูปภาพเหล่านี้รวมกันเกินขีดจำกัด { NUMBER($mb) } MB
ui-image-drop-no-room = สไลด์นี้ไม่มีที่ว่างสำหรับรูปภาพ
ui-image-drop-not-image = วางได้เฉพาะรูปภาพ PNG, JPEG, GIF และ WebP บนสไลด์
ui-image-drop-shrunk = ย่อรูปภาพ { $count } รูปให้อยู่ในขีดจำกัดขนาดแล้ว
ui-image-drop-animated = { $name } เป็นภาพเคลื่อนไหวและเกินขีดจำกัด { NUMBER($mb) } MB: หากย่อจะเหลือเพียงเฟรมแรก
ui-image-drop-unreadable = ไม่สามารถอ่าน { $name } เป็นรูปภาพได้
ui-attach-files = แนบไฟล์
ui-draft-send-needs-text = บอกว่าจะให้ทำอะไรกับรูปนี้
ui-agent-state-idle = เอเจนต์
ui-agent-state-starting = เอเจนต์กำลังเริ่ม…
ui-agent-state-working = เอเจนต์กำลังทำงาน…
ui-agent-dock = กำลังดำเนินการ
ui-agent-jump = ↓ รอบปัจจุบัน
ui-agent-tool-input = อาร์กิวเมนต์
ui-agent-tool-output = ผลลัพธ์
ui-agent-sheet = คำถามของเอเจนต์
ui-agent-sheet-keys = 1–4 เลือก · Enter ยืนยัน · E แก้ไข · Esc ยกเลิก
ui-agent-variants = รูปแบบอื่น
ui-agent-drawer-keys = คลิกหรือ 1–4 · Esc ปิด
ui-agent-confirm = การยืนยันของเอเจนต์

## การพิมพ์ด้วยเสียง

ui-dictation = การพิมพ์ด้วยเสียง
ui-dictation-start = พิมพ์ด้วยเสียง
ui-dictation-start-title = พิมพ์ด้วยเสียง (⌘D)
ui-dictation-type = พิมพ์ถึงเอเจนต์
ui-dictation-type-title = พิมพ์ถึงเอเจนต์ (⌘K)
ui-dictation-agent-stop = หยุดเอเจนต์ (⌘⇧D หรือ Esc)
ui-dictation-agent-working = เอเจนต์กำลังทำงาน…
ui-dictation-agent-working-hint = ⌘⇧D หรือ Esc เพื่อหยุด
ui-dictation-finish = จบการพิมพ์ด้วยเสียง
ui-dictation-finish-title = จบ (⌘D)
ui-dictation-finish-send-title = จบและส่ง (⌘D)
ui-dictation-cancel = ยกเลิก
ui-dictation-preparing = กำลังเตรียมการพิมพ์ด้วยเสียง…
ui-dictation-heard-nothing = ไม่ได้ยินเสียง: ลองพูดใกล้ไมโครโฟนขึ้นอีกนิด
ui-dictation-to-cursor = ที่เคอร์เซอร์
ui-dictation-to-draft = ลงในฉบับร่าง
ui-dictation-downloading = กำลังดาวน์โหลดโมเดล { $name }
ui-dictation-download-progress = { $percent }% · { $received } จาก { $total } · ครั้งเดียวเท่านั้น
ui-dictation-listening = กำลังฟัง · { $time }
ui-dictation-transcribing = กำลังถอดเสียงประโยคสุดท้าย…
ui-dictation-stop-in = หยุดใน { $duration }
ui-dictation-speak = พูดได้เลย ข้อความจะปรากฏที่นี่…
ui-dictation-auto-stop = หยุดเมื่อเงียบ { $duration }
ui-dictation-to-download = ต้องดาวน์โหลด { $size }
ui-dictation-settings = การตั้งค่า
ui-dictation-language-auto = ตรวจหาอัตโนมัติ
ui-dictation-model-unavailable = ไม่รองรับภาษานี้
ui-dictation-api-key-missing = ยังไม่ได้ตั้งค่า { $var }
ui-hands-free-on = กำลังฟังแบบแฮนด์ฟรี
ui-hands-free-pause = หยุดหรือฟังต่อแบบแฮนด์ฟรี (⌘D)
ui-hands-free-paused = หยุดฟังแบบแฮนด์ฟรีชั่วคราว
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } วินาที
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## ตัวเลือกเทมเพลต

ui-picker-new-slide = สไลด์ใหม่
ui-picker-set-mine = { $name } · ของฉัน
ui-picker-set-received = { $name } · ที่ได้รับ
ui-picker-keys = ← → เพื่อเลื่อนดู · Enter เพื่อเพิ่ม · Esc เพื่อปิด
ui-picker-close = ปิด
ui-picker-list = เลย์เอาต์
ui-widget-picker-filter = กรองตามชื่อ ป้ายกำกับ หรือคำอธิบาย
ui-widget-picker-empty = ไม่มีวิดเจ็ตที่ตรงกับ “{ $query }”
ui-widget-picker-list = วิดเจ็ต
ui-widget-picker-keys = ลูกศรเพื่อเลื่อนดู · Enter เพื่อเพิ่ม · Esc เพื่อปิด

## แผนภูมิ

ui-chart-panel = แผนภูมิ
ui-chart-kinds = ประเภทแผนภูมิ
ui-chart-kind = { $kind ->
    [line] เส้น
    [pie] วงกลม
    [scatter] กระจาย
    [radar] เรดาร์
    [waterfall] น้ำตก
   *[bar] แท่ง
}
ui-chart-no-data = แผนภูมินี้ไม่มีตารางข้อมูล
ui-chart-options = ตัวเลือกแผนภูมิ
ui-chart-stack = ซ้อนกัน
ui-chart-waterfall-hint = เลือก «รวม» เพื่อแสดงแท่งผลรวม
ui-chart-waterfall-hint-colors = เลือกสีของแท่งได้ที่ท้ายแถว
ui-chart-colors = สีของชุดข้อมูล
ui-chart-color-of = สีของ { $name }
ui-chart-color-auto = อัตโนมัติ
ui-chart-color-pick = สี { $n }
ui-chart-row-color-header = สีของแท่ง
ui-chart-row-color-of = สีของแท่งในแถว { $row }
ui-chart-column-name = ชื่อคอลัมน์ { $col }
ui-chart-remove-column = ลบคอลัมน์
ui-chart-cell = แถว { $row }, คอลัมน์ { $col }
ui-chart-remove-row = ลบแถว
ui-chart-add-row = แถว
ui-chart-add-column = คอลัมน์
ui-chart-series = ชุดข้อมูล { $n }

## ตาราง

ui-table-panel = ตาราง
ui-table-options = ตัวเลือกตาราง
ui-table-header-row = แถวส่วนหัว
ui-table-header-column = คอลัมน์แรกเป็นส่วนหัว
ui-table-striped = แถวสลับสี
ui-table-alignment = การจัดแนวคอลัมน์
ui-table-align-of = การจัดแนวของ { $name }
ui-table-align = { $align ->
    [start] ชิดต้น
    [center] กึ่งกลาง
    [end] ชิดท้าย
   *[auto] อัตโนมัติ
}
ui-table-column = คอลัมน์ { $n }
ui-table-no-data = ตารางนี้ไม่มีข้อมูล
ui-show-as = แสดงเป็น
ui-show-as-table = แสดงเป็นตาราง
ui-show-as-chart = แสดงเป็นแผนภูมิ

## ไฟล์

ui-file-open-prompt = พาธของไฟล์ที่จะเปิด (.oku-slides.pdf, .json หรือ .pptx)
ui-file-filter-presentations = งานนำเสนอ
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = บันทึกเป็น (พาธแบบเต็ม)

## แท็บ

ui-tabs = งานนำเสนอที่เปิดอยู่
ui-tab-new = แท็บใหม่
ui-tab-close = ปิดแท็บ
ui-tab-unsaved = การเปลี่ยนแปลงที่ยังไม่บันทึก
ui-tab-kind-pack = { $title }, ชุด{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, ธีม{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = ธีม
ui-preview-theme = ธีมตัวอย่าง
ui-preview-label = ตัวอย่าง:
ui-preview-span = ช่องตัวอย่าง
ui-preview-span-full = เต็มความกว้าง
ui-preview-span-half = ครึ่งหนึ่ง
ui-preview-span-third = หนึ่งในสาม
ui-tab-move-new-window = ย้ายไปหน้าต่างใหม่
ui-tab-move-to = ย้ายไปหน้าต่าง { $n }
ui-tab-close-others = ปิดแท็บอื่น
ui-close-cancel = ยกเลิก
ui-disk-replaced-question = { $file } บนดิสก์ถูกแทนที่ด้วยงานนำเสนออื่น
ui-disk-replaced-overwrite = เขียนทับ
ui-disk-replaced-save-as = บันทึกเป็น…
ui-same-deck-question = { $file } เป็นอีกเวอร์ชันหนึ่งของงานนำเสนอที่เปิดอยู่ในแท็บ “{ $title }”
ui-same-deck-merge = รวมเข้ากับแท็บนั้น
ui-same-deck-apart = เปิดแยก
ui-history = ประวัติ
ui-history-version = เวอร์ชันของ { $date }
ui-history-restore = กู้คืน
ui-history-close = ปิดประวัติ
ui-history-anonymous = ไม่ระบุชื่อ
ui-history-slider = เวอร์ชันของงานนำเสนอ
ui-history-removed-since = ถูกลบตั้งแต่นั้น
ui-history-changed-since = ถูกแก้ไขตั้งแต่นั้น
ui-history-added-since = สไลด์ที่เพิ่มตั้งแต่นั้น: { $count }
ui-help = ความช่วยเหลือ
ui-help-caption = สไลด์ { $index } จาก { $count } · อ่านอย่างเดียว
ui-slide-previous = สไลด์ก่อนหน้า
ui-slide-next = สไลด์ถัดไป
ui-present = งานนำเสนอ
ui-present-slide = สไลด์ { $index } จาก { $count }
ui-present-screen = นำเสนอแบบเต็มหน้าจอ
ui-help-close = ปิดความช่วยเหลือ
ui-help-search = ค้นหาในความช่วยเหลือ
ui-help-search-placeholder = ค้นหา…
ui-help-search-empty = ไม่พบผลลัพธ์
ui-help-search-count = { $count } ผลลัพธ์
ui-widgets-common = ใช้ร่วมกัน
ui-widgets-new = วิดเจ็ตใหม่
ui-widgets-name = ชื่อวิดเจ็ต (ตัวพิมพ์เล็ก ตัวเลข และขีดกลาง)
ui-layouts-name = ชื่อเลย์เอาต์ (ตัวพิมพ์เล็ก ตัวเลข และขีดกลาง)
ui-widgets-name-taken = ชื่อนี้ถูกใช้แล้ว
ui-widgets-name-letter = ชื่อต้องขึ้นต้นด้วยตัวอักษร
ui-widgets-empty = แพ็กนี้ยังไม่มีวิดเจ็ต
ui-layouts-new = เลย์เอาต์ใหม่
ui-layouts-empty = แพ็กนี้ยังไม่มีเลย์เอาต์
ui-confirm-delete-ok = ลบ
ui-widgets-preview = ตัวอย่างวิดเจ็ต
ui-widgets-no-preview = ไม่มีตัวอย่าง
ui-widgets-field-bound = เชื่อมกับงานนำเสนอ: อ่านอย่างเดียวที่นี่
ui-widgets-source = ซอร์สโค้ด
ui-widgets-settings-tab = การตั้งค่า
ui-widgets-unsaved = ยังไม่ได้บันทึก
ui-widgets-in-error = วิดเจ็ตที่มีข้อผิดพลาด
ui-widgets-none-in-error = ไม่มีวิดเจ็ตที่มีข้อผิดพลาด
ui-widgets-open = เปิดวิดเจ็ต { $name }
ui-widgets-delete-named = ลบ { $name }
ui-widgets-confirm-delete = ลบวิดเจ็ต “{ $name }” หรือไม่?
ui-layouts-confirm-delete = ลบเลย์เอาต์ “{ $name }” หรือไม่?
ui-pile-menu = การทำงานสำหรับ { $name }
ui-pile-menu-rename = เปลี่ยนชื่อ
ui-pile-menu-delete = ลบ
ui-pile-menu-duplicate = ทำซ้ำ
ui-pack-pile-hint = ลากเพื่อย้าย · ⌥↑ ⌥↓ · ดับเบิลคลิกหรือกด F2 เพื่อเปลี่ยนชื่อ
ui-theme-name = ชื่อธีม
ui-theme-unsaved = ยังไม่ได้บันทึกการเปลี่ยนแปลงธีม
ui-widgets-removed-by-agent = เอเจนต์ลบวิดเจ็ต { $name } แล้ว
ui-layouts-removed-by-agent = เอเจนต์ลบเลย์เอาต์ { $name } แล้ว

## นำเข้า

ui-import-title = นำเข้างานนำเสนอ PowerPoint
ui-import-mode = โหมดการนำเข้า
ui-import-hifi = สำเนาตรงต้นฉบับ
ui-import-hifi-note = คงรูปลักษณ์ของต้นฉบับไว้ ด้วยธีมและเลย์เอาต์ที่สร้างขึ้นสำหรับงานนำเสนอนี้
ui-import-retrofit = ใช้เลย์เอาต์ของฉัน
ui-import-retrofit-note = สร้างสไลด์ใหม่ด้วยชุดเลย์เอาต์และธีมจากคลัง
ui-import-layout-packs = ชุดเลย์เอาต์
ui-import-theme-default = ธีมเริ่มต้น
ui-import-no-packs = ไม่มีชุดเลย์เอาต์ในคลัง
ui-import-tune = ปรับแต่งอย่างละเอียดกับเอเจนต์
ui-import-tune-note = เอเจนต์เทียบแต่ละสไลด์กับต้นฉบับและแก้ส่วนที่ต่างกัน
ui-import-tune-note-retrofit = เอเจนต์เทียบแต่ละสไลด์กับต้นฉบับ และออกแบบวิดเจ็ตสำหรับรูปทรงที่เลย์เอาต์ของคุณแสดงไม่ได้
ui-import-tune-unavailable = ไม่มีเอเจนต์ที่ใช้งานได้: { $reason }
ui-import-submit = นำเข้า
ui-import-busy = กำลังนำเข้า…
ui-import-dismiss-waiting = ข้ามไฟล์ที่รออยู่ ({ $count })
ui-update-available = Oku Slides { $version } พร้อมใช้งานแล้ว
ui-update-install = ติดตั้งและรีสตาร์ท
ui-update-see-release = ดูรุ่นที่เผยแพร่
ui-update-later = ภายหลัง
ui-update-notice-close = ปิด
ui-update-installing = กำลังดาวน์โหลดการอัปเดต… { $percent }%
ui-update-downloading = กำลังดาวน์โหลดการอัปเดต…
ui-update-up-to-date = Oku Slides เป็นเวอร์ชันล่าสุดแล้ว
ui-update-check = ตรวจสอบการอัปเดต…
ui-about = เกี่ยวกับ Oku Slides
ui-about-version = เวอร์ชัน { $version }
ui-about-changelog = มีอะไรใหม่
ui-about-breaking = ไม่เข้ากัน
ui-about-close = ปิด

ui-shortcut-theme = ธีม, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = คู่มือสำหรับเอเจนต์
ui-guides-edit = วิธีแก้ไข
ui-guides-use = วิธีใช้
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = ในตัว
ui-guides-origin-local = ของคุณ
ui-guides-origin-received = ที่ได้รับ
ui-guides-approve = อนุมัติคู่มือนี้
ui-guides-awaiting = จะไม่ส่งให้เอเจนต์จนกว่าคุณจะอนุมัติ
ui-guides-awaiting-mixed = หากต้องการอนุมัติ ให้เลิกทำการแก้ไขคู่มือเหล่านี้ หรือเขียนใหม่หรือล้างคู่มือที่ยังรออนุมัติ
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = งานนำเสนอนี้มีแพ็กหรือธีม
ui-received-intro = ตรวจดูว่าแต่ละรายการมีอะไรบ้าง จะไม่มีสิ่งใดเข้าสู่คลังของคุณและไม่มีคู่มือใดถึงเอเจนต์จนกว่าคุณจะยืนยัน
ui-received-offline = แพ็กและธีมอ่านไฟล์ของคุณหรือเครือข่ายไม่ได้
ui-received-add = เพิ่มลงในคลังของฉัน
ui-received-approve = อนุมัติคู่มือ
ui-received-dismiss = ตกลง
ui-received-later = ภายหลัง
ui-received-install = จะเพิ่มลงในคลังของคุณ
ui-received-kind-widgets = วิดเจ็ต
ui-received-kind-layouts = เลย์เอาต์
ui-received-kind-theme = ธีม
ui-received-relation-new-pack = แพ็กใหม่
ui-received-relation-new-version = เวอร์ชันใหม่
ui-received-relation-held = มีอยู่ในคลังของคุณแล้ว
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = เนมสเปซ: { $namespace }
ui-received-items = เนื้อหา: { $names }
ui-received-more = { $names } และอีก { $count } รายการ
ui-received-requires = ต้องใช้: { $names }
ui-received-tokens = โทเค็น: { $names }
ui-received-fonts = ฟอนต์: { $names }
ui-received-profiles = โปรไฟล์เลย์เอาต์ { $count } รายการ
ui-received-code = โค้ด Typst: { NUMBER($kb) } KB
ui-trace-gone = องค์ประกอบนี้ไม่มีอยู่แล้ว
ui-inspector = ตัวตรวจสอบ
ui-inspector-data = ข้อมูล
ui-inspector-no-theme = ไม่มีธีม
ui-inspector-offer = เสนอโดยเอเจนต์
ui-data-pane = ข้อมูล
ui-data-pane-close = ปิดข้อมูล
ui-data-pane-resize = ปรับขนาดข้อมูล
ui-data-pane-maximize = ขยายข้อมูล
ui-data-pane-restore = ย่อข้อมูล
ui-data-shared-by = ใช้ร่วมกันโดย { $count } มุมมอง
ui-data-tab = ข้อมูล
ui-data-add = เพิ่มข้อมูล
ui-data-rename = เปลี่ยนชื่อ
ui-data-remove = ลบ
ui-data-column-type = ชนิดคอลัมน์
ui-data-type-text = ข้อความ
ui-data-type-number = ตัวเลข
ui-data-type-integer = จำนวนเต็ม
ui-data-type-bool = ใช่/ไม่ใช่
ui-data-type-date = วันที่
ui-data-views = { $count } มุมมอง
ui-data-unused = ไม่ได้ใช้
ui-data-size = คอลัมน์: { $columns } · แถว: { $rows }
ui-data-page = แถว { $first }–{ $last } จาก { $total }
ui-data-previous = แถวก่อนหน้า
ui-data-next = แถวถัดไป
ui-data-open = เปิดข้อมูล
ui-data-add-query = เพิ่มคิวรี
ui-data-kind-manual = ป้อนด้วยมือ
ui-data-kind-query = คิวรี
ui-data-state-pending = กำลังคำนวณ…
ui-data-state-ready = พร้อม
ui-data-state-failed = ล้มเหลว
ui-data-query-sql = คิวรี SQL
ui-data-query-apply = ใช้
ui-data-query-inputs = อ่าน:
ui-data-query-edit = แก้ไขคิวรี
ui-data-tags-title = แท็ก
ui-data-tags-add = ติดแท็กเวอร์ชันนี้
ui-data-tags-name = ชื่อแท็ก
ui-data-tags-remove = ลบแท็ก “{ $name }”
ui-data-tags-previous = PREVIOUS อ่านแท็กนี้
ui-data-tags-unreadable = ไม่มีประวัติที่นี่
ui-themes = ธีม
ui-offer-open = เปิด: { $title }
ui-offer-settings = การตั้งค่าที่เสนอ: { $title }
ui-knowledge-awaiting = งานนำเสนอนี้มีไฟล์ความรู้ { $count } รายการที่คุณยังไม่ได้อนุมัติ: เอเจนต์อ่านไฟล์เหล่านี้ไม่ได้
ui-knowledge-review = ตรวจสอบ…
ui-knowledge-over-limit = ฐานความรู้เกินขีดจำกัดแล้ว ({ $limits }) มีเพียงการลบไฟล์เท่านั้นที่ทำให้กลับมาอยู่ในขีดจำกัด: ขอให้เอเจนต์ลบบางไฟล์
ui-knowledge-limit-too-many-files = ไฟล์มากเกินไป
ui-knowledge-limit-file-too-large = มีไฟล์ที่ใหญ่เกินไป
ui-knowledge-limit-total-too-large = ขนาดรวมใหญ่เกินไป
ui-knowledge-dialog-title = ความรู้ที่ได้รับ
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = แสดง
ui-knowledge-hide = ซ่อน
ui-knowledge-hidden-chars = อักขระที่ซ่อนอยู่ { $count } ตัวแสดงเป็น ⟨U+…⟩
ui-knowledge-approve = อนุมัติ
ui-knowledge-too-large = ไฟล์นี้ใหญ่เกินกว่าจะอนุมัติได้: โปรดลบไฟล์นี้
ui-knowledge-more = มีไฟล์อีก { $count } รายการที่ไม่ได้แสดงในรายการ
ui-knowledge-close = ปิด
ui-knowledge-link-broken = ไฟล์นี้ไม่อยู่ในฐานความรู้
ui-knowledge-tree-label = ไฟล์ความรู้
ui-knowledge-empty = งานนำเสนอนี้ยังไม่มีความรู้
ui-knowledge-awaiting-badge = รอการอนุมัติ
ui-knowledge-file-gone = นำ { $path } ออกจากฐานความรู้แล้ว
ui-knowledge-trace-gone = ไฟล์นี้ไม่อยู่ในฐานความรู้แล้ว
ui-knowledge-truncated = ไม่แสดงส่วนที่เหลือของไฟล์นี้ ({ NUMBER($kb) } KB)
ui-knowledge-in-history = ฐานความรู้ใช้ไม่ได้ขณะดูประวัติ
ui-knowledge-header-invalid = อ่าน frontmatter ของไฟล์นี้ไม่ได้ จึงแสดงข้อความดิบแทน
ui-markdown-failed = ไม่สามารถแสดงข้อความนี้ได้
ui-markdown-link-blocked = ไม่สามารถเปิดลิงก์นี้จากที่นี่ได้
ui-knowledge-close-file = ปิดไฟล์
ui-knowledge-open-files = ไฟล์ที่เปิดอยู่
ui-knowledge-header-type = ประเภท
ui-knowledge-header-status = สถานะ
ui-knowledge-header-tags = แท็ก
ui-knowledge-header-generated = สร้างโดย
ui-knowledge-header-verified = ตรวจสอบแล้ว
ui-knowledge-header-stale = ล้าสมัย
ui-knowledge-header-sources = แหล่งที่มา
ui-knowledge-tab-title = { $name } — ความรู้
ui-data-canvas-tab-title = { $name } — ข้อมูล
ui-knowledge-open = ฐานความรู้
ui-knowledge-open-failed = ไม่สามารถแสดงฐานความรู้ได้
ui-tab-open-data-canvas = แคนวาสข้อมูล
ui-data-canvas-in-history = เด็คกำลังแสดงประวัติ: แคนวาสข้อมูลจะกลับมาเมื่อปิดประวัติ
ui-data-canvas-graph-failed = อ่านกราฟข้อมูลไม่ได้
ui-data-canvas-reveal-failed = แสดงสไลด์ไม่ได้
ui-data-canvas-previous = เวอร์ชันก่อนหน้า
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = กราฟข้อมูล
ui-data-canvas-aria-node = กด Enter หรือ Space เพื่อเลือกโหนด
ui-data-canvas-aria-edge = กด Enter หรือ Space เพื่อเลือกลิงก์
ui-data-canvas-controls = ตัวควบคุมผืนผ้าใบ
ui-data-canvas-zoom-in = ซูมเข้า
ui-data-canvas-zoom-out = ซูมออก
ui-data-canvas-fit = พอดีกับมุมมอง
ui-data-canvas-minimap = แผนที่ภาพรวม
ui-data-canvas-derive = ข้อมูลที่ได้มาใหม่
ui-data-canvas-derive-more = เลือกไว้ด้วย: { $count }
ui-data-canvas-expand = แสดงตารางเสมอ
ui-data-canvas-columns = คอลัมน์
ui-data-picker-title = ข้อมูลใด?
ui-data-picker-keys = ↑ ↓ เพื่อเลื่อนดู · Enter เพื่อเลือก · Esc เพื่อยกเลิก
ui-data-picker-list = ข้อมูลของเด็ค
ui-data-picker-new = ข้อมูลใหม่
ui-data-picker-failed = ไม่สามารถอ่านข้อมูลของเด็คได้
ui-data-picker-old-chart = แพ็ก Base ของงานนำเสนอนี้เก่ากว่าข้อมูล: อัปเดตแพ็กนี้ในแพ็กของงานนำเสนอเพื่อเลือกข้อมูลของแผนภูมินี้
