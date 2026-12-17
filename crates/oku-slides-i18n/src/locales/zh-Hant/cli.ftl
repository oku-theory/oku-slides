cli-reading = 正在讀取 { $path }
cli-invalid-deck = 簡報無效：{ $path }
cli-deck-valid = 簡報有效：{ $slides }張投影片
cli-deck-issue = 問題 { $code }：{ $issue }
cli-rendered = { $pages }頁 → { $out }（編譯 { $compile }，SVG { $svg }）
cli-asset-added = 資源 { $path } → { $id }
cli-saved = { $path }：{ $pages }頁，PDF { $pdf } KB，原始檔 { $sources } KB
cli-opened = { $path }：{ $slides }張投影片，{ $assets }個資源，{ $fonts }個字型
cli-extracted = 已擷取至 { $dir }
cli-knowledge-extracted = 知識庫：在 { $dir } 中寫入 { $files }個檔案、{ $images }張圖片
cli-stripped = { $path }：不含原始檔的副本
cli-pdf-modified = 此 PDF 在 Oku Slides 之後曾被其他工具修改
cli-tag-bases-unsaved = { $path }：已儲存，但不含已標記版本 { $tags } 的資料：在此檔案中按這些標籤讀取將會失敗
cli-iterations = --iterations 必須大於 0
cli-no-block = 簡報中沒有可編輯的區塊
cli-blob-missing = 找不到原始檔資料塊
cli-roundtrip-mismatch = 重新讀取的簡報與已儲存的不一致
cli-bench-world = 建構環境（字型）          { $time }
cli-bench-first = 首次編譯                  { $time }  ({ $pages }頁)
cli-bench-same = 無變更重新編譯            { $time }
cli-bench-edited-text = 已編輯文字 { $n }
cli-bench-edit = set_text 後重新編譯       { $time }
cli-bench-svg = 所有投影片的 SVG          { $time }  (每張 { $each })
cli-bench-pdf = PDF 匯出                  { $time }  ({ $size } KB)
cli-bench-embed = 嵌入原始檔資料塊          { $time }
cli-bench-extract = 讀回資料塊                { $time }
cli-bench-roundtrip = 簡報往返                  一致
cli-bench-history = 歷程步驟                  平均 { $mean } ms，p50 { $p50 } ms
cli-serving = Oku Slides（開發）執行於 http://{ $host }:{ $port }
cli-serving-token = 請開啟 { $url }（權杖在伺服器停止前有效）
cli-models-dir = 聽寫模型：{ $dir }
cli-stopped = 伺服器已停止
cli-not-found = 找不到
cli-bad-request = 要求無效：{ $reason }
cli-sse-full = 已開啟的事件串流過多
cli-forbidden = 請求遭拒：並非來自本機介面
cli-unauthorized = 請求遭拒：缺少存取權杖或權杖錯誤
cli-exposed = 正在 { $host } 上監聽：伺服器可從網路連線；只有出示本次啟動權杖的用戶端才會得到服務。若不需要網路，請將 [serve] host 保持為 127.0.0.1
cli-imported = { $path }：{ $slides }張投影片，{ $pages }頁，{ $losses }處損失，{ $requests }個小工具請求
cli-import-write-failed = 無法寫入匯入的簡報 { $path }
cli-import-hifi-no-target = --pack 與 --theme 僅用於 retrofit 模式：高保真匯入（--mode hifi）會產生自己的範本套件與主題
cli-import-reference-hifi-only = --reference 屬於 hifi 模式：retrofit 匯入不與參考轉譯比較
cli-import-scored = 與 { $witness } 的視覺差異：平均 { $mean }，超過 { $threshold } 的投影片 { $above ->
   *[other] { $above }張
}
cli-import-unscored = { $reason }

cli-about = 渲染並儲存 Oku Slides 簡報
cli-arg-fonts = 額外字型資料夾（TTF/OTF）；預設：設定中的 paths.fonts
cli-cmd-check = 檢查簡報及其知識庫
cli-arg-deck = 簡報（JSON 或 .oku-slides.pdf）
cli-cmd-render = 將每張投影片渲染為 SVG，並附上元素外框
cli-arg-input = deck.json 或 .oku-slides.pdf 檔案
cli-arg-out = 輸出資料夾
cli-arg-theme = 取代簡報的主題：內建主題或資料庫中的主題，以命名空間、ID 或名稱指定
cli-cmd-save = 將簡報儲存為 .oku-slides.pdf（PDF + 原始檔資料塊）
cli-arg-output = 要寫入的檔案
cli-arg-assets = 資源資料夾：每個檔案都會成為一個 sha256:… 資源
cli-arg-embed-fonts = 同時將 --fonts 的字型嵌入原始檔
cli-cmd-open = 重新開啟 .oku-slides.pdf：擷取簡報、其資源及知識庫
cli-arg-extract = 寫入 deck.json、assets/、fonts/ 和知識庫（knowledge/）的資料夾；既有檔案會被覆寫，不會刪除任何檔案
cli-cmd-strip = 複製 .oku-slides.pdf，但不含原始檔資料塊
cli-cmd-bench = 測量編譯與匯出時間
cli-arg-iterations = 每個步驟的測量次數
cli-cmd-schema = 輸出操作的 JSON schema
cli-cmd-serve = 開發伺服器：在瀏覽器中執行介面，不需 Tauri
cli-arg-serve-input = 要開啟的簡報（.oku-slides.pdf 或 .json）
cli-arg-port = 連接埠；預設：設定中的 serve.port
cli-arg-ui = 已建構介面的資料夾（ui/dist）
cli-cmd-usage = 彙總簡報中記錄的 AI 代理用量
cli-arg-usage-decks = 簡報（.oku-slides.pdf 或 JSON）；出現在多份簡報中的回合只計一次
cli-arg-usage-by = 依日期、月份、模型、AI 代理、分頁或簡報分組（UTC 日期）
cli-arg-usage-since = 保留的第一個 UTC 日期（YYYY-MM-DD）
cli-arg-usage-until = 保留的最後一個 UTC 日期（YYYY-MM-DD）
cli-arg-usage-json = 以 JSON 輸出報告
cli-cmd-import = 將 PowerPoint 簡報（.pptx）匯入為 .oku-slides.pdf
cli-arg-pptx = PowerPoint 簡報（.pptx）
cli-arg-mode = retrofit：將內容放到現有的範本套件與主題上；hifi：忠實副本，使用為其產生的範本套件與主題
cli-arg-pack = retrofit 使用的版面配置套件（命名空間、ID 或資料夾）；可重複，預設 essentiel
cli-arg-import-theme = 目標主題：內建主題或資料庫中的主題，以命名空間、ID 或名稱指定；預設：預設主題
cli-arg-report = 同時寫出匯入報告（JSON）：損失、替代、涵蓋率
cli-arg-no-system-fonts = 在 hifi 模式下，不在系統字型中尋找簡報的字型
cli-arg-reference = 在 hifi 模式下，將每張投影片與簡報的參考轉譯比較：auto（預設：[import] witness，未設定則為 office2pdf）、office2pdf、soffice（LibreOffice）或不比較（none）

cli-cmd-replay = 用代理逐步重播情境的提示
cli-cmd-replay-run = 用一個代理重播情境的各個步驟：每一步的投影片圖片、檢查點、回答與費用
cli-arg-replay-scenario = 情境檔案 (scenario.toml)
cli-arg-replay-agent = 設定中的代理預設，可附帶模型（預設:模型）；用 + 連接兩個（簡單+複雜）時由輪次路由器在兩者間選擇；預設值：設定中的目標
cli-arg-replay-steps = 要重播的步驟：23..60、23 或 23..
cli-arg-replay-from = 從此步驟重播到結尾，從 --base 的檢查點繼續
cli-arg-replay-base = 先前執行的代理資料夾，重播從其檢查點繼續
cli-arg-replay-variant = 其 instructions/ 與 packs/ 將為本次執行安裝的資料夾
cli-arg-replay-keep-pins = 保留起始簡報或檢查點固定的套件和主題，不在第一步之前將它們更新到程式庫中的目前版本
cli-arg-replay-fulfilment-judge = 本次執行的需求滿足度評判，寫作 preset 或 preset:model；其 preset 必須宣告 confine；未指定則關閉，絕不沿用應用程式設定
cli-arg-replay-out = 執行結果資料夾；預設值：情境旁的 runs/
cli-arg-replay-step-timeout = 每一步的時限，單位為毫秒
cli-cmd-replay-judge = 依評分標準就地重新評判一個執行資料夾
cli-arg-replay-run-dir = 要評判的執行的代理資料夾
cli-arg-replay-judge-final-only = 只評審最終簡報；各步驟的舊評審結果會被刪除
cli-arg-replay-judge = 評判命令，依 shell 行拆分，但絕不透過 shell 執行；預設：claude -p
cli-arg-replay-judge-model = 預設評判命令的模型
cli-arg-replay-judge-samples = 每輪評判的呼叫次數，取平均（至少 1）
cli-arg-replay-final-judge-samples = 對最終簡報呼叫評審的次數，取平均（預設：--judge-samples）
cli-arg-replay-judge-timeout = 每個步驟給評判的時間，單位為秒
cli-arg-replay-final-judge-timeout = 最終簡報給評判的時間，單位為秒
cli-arg-replay-no-judge = 不評判此次執行
cli-replay-step = 第 { $step } 步耗時 { $seconds }秒完成，變更的投影片：{ $changed }
cli-replay-packs-updated = 已在開始時採用套件和主題更新，移動的固定版本：{ $count }
cli-replay-model-not-used = { $used ->
    [none] 代理不提供模型選擇：未使用模型{ $asked }。
   *[other] 代理使用的是模型{ $used }，而不是{ $asked }：請指定代理提供的模型 ID。
}
cli-replay-done = 執行結果已寫入 { $dir }。步驟：{ $steps }，已知費用：{ $cost } USD，費用未知的步驟：{ $unknown }，被標記的回答：{ $flagged }
cli-replay-judge-step = 步驟 { $step } 已評判：{ $headline }/5
cli-replay-judge-step-unjudged = 步驟 { $step } 未評判：{ $reason }
cli-replay-judge-final = 最終簡報已評判：{ $headline }/5
cli-replay-judge-final-unjudged = 最終簡報未評判：{ $reason }
cli-replay-judged = 已重新評判執行 { $dir }。已知費用：{ $cost } USD，費用未知的評判輪次：{ $unknown }
cli-replay-no-manifest = 套件資料夾中沒有 manifest.json
cli-replay-stack-closed = 代理在回合結束前停止傳送事件
cli-replay-no-tab = 重播工作區沒有分頁
cli-replay-error-read = 無法讀取 { $path }：{ $message }
cli-replay-error-toml = { $path } 不是有效的情境：{ $message }
cli-replay-error-missing-file = 找不到第 { $step } 步的檔案 { $path }
cli-replay-error-path-outside-scenario = 第 { $step } 步的路徑 { $path } 位於情境資料夾之外
cli-replay-error-unsorted-steps = 第 { $step } 步順序錯誤：步驟編號必須遞增
cli-replay-error-empty-scenario = 情境 { $path } 沒有任何步驟
cli-replay-error-bad-range = 無效的步驟範圍「{ $text }」：應為 23..60、23 或 23..
cli-replay-error-bad-weights = 無效的評分權重：{ $reason }
cli-replay-error-unanswered-ask = 沒有規則或預設值能回答代理的問題「{ $question }」
cli-replay-error-choice-not-offered = 對「{ $question }」的回答不在其選項中：{ $labels }
cli-replay-error-rule-kind-mismatch = 針對「{ $question }」的規則 { $rule } 設定了 { $field }，而 { $ask } 類問題不接受它
cli-replay-error-bad-agent = 無效的代理「{ $text }」：應為 預設、預設:模型，或用 + 連接的兩個
cli-replay-error-run-record-invalid = 無效的執行紀錄 { $path }：{ $message }
cli-replay-error-write = 無法寫入 { $path }：{ $message }
cli-replay-error-unknown-preset = 沒有代理預設「{ $preset }」；已知預設：{ $known }
cli-replay-error-pack-refused = 套件 { $pack } 遭拒：{ $diagnostics }
cli-replay-error-out-dir-tracked = 輸出資料夾 { $path } 位於 git 儲存庫中且未被忽略：請將其加入 .gitignore 或選擇其他資料夾
cli-replay-error-out-dir-check = 無法確定 git 是否追蹤輸出資料夾 { $path }：{ $message }
cli-replay-error-missing-checkpoint = 無法繼續：缺少第 { $step } 步的檢查點（{ $path }）
cli-replay-error-step-failed = 第 { $step } 步失敗：{ $error }；run.json 保留已完成的步驟
cli-replay-error-theme-refused = 無法套用主題「{ $theme }」：{ $message }
cli-replay-error-pack-update-refused = 起始簡報拒絕了套件或主題更新：{ $message }
cli-replay-error-no-step-in-range = { $range } 中沒有情境的步驟
cli-replay-error-run-exists = 執行資料夾 { $path } 已存在
cli-replay-error-verdict-parse = 評判的回答不是有效的裁決：{ $message }
cli-replay-error-judge-error = 評判失敗：{ $message }
cli-replay-error-judge-timeout = 評判未在 { $seconds }秒內回答
cli-replay-error-child-timeout = 命令未在 { $seconds }秒內結束
cli-replay-error-child-failed = 命令失敗（{ $status }）：{ $stderr }
cli-replay-error-child-output-too-large = 命令輸出超過 { $limit } 位元組
cli-replay-error-child-spawn = 無法啟動 { $program }：{ $message }
cli-replay-error-bad-judge-command = 無效的評判命令「{ $text }」：{ $message }
cli-replay-error-judge-not-found = 找不到評判程式 { $program }
cli-replay-error-scenario-mismatch = 執行 { $run } 不是情境 { $scenario } 的執行：{ $reason }
cli-replay-error-duplicate-agent = 代理 { $agent } 被指定了兩次：每個代理需要各自的執行資料夾
cli-replay-error-agents-failed = 失敗的代理：{ $agents }
cli-replay-error-router-unavailable = 輪次路由器無法執行：{ $message }
cli-cmd-replay-compare = 在 HTML 頁面中並排比較多次執行：評分、與第一次執行的差異、費用和投影片圖片
cli-arg-replay-compare-runs = 要比較的執行的代理資料夾（至少兩個）；第一個是差異的參照
cli-arg-replay-compare-out = 要寫入的 HTML 檔案；預設值：第一次執行資料夾旁的 compare.html
cli-replay-compare-row = { $agent }：總分 { $headline }（與第一次執行相比 { $delta }），步驟平均 { $steps }，費用 { $cost } USD，費用未知的評判輪次：{ $unknown }，被標記的回答：{ $flagged }
cli-replay-compare-routes = { $agent }：簡單 { $simple }/{ $routed }，{ $fallbacks ->
    [one] 回退 { $fallbacks }次
   *[other] 回退 { $fallbacks }次
}
cli-replay-compare-cache = { $agent }：輸入的 { $share }% 讀自提示詞快取
cli-replay-compare-cache-unknown = { $agent }：快取讀取占比未知（有步驟缺少快取計數）
cli-replay-compared = 比較結果已寫入 { $path }
cli-replay-agent-failed = { $agent } 失敗：{ $error }
cli-replay-error-compare-too-few = 至少需要兩次執行才能比較
cli-replay-error-compare-mismatch = 這些執行無法比較：它們的 { $field } 不同
replay-report-started = 開始於 { $at }
replay-report-judge = 評判 { $model } · 評分標準 { $rubric }
replay-report-not-judged = 未評判
replay-report-resumed = 從步驟 { $step } 恢復，檢查點 { $checkpoint }，來自執行 { $run }
replay-report-totals = 合計
replay-report-cost = 費用 { $cost } USD
replay-report-unknown-turns = 費用未知的評判輪次：{ $unknown }
replay-report-duration-flagged = 時長 { $seconds }秒 · 被標記的回答：{ $flagged }
replay-report-seconds = { $seconds }秒
replay-report-cache = 快取讀取 { $share }%
replay-report-fulfilment = { $agent }：滿足度評判成本 { $cost } USD（佔代理與評判成本 { $share }%，成本未知 { $unknown }次），發現缺漏 { $found }，無缺漏 { $nothing }，失敗 { $failed }，無法識別 { $other }
replay-report-step = 步驟 { $id }
replay-report-skipped = 已跳過
replay-report-manual-edit = 手動編輯
replay-report-step-unknown = （情境中沒有該步驟）
replay-report-reference-text = 參考文字
replay-report-reference = 參考
replay-report-substitutions = 取代
replay-report-slides = 投影片
replay-report-judge-title = 評判
replay-report-answers = 回答
replay-report-warning = 警告：{ $text }
replay-report-stopped = 已停止：{ $reason }
replay-report-error = 錯誤：{ $text }
replay-report-deck = 簡報
replay-report-final-deck = 最終簡報
replay-report-verdict = 總分 { $headline }/5 · 離散度 { $spread } · 樣本 { $samples }
replay-report-sample = 樣本 { $n }
replay-report-slide-comment = 投影片 { $slide }：{ $comment }
replay-report-unjudged = 未評判：{ $reason }
replay-report-raw-output = 評判的原始輸出
replay-report-layout-richness = 版面豐富度
replay-report-widget-craft = 元件品質
replay-report-hierarchy-polish = 層次打磨
replay-report-defects = 缺陷
replay-report-instruction-fidelity = 指令遵循度
replay-report-fact-fidelity = 事實準確度
replay-report-picture-unavailable = { $caption }（無圖片）
replay-report-flagged = 已標記（預設）
replay-report-comparison = 比較
replay-report-comparison-title = 比較 - { $scenario }
replay-report-vs-first = 與第一次執行的得分對比
replay-report-col-agent = 代理
replay-report-col-headline = 總分
replay-report-col-steps-mean = 步驟平均
replay-report-col-cost = 費用 (USD)
replay-report-col-duration = 時長
replay-report-col-flagged = 被標記的回答
replay-report-col-routes = 路由
replay-report-routes = 簡單 { $simple }/{ $routed }，{ $fallbacks ->
    [one] 回退 { $fallbacks }次
   *[other] 回退 { $fallbacks }次
}
replay-report-col-lint = 投影片檢查
replay-report-col-cache = 快取讀取
replay-report-percent = { $share }%
replay-report-lint = { $total ->
    [0] 投影片檢查：無問題
   *[other] 投影片檢查：{ $counts }
}
replay-report-lint-blocking = { $errors } 阻斷
replay-report-step-missing = 此次執行中沒有該步驟
replay-report-final-decks = 最終簡報
replay-report-cost-unknown = { $cost }（另有費用未知的 { $unknown }輪）
replay-report-train-title = 訓練
replay-report-train-best = 最佳變體 { $path }
replay-report-train-curve = 每次迭代的訓練分數
replay-report-train-iterations = 迭代
replay-report-train-col-train = { $agent } 訓練
replay-report-train-col-holdout = { $agent } 驗證
replay-report-train-col-kept = 保留
replay-report-train-col-reason = 原因
replay-report-train-col-rationale = 理由
replay-report-train-diff = 最佳變體與起始變體的比較
replay-report-train-binary = 二進位檔案,不顯示
replay-report-train-unchanged = 最佳變體就是起始變體
cli-replay-error-variant-layout = 變體 { $path } 遭拒:{ $reason }
cli-replay-error-bad-train-config = 訓練選項無效:{ $reason }
cli-replay-error-baseline-failed = 基準重播沒有得到分數:{ $reason }
cli-replay-error-train-not-resumable = 無法恢復訓練:{ $reason ->
       [no-setup] train.json 早於 --resume，未記錄任何設定
       [older-format] train.json 由舊版本寫入，此版本無法讀取其分數
       [scenario-differs] 情境與訓練時不同
       [train-range-differs] 訓練範圍與記錄的不同
       [holdout-range-differs] 驗證範圍與訓練時不同
       [start-variant-differs] 起始變體與訓練時不同
       [judge-differs] 評判與訓練時不同
       [judge-samples-differ] 評判樣本數與訓練時不同
       [final-judge-samples-differ] 最終簡報的評判樣本數與訓練時不同
       [rubric-differs] 評分標準與訓練時不同
       [pins-frozen-in-training] 訓練凍結了固定版本：請使用 --keep-pins 繼續
       [pins-adopted-in-training] 訓練採用了程式庫的版本：請不使用 --keep-pins 繼續
       [train-base-differs] 訓練範圍起始的檢查點與記錄的不同
       [holdout-base-differs] 驗證範圍起始的檢查點與訓練時不同
       [agents-differ] 代理程式與訓練時不同
       [baseline-scores-missing] 缺少基準分數
       [scores-mismatch] 分數與代理程式不符
       [note-missing] 缺少筆記 { $path }
      *[best-variant-changed] 最佳變體 { $path } 在保留後已被變更
    }
cli-replay-error-unknown-cost = 有 { $turns }個回合或呼叫的成本未知:傳入 --allow-unknown-cost 以繼續訓練
cli-replay-error-optimizer-wrote-outside = 最佳化器修改了變體資料夾之外的 { $path }:訓練已停止
cli-replay-error-optimizer-failed = 最佳化器失敗:{ $message }
cli-replay-error-child-io = 無法讀取 { $program } 的輸出:{ $message }
cli-replay-error-guard-too-many-files = { $root } 中需在訓練期間監看的項目超過 { $limit }個
cli-replay-error-judge-samples-too-few = 訓練至少需要2個最終簡報的評審樣本，而不是{ $samples }個
cli-replay-error-base-step-failed = 基礎執行 { $path } 的第 { $step } 步失敗:無法從那裡繼續
cli-cmd-replay-train = 訓練指示與套件的變體:最佳化器提出變體,重播與評審為其評分
cli-arg-replay-train-base = 先前執行的代理程式資料夾,兩個範圍都從它的檢查點繼續
cli-arg-replay-train-train = 用來訓練變體的步驟:23..60、23 或 23..
cli-arg-replay-train-holdout = 保留的步驟,用來檢查變體沒有退步
cli-arg-replay-train-iterations = 基準之後的最多迭代次數
cli-arg-replay-train-max-cost = 以美元計的成本上限:達到後不再開始新的迭代
cli-arg-replay-train-out = 訓練資料夾;預設:情境旁的 train/
cli-arg-replay-train-variant = 起始變體資料夾(instructions/ 與 packs/);預設:內建指示
cli-arg-replay-train-optimizer = 最佳化器命令,依 shell 行拆分但絕不經由 shell 執行;預設:claude -p
cli-arg-replay-train-optimizer-timeout = 每次提議給最佳化器的時間,單位為秒
cli-arg-replay-train-final-judge-samples = 對每個範圍的最終簡報呼叫評審的次數，取平均（至少2次）
cli-arg-replay-train-allow-unknown-cost = 部分呼叫未回報成本時繼續訓練
cli-arg-replay-train-resume = 恢復輸出資料夾中已有的訓練,重用其已完成並已評審的執行
cli-replay-train-done = 訓練已寫入 { $dir }。迭代:{ $iterations },最佳變體:{ $best },已知成本:{ $cost } 美元,成本未知的呼叫:{ $unknown }
cli-replay-error-bad-optimizer-command = 無效的最佳化器命令「{ $text }」：{ $message }
cli-replay-error-optimizer-not-found = 找不到最佳化器程式 { $program }
