pdf-unreadable = Không đọc được PDF
pdf-unsupported-version = PDF này được tạo bởi phiên bản Oku Slides mới hơn
pdf-corrupted = Nguồn trong PDF này bị hỏng
pdf-write = Không thể ghi PDF

render-compile = Không thể kết xuất bản trình bày
render-pdf = Xuất PDF thất bại
render-no-page = Trang này không tồn tại
render-image = Không thể tạo hình ảnh của slide

render-setup = Không thể khởi động trình kết xuất
render-missing-image = thiếu hình ảnh
diagnostic-error = lỗi
diagnostic-warning = cảnh báo
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = gợi ý: { $hint }
diagnostic-unknown-color = chủ đề không có màu “{ $name }”: màu này được vẽ bằng ink-muted
diagnostic-recolor-failed = không thể đổi màu hình ảnh ({ $mode }): hình được vẽ nguyên trạng
render-chart-failed = không thể vẽ biểu đồ

registry-bad-pack-id = Định danh gói không hợp lệ: { $id }
registry-base-pack-broken = Gói tích hợp bị hỏng ({ $file }); hãy cài đặt lại ứng dụng.
registry-duplicate-pack = Hai gói của bản trình bày dùng chung { $pack }.
registry-compile = Không thể biên dịch các widget của gói
registry-missing = Gói không khai báo widget của nó
render-timeout = Kết xuất mất hơn { $seconds } giây và đã bị dừng
render-out-of-memory = Kết xuất cần hơn { $mib } MiB bộ nhớ và đã bị dừng
render-worker-lost = Tiến trình kết xuất đã dừng: { $reason }
render-frame = Thông điệp không đọc được từ tiến trình kết xuất: { $reason }
render-page-too-large = Trang chiếu này quá lớn để xem trước (hơn { $mib } MiB, thường do một hình ảnh rất lớn). Bạn vẫn có thể xuất nó dưới dạng PDF hoặc PNG.
render-stale = Bản kết xuất đã bị thay thế; hãy thử lại
render-pack-disabled = Các widget của gói “{ $pack }” bị tắt trong phiên này
render-protocol = Tiến trình kết xuất thuộc về một phiên bản Oku Slides khác; hãy khởi động lại ứng dụng
render-chart-ink = Giao diện tối này không có màu “{ $color }” dùng được, nên biểu đồ của nó sẽ không đọc được
render-remote = Tiến trình kết xuất không thể hoàn tất yêu cầu: { $reason }
registry-schema-remote = Sổ đăng ký widget không hợp lệ: { $message }
probe-not-probed = Chưa kiểm tra: đã hết thời gian dành cho các widget của gói. Sẽ kiểm tra ở lần hiển thị tiếp theo.
probe-too-many-files = Gói có hơn { $max } tệp widget: tệp này không được tải.
probe-too-large = Lớn hơn { $max } KiB: không được tải.

import-unreadable = Không thể đọc bản trình bày này
import-not-a-presentation = Tệp này không phải là bản trình bày PowerPoint
import-protected = Bản trình bày này đã được mã hóa hoặc ở định dạng .ppt cũ: hãy lưu thành .pptx trước
import-too-large = Bản trình bày này quá lớn để nhập
import-output-too-large = Bản trình bày thu được sẽ vượt quá kích thước cho phép khi nhập
import-no-profiles = Các gói bố cục đã chọn không đề xuất hồ sơ nào.
import-generated-registry = Các bố cục được tạo cho lần nhập này không hợp lệ.
import-generated-pack = Không ghi được tệp kê khai của các bố cục được tạo cho lần nhập này.
import-plan-refused = Bản trình bày được dựng cho lần nhập này không hợp lệ.
import-loss-list-levels = Các cấp danh sách được gộp thành một cấp
import-loss-merged-cells = Các ô đã hợp nhất được tách ra
import-loss-percent-stacked = Biểu đồ xếp chồng 100% được hiển thị dạng xếp chồng
import-loss-chart-format = Không giữ định dạng số { $format } của biểu đồ
import-loss-run-style = { $effect ->
    [underline] Mất gạch chân
    [strike] Mất gạch ngang
    [baseline] Mất chỉ số trên hoặc chỉ số dưới
    [caps] Mất chữ in hoa
    [font] Phông chữ của một đoạn được thay bằng phông của hộp
    [tracking] Khoảng cách chữ của một đoạn được thay bằng khoảng cách của hộp
    [weight] Đoạn thường hiển thị in đậm như hộp
    [slant] Đoạn đứng hiển thị in nghiêng như hộp
   *[highlight] Mất tô sáng
}
import-loss-transform = Mất xoay, lật hoặc cắt xén
import-loss-color-dropped = Màu { $color } không có màu gần giống trong chủ đề: đã dùng màu của chủ đề
import-loss-text-truncated = Văn bản đã được rút gọn để nằm trong giới hạn
import-loss-table-truncated = Bảng đã được rút gọn để nằm trong giới hạn
import-loss-chart-truncated = Dữ liệu biểu đồ đã được rút gọn để nằm trong giới hạn
import-loss-opaque = { $reason ->
    [media] Không nhập video hoặc âm thanh (không có ảnh thay thế)
    [ole] Không nhập đối tượng nhúng (không có ảnh thay thế)
    [math] Không nhập phương trình (không có ảnh thay thế)
    [smartart] Không nhập SmartArt (không có ảnh thay thế)
   *[unknown] Không nhập đối tượng không được hỗ trợ (không có ảnh thay thế)
}
import-loss-smartart-layout = SmartArt không có bản vẽ: văn bản được xếp thành thẻ, bố cục sơ đồ bị mất
import-loss-unsupported-image = Không nhập ảnh định dạng { $format }
import-loss-hidden-slide = Trang chiếu ẩn được nhập dưới dạng hiển thị
import-loss-effects = Mất bóng đổ, phản chiếu và hiệu ứng 3D
import-loss-series-dropped = Biểu đồ tròn chỉ hiển thị một chuỗi: giữ { $kept }, bỏ { $dropped }
import-loss-repeated-decor = Đã bỏ đầu trang hoặc chân trang “{ $text }” lặp lại trên { $slides } trang chiếu: chủ đề tự vẽ của nó
import-loss-no-slot = Đã bỏ nội dung: bố cục đã chọn không có chỗ cho nó
import-loss-moved-to-notes = Đã chuyển văn bản vào ghi chú của người thuyết trình: trang bìa không có chỗ cho nó
import-loss-items-dropped = Trang chiếu có quá nhiều phần tử: bỏ qua { $dropped } phần tử
import-loss-page-fitted = Trang nguồn { $width } × { $height } pt không phải 16:9: nội dung đã được co giãn và căn giữa
import-loss-paragraph-style = Căn lề, giãn dòng, khoảng cách đoạn hoặc thụt lề của đoạn văn được đưa về theo hộp
import-loss-shape-style = { $effect ->
    [gradient] Dải màu được hiển thị thành màu đơn
    [picture] Ảnh tô được kéo giãn theo khung của hình
    [dash] Nét đứt được hiển thị liền
    [arrow] Không vẽ đầu mũi tên của đường
   *[geometry] Hình không xác định được hiển thị thành hình chữ nhật
}
import-loss-layout-dropped = Quá nhiều bố cục cho một gói: “{ $layout }” không có widget; các trang chiếu của nó dùng widget trống và nhận phần trang trí dưới dạng phần tử
import-loss-decor-truncated = Phần trang trí bị cắt để vừa kích thước tệp gói: bỏ qua { $omitted } phần tử
import-loss-table-style = Kiểu bảng được ước lượng: nền ô, đường viền, độ rộng cột, chiều cao hàng hoặc cỡ chữ riêng của bảng bị mất
import-loss-overflow = Phần tử “{ $element }” vượt quá mép trang chiếu
import-loss-empty-data = Bảng hoặc biểu đồ không có dữ liệu: không đặt gì
import-reference-unavailable = Không có điểm hình ảnh: { $cause ->
    [timeout] bản kết xuất tham chiếu mất quá nhiều thời gian
    [memory] bản kết xuất tham chiếu dùng quá nhiều bộ nhớ
    [pages] bản kết xuất tham chiếu có { $reference } trang so với { $deck } trong bản trình bày
    [missing] không tìm thấy LibreOffice (soffice); hãy đặt đường dẫn trong import.soffice
    [refused] đã tìm thấy LibreOffice nhưng không chạy được ở đây; hãy đặt tệp nhị phân của nó trong import.soffice (…/LibreOffice.app/Contents/MacOS/soffice), không phải một script
   *[failed] trình kết xuất tham chiếu không đọc được bản trình bày
}
import-region-suspect = Chênh lệch được để riêng, một lỗi đã biết của trình kết xuất tham chiếu: { $limit ->
    [autofit] nó thu nhỏ văn bản được co vừa khung khi PowerPoint không lưu tỉ lệ nào
    [tracking] nó vẽ văn bản giãn cách ký tự rộng hơn
    [chart] nó chỉ vẽ biểu đồ một cách gần đúng
    [default_font] nó vẽ bằng phông dự phòng của nó văn bản chỉ có mặc định của bản trình bày đặt phông
    [no_substitute] nó không có phông thay thế cho phông này nên vẽ bằng phông khác
    [smart_art_style] nó vẽ chữ SmartArt theo kiểu riêng của nó
   *[smart_art] nó vẽ chữ SmartArt quá nhỏ
}
import-font-substituted = Đã thay { $family } bằng { $by }, có số đo tương thích
import-font-missing = Không tìm thấy { $family }: văn bản dùng phông chữ { $by }
import-font-restricted = { $family }: giấy phép cấm nhúng một số kiểu của phông vào bản trình bày; văn bản ở các kiểu đó dùng các kiểu còn lại
import-font-restricted-substituted = Không thể nhúng { $family } vào bản trình bày (giấy phép): đã thay bằng { $by }, có số đo tương thích
import-font-restricted-missing = Không thể nhúng { $family } vào bản trình bày (giấy phép): văn bản dùng phông chữ { $by }
import-font-too-large = { $family }: tệp quá lớn để nhúng vào bộ trình chiếu; văn bản dùng phông chữ { $by }
import-font-missing-no-fallback = Không tìm thấy { $family } cũng như phông chữ nội dung của chủ đề: văn bản hiển thị bằng phông chữ mặc định của bộ máy
import-font-too-large-no-fallback = { $family }: tệp quá lớn để nhúng vào bộ trình chiếu, và phông chữ nội dung của chủ đề cũng không có: văn bản hiển thị bằng phông chữ mặc định của bộ máy
import-font-restricted-no-fallback = Không thể nhúng { $family } vào bản trình bày (giấy phép), và phông chữ nội dung của chủ đề cũng không có: văn bản hiển thị bằng phông chữ mặc định của bộ máy
import-warning-effect-ignored = Không nhập hiệu ứng: { $detail }
import-warning-approximated = Hiển thị gần đúng: { $detail }
import-warning-unreadable-item = Đã bỏ qua mục không đọc được: { $detail }
import-warning-unreadable-part = Phần không đọc được: { $detail }
import-warning-missing-part = Thiếu phần: { $detail }
import-warning-unsupported-chart = Biểu đồ không được hỗ trợ: { $detail }
import-warning-unsupported-image = Định dạng ảnh không được hỗ trợ: { $detail }
import-warning-oversized-image = Ảnh quá lớn để nhập (số điểm ảnh): { $detail }
import-warning-external-image = Ảnh được liên kết bên ngoài tệp, không được nhập: { $detail }
import-warning-unsafe-svg = Ảnh SVG đã được loại bỏ nội dung không an toàn, hoặc bị bỏ qua: { $detail }
import-warning-unknown-table-style = Kiểu bảng không xác định: { $detail }
import-warning-unsafe-link = Liên kết bị từ chối: { $detail }
import-warning-nesting-too-deep = Lồng nhau quá sâu, đã cắt: { $detail }
import-warning-font-embedded-unreadable = Không đọc được phông chữ nhúng: { $detail }
import-warning-truncated = Quá nhiều cảnh báo: các cảnh báo tiếp theo bị bỏ qua
render-chart-too-many-values = quá nhiều giá trị để vẽ ({ $count }, tối đa { $max })

lint-at-slide = trang chiếu { $number } ({ $slide })
lint-at-element = trang chiếu { $number } ({ $slide }), phần tử { $element }
lint-underfilled = { $at }: nội dung chỉ lấp { $fill }% vùng thân; thêm nội dung, phóng to hoặc dùng bố cục thoáng hơn
lint-empty-body = { $at }: { $kind ->
    [headings] phần thân chỉ có các dòng tiêu đề, chưa có nội dung; hãy viết nội dung bên dưới, hoặc xóa slide
   *[empty] phần thân dưới tiêu đề trống; hãy viết nội dung mà tiêu đề nêu, hoặc xóa slide
}
lint-overflow = { $at }: { $side ->
    [page] tràn sang trang khác; rút ngắn văn bản hoặc tách trang chiếu
    [right] vượt mép phải { $pt } pt; rút ngắn hoặc thu hẹp
   *[bottom] vượt mép dưới { $pt } pt; rút ngắn văn bản hoặc tách trang chiếu
}
lint-overlap = { $at }: văn bản bị vẽ chồng lên { $with } ({ $pct }% của phần nhỏ hơn); di chuyển hoặc đổi kích thước một trong hai
lint-placeholder = { $at }: { $field } vẫn chứa văn bản giữ chỗ “{ $text }”; hãy viết văn bản thật
lint-title-count = { $at }: tiêu đề nêu { $said }, nhưng không nhóm nào trong nội dung có số lượng đó (nhóm lớn nhất có { $shown }); hãy làm cho tiêu đề và slide khớp nhau
lint-param-weights-count = { $at }: tỉ lệ { $param } có { $parts } phần cho { $columns } cột, nên các cột được vẽ bằng nhau; hãy chọn tỉ lệ { $columns } phần, hoặc equal
lint-param-zero-total = { $at }: các giá trị của { $param } cộng lại bằng không nên phần tử được vẽ trống; hãy cho ít nhất một phần giá trị lớn hơn không
lint-param-negative-value = { $at }: một giá trị của { $param } nhỏ hơn không nên phần tử được vẽ trống; hãy dùng không hoặc lớn hơn
lint-param-missing-target = { $at }: chế độ tiến độ không có { $param } nên thanh được vẽ trống; hãy nhập giá trị lấp đầy thanh
lint-param-target-not-positive = { $at }: { $param } không lớn hơn không nên thanh được vẽ trống; hãy đặt mục tiêu lớn hơn không
lint-param-unknown-endpoint = { $at }: một liên kết của { $param } đi từ “{ $from }” đến “{ $to }”, nhưng một trong hai khóa không thuộc mục nào nên liên kết không được vẽ; hãy dùng khóa của một mục có sẵn
lint-param-self-link = { $at }: một liên kết của { $param } nối “{ $key }” với chính nó nên không được vẽ; hãy nối hai mục khác nhau
lint-param-duplicate-link = { $at }: liên kết của { $param } từ “{ $from }” đến “{ $to }” được ghi hai lần nên chỉ được vẽ một lần; hãy xóa bản sao
lint-param-cycle = { $at }: liên kết của { $param } từ “{ $from }” đến “{ $to }” khép một vòng nên không được vẽ; hãy cho các liên kết đi theo một chiều
lint-param-duplicate-key = { $at }: nhiều mục của { $param } có cùng khóa “{ $key }” nên chỉ mục đầu tiên được vẽ; hãy cho mỗi mục một khóa riêng
lint-param-missing-cells = { $at }: một hàng của { $param } có { $found } giá trị cho { $expected } cột, nên các ô thiếu được vẽ trống; hãy thêm các giá trị còn thiếu
lint-param-extra-cells = { $at }: một hàng của { $param } có { $found } giá trị cho { $expected } cột, nên các giá trị thừa không được vẽ; hãy xóa chúng
lint-param-several-recommended = { $at }: { $count } mục của { $param } được đánh dấu là đề xuất, nên chỉ mục đầu tiên được làm nổi bật; chỉ giữ lại một mục
lint-param-span-columns = { $at }: { $param } trải trên { $span } cột nhưng chỉ có { $columns } cột, nên ô đầu tiên được vẽ ở kích thước đơn; hãy thêm cột, hoặc chọn một giá trị chỉ trải trên một cột
lint-unchanged-slides = { $slides }: bản hiển thị không đổi, nên không có gì người dùng thấy thay đổi; đừng báo là đã xong; kiểm tra bố cục hoặc widget có đọc giá trị đã đặt không (một khung trong ô dạng luồng, một tham số mà chế độ của nó bỏ qua)
lint-unchanged-deck = giao diện bản trình bày đã đổi nhưng bản hiển thị của không trang nào đổi, nên không có gì người dùng thấy thay đổi; đừng báo là đã xong; kiểm tra một trang có đọc giá trị đã đặt không (một token không widget nào dùng, một chủ đề đã áp dụng sẵn)
lint-unavailable = Việc ghi đã xong, nhưng lint slide không chạy được ({ $reason }), nên không có phát hiện nào được báo: hãy kiểm tra bài thuyết trình bằng deck_outline trước khi nói là sạch.
lint-reason-stale = lần kết xuất cuối của bài thuyết trình chưa hoàn tất
lint-review-unavailable = Việc rà soát bài thuyết trình không chạy được ({ $reason }), nên chưa biết gì về các cảnh báo: hãy kiểm tra bài thuyết trình bằng deck_outline trước khi nói là sạch.
review-text-gone = Đã xóa khỏi bài trình bày mà không được yêu cầu: { $tokens }. Hãy kiểm tra xem có chủ ý không.
review-text-gone-more = Đã xóa khỏi bài trình bày mà không được yêu cầu: { $tokens } và { $more } mục nữa. Hãy kiểm tra xem có chủ ý không.
review-text-stale = “{ $old }” đã đổi thành “{ $new }” ở { $done }, nhưng cách diễn đạt cũ vẫn còn ở { $left }. Áp dụng thay đổi ở đó nếu yêu cầu bao gồm.
review-list-more = { $list } và { $more } mục nữa
lint-count-2 = hai
lint-count-3 = ba
lint-count-4 = bốn
# Left empty on purpose: "năm" also means "year", so it would raise false counts.
lint-count-5 = { "" }
lint-count-6 = sáu
lint-count-7 = bảy
lint-count-8 = tám
lint-count-9 = chín
lint-count-10 = mười
lint-count-measures = năm, tháng, tuần, ngày, giờ, phút, giây, triệu, tỷ, nghìn, ngàn, lần, phần trăm, kg, km, gb, tb, mb, usd, eur, đồng, vnd, đô
lint-count-labels = bước, giai đoạn, phần, chương, trang, slide, mục, cấp, vòng, phiên bản, ngày, tuần, năm, quý, số, trên, mô-đun, bài, phụ lục, hình, bảng, điểm
lint-count-ranks = top, tốt nhất, hàng đầu
lint-param-short-trend = { $at }: xu hướng trong { $param } chỉ có một số nên không vẽ biểu đồ mini; hãy cho ít nhất hai số hoặc xóa nó
lint-param-gauge-range = { $at }: đồng hồ đo trong { $param } có mức tối đa không lớn hơn mức tối thiểu nên chỉ vẽ rãnh của nó; hãy đặt mức tối đa lớn hơn mức tối thiểu
