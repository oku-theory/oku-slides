cli-reading = đang đọc { $path }
cli-invalid-deck = bản trình bày không hợp lệ: { $path }
cli-deck-valid = bản trình bày hợp lệ: { $slides } trang chiếu
cli-deck-issue = vấn đề { $code }: { $issue }
cli-rendered = { $pages } trang → { $out } (biên dịch { $compile }, SVG { $svg })
cli-asset-added = tài nguyên { $path } → { $id }
cli-saved = { $path }: { $pages } trang, PDF { $pdf } KB, nguồn { $sources } KB
cli-opened = { $path }: { $slides } trang chiếu, { $assets } tài nguyên, { $fonts } phông chữ
cli-extracted = đã trích xuất vào { $dir }
cli-knowledge-extracted = kiến thức: { $files } tệp, { $images } hình ảnh trong { $dir }
cli-stripped = { $path }: bản sao không có nguồn
cli-pdf-modified = PDF đã bị công cụ khác sửa đổi sau Oku Slides
cli-tag-bases-unsaved = { $path }: đã lưu mà không có dữ liệu của các phiên bản được gắn thẻ { $tags }: đọc chúng tại các thẻ đó sẽ thất bại trong tệp này
cli-iterations = --iterations phải > 0
cli-no-block = bản trình bày không có khối nào để chỉnh sửa
cli-blob-missing = không tìm thấy blob nguồn
cli-roundtrip-mismatch = bản trình bày đọc lại khác với bản đã lưu
cli-bench-world = dựng môi trường (phông chữ)      { $time }
cli-bench-first = biên dịch lần đầu               { $time }  ({ $pages } trang)
cli-bench-same = biên dịch lại không thay đổi    { $time }
cli-bench-edited-text = Văn bản đã sửa { $n }
cli-bench-edit = biên dịch lại sau set_text      { $time }
cli-bench-svg = SVG của mọi trang chiếu         { $time }  ({ $each } mỗi trang)
cli-bench-pdf = xuất PDF                        { $time }  ({ $size } KB)
cli-bench-embed = nhúng blob nguồn                { $time }
cli-bench-extract = đọc lại blob                    { $time }
cli-bench-roundtrip = khứ hồi bản trình bày           giống hệt
cli-bench-history = bước lịch sử                   trung bình { $mean } ms, p50 { $p50 } ms
cli-serving = Oku Slides (dev) tại http://{ $host }:{ $port }
cli-serving-token = hãy mở { $url } (mã thông báo có hiệu lực đến khi máy chủ dừng)
cli-models-dir = mô hình đọc chính tả: { $dir }
cli-stopped = đã dừng máy chủ
cli-not-found = không tìm thấy
cli-bad-request = yêu cầu không hợp lệ: { $reason }
cli-sse-full = đã mở quá nhiều luồng sự kiện
cli-forbidden = yêu cầu bị từ chối: không đến từ giao diện cục bộ
cli-unauthorized = yêu cầu bị từ chối: thiếu mã thông báo truy cập hoặc mã sai
cli-exposed = đang lắng nghe trên { $host }: máy chủ có thể truy cập từ mạng; chỉ những máy khách xuất trình mã thông báo của lần khởi chạy này mới được phục vụ. Hãy giữ [serve] host ở 127.0.0.1 nếu bạn không cần mạng
cli-imported = { $path }: { $slides } trang chiếu, { $pages } trang, { $losses } mất mát, { $requests } yêu cầu widget
cli-import-write-failed = không thể ghi bản trình bày đã nhập { $path }
cli-import-hifi-no-target = --pack và --theme chỉ dùng cho chế độ retrofit: chế độ nhập độ trung thực cao (--mode hifi) tự tạo gói và chủ đề riêng
cli-import-reference-hifi-only = --reference thuộc chế độ hifi: bản nhập retrofit không được so sánh với bản kết xuất tham chiếu
cli-import-scored = Khác biệt hình ảnh so với { $witness }: trung bình { $mean }, { $above ->
    [0] không trang chiếu nào
   *[other] { $above } trang chiếu
} vượt quá { $threshold }
cli-import-unscored = { $reason }

cli-about = Kết xuất và lưu trữ bản trình bày Oku Slides
cli-arg-fonts = Thư mục phông chữ bổ sung (TTF/OTF); mặc định: paths.fonts trong cài đặt
cli-cmd-check = Kiểm tra bản trình bày và cơ sở tri thức
cli-arg-deck = Bản trình bày (JSON hoặc .oku-slides.pdf)
cli-cmd-render = Kết xuất từng trang chiếu sang SVG, kèm khung các phần tử
cli-arg-input = Tệp deck.json hoặc .oku-slides.pdf
cli-arg-out = Thư mục đầu ra
cli-arg-theme = Thay chủ đề của bản trình bày: chủ đề có sẵn hoặc trong thư viện, theo không gian tên, mã hoặc tên
cli-cmd-save = Lưu bản trình bày thành .oku-slides.pdf (PDF + blob nguồn)
cli-arg-output = Tệp cần ghi
cli-arg-assets = Thư mục tài nguyên: mỗi tệp thành một tài nguyên sha256:…
cli-arg-embed-fonts = Nhúng cả phông chữ của --fonts vào nguồn
cli-cmd-open = Mở lại tệp .oku-slides.pdf: trích xuất bản trình bày, tài nguyên và cơ sở kiến thức
cli-arg-extract = Thư mục để ghi deck.json, assets/, fonts/ và cơ sở kiến thức (knowledge/); tệp đã có sẽ bị ghi đè, không tệp nào bị xóa
cli-cmd-strip = Sao chép tệp .oku-slides.pdf không kèm blob nguồn
cli-cmd-bench = Đo thời gian biên dịch và xuất
cli-arg-iterations = Số lần đo mỗi bước
cli-cmd-schema = In lược đồ JSON của các thao tác
cli-cmd-serve = Máy chủ phát triển: giao diện trong trình duyệt, không cần Tauri
cli-arg-serve-input = Bản trình bày cần mở (.oku-slides.pdf hoặc .json)
cli-arg-port = Cổng; mặc định: serve.port trong cài đặt
cli-arg-ui = Thư mục giao diện đã build (ui/dist)
cli-cmd-usage = Cộng dồn mức dùng tác nhân AI được ghi trong các bản trình bày
cli-arg-usage-decks = Bản trình bày (.oku-slides.pdf hoặc JSON); một lượt có trong nhiều bản chỉ tính một lần
cli-arg-usage-by = Nhóm các dòng theo ngày, tháng, mô hình, tác nhân AI, thẻ hoặc bản trình bày (ngày UTC)
cli-arg-usage-since = Ngày UTC đầu tiên được giữ (YYYY-MM-DD)
cli-arg-usage-until = Ngày UTC cuối cùng được giữ (YYYY-MM-DD)
cli-arg-usage-json = In báo cáo dưới dạng JSON
cli-cmd-import = Nhập bản trình bày PowerPoint (.pptx) thành .oku-slides.pdf
cli-arg-pptx = Bản trình bày PowerPoint (.pptx)
cli-arg-mode = retrofit: nội dung trên một gói mẫu và chủ đề có sẵn; hifi: bản sao trung thực, trên gói và chủ đề được tạo riêng
cli-arg-pack = Gói bố cục cho retrofit (không gian tên, mã hoặc thư mục); có thể lặp lại, mặc định essentiel
cli-arg-import-theme = Chủ đề đích: chủ đề có sẵn hoặc trong thư viện, theo không gian tên, mã hoặc tên; mặc định: chủ đề mặc định
cli-arg-report = Ghi thêm báo cáo nhập (JSON): mất mát, phương án thay thế, độ bao phủ
cli-arg-no-system-fonts = Ở chế độ hifi, không tìm phông chữ của bản trình bày trong phông chữ hệ thống
cli-arg-reference = Ở chế độ hifi, so sánh từng trang chiếu với bản kết xuất tham chiếu của bản trình bày: auto (mặc định: [import] witness, nếu không thì office2pdf), office2pdf, soffice (LibreOffice) hoặc không (none)

cli-cmd-replay = Phát lại các lời nhắc của một kịch bản với một tác nhân, từng bước một
cli-cmd-replay-run = Phát lại các bước của kịch bản với một tác nhân: hình trang chiếu, điểm khôi phục, câu trả lời và chi phí của mỗi bước
cli-arg-replay-scenario = Tệp kịch bản (scenario.toml)
cli-arg-replay-agent = Cấu hình sẵn tác nhân trong phần cài đặt, kèm mô hình tùy chọn (cấu-hình:mô-hình); hai mục nối bằng + (đơn-giản+phức-tạp) để bộ định tuyến lượt chọn giữa chúng; mặc định: các đích trong cài đặt
cli-arg-replay-steps = Các bước cần phát lại: 23..60, 23 hoặc 23..
cli-arg-replay-from = Phát lại từ bước này đến hết, tiếp tục từ điểm khôi phục của --base
cli-arg-replay-base = Thư mục tác nhân của một lần chạy trước, nơi lấy điểm khôi phục để tiếp tục
cli-arg-replay-variant = Thư mục có instructions/ và packs/ được cài cho lần chạy
cli-arg-replay-keep-pins = Giữ các gói và chủ đề mà bộ trình chiếu ban đầu hoặc điểm kiểm tra đã ghim, thay vì đưa chúng lên phiên bản hiện tại của thư viện trước bước đầu tiên
cli-arg-replay-fulfilment-judge = Bộ chấm mức đáp ứng yêu cầu của lần chạy, dạng preset hoặc preset:model; preset của nó phải khai báo confine; tắt nếu không chỉ định, không bao giờ lấy từ cài đặt ứng dụng
cli-arg-replay-out = Thư mục chứa các lần chạy; mặc định: runs/ cạnh kịch bản
cli-arg-replay-step-timeout = Thời gian dành cho mỗi bước, tính bằng mili giây
cli-cmd-replay-judge = Chấm lại một thư mục lượt chạy, tại chỗ, theo thang chấm
cli-arg-replay-run-dir = Thư mục tác tử của lượt chạy cần chấm
cli-arg-replay-judge-final-only = Chỉ chấm bản trình bày cuối; các đánh giá cũ của từng bước bị xóa
cli-arg-replay-judge = Lệnh của giám khảo, tách như một dòng shell nhưng không bao giờ chạy qua shell; mặc định: claude -p
cli-arg-replay-judge-model = Mô hình của lệnh giám khảo mặc định
cli-arg-replay-judge-samples = Số lần gọi giám khảo mỗi lượt chấm, lấy trung bình (ít nhất 1)
cli-arg-replay-final-judge-samples = Số lần gọi người chấm cho bản trình bày cuối, lấy trung bình (mặc định: --judge-samples)
cli-arg-replay-judge-timeout = Thời gian cho giám khảo ở mỗi bước, tính bằng giây
cli-arg-replay-final-judge-timeout = Thời gian cho giám khảo với bộ trình chiếu cuối, tính bằng giây
cli-arg-replay-no-judge = Không chấm lượt chạy
cli-replay-step = Bước { $step } xong trong { $seconds } giây, trang chiếu đã đổi: { $changed }
cli-replay-packs-updated = Đã áp dụng cập nhật gói và chủ đề khi bắt đầu, số ghim đã chuyển: { $count }
cli-replay-model-not-used = { $used ->
    [none] Tác tử không cho chọn mô hình: mô hình { $asked } không được dùng.
   *[other] Tác tử đã chạy trên mô hình { $used }, không phải { $asked }: hãy chỉ định id mô hình mà tác tử cung cấp.
}
cli-replay-done = Đã ghi lần chạy vào { $dir }. Số bước: { $steps }, chi phí đã biết: { $cost } USD, bước chưa rõ chi phí: { $unknown }, câu trả lời bị đánh dấu: { $flagged }
cli-replay-judge-step = Bước { $step } đã chấm: { $headline }/5
cli-replay-judge-step-unjudged = Bước { $step } chưa chấm: { $reason }
cli-replay-judge-final = Bộ trình chiếu cuối đã chấm: { $headline }/5
cli-replay-judge-final-unjudged = Bộ trình chiếu cuối chưa chấm: { $reason }
cli-replay-judged = Đã chấm lại lượt chạy { $dir }. Chi phí đã biết: { $cost } USD, lượt chấm chưa rõ chi phí: { $unknown }
cli-replay-no-manifest = không có manifest.json trong thư mục gói
cli-replay-stack-closed = tác nhân ngừng gửi sự kiện trước khi lượt kết thúc
cli-replay-no-tab = không gian làm việc của lần phát lại không có thẻ nào
cli-replay-error-read = Không thể đọc { $path }: { $message }
cli-replay-error-toml = { $path } không phải là kịch bản hợp lệ: { $message }
cli-replay-error-missing-file = Không tìm thấy tệp { $path } của bước { $step }
cli-replay-error-path-outside-scenario = Đường dẫn { $path } của bước { $step } nằm ngoài thư mục kịch bản
cli-replay-error-unsorted-steps = Bước { $step } sai thứ tự: số bước phải tăng dần
cli-replay-error-empty-scenario = Kịch bản { $path } không có bước nào
cli-replay-error-bad-range = Khoảng bước không hợp lệ “{ $text }”: cần 23..60, 23 hoặc 23..
cli-replay-error-bad-weights = Trọng số điểm không hợp lệ: { $reason }
cli-replay-error-unanswered-ask = Không có quy tắc hay giá trị mặc định nào trả lời câu hỏi “{ $question }” của tác nhân
cli-replay-error-choice-not-offered = Câu trả lời cho “{ $question }” không nằm trong các lựa chọn: { $labels }
cli-replay-error-rule-kind-mismatch = Quy tắc { $rule } cho “{ $question }” đặt { $field }, điều mà câu hỏi loại { $ask } không nhận
cli-replay-error-bad-agent = Tác nhân không hợp lệ “{ $text }”: cần cấu-hình, cấu-hình:mô-hình hoặc hai mục nối bằng +
cli-replay-error-run-record-invalid = Bản ghi lần chạy không hợp lệ { $path }: { $message }
cli-replay-error-write = Không thể ghi { $path }: { $message }
cli-replay-error-unknown-preset = Không có cấu hình sẵn tác nhân “{ $preset }”; các cấu hình đã biết: { $known }
cli-replay-error-pack-refused = Gói { $pack } bị từ chối: { $diagnostics }
cli-replay-error-out-dir-tracked = Thư mục đầu ra { $path } nằm trong kho git và không bị bỏ qua: thêm nó vào .gitignore hoặc chọn thư mục khác
cli-replay-error-out-dir-check = Không xác định được git có theo dõi thư mục đầu ra { $path } hay không: { $message }
cli-replay-error-missing-checkpoint = Không thể tiếp tục: thiếu điểm khôi phục của bước { $step } ({ $path })
cli-replay-error-step-failed = Bước { $step } thất bại: { $error }; run.json giữ các bước đã xong
cli-replay-error-theme-refused = Không thể áp dụng chủ đề “{ $theme }”: { $message }
cli-replay-error-pack-update-refused = Bộ trình chiếu ban đầu đã từ chối cập nhật gói hoặc chủ đề: { $message }
cli-replay-error-no-step-in-range = Không có bước nào của kịch bản trong { $range }
cli-replay-error-run-exists = Thư mục lần chạy { $path } đã tồn tại
cli-replay-error-verdict-parse = Câu trả lời của giám khảo không phải là phán quyết hợp lệ: { $message }
cli-replay-error-judge-error = Giám khảo thất bại: { $message }
cli-replay-error-judge-timeout = Giám khảo không trả lời trong { $seconds } giây
cli-replay-error-child-timeout = Lệnh không kết thúc trong { $seconds } giây
cli-replay-error-child-failed = Lệnh thất bại ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = Lệnh đã ghi hơn { $limit } byte
cli-replay-error-child-spawn = Không thể khởi động { $program }: { $message }
cli-replay-error-bad-judge-command = Lệnh giám khảo “{ $text }” không hợp lệ: { $message }
cli-replay-error-judge-not-found = Không tìm thấy chương trình giám khảo { $program }
cli-replay-error-scenario-mismatch = Lượt chạy { $run } không phải lượt chạy của kịch bản { $scenario }: { $reason }
cli-replay-error-duplicate-agent = Tác nhân { $agent } được nêu hai lần: mỗi tác nhân cần thư mục chạy riêng
cli-replay-error-agents-failed = Các tác nhân thất bại: { $agents }
cli-replay-error-router-unavailable = Bộ định tuyến lượt không chạy được: { $message }
cli-cmd-replay-compare = So sánh các lần chạy cạnh nhau trong một trang HTML: điểm, chênh lệch so với lần chạy đầu, chi phí và hình ảnh trang chiếu
cli-arg-replay-compare-runs = Thư mục tác nhân của các lần chạy cần so sánh (ít nhất hai); lần đầu là mốc để tính chênh lệch
cli-arg-replay-compare-out = Tệp HTML cần ghi; mặc định: compare.html cạnh thư mục của lần chạy đầu
cli-replay-compare-row = { $agent }: điểm chung { $headline } ({ $delta } so với lần đầu), trung bình các bước { $steps }, chi phí { $cost } USD, lượt chấm chưa rõ chi phí: { $unknown }, câu trả lời bị đánh dấu: { $flagged }
cli-replay-compare-routes = { $agent }: đơn giản { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } lần dự phòng
   *[other] { $fallbacks } lần dự phòng
}
cli-replay-compare-cache = { $agent }: { $share } % đầu vào được đọc từ bộ nhớ đệm prompt
cli-replay-compare-cache-unknown = { $agent }: không rõ tỷ lệ đọc từ bộ nhớ đệm (một bước không có số liệu bộ nhớ đệm)
cli-replay-compared = Đã ghi bản so sánh vào { $path }
cli-replay-agent-failed = { $agent } đã thất bại: { $error }
cli-replay-error-compare-too-few = Cần ít nhất hai lần chạy để so sánh
cli-replay-error-compare-mismatch = Không thể so sánh các lần chạy này: chúng khác nhau ở { $field }
replay-report-started = bắt đầu { $at }
replay-report-judge = giám khảo { $model } · tiêu chí { $rubric }
replay-report-not-judged = chưa chấm
replay-report-resumed = Tiếp tục từ bước { $step } tại điểm kiểm tra { $checkpoint } của { $run }
replay-report-totals = Tổng cộng
replay-report-cost = chi phí { $cost } USD
replay-report-unknown-turns = { $unknown } lượt chấm chưa rõ chi phí
replay-report-duration-flagged = thời lượng { $seconds } giây · câu trả lời bị đánh dấu: { $flagged }
replay-report-seconds = { $seconds } giây
replay-report-cache = đọc từ bộ nhớ đệm { $share } %
replay-report-fulfilment = { $agent }: bộ chấm mức đáp ứng, chi phí { $cost } USD ({ $share } % chi phí của tác tử và bộ chấm, { $unknown } không rõ chi phí), tìm thấy { $found }, không có gì { $nothing }, thất bại { $failed }, không nhận ra { $other }
replay-report-step = Bước { $id }
replay-report-skipped = bỏ qua
replay-report-manual-edit = sửa thủ công
replay-report-step-unknown = (bước không có trong kịch bản)
replay-report-reference-text = Văn bản tham chiếu
replay-report-reference = Tham chiếu
replay-report-substitutions = Thay thế
replay-report-slides = Trang chiếu
replay-report-judge-title = Giám khảo
replay-report-answers = Câu trả lời
replay-report-warning = cảnh báo: { $text }
replay-report-stopped = đã dừng: { $reason }
replay-report-error = lỗi: { $text }
replay-report-deck = Bộ trang chiếu
replay-report-final-deck = Bộ trang chiếu cuối
replay-report-verdict = điểm { $headline }/5 · độ lệch { $spread } · mẫu { $samples }
replay-report-sample = Mẫu { $n }
replay-report-slide-comment = trang chiếu { $slide }: { $comment }
replay-report-unjudged = chưa chấm: { $reason }
replay-report-raw-output = Đầu ra thô của giám khảo
replay-report-layout-richness = độ phong phú bố cục
replay-report-widget-craft = chất lượng widget
replay-report-hierarchy-polish = độ chỉn chu thứ bậc
replay-report-defects = lỗi
replay-report-instruction-fidelity = tuân thủ chỉ dẫn
replay-report-fact-fidelity = độ chính xác sự kiện
replay-report-picture-unavailable = { $caption } (không có hình)
replay-report-flagged = đã đánh dấu (mặc định)
replay-report-comparison = So sánh
replay-report-comparison-title = So sánh - { $scenario }
replay-report-vs-first = Điểm so với lần chạy đầu
replay-report-col-agent = tác nhân
replay-report-col-headline = điểm
replay-report-col-steps-mean = trung bình các bước
replay-report-col-cost = chi phí (USD)
replay-report-col-duration = thời lượng
replay-report-col-flagged = câu trả lời bị đánh dấu
replay-report-col-routes = định tuyến
replay-report-routes = đơn giản { $simple }/{ $routed }, { $fallbacks ->
    [one] { $fallbacks } lần dự phòng
   *[other] { $fallbacks } lần dự phòng
}
replay-report-col-lint = kiểm tra trang chiếu
replay-report-col-cache = đọc từ bộ nhớ đệm
replay-report-percent = { $share } %
replay-report-lint = { $total ->
    [0] kiểm tra trang chiếu: không có vấn đề
   *[other] kiểm tra trang chiếu: { $counts }
}
replay-report-lint-blocking = { $errors } chặn
replay-report-step-missing = bước không có trong lần chạy này
replay-report-final-decks = Các bộ trang chiếu cuối
replay-report-cost-unknown = { $cost } (+{ $unknown } lượt chấm chưa rõ chi phí)
replay-report-train-title = Huấn luyện
replay-report-train-best = biến thể tốt nhất { $path }
replay-report-train-curve = Điểm huấn luyện theo vòng lặp
replay-report-train-iterations = Vòng lặp
replay-report-train-col-train = { $agent } huấn luyện
replay-report-train-col-holdout = { $agent } kiểm tra
replay-report-train-col-kept = giữ lại
replay-report-train-col-reason = lý do
replay-report-train-col-rationale = giải thích
replay-report-train-diff = Biến thể tốt nhất so với biến thể ban đầu
replay-report-train-binary = Tệp nhị phân, không hiển thị
replay-report-train-unchanged = Biến thể tốt nhất là biến thể ban đầu
cli-replay-error-variant-layout = Biến thể { $path } bị từ chối: { $reason }
cli-replay-error-bad-train-config = Tùy chọn huấn luyện không hợp lệ: { $reason }
cli-replay-error-baseline-failed = Lần phát lại cơ sở không cho điểm nào: { $reason }
cli-replay-error-train-not-resumable = Không thể tiếp tục huấn luyện: { $reason ->
       [no-setup] tệp train.json cũ hơn --resume và không ghi lại thiết lập nào
       [older-format] tệp train.json do một phiên bản cũ hơn ghi, phiên bản này không đọc được điểm của nó
       [scenario-differs] kịch bản khác với lúc huấn luyện
       [train-range-differs] khoảng huấn luyện khác với khoảng đã ghi
       [holdout-range-differs] khoảng kiểm tra khác với lúc huấn luyện
       [start-variant-differs] biến thể khởi đầu khác với lúc huấn luyện
       [judge-differs] giám khảo khác với lúc huấn luyện
       [judge-samples-differ] số mẫu của giám khảo khác với lúc huấn luyện
       [final-judge-samples-differ] số mẫu của giám khảo trên bản trình bày cuối khác với lúc huấn luyện
       [rubric-differs] tiêu chí khác với lúc huấn luyện
       [pins-frozen-in-training] quá trình huấn luyện đã cố định các ghim: tiếp tục với --keep-pins
       [pins-adopted-in-training] quá trình huấn luyện đã dùng các ghim của thư viện: tiếp tục không có --keep-pins
       [train-base-differs] điểm khôi phục mà khoảng huấn luyện bắt đầu khác với điểm đã ghi
       [holdout-base-differs] điểm khôi phục mà khoảng kiểm tra bắt đầu khác với lúc huấn luyện
       [agents-differ] các tác tử khác với lúc huấn luyện
       [baseline-scores-missing] thiếu điểm cơ sở
       [scores-mismatch] điểm số không khớp với các tác tử
       [note-missing] thiếu ghi chú { $path }
      *[best-variant-changed] biến thể tốt nhất { $path } đã thay đổi kể từ khi được giữ lại
    }
cli-replay-error-unknown-cost = { $turns } lượt hoặc lệnh gọi có chi phí không rõ: thêm --allow-unknown-cost để tiếp tục huấn luyện
cli-replay-error-optimizer-wrote-outside = Bộ tối ưu đã sửa { $path } bên ngoài thư mục biến thể: đã dừng huấn luyện
cli-replay-error-optimizer-failed = Bộ tối ưu thất bại: { $message }
cli-replay-error-child-io = Không đọc được đầu ra của { $program }: { $message }
cli-replay-error-guard-too-many-files = { $root } có hơn { $limit } mục cần giám sát trong khi huấn luyện
cli-replay-error-judge-samples-too-few = Huấn luyện cần ít nhất 2 mẫu chấm bản trình bày cuối, không phải { $samples }
cli-replay-error-base-step-failed = Bước { $step } của lần chạy gốc { $path } đã thất bại: không thể tiếp tục từ đó
cli-cmd-replay-train = Huấn luyện các biến thể chỉ dẫn và gói: bộ tối ưu đề xuất, các lần phát lại và giám khảo chấm điểm
cli-arg-replay-train-base = Thư mục tác tử của một lần chạy trước mà cả hai khoảng tiếp tục từ điểm lưu của nó
cli-arg-replay-train-train = Các bước dùng để huấn luyện biến thể: 23..60, 23 hoặc 23..
cli-arg-replay-train-holdout = Các bước để riêng nhằm kiểm tra biến thể không kém đi
cli-arg-replay-train-iterations = Số vòng lặp tối đa sau cơ sở
cli-arg-replay-train-max-cost = Mức trần chi phí bằng USD: khi đạt tới thì không bắt đầu vòng lặp nào nữa
cli-arg-replay-train-out = Thư mục huấn luyện; mặc định: train/ cạnh kịch bản
cli-arg-replay-train-variant = Thư mục biến thể ban đầu (instructions/ và packs/); mặc định: chỉ dẫn có sẵn
cli-arg-replay-train-optimizer = Lệnh của bộ tối ưu, tách như một dòng shell nhưng không bao giờ chạy qua shell; mặc định: claude -p
cli-arg-replay-train-optimizer-timeout = Thời gian dành cho bộ tối ưu mỗi đề xuất, tính bằng giây
cli-arg-replay-train-final-judge-samples = Số lần gọi người chấm cho bản trình bày cuối của mỗi khoảng, lấy trung bình (ít nhất 2)
cli-arg-replay-train-allow-unknown-cost = Tiếp tục huấn luyện khi một số lệnh gọi không báo chi phí
cli-arg-replay-train-resume = Tiếp tục lần huấn luyện có sẵn trong thư mục đầu ra, dùng lại các lần chạy đã xong và đã chấm
cli-replay-train-done = Đã ghi huấn luyện vào { $dir }. Vòng lặp: { $iterations }, biến thể tốt nhất: { $best }, chi phí đã biết: { $cost } USD, lệnh gọi chưa rõ chi phí: { $unknown }
cli-replay-error-bad-optimizer-command = Lệnh trình tối ưu “{ $text }” không hợp lệ: { $message }
cli-replay-error-optimizer-not-found = Không tìm thấy chương trình trình tối ưu { $program }
