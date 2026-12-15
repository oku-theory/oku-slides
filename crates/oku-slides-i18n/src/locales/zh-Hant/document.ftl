pdf-unreadable = 無法讀取 PDF
pdf-unsupported-version = 此 PDF 由較新版本的 Oku Slides 寫入
pdf-corrupted = 此 PDF 中的原始檔已損毀
pdf-write = 無法寫入 PDF

render-compile = 無法渲染簡報
render-pdf = PDF 匯出失敗
render-no-page = 此頁面不存在
render-image = 無法生成幻燈片的圖像

render-setup = 渲染器無法啟動
render-missing-image = 缺少圖片
diagnostic-error = 錯誤
diagnostic-warning = 警告
diagnostic = { $level }（{ $place }）：{ $message }
diagnostic-unplaced = { $level }：{ $message }
diagnostic-hint = 提示：{ $hint }
diagnostic-unknown-color = 主題中沒有顏色「{ $name }」：改用 ink-muted 繪製
diagnostic-recolor-failed = 無法為圖片重新著色（{ $mode }）：依原樣繪製
render-chart-failed = 無法繪製圖表

registry-bad-pack-id = 套件識別碼無效: { $id }
registry-base-pack-broken = 內建套件已損毀 ({ $file })；請重新安裝 App。
registry-duplicate-pack = 簡報的兩個套件共用 { $pack }。
registry-compile = 無法編譯套件的元件
registry-missing = 套件未宣告其元件
render-timeout = 算繪耗時超過 { $seconds }秒，已中斷
render-out-of-memory = 算繪所需記憶體超過 { $mib } MiB，已中斷
render-worker-lost = 算繪程序已停止：{ $reason }
render-frame = 算繪程序傳來的訊息無法讀取：{ $reason }
render-page-too-large = 此投影片過大，無法預覽（超過 { $mib } MiB，通常是因為圖片過大）。仍可匯出為 PDF 或 PNG。
render-stale = 算繪已被取代，請重試
render-pack-disabled = 「{ $pack }」套件的小工具在本次工作階段中已停用
render-protocol = 算繪程序屬於另一個版本的 Oku Slides，請重新啟動應用程式
render-chart-ink = 此深色主題沒有可用的顏色「{ $color }」，其圖表將無法閱讀
render-remote = 算繪程序無法完成該請求：{ $reason }
registry-schema-remote = 小工具登錄表無效：{ $message }
probe-not-probed = 尚未檢查：分配給此套件小工具的時間已用完，將於下次轉譯時檢查。
probe-too-many-files = 套件中的小工具檔案超過 { $max }個：此檔案未載入。
probe-too-large = 超過 { $max } KiB：未載入。

import-unreadable = 無法讀取此簡報
import-not-a-presentation = 此檔案不是 PowerPoint 簡報
import-protected = 此簡報已加密或為舊版 .ppt 格式：請先另存為 .pptx
import-too-large = 此簡報太大，無法匯入
import-output-too-large = 匯入後的簡報將超過匯入允許的大小
import-no-profiles = 所選版面配置套件未提供任何設定檔。
import-generated-registry = 為此次匯入產生的版面配置無效。
import-generated-pack = 無法寫入為此次匯入產生的版面配置資訊清單。
import-plan-refused = 為此次匯入建立的簡報無效。
import-loss-list-levels = 清單層級已合併為一層
import-loss-merged-cells = 已分割合併的儲存格
import-loss-percent-stacked = 百分比堆疊圖已顯示為堆疊圖
import-loss-chart-format = 未保留圖表的數字格式 { $format }
import-loss-run-style = { $effect ->
    [underline] 底線已遺失
    [strike] 刪除線已遺失
    [baseline] 上標或下標已遺失
    [caps] 大寫已遺失
    [font] 部分文字的字型已改用文字方塊的字型
    [tracking] 部分文字的字距已改用文字方塊的字距
    [weight] 一般文字段依文字方塊顯示為粗體
    [slant] 正體文字段依文字方塊顯示為斜體
   *[highlight] 醒目提示已遺失
}
import-loss-transform = 旋轉、翻轉或裁剪已遺失
import-loss-color-dropped = 色彩 { $color } 在佈景主題中沒有相近的色彩：已使用佈景主題色彩
import-loss-text-truncated = 文字已縮短以符合限制
import-loss-table-truncated = 表格已縮短以符合限制
import-loss-chart-truncated = 圖表資料已縮短以符合限制
import-loss-opaque = { $reason ->
    [media] 影片或聲音未匯入（無替代影像）
    [ole] 內嵌物件未匯入（無替代影像）
    [math] 方程式未匯入（無替代影像）
    [smartart] SmartArt 未匯入（無替代影像）
   *[unknown] 不支援的物件未匯入（無替代影像）
}
import-loss-smartart-layout = 沒有繪圖的 SmartArt：其文字以卡片排列，圖表版面配置已遺失
import-loss-unsupported-image = { $format } 格式的影像未匯入
import-loss-hidden-slide = 隱藏的投影片已以可見方式匯入
import-loss-effects = 陰影、反射與立體效果已遺失
import-loss-series-dropped = 圓餅圖只顯示一個數列：保留 { $kept }個，捨棄 { $dropped }個
import-loss-repeated-decor = 已省略在 { $slides }張投影片上重複的頁首或頁尾「{ $text }」：佈景主題會繪製自己的頁首頁尾
import-loss-no-slot = 已省略內容：所選版面配置中沒有可放置它的位置
import-loss-moved-to-notes = 文字已移至演講者備忘稿：封面上沒有可放置它的位置
import-loss-items-dropped = 投影片上的元素過多：省略了{ $dropped }個元素
import-loss-page-fitted = 來源頁面（{ $width } × { $height } pt）不是 16:9：內容已縮放並置中
import-loss-paragraph-style = 段落的對齊方式、行距、段間距或縮排已改為文字方塊的設定
import-loss-shape-style = { $effect ->
    [gradient] 漸層已顯示為單色
    [picture] 填滿圖片已延展至圖案的外框
    [dash] 虛線已顯示為實線
    [arrow] 未繪製線條箭頭
   *[geometry] 未知圖案已顯示為矩形
}
import-loss-layout-dropped = 一個套件中的版面配置過多：「{ $layout }」沒有元件，其投影片使用空白元件，並以元素形式取得其裝飾
import-loss-decor-truncated = 為符合套件檔案大小而截斷了裝飾：省略了{ $omitted }個元素
import-loss-table-style = 表格樣式為近似：其自身的儲存格背景、框線、欄寬、列高或文字大小已遺失
import-loss-overflow = 元素「{ $element }」超出了投影片邊緣
import-loss-empty-data = 沒有資料的表格或圖表：未放置任何內容
import-reference-unavailable = 無視覺評分：{ $cause ->
    [timeout] 參考轉譯耗時過長
    [memory] 參考轉譯佔用記憶體過多
    [pages] 參考轉譯有{ $reference }頁，而簡報有{ $deck }頁
    [missing] 找不到 LibreOffice (soffice)；請在 import.soffice 中設定其路徑
    [refused] 找到了 LibreOffice，但無法在此執行；請在 import.soffice 中設定其二進位檔（…/LibreOffice.app/Contents/MacOS/soffice），而非指令碼
   *[failed] 參考轉譯器無法讀取該簡報
}
import-region-suspect = 已擱置的差異，參考轉譯器的已知錯誤：{ $limit ->
    [autofit] PowerPoint 未儲存縮放比例時，它會縮小自動調整至文字方塊的文字
    [tracking] 它把加寬字元間距的文字畫得更寬
    [chart] 它只能大致繪製圖表
    [default_font] 它用自己的後備字型繪製僅由簡報預設值指定字型的文字
    [no_substitute] 它沒有此字型的替代字型，改用其他字型繪製
    [smart_art_style] 它用自己的樣式繪製 SmartArt 文字
   *[smart_art] 它把 SmartArt 文字畫得太小
}
import-font-substituted = { $family } 已替換為度量相容的 { $by }
import-font-missing = 找不到 { $family }：文字使用 { $by }
import-font-restricted = { $family }：其授權禁止將部分字樣內嵌到簡報；這些樣式的文字使用其其他字樣
import-font-restricted-substituted = { $family } 不能內嵌到簡報（授權）：已替換為度量相容的 { $by }
import-font-restricted-missing = { $family } 不能內嵌到簡報（授權）：文字使用 { $by }
import-font-too-large = { $family }：檔案太大，無法嵌入簡報；文字使用 { $by }
import-font-missing-no-fallback = 找不到 { $family }，也找不到主題的內文字型：文字以引擎的預設字型顯示
import-font-too-large-no-fallback = { $family }：檔案太大，無法嵌入簡報，主題的內文字型也無法使用：文字以引擎的預設字型顯示
import-font-restricted-no-fallback = { $family } 不能內嵌到簡報（授權），主題的內文字型也無法使用：文字以引擎的預設字型顯示
import-warning-effect-ignored = 效果未匯入：{ $detail }
import-warning-approximated = 近似呈現：{ $detail }
import-warning-unreadable-item = 已略過無法讀取的項目：{ $detail }
import-warning-unreadable-part = 無法讀取的部分：{ $detail }
import-warning-missing-part = 缺少部分：{ $detail }
import-warning-unsupported-chart = 不支援的圖表：{ $detail }
import-warning-unsupported-image = 不支援的影像格式：{ $detail }
import-warning-oversized-image = 影像過大，無法匯入（像素數）：{ $detail }
import-warning-external-image = 檔案外連結的影像，未匯入：{ $detail }
import-warning-unsafe-svg = SVG 影像已清除不安全內容，或已捨棄：{ $detail }
import-warning-unknown-table-style = 未知的表格樣式：{ $detail }
import-warning-unsafe-link = 連結遭拒：{ $detail }
import-warning-nesting-too-deep = 巢狀層級過深，已截斷：{ $detail }
import-warning-font-embedded-unreadable = 無法讀取內嵌字型：{ $detail }
import-warning-truncated = 警告過多：其餘警告已省略
render-chart-too-many-values = 要繪製的值過多（{ $count }，最多{ $max }）

lint-at-slide = 投影片 { $number }（{ $slide }）
lint-at-element = 投影片 { $number }（{ $slide }）的元素 { $element }
lint-underfilled = { $at }：內容只填滿正文區域的 { $fill }%；請新增內容、放大內容或改用較疏朗的版面
lint-empty-body = { $at }： { $kind ->
    [headings] 正文只有標題行，沒有內容；請在其下寫出內容，或刪除該投影片
   *[empty] 標題下的正文為空；請寫出標題所說明的內容，或刪除該投影片
}
lint-overflow = { $at }：{ $side ->
    [page] 溢出到另一頁；請縮短文字或拆分投影片
    [right] 超出右邊緣 { $pt } pt；請縮短或收窄
   *[bottom] 超出下邊緣 { $pt } pt；請縮短文字或拆分投影片
}
lint-overlap = { $at }：其文字壓在 { $with } 上（佔較小者的 { $pct }%）；請移動其中之一或調整大小
lint-placeholder = { $at }：{ $field } 仍是預留文字「{ $text }」；請寫入實際文字
lint-title-count = { $at }：標題宣稱 { $said }，但內容中沒有任何一組達到這個數目（最大的一組為 { $shown }）；請讓標題與投影片保持一致
lint-param-weights-count = { $at }：{ $param } 比例有 { $parts }份，但有 { $columns }欄，因此各欄等寬繪製；請選擇 { $columns }份的比例，或 equal
lint-param-zero-total = { $at }：{ $param } 的數值總和為0，因此元素繪製為空；請至少為一個區段設定大於0的值
lint-param-negative-value = { $at }：{ $param } 中有小於0的值，因此元素繪製為空；請使用0或更大的值
lint-param-missing-target = { $at }：進度模式沒有 { $param }，因此長條圖繪製為空；請填寫使長條圖填滿的值
lint-param-target-not-positive = { $at }：{ $param } 不大於0，因此長條圖繪製為空；請設定大於0的目標
lint-param-unknown-endpoint = { $at }：{ $param } 中的一條連線從「{ $from }」指向「{ $to }」，但其中一個鍵不屬於任何項目，因此不繪製；請使用既有項目的鍵
lint-param-self-link = { $at }：{ $param } 中的一條連線把「{ $key }」連向自身，因此不繪製；請連接兩個不同的項目
lint-param-duplicate-link = { $at }：{ $param } 中從「{ $from }」到「{ $to }」的連線出現兩次，因此只繪製一次；請刪除重複項
lint-param-cycle = { $at }：{ $param } 中從「{ $from }」到「{ $to }」的連線形成閉環，因此不繪製；請讓連線保持單一方向
lint-param-duplicate-key = { $at }：{ $param } 中有多個項目的鍵為「{ $key }」，因此只繪製第一個；請為每個項目設定不同的鍵
lint-param-missing-cells = { $at }：{ $param } 的某一列有 { $found }個值，而有 { $expected }欄，因此缺少的儲存格繪製為空；請補上缺少的值
lint-param-extra-cells = { $at }：{ $param } 的某一列有 { $found }個值，而有 { $expected }欄，因此多餘的值不繪製；請刪除多餘的值
lint-param-several-recommended = { $at }：{ $param } 中有 { $count }項標記為推薦，因此只突顯第一項；請只保留一項
lint-param-span-columns = { $at }：{ $param } 跨 { $span }欄，但只有 { $columns }欄，因此第一個儲存格按單格大小繪製；請增加欄，或選擇只跨一欄的值
lint-unchanged-slides = { $slides }：轉譯結果沒有改變，使用者看到的畫面完全沒變；不要回報為已完成；請確認版面或小工具確實讀取了所設定的值（流式插槽中的外框、其模式會忽略的參數）
lint-unchanged-deck = 簡報的外觀已變更，但沒有任何投影片的轉譯結果改變，使用者看到的畫面完全沒變；不要回報為已完成；請確認有投影片讀取了所設定的值（任何小工具都沒用到的設計權杖、早已生效的主題）
lint-unavailable = 寫入已完成，但投影片 lint 無法執行（{ $reason }），因此沒有回報任何發現：在說簡報沒有問題之前，請先用 deck_outline 檢查。
lint-reason-stale = 簡報的上一次轉譯未完成
lint-review-unavailable = 簡報審查無法執行（{ $reason }），因此不知道它有哪些警告：在說沒有問題之前，請先用 deck_outline 檢查簡報。
review-text-gone = 未經要求從簡報中刪除：{ $tokens }。請確認這是有意為之。
review-text-gone-more = 未經要求從簡報中刪除：{ $tokens } 等另外 { $more }項。請確認這是有意為之。
review-text-stale = 「{ $old }」在 { $done } 已改為「{ $new }」，但舊措辭仍在 { $left }。如果要求涵蓋，請在那裡也套用該變更。
review-list-more = { $list } 等另外 { $more }項
lint-count-2 = 兩個, 兩大, 兩項, 兩種, 兩步, 二大
lint-count-3 = 三個, 三大, 三項, 三種, 三步
lint-count-4 = 四個, 四大, 四項, 四種, 四步
lint-count-5 = 五個, 五大, 五項, 五種, 五步
lint-count-6 = 六個, 六大, 六項, 六種, 六步
lint-count-7 = 七個, 七大, 七項, 七種, 七步
lint-count-8 = 八個, 八大, 八項, 八種, 八步
lint-count-9 = 九個, 九大, 九項, 九種, 九步
lint-count-10 = 十個, 十大, 十項, 十種, 十步
lint-count-measures = 個月, 月, 年, 天, 日, 週, 星期, 小時, 時, 分鐘, 分, 秒, 萬, 億, 千, 百, 倍, %, 元, 美元, 歐元, 人, 號, 学
lint-count-labels = 第, 步驟, 階段, 之
lint-count-ranks = 前, 最佳, 最好
lint-param-short-trend = { $at }：{ $param } 中的趨勢只有一個數字，因此不繪製迷你折線；請至少給出兩個數字，或刪除它
lint-param-gauge-range = { $at }：{ $param } 中的儀表最大值不大於最小值，因此只繪製其軌道；請把最大值設為大於最小值
