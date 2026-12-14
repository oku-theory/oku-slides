op-slide-not-found = 找不到投影片：{ $subject }
op-element-not-found = 找不到元素：{ $subject }
op-duplicate-id = 識別碼已被使用：{ $subject }
op-index-out-of-range = 位置超出範圍
op-invalid-value = { $subject } 的值無效
op-invalid-value-because = { $subject } 的值無效：{ $reason }
op-value-no-value = 此參數沒有值
op-value-grid-tracks = 格線的欄數和列數為 1 到 24
op-value-bad-item-id = 項目 ID 是不含「/」的非空白文字
op-value-missing-item-id = 每個項目都需要一個 ID
op-value-too-deep = 元素巢狀過深
op-value-empty-path = 路徑為空
op-value-not-text = 需要文字或 null
op-value-empty-frame = 寬度和高度必須大於 0
op-value-blocks-off-grid = 流式插槽由投影片排列，格線會將其隱藏；請先將每個元素移到空閒插槽
op-value-outside-grid = 儲存格超出格線
op-value-not-tokens = 需要物件或 null
op-value-not-a-slot = 此參數不是插槽
op-value-out-of-bounds = 數值超出允許範圍
op-value-unreadable = 值的格式不符合預期
op-value-valign = 應為 top、middle 或 bottom
op-value-weight = 應為 100 到 900 之間的整數
op-value-path = 路徑由 M、L、C、Q、Z 指令及其數字組成，以 M 開頭
knowledge-path-empty = 路徑為空
knowledge-path-not-absolute = 路徑必須以 / 開頭
knowledge-path-bad-segment = 某個段為空、以點結尾，或使用了 a-z、0-9、點、底線和連字號以外的字元
knowledge-path-dot-segment = 段不能以點開頭
knowledge-path-reserved = 某個段是系統保留名稱
knowledge-path-too-deep = 路徑的段數過多
knowledge-path-too-long = 路徑過長
knowledge-path-not-markdown = 檔案名稱必須以 .md 結尾
knowledge-frontmatter-missing = 檔案必須以由 --- 包圍的標頭區塊開頭
knowledge-frontmatter-unterminated = 標頭區塊缺少結束的 ---
knowledge-frontmatter-too-large = 標頭區塊過大
knowledge-frontmatter-not-yaml = 標頭不是有效的 YAML
knowledge-frontmatter-not-mapping = 標頭必須是以文字為鍵的對應
knowledge-frontmatter-duplicate-key = 標頭中的鍵「{ $key }」出現了兩次
knowledge-frontmatter-alias = 標頭不能使用 YAML 錨點或別名
knowledge-frontmatter-tag = 標頭不能使用 YAML 標籤
knowledge-frontmatter-too-deep = 標頭巢狀過深
knowledge-frontmatter-after-document-end = 標頭在 YAML 文件結束符 ... 之後還有文字
knowledge-frontmatter-flow-mapping = 標頭必須是單一區塊對映，每行一個鍵，不能有 `...` 結束符
knowledge-frontmatter-type-missing = 標頭需要非空的 type
knowledge-frontmatter-bad-timestamp = 標頭的值「{ $key }」必須是帶時區偏移的 RFC 3339 日期時間
knowledge-frontmatter-not-allowed = 此檔案的標頭不允許使用鍵「{ $key }」
knowledge-reason-not-found = 此路徑下沒有檔案
knowledge-reason-exists = 此路徑下已有檔案
knowledge-reason-id-missing = 新檔案需要 ID
knowledge-reason-id-invalid = 檔案 ID 是 32 位小寫十六進位數字
knowledge-reason-id-taken = 另一個檔案已使用此 ID
knowledge-reason-id-mismatch = 此路徑下的檔案有另一個 ID
knowledge-reason-edit-empty-old = 要取代的文字不能為空
knowledge-reason-edit-no-match = 要取代的文字不在檔案中
knowledge-reason-edit-ambiguous = 要取代的文字在檔案中出現多次
knowledge-reason-too-many-files = 知識包中的檔案太多
knowledge-reason-file-too-large = 檔案太大
knowledge-reason-total-too-large = 知識包太大
knowledge-reason-over-limit = 知識庫已超出其限制：只有刪除檔案才能使其回到限制以內
knowledge-no-text-layer = 此 PDF 沒有文字層（是掃描檔）：請連同文字匯出，或貼上其文字
knowledge-legacy-format = 無法讀取這種舊版 Office 格式：請另存為 .pptx、.docx 或 .xlsx
knowledge-document-encrypted = 此文件受密碼保護：請儲存一份未加保護的副本
knowledge-unsupported-document = 無法匯入此類文件：支援 PDF、DOCX、PPTX、XLSX、ODS、Markdown 或文字
knowledge-document-damaged = 此文件已損毀，無法讀取
knowledge-document-type-mismatch = 此檔案的內容與其名稱不符
knowledge-document-too-large = 此文件太大，無法匯入
op-knowledge = 知識檔案 { $path }：{ $reason }
op-unknown-widget = 未知的元件：{ $subject }
op-unknown-namespace = 此簡報沒有套件 { $pack }。
op-pack-required = 套件 { $pack } 是 { $by } 所需的；請先移除後者。
op-pack-in-use = 套件 { $pack } 仍被 { $count }個項目使用。
op-pack-requirement-missing = 套件 { $pack } 需要 { $required }，但此簡報中沒有。
op-base-required = 每個簡報都保留基礎元件套件。
op-pack-kind-conflict = 此簡報已有另一類型（元件或版面）的套件 { $pack }。
op-theme-cycle = 主題循環相互擴充：{ $chain }。
op-theme-closure = 此簡報固定的主題並非恰好是其主題及其父主題（{ $namespace }）。
op-unknown-param = 未知的參數：{ $subject }
op-param-type-because = { $subject } 的值無效：{ $reason }
op-param-shape-text = { $nullable ->
    [yes] 需要文字或 null
   *[no] 需要文字
}
op-param-shape-choice = { $nullable ->
    [yes] 需要其值之一或 null
   *[no] 需要其值之一
}
op-param-shape-paragraphs = { $nullable ->
    [yes] 需要段落清單或 null
   *[no] 需要段落清單
}
op-param-shape-elements = { $nullable ->
    [yes] 需要元素清單或 null
   *[no] 需要元素清單
}
op-param-shape-flag = { $nullable ->
    [yes] 需要布林值或 null
   *[no] 需要布林值
}
op-param-shape-number = { $nullable ->
    [yes] 需要數字或 null
   *[no] 需要數字
}
op-param-shape-bounded-number = { $nullable ->
    [yes] 需要範圍內的數字或 null
   *[no] 需要範圍內的數字
}
op-param-shape-grid = { $nullable ->
    [yes] 需要格線或 null
   *[no] 需要格線
}
op-param-shape-chart-option = { $nullable ->
    [yes] 需要圖表選項或 null
   *[no] 需要圖表選項
}
op-param-shape-table-option = { $nullable ->
    [yes] 需要表格選項或 null
   *[no] 需要表格選項
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] 需要圖表或表格選項或 null
   *[no] 需要圖表或表格選項
}
op-param-shape-items = { $nullable ->
    [yes] 需要項目清單或 null
   *[no] 需要項目清單
}
op-param-shape-list = { $nullable ->
    [yes] 需要清單或 null
   *[no] 需要清單
}
op-param-shape-add-element-only = { $nullable ->
    [yes] 元素透過 add_element 新增，或 null
   *[no] 元素透過 add_element 新增
}
op-param-shape-set-param-only = { $nullable ->
    [yes] 值透過 set_param 設定，或 null
   *[no] 值透過 set_param 設定
}
op-param-shape-path-option = { $nullable ->
    [yes] 應為形狀路徑（帶鍵 d 的物件）或 null
   *[no] 應為形狀路徑（帶鍵 d 的物件）
}
op-item-not-found = 沒有項目 { $subject }
op-list-full = 清單 { $subject } 已滿（最多 { $max }個項目）
op-list-minimum = 清單 { $subject } 至少需要 { $min }個項目
op-list-cell-too-long = 清單 { $subject } 的儲存格過長（欄 { $column }）
op-list-id-too-long = 清單 { $subject } 的項目 ID 過長
op-list-too-many-items = 清單 { $subject } 的項目過多（最多 { $max }個）
op-list-too-many-fields = 清單 { $subject } 的項目欄位過多（最多 { $max }個）
op-list-field-name-invalid = 清單 { $subject } 的某個項目欄位名稱無效
op-slot-rejects = 此處不接受 { $subject }
op-wrong-category = 此處不能使用 { $subject }
op-choice-out-of-range = { $subject } 不允許此值
transaction-refused = 操作 { $index } 遭拒：{ $reason }

sources-unreadable = 無法讀取原始檔
deck-inline-data = 元素 { $element } 把資料存放在選項中：此簡報檔案不是目前格式
sources-not-sources = 這不是 Oku Slides 原始檔封存
sources-unsupported-version = 這些原始檔由較新版本的 Oku Slides 寫入：請更新應用程式以開啟
sources-bad-name = 原始檔中的檔名遭拒
sources-missing-deck = 原始檔中缺少簡報
sources-too-large = 此檔案中的原始檔過大，無法開啟
sources-too-deep = 此簡報的元素巢狀過深
sources-base-refused = 此簡報的一個資料檔已損毀或無法儲存

issue-empty-slide-id = 投影片識別碼為空
issue-duplicate-slide-id = 投影片識別碼重複
issue-duplicate-element-id = 元素識別碼重複
issue-empty-element-id = 識別碼為空
issue-cell-outside-grid = 儲存格超出格線
issue-empty-frame = 框架尺寸為零
issue-free-without-frame = 自由元素缺少框架
issue-unknown-widget = 未知元件：{ $kind }
issue-wrong-category = { $kind } 不能在此處使用
issue-unknown-param = 未知參數：{ $param }
issue-param-type = { $param } 的值無效
issue-choice-out-of-range = { $param } 不允許此值
issue-slot-rejects = 此處不接受 { $kind }
issue-placed-in-flow = 在排版清單中以框架放置的元素
issue-unknown-bind = { $param } 連結到未知的簡報設定
issue-slot-too-deep = 元素巢狀過深
issue-invalid-style = 無效的樣式值：{ $field }（{ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    }）
issue-missing-asset = 缺少資源：{ $asset }
issue-pack-version-mismatch = 已捨棄遭竄改的範本套件版本：{ $version }
issue-pack-version-missing = 原始檔中缺少範本套件版本：{ $version }
issue-pack-pin-mismatch = 內嵌的套件 { $pack } 與簡報所期望的不符。
issue-pack-tokens-invalid = 內嵌的套件 { $pack } 含有無效的元件權杖：{ $reason }
issue-pack-kind-mismatch = 內嵌的套件 { $pack } 不是簡報所期望的類型（元件或版面）。
issue-pack-kind-conflict = 命名空間 { $pack } 同時被固定為元件套件和版面套件：只能使用其中一個。
issue-pack-requirement-missing = 套件 { $pack } 需要 { $required }，但此簡報中沒有。
issue-theme-version-mismatch = 已捨棄遭竄改的主題版本：{ $version }
issue-theme-version-missing = 原始檔中缺少主題版本：{ $version }
issue-theme-pin-mismatch = 內嵌的主題 { $namespace } 與簡報所期望的不符。
issue-theme-closure = 此簡報固定的主題並非恰好是其主題及其父主題（{ $namespace }）。
issue-usage-line-invalid = 用量日誌第 { $line } 行無法讀取，已捨棄
issue-usage-line-forged = 用量回合 { $turn } 以不同內容記錄了兩次，已捨棄其中一筆
issue-usage-too-large = 用量日誌過大，已捨棄
issue-usage-unreadable = 用量日誌無法讀取，已捨棄
issue-usage-lines-dropped = { $count ->
   *[other] 另有{ $count }行用量日誌已捨棄
}
usage-range-bad-date = 「{ $date }」不是日期：請使用 YYYY-MM-DD。
usage-range-reversed = 開始日期 { $since } 晚於結束日期 { $until }。
pack-token-entry-invalid = 套件資訊清單中的元件權杖「{ $path }」無效。
pack-manifest-json = 無法讀取套件資訊清單：{ $reason }
pack-manifest-order = 套件的項目順序在「{ $name }」處無效。
pack-manifest-data-count = 此套件包含 { $count }個資料，最多 { $max }個。
pack-manifest-data-base = 套件中的資料「{ $data }」參照了外部檔案；套件的資料應包含自己的儲存格。
pack-manifest-data-cells = 套件的資料包含 { $count }個儲存格，最多 { $max }個。
issue-unsupported-link = 不支援的連結：{ $link }
issue-highlight-zero = 醒目提示顏色從 1 開始編號
-figure-advice = 表示詞語或名次時，請使用標題加文字、卡片或比較
issue-key-figure-not-number = 關鍵數字 { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (資料表: { $item } / { $column })
   *[param] { $param }
  }：「{ $value }」不是數字；{ -figure-advice }
issue-key-figure-not-number-more = 關鍵數字 { $param }：{ $count ->
   *[other] 另有{ $count }個值不是數字，未列出
}
issue-unreadable-element = 無法讀取的元素，已移出
issue-slot-repaired = 元素沒有已知的插槽，已放入 { $slot }
issue-unreadable-item = 無法讀取的清單項目，已移出
issue-unreadable-row = 無法讀取的表格列，已移出
issue-data-truncated = 資料「{ $data }」過大，讀取時已截斷並設為唯讀
issue-data-name-taken = 資料名稱「{ $data }」已被使用
issue-data-cell-type = 資料「{ $data }」：欄「{ $column }」包含不屬於 { $type } 類型的值
issue-data-too-many = 簡報中的資料過多（{ $count }）；未讀取：{ $dropped }
issue-data-base-missing = 資料「{ $data }」：缺少其基礎檔案，已設為唯讀
issue-data-edits-lost = 資料「{ $data }」：對已取代表格的編輯在合併時遺失
issue-data-inline-dropped = 元素 { $element }：舊版本把其圖表或表格的資料存放在選項中；這些資料已被移除
issue-data-kind-unknown = 資料「{ $data }」：未知類型「{ $kind }」，可能來自較新版本；未讀取
issue-data-query-cycle = 資料「{ $data }」：其查詢直接或透過其他查詢讀回自身；未計算
issue-data-query-missing-input = 資料「{ $data }」：其查詢讀取的「{ $input }」不在簡報中；未計算
issue-data-query-invalid = 資料「{ $data }」：其查詢無效（{ $reason }）；未計算
issue-data-query-failed = 資料「{ $data }」：其查詢失敗（{ $reason }）；無結果
issue-more = 另有{ $count }個問題未顯示
op-data-deck-full = 簡報的資料將超出上限：{ $what ->
    [row-ids] 列 ID
    [overlay] 已編輯儲存格
    [text] 文字位元組
   *[data] 資料
}最多 { $max }
op-data-missing = 找不到資料「{ $data }」
op-data-name-taken = 資料名稱「{ $name }」已被使用
op-data-column-in-use = 欄「{ $column }」正由 { $views } 顯示；請先將它們繫結到其他欄（使用 columns 的 bind_data）
op-data-in-use = 此資料由 { $views }{ $more ->
    [0] {""}
   *[other] {" "}等另外 { $more }個檢視
}顯示；請先刪除它們或將其繫結到其他資料
op-data-column-missing = 資料「{ $data }」沒有欄「{ $column }」
op-data-not-view = 參數「{ $param }」無法顯示資料：只有圖表或表格選項，或清單，可以
op-data-list-nested = 清單的欄「{ $column }」本身是清單：包含巢狀清單的清單無法顯示資料，仍在原處編輯
op-data-list-column = 資料中沒有類型合適的欄「{ $column }」（應為：{ $expected ->
    [text-or-date] 文字或日期
    [bool] 真假
    [number] 數字
   *[text] 文字
}）
op-data-list-inline = 清單「{ $param }」不保存內嵌項目：請將其繫結到資料，再用 edit_list 編輯
op-data-list-too-large = 內嵌清單超過 { $max }個項目
op-data-truncated = 資料「{ $data }」在讀取時被截斷，為唯讀；如需編輯，請取代其整個表格
op-data-rebind = 元素 { $subject } 已顯示其他資料；如需變更，請使用 bind_data
op-data-internal = 批次不能設定表格的基礎或覆蓋層
op-data-batch-too-large = 批次過大：儲存格數 { $count }，最多 { $max }
op-data-inline = 元素 { $subject } 的資料放在其選項中；請用 add_data 將其新增為簡報資料，並用 bind_data 繫結
op-data-derived = 資料「{ $data }」由查詢衍生：請編輯其查詢，而不是其列
op-data-source = 資料只能取表格或查詢（sql）其中之一
op-data-cycle = 資料「{ $data }」會透過其查詢讀回自身；請移除該迴圈
op-data-unknown-input = 查詢讀取的「{ $name }」不是本簡報中的資料
op-data-not-query = 資料「{ $data }」不是查詢；請用 edit_data 編輯其表格
op-data-read-by-queries = 此資料被查詢 { $queries } 讀取{ $shown ->
    [0] {""}
   *[other] {"，"}並由 { $views } 顯示
}{ $more ->
    [0] {""}
   *[other] {"，"}另有{ $more }個
}；請先編輯或移除它們
op-data-rename-captured = 「{ $reader }」的查詢已將其自身的一個表格命名為「{ $name }」；請在其查詢中重新命名該表格（set_query）或另選名稱
op-data-name-ambiguous = 有多個資料名為「{ $name }」，且有查詢讀取該名稱，無法確定讀取哪一個；請先修改這些查詢（set_query）
rich-markdown-invalid = 富文字無效：{ $reason ->
    [link] 連結位址須以編碼形式書寫（%20、%28、%29、%5C、%3C）
    [highlight] 標示顏色是 0 到 255 之間的數字
   *[size] 文字過長
}
issue-tag-malformed = 無法讀取的標籤 { $tag }，已移出
issue-tag-unreadable = 標籤 { $tag } 指向此簡報副本中沒有的版本
issue-tag-duplicate = 有多個標籤名為「{ $tag }」
issue-tags-dropped = 未讀取即捨棄的標籤：{ $count }
op-not-a-figure = 關鍵數字 { $subject }：「{ $value }」不是數字；{ -figure-advice }
op-tag-name = 標籤名稱為 1 到 100個字元，不含控制字元
op-tag-duplicate = 已有名為「{ $name }」的標籤；請另選名稱
op-tag-too-many = 簡報已有{ $max }個標籤，已達上限；請先刪除一個 (remove_tag)
op-tag-not-alone = tag_version 必須是其批次中唯一的操作
op-tag-in-use = 標籤「{ $tag }」被查詢 { $data }{ $more ->
    [0] {""}
   *[other] {""}及另外{ $more }個
}讀取；請先修改它們 (set_query)
op-tag-stamp-external = tag_version 操作不能自帶印記；由應用程式設定
op-tag-unstamped = 此 tag_version 操作未經應用程式準備，因此沒有印記
op-tag-too-large = 簡報的歷史過大，無法加上標籤
op-tag-missing = 簡報中沒有標籤「{ $tag }」
op-data-query-unknown-tag = 查詢讀取標籤「{ $tag }」時的版本，但簡報中沒有此名稱的標籤
op-data-query-ambiguous-tag = 查詢讀取標籤「{ $tag }」時的版本，但有多個標籤使用此名稱
op-data-query-no-previous = 查詢讀取 PREVIOUS，但簡報還沒有標籤
issue-data-query-unknown-tag = 資料「{ $data }」：其查詢讀取簡報中不存在的標籤「{ $tag }」；未計算
issue-data-query-ambiguous-tag = 資料「{ $data }」：其查詢讀取多個標籤共用的名稱「{ $tag }」；未計算
issue-data-query-no-previous = 資料「{ $data }」：其查詢讀取 PREVIOUS，但簡報沒有標籤；未計算
issue-unreadable-slide = 無法讀取的投影片，已移出
issue-unreadable-field = 無法讀取的簡報欄位 { $field }，已重設
issue-knowledge-unreadable = 無法讀取的知識項目 { $id }，已移出
issue-knowledge-entries-dropped = 未讀取即捨棄的知識項目：{ $count }個（{ $cause ->
        [files] 檔案數超出讀取上限
        [file-bytes] 檔案超出讀取大小上限
        [total-bytes] 整體超出讀取大小上限
       *[unreadable] 其餘無法讀取的項目
    }）
issue-knowledge-over-limit = 知識集合超出限制：{ $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    }（涉及檔案：{ $count }個，第一個為 { $id }）；所有檔案均保留；只有刪除檔案才能使其回到限制以內（在此之前寫入和編輯會被拒絕）
issue-knowledge-path-invalid = 知識檔案 { $id } 已移至 /recovered：{ $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = { $path } 有多個知識檔案：其餘檔案已重新命名
issue-knowledge-invalid = 知識檔案 { $path } 無效：{ $reason ->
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
issue-knowledge-link-broken = 知識檔案 { $path } 連結到 { $target }，但它不在套件中{ $reason ->
        [not-image] （不是圖片）
        [asset-missing] （簡報中缺少該資源）
       *[missing] {""}
    }
op-invalid-chart = 圖表 { $subject }：{ $reason }
op-invalid-table = 表格 { $subject }：{ $reason }

replica-corrupted = 此檔案中的簡報歷程已損毀
replica-too-large = 此檔案中的簡報歷程過大，無法開啟
replica-write = 無法更新簡報歷程
replica-unrelated = 這兩份簡報沒有共同的來源
replica-unsupported-version = 此簡報使用的格式無法由此版本的 Oku Slides 讀取
replica-newer-version = 此簡報由較新版本的 Oku Slides 建立：請更新應用程式以開啟。
replica-too-deep = 無法儲存此簡報：已刪除的元素在其歷史記錄中巢狀過深。請復原最近的移動操作，然後重新儲存。

widget-unreadable = 無法讀取小工具宣告
widget-fault-empty-name = 小工具 { $widget }：某個小工具或參數沒有名稱
widget-fault-duplicate-widget = 小工具 { $widget } 被宣告了兩次
widget-fault-duplicate-param = 小工具 { $widget } 兩次宣告了同一個參數
widget-fault-empty-choice = 小工具 { $widget }：某個選項沒有任何值
widget-fault-default-not-in-choice = 小工具 { $widget }：選項的預設值不在其取值範圍內
widget-fault-default-wrong-type = 小工具 { $widget }：預設值與其參數類型不符
widget-fault-bind-not-plain = 小工具 { $widget }：只有純文字參數才能綁定到簡報
widget-fault-unknown-slot-kind = 小工具 { $widget }：插槽接受了未知的元素小工具
widget-fault-empty-list = 小工具 { $widget }：清單至少需要一欄
widget-fault-column-type = 小工具 { $widget }：清單的欄可以是 plain、rich、number、flag、choice 或 asset（或巢狀一層的 p.list）；若每項需要自由內容，請使用帶子小工具的 p.slot
widget-fault-reserved-name = 小工具 { $widget }：保留名稱：id、kind，或包含 / 的名稱
widget-fault-list-bounds = 小工具 { $widget }：清單的最大值小於其最小值
widget-fault-list-default-too-large = 小工具 { $widget }：清單的預設值超出清單的大小限制
widget-fault-list-depth = 小工具 { $widget }：巢狀清單不能再包含清單欄；清單只能巢狀一層
widget-fault-list-default-below-min = 小工具 { $widget }：巢狀清單預設值的項目數少於其最小值
widget-fault-slide-sizing = 小工具 { $widget }：這是投影片，只有元素小工具才能宣告 grow 或 typography
widget-fault-pack-category = 小工具 { $widget }：與所在套件的類型不符，版面配置套件只含投影片小工具，小工具套件只含元素小工具
widget-fault-unqualified = 小工具 { $widget }：沒有套件命名空間
widget-fault-too-long = 小工具 { $widget }：名稱、標籤、值、說明或清單超出限制
widget-fault-figure-not-plain = 小工具 { $widget }：只有未綁定的純文字參數（頂層或非巢狀清單的欄）才能作為關鍵數字
widget-fault-figure-default = 小工具 { $widget }：關鍵數字的預設值必須是數字
issue-empty-item-id = 清單 { $param } 中有項目沒有識別碼
issue-duplicate-item-id = 清單 { $param } 中有重複的項目識別碼
issue-invalid-item-id = 清單 { $param } 有包含斜線的項目識別碼
issue-list-bounds = 清單 { $param } 的項目過少或過多
issue-view-truncated = { $element }只顯示部分資料（{ $what ->
    [rows] 列
   *[columns] 欄
}：{ $total }中的{ $shown }）
issue-render-budget = 未繪製{ $element }：簡報的檢視讀取的資料超過一次算繪允許的量
issue-data-missing = { $element }引用的資料「{ $data }」不在簡報中
issue-view-column-missing = { $element }讀取的欄「{ $column }」不在其資料中
issue-view-unreadable = 未繪製{ $element }：無法讀取其選項
issue-chart-row-color-stale = 無法繪製{ $element }：其系列的 rowColors 指向資料中已不存在的列「{ $id }」（過期鍵：{ $count }個）；請從 rowColors 中刪除，或用 data_read 讀取列 ID
issue-list-cut = { $element }僅列出其部分資料（列：{ $shown }/{ $rows }）
issue-list-cell-invalid = { $element }在{ $count }列中略去欄位「{ $column }」（第一列：{ $row }）：其儲存格不適合該欄位
issue-list-pending = { $element }正在等待讀取其資料：其項目將在下次算繪後顯示
issue-list-inline-kept = 無法將清單「{ $param }」轉換為資料：它保留自己的項目，以唯讀方式顯示
issue-list-lift-column-kept = 清單「{ $param }」有一欄「{ $column }」，其元件已不再包含：已保留在其資料中
issue-list-lift-column-text = 清單「{ $param }」：「{ $column }」中不符合欄位的值已以文字保留在「{ $kept }」中
issue-list-lift-ids-redrawn = 清單「{ $param }」：{ $count ->
   *[other] 已取代{ $count }個項目 ID
}
op-replica-full = 簡報的歷史接近 { $max } MiB，即可重新開啟的上限：請先移除內容再新增。
issue-chart-annotation-stale = 無法繪製 { $element }：其數列的註解指向列「{ $id }」，而資料中已沒有該列（過期的鍵：{ $count }）；請刪除它們，或用 data_read 讀取列 ID
