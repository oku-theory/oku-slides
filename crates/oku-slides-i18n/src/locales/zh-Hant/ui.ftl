# 應用程式介面（React）。由 ui/src/i18n.ts 透過「messages」請求載入。
ui-loading = 載入中…

## 文件

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · 版面配置套件
   *[other] { $name } · 小工具套件
}
ui-title-rename = 重新命名簡報
ui-title-field = 簡報標題
ui-status-unsaved = 有未儲存的變更
ui-status-saved = 已儲存
ui-status-never-saved = 尚未儲存
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count }個版面配置
       *[other] { $count }個版面配置
    }
   *[other] { $count ->
        [one] { $count }個小工具
       *[other] { $count }個小工具
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count }張投影片
   *[other] { $count }張投影片
} · { $status }
ui-warnings-count = { $count ->
   *[other] { $count }則警告
}
ui-warnings-more = { $count ->
   *[other] 另外{ $count }則警告
}
ui-warnings-entry = { $slide }：{ $text }
ui-warnings-entry-deck = 簡報：{ $text }
ui-confirm-quit-pack = 要結束而不儲存已修改的套件嗎？
ui-confirm-quit-theme = 要結束而不儲存已修改的主題嗎？
ui-confirm-quit-read-only-theme = 無法在此儲存 { $theme }。要關閉此分頁並遺失其變更嗎？
ui-confirm-update-opener = 要將「{ $deck }」更新為套件「{ $pack }」的此版本嗎？
ui-confirm-update-opener-copy = 要將「{ $deck }」切換為副本「{ $pack }」嗎？
ui-confirm-update-opener-theme = 要將「{ $deck }」更新為主題「{ $pack }」的此版本嗎？
ui-close-writes-pending = 此分頁仍在儲存：請稍後再次關閉。
ui-confirm-close-writes-pending = 此分頁仍在儲存。仍要關閉並遺失尚未儲存的內容嗎？
ui-confirm-close-writes-pending-linked = 此分頁仍在儲存，以下套件分頁將隨之關閉且不會儲存：{ $tabs }。仍要關閉並遺失尚未儲存的內容嗎？
ui-confirm-close-tab-writes-pending = 「{ $tab }」仍在儲存。仍要關閉並遺失尚未儲存的內容嗎？
ui-confirm-quit-read-only-pack = 無法在此儲存 { $pack }。要關閉此分頁並遺失其變更嗎？若要保留，請讓 AI 代理將其另存為新套件。
ui-confirm-discard-ok = 不儲存並關閉
ui-confirm-update-ok = 更新
ui-confirm-update-later = 以後再說

## 通知

ui-toast-copied = 副本已儲存
ui-toast-field-gone = 正在編輯的欄位已不存在：輸入的內容已遺失。
ui-toast-edit-replaced = 此文字在你編輯期間被更改：你的版本已取代它。還原可恢復另一個版本。

## 工具列

ui-toolbar-undo = 還原
ui-toolbar-undo-label = 還原：{ $label }
ui-toolbar-redo = 重做
ui-toolbar-redo-label = 重做：{ $label }
ui-divider-pile = 投影片堆寬度
ui-divider-notes = AI 代理對話寬度
ui-toolbar-theme = 主題
ui-toolbar-finish = 完成
ui-pack-deck-only = 僅儲存在此簡報中
ui-toolbar-open = 開啟
ui-menu = 選單
ui-menu-new-widget-pack = 新增小工具包
ui-menu-new-layout-pack = 新增版面包
ui-menu-new-theme = 新增主題
ui-toolbar-add-label = 新增至投影片
ui-side-packs = 簡報的套件
ui-side-packs-update = 簡報的套件（有可用的更新）
ui-side-panel = 側邊欄
ui-side-fold = 收合側邊欄
ui-side-unfold = 展開側邊欄
ui-toolbar-history = 顯示歷程記錄
ui-toolbar-thumbs-show = 顯示縮圖
ui-toolbar-thumbs-hide = 隱藏縮圖
ui-toolbar-remove-slide = 刪除投影片
ui-toolbar-remove-hint = 投影片 { $n } · 按 ⌘Z 還原

## 還原標籤

ui-undo-add-widget = 新增「{ $name }」
ui-undo-new-slide = 新投影片：{ $name }
ui-undo-move-slide = 移動投影片
ui-undo-remove-slide = 刪除投影片
ui-undo-remove = 刪除
ui-undo-paste = 貼上
ui-undo-place-on-grid = 放到格線上
ui-undo-move-on-grid = 在格線上移動
ui-undo-resize-on-grid = 在格線上調整大小
ui-undo-change-anchor = 變更錨定
ui-undo-move = 移動
ui-undo-resize = 調整大小
ui-undo-edit-slide = 編輯投影片
ui-undo-rename-pack = 重新命名套件
ui-undo-rename-deck = 重新命名簡報

## 投影片列表

ui-pile-slides = 投影片
ui-pile-layouts = 版面配置
ui-pile-add-slide = 新投影片
ui-pile-drag-hint = 拖曳以移動 · ⌥↑ ⌥↓
ui-slide-alt = 投影片 { $n }

## 舞台

ui-stage-rendering = 渲染中…
ui-stage-elements = 投影片元素
ui-stage-fields = 投影片欄位
ui-stage-edit-text = 編輯文字
ui-stage-hint-plain = Enter 或 Tab 前往下一個 · Esc 取消
ui-stage-hint-rich = Tab 前往下一個 · ⌘ Enter 確認 · 「- 」表示項目符號 · 「# 」表示標題 · ⌘B 粗體，⌘I 斜體，⌘K 連結
ui-field = { $kind ->
    [title] 標題
    [subtitle] 副標題
    [kicker] 眉標
    [text] 文字
    [body] 正文
    [author] 作者
    [date] 日期
    [organization] 組織
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] 文字
    [card] 卡片
    [image] 圖片
    [shape] 形狀
    [chart] 圖表
    [table] 表格
    [stack] 堆疊
   *[other] { $kind }
}
ui-grid-cell = 欄 { $cols } · 列 { $rows }
ui-ghost-zone = 區域

## 投影片備註

ui-notes = 投影片工具
ui-stepper-less = { $label }：減少一個
ui-stepper-more = { $label }：增加一個
ui-list-item = 項目
ui-list-add = 新增{ $item }
ui-list-remove = 刪除{ $item }
ui-list-move = 移動{ $item }
ui-list-full = 清單已滿（{ $max }）
ui-list-data-header = 清單資料
ui-list-data-shared = 由 { $count }個檢視共用
ui-list-data-bind = 資料
ui-list-data-read-only = 來自查詢：唯讀
ui-list-cell-refused = 此值不符合該欄位，因此投影片在此處不顯示任何內容。請編輯以修正。
ui-list-cell-refused-query = 此值不符合該欄位，因此投影片在此處不顯示任何內容。該值由查詢決定。
ui-list-cell-refused-unread = 此值不符合該欄位，且過長，無法在此顯示。
ui-list-cell-refused-empty = （被拒絕的值）
ui-list-cell-refused-asset = 此檔案不符合該欄位，因此投影片在此處不顯示任何內容。
ui-list-cells-refused-more = { $count ->
   *[other] 另有{ $count }個儲存格不符合
}
ui-undo-list-move = 移動{ $item }
ui-agent-color-other = 其他顏色
ui-agent-thread = AI 代理
ui-agent-new-conversation = 新對話
ui-agent-undo-turn = 還原本輪
ui-agent-detach = 在獨立視窗中開啟代理
ui-agent-attach = 將代理放回主視窗
ui-agent-window-empty = 此分頁沒有代理
ui-agent-kept-in-draft = 沒有可寫入的位置：文字已保留在草稿中
ui-agent-panel-missing = AI 代理尚未就緒：文字已保留在草稿中
ui-agent-md-table = 可捲動表格
ui-draft = 草稿
ui-draft-send = 傳送給 AI 代理
ui-draft-send-title = 傳送給 AI 代理 (⌘↩)
ui-draft-discard = 捨棄
ui-pasted-image = { $type } { $size }
ui-draft-attachments = 附件
ui-draft-remove-image = 移除此圖片
ui-attachment-remove = 移除 { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } 是空檔案。
ui-attach-too-large = { $name } 超過了 { NUMBER($mb) }MB 的上限。
ui-attach-too-many-images = 草稿中的圖片已達上限（{ $max }）。
ui-attach-too-many-documents = 草稿中的文件已達上限（{ $max }）。
ui-attach-not-ready = 附件尚未就緒：請稍後再試。
ui-attach-too-many-files = 一次加入的檔案太多：上限為{ $max }個。
ui-image-drop-insecure = 此頁面無法放置圖片：請在應用程式中或透過本機位址開啟。
ui-image-drop-too-large = 這些圖片合計超過了 { NUMBER($mb) }MB 的上限。
ui-image-drop-no-room = 此投影片沒有放置圖片的空間。
ui-image-drop-not-image = 只能將 PNG、JPEG、GIF 和 WebP 圖片拖放到投影片上。
ui-image-drop-shrunk = 已縮小{ $count }張圖片以符合大小上限。
ui-image-drop-animated = { $name } 是動畫圖片，超過了 { NUMBER($mb) }MB 的上限：縮小後只會保留第一格。
ui-image-drop-unreadable = 無法將 { $name } 讀取為圖片。
ui-attach-files = 附加檔案
ui-draft-send-needs-text = 請說明要如何處理它
ui-agent-state-idle = AI 代理
ui-agent-state-starting = AI 代理正在啟動…
ui-agent-state-working = AI 代理正在工作…
ui-agent-dock = 進行中
ui-agent-jump = ↓ 本輪
ui-agent-tool-input = 參數
ui-agent-tool-output = 結果
ui-agent-sheet = AI 代理的問題
ui-agent-sheet-keys = 1–4 選擇 · Enter 確認 · E 修改 · Esc 取消
ui-agent-variants = 變體
ui-agent-drawer-keys = 點擊或 1–4 · Esc 關閉
ui-agent-confirm = AI 代理的確認

## 聽寫

ui-dictation = 聽寫
ui-dictation-start = 聽寫
ui-dictation-start-title = 聽寫（⌘D）
ui-dictation-type = 寫訊息給 AI 代理
ui-dictation-type-title = 寫訊息給 AI 代理（⌘K）
ui-dictation-agent-stop = 停止 AI 代理（⌘⇧D 或 Esc）
ui-dictation-agent-working = AI 代理正在工作…
ui-dictation-agent-working-hint = ⌘⇧D 或 Esc 可停止
ui-dictation-finish = 結束聽寫
ui-dictation-finish-title = 結束（⌘D）
ui-dictation-finish-send-title = 結束並傳送（⌘D）
ui-dictation-cancel = 取消
ui-dictation-preparing = 正在準備聽寫…
ui-dictation-heard-nothing = 沒有聽到聲音：請靠近麥克風一點再說
ui-dictation-to-cursor = 插入至游標處
ui-dictation-to-draft = 到草稿
ui-dictation-downloading = 正在下載 { $name } 模型
ui-dictation-download-progress = { $percent }% · { $received } / { $total } · 只需一次
ui-dictation-listening = 聆聽中 · { $time }
ui-dictation-transcribing = 正在轉錄最後一句…
ui-dictation-stop-in = { $duration } 後停止
ui-dictation-speak = 請開始說話，文字會顯示在這裡…
ui-dictation-auto-stop = 靜音 { $duration } 後停止
ui-dictation-to-download = 需下載 { $size }
ui-dictation-settings = 設定
ui-dictation-language-auto = 自動偵測
ui-dictation-model-unavailable = 不支援該語言
ui-dictation-api-key-missing = 未設定 { $var }
ui-hands-free-on = 正在免持聆聽
ui-hands-free-pause = 暫停或繼續免持聆聽（⌘D）
ui-hands-free-paused = 免持聆聽已暫停
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } 秒
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## 範本選擇器

ui-picker-new-slide = 新投影片
ui-picker-set-mine = { $name } · 我的
ui-picker-set-received = { $name } · 收到的
ui-picker-keys = ← → 瀏覽 · Enter 新增 · Esc 關閉
ui-picker-close = 關閉
ui-picker-list = 版面配置
ui-widget-picker-filter = 依名稱、標籤或說明篩選
ui-widget-picker-empty = 沒有符合「{ $query }」的小工具。
ui-widget-picker-list = 小工具
ui-widget-picker-keys = 方向鍵瀏覽 · Enter 新增 · Esc 關閉

## 圖表

ui-chart-panel = 圖表
ui-chart-kinds = 圖表類型
ui-chart-kind = { $kind ->
    [line] 折線圖
    [pie] 圓餅圖
    [scatter] 散佈圖
    [radar] 雷達圖
    [waterfall] 瀑布圖
   *[bar] 長條圖
}
ui-chart-no-data = 此圖表沒有資料表。
ui-chart-options = 圖表選項
ui-chart-stack = 堆疊
ui-chart-waterfall-hint = 勾選「合計」即為合計長條。
ui-chart-waterfall-hint-colors = 在列末選擇長條的顏色。
ui-chart-colors = 系列顏色
ui-chart-color-of = { $name } 的顏色
ui-chart-color-auto = 自動
ui-chart-color-pick = 顏色 { $n }
ui-chart-row-color-header = 長條顏色
ui-chart-row-color-of = 第{ $row }列長條的顏色
ui-chart-column-name = 第 { $col } 欄的名稱
ui-chart-remove-column = 刪除欄
ui-chart-cell = 第 { $row } 列，第 { $col } 欄
ui-chart-remove-row = 刪除列
ui-chart-add-row = 列
ui-chart-add-column = 欄
ui-chart-series = 數列 { $n }

## 表格

ui-table-panel = 表格
ui-table-options = 表格選項
ui-table-header-row = 標題列
ui-table-header-column = 首欄作標題
ui-table-striped = 斑馬紋列
ui-table-alignment = 欄對齊
ui-table-align-of = { $name }的對齊方式
ui-table-align = { $align ->
    [start] 起始
    [center] 置中
    [end] 末尾
   *[auto] 自動
}
ui-table-column = 欄 { $n }
ui-table-no-data = 此表格沒有資料。
ui-show-as = 顯示為
ui-show-as-table = 顯示為表格
ui-show-as-chart = 顯示為圖表

## 檔案

ui-file-open-prompt = 要開啟的檔案路徑（.oku-slides.pdf、.json 或 .pptx）
ui-file-filter-presentations = 簡報
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = 另存為（完整路徑）

## 分頁

ui-tabs = 已開啟的簡報
ui-tab-new = 新增分頁
ui-tab-close = 關閉分頁
ui-tab-unsaved = 未儲存的變更
ui-tab-kind-pack = { $title }, 套件{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, 主題{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = 主題
ui-preview-theme = 預覽主題
ui-preview-label = 預覽：
ui-preview-span = 預覽位置
ui-preview-span-full = 整寬
ui-preview-span-half = 一半
ui-preview-span-third = 三分之一
ui-tab-move-new-window = 移至新視窗
ui-tab-move-to = 移至視窗 { $n }
ui-tab-close-others = 關閉其他分頁
ui-close-cancel = 取消
ui-disk-replaced-question = 磁碟上的 { $file } 已被另一份簡報取代。
ui-disk-replaced-overwrite = 覆寫
ui-disk-replaced-save-as = 另存新檔…
ui-same-deck-question = { $file } 是分頁「{ $title }」中已開啟簡報的一個版本。
ui-same-deck-merge = 合併到該分頁
ui-same-deck-apart = 單獨開啟
ui-history = 歷程記錄
ui-history-version = { $date } 的版本
ui-history-restore = 還原
ui-history-close = 關閉歷程記錄
ui-history-anonymous = 匿名
ui-history-slider = 簡報的版本
ui-history-removed-since = 此後已刪除
ui-history-changed-since = 此後已修改
ui-history-added-since = 此後新增的投影片：{ $count }
ui-help = 說明
ui-help-caption = 第{ $index }張，共 { $count }張 · 唯讀
ui-slide-previous = 上一張投影片
ui-slide-next = 下一張投影片
ui-present = 簡報
ui-present-slide = 第{ $index }張，共 { $count }張
ui-present-screen = 全螢幕簡報
ui-help-close = 關閉說明
ui-help-search = 搜尋說明
ui-help-search-placeholder = 搜尋…
ui-help-search-empty = 沒有結果
ui-help-search-count = { $count }個結果
ui-widgets-common = 共用
ui-widgets-new = 新增小工具
ui-widgets-name = 小工具名稱（小寫字母、數字和連字號）
ui-layouts-name = 版面配置名稱（小寫字母、數字和連字號）
ui-widgets-name-taken = 此名稱已被使用
ui-widgets-name-letter = 名稱必須以字母開頭
ui-widgets-empty = 此套件還沒有小工具。
ui-layouts-new = 新增版面配置
ui-layouts-empty = 此套件還沒有版面配置。
ui-confirm-delete-ok = 刪除
ui-widgets-preview = 小工具預覽
ui-widgets-no-preview = 無預覽
ui-widgets-field-bound = 已連結到簡報：此處唯讀
ui-widgets-source = 原始碼
ui-widgets-settings-tab = 設定
ui-widgets-unsaved = 未儲存
ui-widgets-in-error = 有錯誤的小工具
ui-widgets-none-in-error = 沒有小工具有錯誤
ui-widgets-open = 開啟小工具 { $name }
ui-widgets-delete-named = 刪除 { $name }
ui-widgets-confirm-delete = 刪除小工具「{ $name }」?
ui-layouts-confirm-delete = 刪除版面配置「{ $name }」?
ui-pile-menu = { $name } 的操作
ui-pile-menu-rename = 重新命名
ui-pile-menu-delete = 刪除
ui-pile-menu-duplicate = 複製
ui-pack-pile-hint = 拖曳以移動 · ⌥↑ ⌥↓ · 按兩下或按 F2 重新命名
ui-theme-name = 主題名稱
ui-theme-unsaved = 主題變更未儲存
ui-widgets-removed-by-agent = AI 代理刪除了小工具 { $name }。
ui-layouts-removed-by-agent = AI 代理刪除了版面配置 { $name }。

## 匯入

ui-import-title = 匯入 PowerPoint 簡報
ui-import-mode = 匯入方式
ui-import-hifi = 忠實副本
ui-import-hifi-note = 保留原稿的外觀，使用為此簡報產生的主題和版面配置。
ui-import-retrofit = 使用我的版面配置
ui-import-retrofit-note = 以資料庫中的版面配置套件和主題重建投影片。
ui-import-layout-packs = 版面配置套件
ui-import-theme-default = 預設主題
ui-import-no-packs = 資料庫中沒有版面配置套件。
ui-import-tune = 由 AI 代理微調
ui-import-tune-note = AI 代理會將每張投影片與原稿比較並修正差異。
ui-import-tune-note-retrofit = AI 代理會將每張投影片與原稿比較，並為版面配置無法呈現的形狀設計小工具。
ui-import-tune-unavailable = 沒有可用的 AI 代理：{ $reason }
ui-import-submit = 匯入
ui-import-busy = 正在匯入…
ui-import-dismiss-waiting = 略過等待中的檔案（{ $count }）
ui-update-available = Oku Slides { $version } 現已推出。
ui-update-install = 安裝並重新啟動
ui-update-see-release = 查看發行版
ui-update-later = 稍後
ui-update-notice-close = 關閉
ui-update-installing = 正在下載更新… { $percent }%
ui-update-downloading = 正在下載更新…
ui-update-up-to-date = Oku Slides 已是最新版本。
ui-update-check = 檢查更新…
ui-about = 關於 Oku Slides
ui-about-version = 版本 { $version }
ui-about-changelog = 新功能
ui-about-breaking = 不相容
ui-about-close = 關閉

ui-shortcut-theme = 主題, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = AI 代理指南
ui-guides-edit = 如何編輯
ui-guides-use = 如何使用
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = 內建
ui-guides-origin-local = 自有
ui-guides-origin-received = 已接收
ui-guides-approve = 核准此指南
ui-guides-awaiting = 在你核准之前不會傳送給 AI 代理。
ui-guides-awaiting-mixed = 要核准，請復原你對這些指南的修改，或重寫或清空仍在等待的指南。
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = 此簡報附帶套件或主題
ui-received-intro = 請查看每一項的內容。在你確認之前，任何內容都不會加入你的資料庫，也沒有指南會交給 AI 代理。
ui-received-offline = 套件和主題無法讀取你的檔案或存取網路。
ui-received-add = 加入我的資料庫
ui-received-approve = 核准指南
ui-received-dismiss = 好
ui-received-later = 稍後
ui-received-install = 將加入你的資料庫
ui-received-kind-widgets = 小工具
ui-received-kind-layouts = 版面配置
ui-received-kind-theme = 主題
ui-received-relation-new-pack = 新套件
ui-received-relation-new-version = 新版本
ui-received-relation-held = 已在你的資料庫中
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = 命名空間：{ $namespace }
ui-received-items = 內容：{ $names }
ui-received-more = { $names } 等另外{ $count }項
ui-received-requires = 需要：{ $names }
ui-received-tokens = 權杖：{ $names }
ui-received-fonts = 字型：{ $names }
ui-received-profiles = 版面配置設定檔{ $count }個
ui-received-code = Typst 程式碼：{ NUMBER($kb) } KB
ui-trace-gone = 此元素已不存在
ui-inspector = 檢查器
ui-inspector-data = 資料
ui-inspector-no-theme = 無主題
ui-inspector-offer = 由代理提供
ui-data-pane = 資料
ui-data-pane-close = 關閉資料
ui-data-pane-resize = 調整資料大小
ui-data-pane-maximize = 放大資料
ui-data-pane-restore = 縮小資料
ui-data-shared-by = 由 { $count }個檢視共用
ui-data-tab = 資料
ui-data-add = 新增資料
ui-data-rename = 重新命名
ui-data-remove = 刪除
ui-data-column-type = 欄類型
ui-data-type-text = 文字
ui-data-type-number = 數字
ui-data-type-integer = 整數
ui-data-type-bool = 是/否
ui-data-type-date = 日期
ui-data-views = { $count }個檢視
ui-data-unused = 未使用
ui-data-size = 欄：{ $columns } · 列：{ $rows }
ui-data-page = 第 { $first }–{ $last }列，共 { $total }列
ui-data-previous = 上一頁
ui-data-next = 下一頁
ui-data-open = 開啟資料
ui-data-add-query = 新增查詢
ui-data-kind-manual = 手動輸入
ui-data-kind-query = 查詢
ui-data-state-pending = 正在計算…
ui-data-state-ready = 就緒
ui-data-state-failed = 失敗
ui-data-query-sql = SQL 查詢
ui-data-query-apply = 套用
ui-data-query-inputs = 讀取：
ui-data-query-edit = 編輯查詢
ui-data-tags-title = 標籤
ui-data-tags-add = 為此版本加上標籤
ui-data-tags-name = 標籤名稱
ui-data-tags-remove = 刪除標籤「{ $name }」
ui-data-tags-previous = PREVIOUS 讀取此標籤
ui-data-tags-unreadable = 此處缺少歷史記錄
ui-themes = 主題
ui-offer-open = 開啟：{ $title }
ui-offer-settings = 建議的設定：{ $title }
ui-knowledge-awaiting = 此簡報包含{ $count }個您尚未核准的知識檔案：AI 代理無法讀取它們。
ui-knowledge-review = 檢閱…
ui-knowledge-over-limit = 知識庫已超出其限制（{ $limits }）。只有刪除檔案才能使其回到限制以內：請讓 AI 代理刪除一些檔案。
ui-knowledge-limit-too-many-files = 檔案過多
ui-knowledge-limit-file-too-large = 有檔案過大
ui-knowledge-limit-total-too-large = 總大小過大
ui-knowledge-dialog-title = 收到的知識
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = 顯示
ui-knowledge-hide = 隱藏
ui-knowledge-hidden-chars = { $count }個隱藏字元以 ⟨U+…⟩ 形式顯示。
ui-knowledge-approve = 核准
ui-knowledge-too-large = 此檔案太大，無法核准：請刪除它。
ui-knowledge-more = 還有{ $count }個檔案未列出。
ui-knowledge-close = 關閉
ui-knowledge-link-broken = 此檔案不在知識庫中。
ui-knowledge-tree-label = 知識檔案
ui-knowledge-empty = 此簡報還沒有知識。
ui-knowledge-awaiting-badge = 等待核准
ui-knowledge-file-gone = { $path } 已從知識庫中移除。
ui-knowledge-trace-gone = 此檔案已不在知識庫中
ui-knowledge-truncated = 此檔案的其餘部分（{ NUMBER($kb) } KB）未顯示。
ui-knowledge-in-history = 瀏覽歷史記錄時無法使用知識庫。
ui-knowledge-header-invalid = 無法讀取此檔案的前置中繼資料：顯示其原始文字。
ui-markdown-failed = 無法顯示此文字。
ui-markdown-link-blocked = 無法從此處開啟此連結。
ui-knowledge-close-file = 關閉檔案
ui-knowledge-open-files = 開啟的檔案
ui-knowledge-header-type = 類型
ui-knowledge-header-status = 狀態
ui-knowledge-header-tags = 標籤
ui-knowledge-header-generated = 產生
ui-knowledge-header-verified = 已驗證
ui-knowledge-header-stale = 已過時
ui-knowledge-header-sources = 來源
ui-knowledge-tab-title = { $name } — 知識
ui-data-canvas-tab-title = { $name } — 資料
ui-knowledge-open = 知識庫
ui-knowledge-open-failed = 無法顯示知識庫。
ui-tab-open-data-canvas = 資料畫布
ui-data-canvas-in-history = 簡報正在顯示歷史記錄：關閉歷史記錄後資料畫布會回來。
ui-data-canvas-graph-failed = 無法讀取資料圖。
ui-data-canvas-reveal-failed = 無法顯示該投影片。
ui-data-canvas-previous = 上一版本
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = 資料圖
ui-data-canvas-aria-node = 按 Enter 或空白鍵選取節點。
ui-data-canvas-aria-edge = 按 Enter 或空白鍵選取連線。
ui-data-canvas-controls = 畫布控制項
ui-data-canvas-zoom-in = 放大
ui-data-canvas-zoom-out = 縮小
ui-data-canvas-fit = 符合檢視
ui-data-canvas-minimap = 概覽圖
ui-data-canvas-derive = 新的衍生資料
ui-data-canvas-derive-more = 另外選取：{ $count }
ui-data-canvas-expand = 一律顯示表格
ui-data-canvas-columns = 欄
ui-data-picker-title = 哪份資料？
ui-data-picker-keys = ↑ ↓ 瀏覽 · Enter 選擇 · Esc 取消
ui-data-picker-list = 簡報的資料
ui-data-picker-new = 新資料
ui-data-picker-failed = 無法讀取簡報的資料。
ui-data-picker-old-chart = 此簡報的 Base 套件早於資料功能：請在「簡報的套件」中更新它，以選擇此圖表的資料。
