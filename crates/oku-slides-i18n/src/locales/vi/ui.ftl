# Giao diện ứng dụng (React). Được ui/src/i18n.ts tải qua yêu cầu « messages ».
ui-loading = Đang tải…

## Tài liệu

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · gói bố cục
   *[other] { $name } · gói widget
}
ui-title-rename = Đổi tên bản trình bày
ui-title-field = Tiêu đề bản trình bày
ui-status-unsaved = có thay đổi chưa lưu
ui-status-saved = đã lưu
ui-status-never-saved = chưa lưu
ui-caption-pack = { $kind ->
    [layouts] { $count ->
       *[other] { $count } bố cục
    }
   *[other] { $count ->
       *[other] { $count } widget
    }
} · { $status }
ui-caption-slides = { $count ->
   *[other] { $count } trang chiếu
} · { $status }
ui-warnings-count = { $count ->
   *[other] { $count } cảnh báo
}
ui-warnings-more = { $count ->
   *[other] { $count } cảnh báo khác
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = Bản trình bày: { $text }
ui-confirm-quit-pack = Thoát mà không lưu gói đã sửa?
ui-confirm-quit-theme = Thoát mà không lưu chủ đề đã sửa?
ui-confirm-quit-read-only-theme = Không thể lưu { $theme } ở đây. Đóng thẻ này và mất các thay đổi của nó?
ui-confirm-update-opener = Cập nhật “{ $deck }” lên phiên bản này của gói “{ $pack }”?
ui-confirm-update-opener-copy = Chuyển “{ $deck }” sang bản sao “{ $pack }”?
ui-confirm-update-opener-theme = Cập nhật “{ $deck }” lên phiên bản này của chủ đề “{ $pack }”?
ui-close-writes-pending = Thẻ này vẫn đang lưu: hãy đóng lại sau giây lát.
ui-confirm-close-writes-pending = Thẻ này vẫn đang lưu. Vẫn đóng và mất những gì chưa được lưu?
ui-confirm-close-writes-pending-linked = Thẻ này vẫn đang lưu, và các thẻ gói này sẽ đóng cùng nó mà chưa được lưu: { $tabs }. Vẫn đóng chúng và mất những gì chưa được lưu?
ui-confirm-close-tab-writes-pending = Thẻ “{ $tab }” vẫn đang lưu. Vẫn đóng và mất những gì chưa được lưu?
ui-confirm-quit-read-only-pack = Không thể lưu { $pack } ở đây. Đóng thẻ này và mất các thay đổi của nó? Để giữ lại, hãy nhờ tác nhân AI lưu nó thành một gói mới.
ui-confirm-discard-ok = Đóng mà không lưu
ui-confirm-update-ok = Cập nhật
ui-confirm-update-later = Để sau

## Thông báo

ui-toast-copied = Đã lưu bản sao
ui-toast-field-gone = Trường bạn đang sửa không còn nữa: nội dung đã nhập bị mất.
ui-toast-edit-replaced = Văn bản này đã thay đổi trong lúc bạn sửa: phiên bản của bạn đã thay thế nó. Hoàn tác sẽ khôi phục phiên bản kia.

## Thanh công cụ

ui-toolbar-undo = Hoàn tác
ui-toolbar-undo-label = Hoàn tác: { $label }
ui-toolbar-redo = Làm lại
ui-toolbar-redo-label = Làm lại: { $label }
ui-divider-pile = Độ rộng chồng trang chiếu
ui-divider-notes = Độ rộng luồng của tác nhân AI
ui-toolbar-theme = Chủ đề
ui-toolbar-finish = Xong
ui-pack-deck-only = Chỉ được lưu trong bài trình bày này
ui-toolbar-open = Mở
ui-menu = Menu
ui-menu-new-widget-pack = Gói widget mới
ui-menu-new-layout-pack = Gói bố cục mới
ui-menu-new-theme = Giao diện mới
ui-toolbar-add-label = Thêm vào trang chiếu
ui-side-packs = Gói của bản trình bày
ui-side-packs-update = Gói của bản trình bày — có bản cập nhật
ui-side-panel = Bảng bên
ui-side-fold = Thu gọn bảng bên
ui-side-unfold = Mở rộng bảng bên
ui-toolbar-history = Hiện lịch sử
ui-toolbar-thumbs-show = Hiện hình thu nhỏ
ui-toolbar-thumbs-hide = Ẩn hình thu nhỏ
ui-toolbar-remove-slide = Xóa trang chiếu
ui-toolbar-remove-hint = Trang chiếu { $n } · hoàn tác bằng ⌘Z

## Nhãn hoàn tác

ui-undo-add-widget = Thêm “{ $name }”
ui-undo-new-slide = Trang chiếu mới: { $name }
ui-undo-move-slide = Di chuyển trang chiếu
ui-undo-remove-slide = Xóa trang chiếu
ui-undo-remove = Xóa
ui-undo-paste = Dán
ui-undo-place-on-grid = Đặt lên lưới
ui-undo-move-on-grid = Di chuyển trên lưới
ui-undo-resize-on-grid = Đổi kích thước trên lưới
ui-undo-change-anchor = Đổi điểm neo
ui-undo-move = Di chuyển
ui-undo-resize = Đổi kích thước
ui-undo-edit-slide = Sửa trang chiếu
ui-undo-rename-pack = Đổi tên gói
ui-undo-rename-deck = Đổi tên bản trình bày

## Danh sách trang chiếu

ui-pile-slides = Trang chiếu
ui-pile-layouts = Bố cục
ui-pile-add-slide = Trang chiếu mới
ui-pile-drag-hint = Kéo để di chuyển · ⌥↑ ⌥↓
ui-slide-alt = Trang chiếu { $n }

## Vùng làm việc

ui-stage-rendering = Đang kết xuất…
ui-stage-elements = Các phần tử của trang chiếu
ui-stage-fields = Các trường của trang chiếu
ui-stage-edit-text = Sửa văn bản
ui-stage-hint-plain = Enter hoặc Tab để sang mục tiếp · Esc để hủy
ui-stage-hint-rich = Tab để sang mục tiếp · ⌘ Enter để xác nhận · “- ” cho gạch đầu dòng · “# ” cho tiêu đề · ⌘B đậm, ⌘I nghiêng, ⌘K liên kết
ui-field = { $kind ->
    [title] Tiêu đề
    [subtitle] Phụ đề
    [kicker] Dòng dẫn
    [text] Văn bản
    [body] Nội dung
    [author] Tác giả
    [date] Ngày
    [organization] Tổ chức
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] Văn bản
    [card] Thẻ
    [image] Hình ảnh
    [shape] Hình
    [chart] Biểu đồ
    [table] Bảng
    [stack] Ngăn xếp
   *[other] { $kind }
}
ui-grid-cell = cột { $cols } · hàng { $rows }
ui-ghost-zone = Vùng

## Ghi chú trang chiếu

ui-notes = Công cụ trang chiếu
ui-stepper-less = { $label }: bớt một
ui-stepper-more = { $label }: thêm một
ui-list-item = mục
ui-list-add = Thêm { $item }
ui-list-remove = Xóa { $item }
ui-list-move = Di chuyển { $item }
ui-list-full = Danh sách đã đầy ({ $max })
ui-list-data-header = Dữ liệu của danh sách
ui-list-data-shared = Được chia sẻ bởi { $count } chế độ xem
ui-list-data-bind = Dữ liệu
ui-list-data-read-only = Từ một truy vấn: chỉ đọc
ui-list-cell-refused = Giá trị này không phù hợp với trường này nên trang chiếu không hiển thị gì ở đây. Hãy sửa giá trị để khắc phục.
ui-list-cell-refused-query = Giá trị này không phù hợp với trường này nên trang chiếu không hiển thị gì ở đây. Truy vấn quyết định giá trị này.
ui-list-cell-refused-unread = Giá trị này không phù hợp với trường này và quá dài để hiển thị ở đây.
ui-list-cell-refused-empty = (giá trị bị từ chối)
ui-list-cell-refused-asset = Tệp này không phù hợp với trường này nên trang chiếu không hiển thị gì ở đây.
ui-list-cells-refused-more = { $count ->
   *[other] Còn { $count } ô khác không phù hợp
}
ui-undo-list-move = Di chuyển { $item }
ui-agent-color-other = Màu khác
ui-agent-thread = Tác nhân AI
ui-agent-new-conversation = Cuộc trò chuyện mới
ui-agent-undo-turn = Hoàn tác lượt này
ui-agent-detach = Mở tác nhân trong cửa sổ riêng
ui-agent-attach = Đưa tác nhân trở lại cửa sổ chính
ui-agent-window-empty = Không có tác nhân cho thẻ này
ui-agent-kept-in-draft = Không có chỗ để ghi: văn bản được giữ trong bản nháp
ui-agent-panel-missing = Tác nhân AI chưa sẵn sàng: văn bản được giữ trong bản nháp
ui-agent-md-table = Bảng cuộn được
ui-draft = Bản nháp
ui-draft-send = Gửi cho tác nhân AI
ui-draft-send-title = Gửi cho tác nhân AI (⌘↩)
ui-draft-discard = Bỏ
ui-pasted-image = { $type } { $size }
ui-draft-attachments = Tệp đính kèm
ui-draft-remove-image = Xóa ảnh này
ui-attachment-remove = Xóa { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } trống.
ui-attach-too-large = { $name } vượt quá giới hạn { NUMBER($mb) } MB.
ui-attach-too-many-images = Bản nháp đã có số ảnh tối đa ({ $max }).
ui-attach-too-many-documents = Bản nháp đã có số tài liệu tối đa ({ $max }).
ui-attach-not-ready = Tệp đính kèm chưa sẵn sàng: hãy thử lại sau giây lát.
ui-attach-too-many-files = Quá nhiều tệp cùng lúc: giới hạn là { $max }.
ui-image-drop-insecure = Trang này không thể đặt ảnh: hãy mở trong ứng dụng hoặc từ một địa chỉ cục bộ.
ui-image-drop-too-large = Các hình ảnh này cộng lại vượt quá giới hạn { NUMBER($mb) } MB.
ui-image-drop-no-room = Trang chiếu này không còn chỗ cho ảnh.
ui-image-drop-not-image = Chỉ có thể thả ảnh PNG, JPEG, GIF và WebP lên trang chiếu.
ui-image-drop-shrunk = Đã thu nhỏ { $count } ảnh để vừa giới hạn kích thước.
ui-image-drop-animated = { $name } là ảnh động và vượt quá giới hạn { NUMBER($mb) } MB: thu nhỏ sẽ chỉ giữ lại khung hình đầu tiên.
ui-image-drop-unreadable = Không thể đọc { $name } dưới dạng hình ảnh.
ui-attach-files = Đính kèm tệp
ui-draft-send-needs-text = Hãy nói cần làm gì với ảnh này
ui-agent-state-idle = Tác nhân AI
ui-agent-state-starting = Tác nhân AI đang khởi động…
ui-agent-state-working = Tác nhân AI đang làm việc…
ui-agent-dock = Đang thực hiện
ui-agent-jump = ↓ Lượt hiện tại
ui-agent-tool-input = Đối số
ui-agent-tool-output = Kết quả
ui-agent-sheet = Câu hỏi của tác nhân AI
ui-agent-sheet-keys = 1–4 chọn · Enter xác nhận · E chỉnh sửa · Esc hủy
ui-agent-variants = Biến thể
ui-agent-drawer-keys = Nhấp hoặc 1–4 · Esc đóng
ui-agent-confirm = Xác nhận của tác nhân AI

## Đọc chính tả

ui-dictation = Đọc chính tả
ui-dictation-start = Đọc chính tả
ui-dictation-start-title = Đọc chính tả (⌘D)
ui-dictation-type = Viết cho tác nhân AI
ui-dictation-type-title = Viết cho tác nhân AI (⌘K)
ui-dictation-agent-stop = Dừng tác nhân AI (⌘⇧D hoặc Esc)
ui-dictation-agent-working = Tác nhân AI đang làm việc…
ui-dictation-agent-working-hint = ⌘⇧D hoặc Esc để dừng
ui-dictation-finish = Kết thúc đọc chính tả
ui-dictation-finish-title = Kết thúc (⌘D)
ui-dictation-finish-send-title = Kết thúc và gửi (⌘D)
ui-dictation-cancel = Hủy
ui-dictation-preparing = Đang chuẩn bị đọc chính tả…
ui-dictation-heard-nothing = Không nghe thấy gì: hãy nói gần micrô hơn một chút
ui-dictation-to-cursor = tại con trỏ
ui-dictation-to-draft = vào bản nháp
ui-dictation-downloading = Đang tải xuống mô hình { $name }
ui-dictation-download-progress = { $percent }% · { $received } / { $total } · chỉ một lần
ui-dictation-listening = Đang nghe · { $time }
ui-dictation-transcribing = Đang chuyển câu cuối thành văn bản…
ui-dictation-stop-in = Dừng sau { $duration }
ui-dictation-speak = Hãy nói, văn bản sẽ xuất hiện ở đây…
ui-dictation-auto-stop = dừng sau { $duration } im lặng
ui-dictation-to-download = { $size } cần tải xuống
ui-dictation-settings = Cài đặt
ui-dictation-language-auto = Tự động nhận diện
ui-dictation-model-unavailable = Ngôn ngữ không được hỗ trợ
ui-dictation-api-key-missing = Chưa đặt { $var }
ui-hands-free-on = Đang nghe rảnh tay
ui-hands-free-pause = Tạm dừng hoặc tiếp tục nghe rảnh tay (⌘D)
ui-hands-free-paused = Đã tạm dừng nghe rảnh tay
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } giây
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## Bộ chọn mẫu

ui-picker-new-slide = Trang chiếu mới
ui-picker-set-mine = { $name } · của tôi
ui-picker-set-received = { $name } · đã nhận
ui-picker-keys = ← → để duyệt · Enter để thêm · Esc để đóng
ui-picker-close = Đóng
ui-picker-list = Bố cục
ui-widget-picker-filter = Lọc theo tên, nhãn hoặc mô tả
ui-widget-picker-empty = Không có widget nào khớp với “{ $query }”.
ui-widget-picker-list = Widget
ui-widget-picker-keys = Phím mũi tên để duyệt · Enter để thêm · Esc để đóng

## Biểu đồ

ui-chart-panel = Biểu đồ
ui-chart-kinds = Loại biểu đồ
ui-chart-kind = { $kind ->
    [line] Đường
    [pie] Tròn
    [scatter] Phân tán
    [radar] Radar
    [waterfall] Thác nước
   *[bar] Cột
}
ui-chart-no-data = Biểu đồ này không có bảng dữ liệu.
ui-chart-options = Tùy chọn biểu đồ
ui-chart-stack = Xếp chồng
ui-chart-waterfall-hint = Đánh dấu Tổng để có cột tổng.
ui-chart-waterfall-hint-colors = Chọn màu của cột ở cuối hàng của nó.
ui-chart-colors = Màu của chuỗi
ui-chart-color-of = Màu của { $name }
ui-chart-color-auto = Tự động
ui-chart-color-pick = Màu { $n }
ui-chart-row-color-header = Màu cột
ui-chart-row-color-of = Màu của cột ở hàng { $row }
ui-chart-column-name = Tên cột { $col }
ui-chart-remove-column = Xóa cột
ui-chart-cell = Hàng { $row }, cột { $col }
ui-chart-remove-row = Xóa hàng
ui-chart-add-row = Hàng
ui-chart-add-column = Cột
ui-chart-series = Chuỗi { $n }

## Bảng

ui-table-panel = Bảng
ui-table-options = Tùy chọn bảng
ui-table-header-row = Hàng tiêu đề
ui-table-header-column = Cột đầu tiên làm tiêu đề
ui-table-striped = Hàng xen kẽ
ui-table-alignment = Căn lề cột
ui-table-align-of = Căn lề của { $name }
ui-table-align = { $align ->
    [start] Đầu
    [center] Giữa
    [end] Cuối
   *[auto] Tự động
}
ui-table-column = Cột { $n }
ui-table-no-data = Bảng này không có dữ liệu.
ui-show-as = Hiển thị dưới dạng
ui-show-as-table = Hiển thị dưới dạng bảng
ui-show-as-chart = Hiển thị dưới dạng biểu đồ

## Tệp

ui-file-open-prompt = Đường dẫn tệp cần mở (.oku-slides.pdf, .json hoặc .pptx)
ui-file-filter-presentations = Bài trình bày
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = Lưu thành (đường dẫn đầy đủ)

## Thẻ

ui-tabs = Bản trình bày đang mở
ui-tab-new = Thẻ mới
ui-tab-close = Đóng thẻ
ui-tab-unsaved = Thay đổi chưa lưu
ui-tab-kind-pack = { $title }, gói{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, chủ đề{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = Chủ đề
ui-preview-theme = Chủ đề xem trước
ui-preview-label = Xem trước:
ui-preview-span = Ô xem trước
ui-preview-span-full = Toàn chiều rộng
ui-preview-span-half = Một nửa
ui-preview-span-third = Một phần ba
ui-tab-move-new-window = Chuyển sang cửa sổ mới
ui-tab-move-to = Chuyển sang cửa sổ { $n }
ui-tab-close-others = Đóng các thẻ khác
ui-close-cancel = Hủy
ui-disk-replaced-question = { $file } đã bị thay trên ổ đĩa bằng một bản trình bày khác.
ui-disk-replaced-overwrite = Ghi đè
ui-disk-replaced-save-as = Lưu thành…
ui-same-deck-question = { $file } là một phiên bản của bản trình bày đang mở trong thẻ “{ $title }”.
ui-same-deck-merge = Hợp nhất vào thẻ đó
ui-same-deck-apart = Mở riêng
ui-history = Lịch sử
ui-history-version = Phiên bản lúc { $date }
ui-history-restore = Khôi phục
ui-history-close = Đóng lịch sử
ui-history-anonymous = Ẩn danh
ui-history-slider = Các phiên bản của bản trình bày
ui-history-removed-since = đã xóa từ đó
ui-history-changed-since = đã thay đổi từ đó
ui-history-added-since = số trang chiếu thêm từ đó: { $count }
ui-help = Trợ giúp
ui-help-caption = Trang { $index } / { $count } · chỉ đọc
ui-slide-previous = Trang trước
ui-slide-next = Trang sau
ui-present = Bản trình bày
ui-present-slide = Trang chiếu { $index } / { $count }
ui-present-screen = Trình chiếu toàn màn hình
ui-help-close = Đóng trợ giúp
ui-help-search = Tìm trong trợ giúp
ui-help-search-placeholder = Tìm…
ui-help-search-empty = Không có kết quả
ui-help-search-count = { $count } kết quả
ui-widgets-common = Dùng chung
ui-widgets-new = Widget mới
ui-widgets-name = Tên widget (chữ thường, chữ số và dấu gạch nối)
ui-layouts-name = Tên bố cục (chữ thường, chữ số và dấu gạch nối)
ui-widgets-name-taken = Tên này đã được dùng
ui-widgets-name-letter = Tên phải bắt đầu bằng một chữ cái
ui-widgets-empty = Gói này chưa có widget nào.
ui-layouts-new = Bố cục mới
ui-layouts-empty = Gói này chưa có bố cục nào.
ui-confirm-delete-ok = Xóa
ui-widgets-preview = Xem trước widget
ui-widgets-no-preview = Không có bản xem trước
ui-widgets-field-bound = Liên kết với bản trình bày: chỉ đọc ở đây
ui-widgets-source = Mã nguồn
ui-widgets-settings-tab = Cài đặt
ui-widgets-unsaved = Chưa lưu
ui-widgets-in-error = Widget có lỗi
ui-widgets-none-in-error = Không widget nào có lỗi
ui-widgets-open = Mở widget { $name }
ui-widgets-delete-named = Xóa { $name }
ui-widgets-confirm-delete = Xóa widget “{ $name }”?
ui-layouts-confirm-delete = Xóa bố cục “{ $name }”?
ui-pile-menu = Thao tác cho { $name }
ui-pile-menu-rename = Đổi tên
ui-pile-menu-delete = Xóa
ui-pile-menu-duplicate = Nhân đôi
ui-pack-pile-hint = Kéo để di chuyển · ⌥↑ ⌥↓ · Nhấp đúp hoặc nhấn F2 để đổi tên
ui-theme-name = Tên chủ đề
ui-theme-unsaved = Thay đổi chủ đề chưa lưu
ui-widgets-removed-by-agent = Tác nhân AI đã xóa widget { $name }.
ui-layouts-removed-by-agent = Tác nhân AI đã xóa bố cục { $name }.

## Nhập

ui-import-title = Nhập bài trình bày PowerPoint
ui-import-mode = Chế độ nhập
ui-import-hifi = Bản sao trung thực
ui-import-hifi-note = Giữ giao diện của bản gốc, với chủ đề và bố cục được tạo cho bài trình bày này.
ui-import-retrofit = Dùng bố cục của tôi
ui-import-retrofit-note = Dựng lại các trang chiếu bằng các gói bố cục và một chủ đề trong thư viện.
ui-import-layout-packs = Gói bố cục
ui-import-theme-default = Chủ đề mặc định
ui-import-no-packs = Thư viện không có gói bố cục nào.
ui-import-tune = Tinh chỉnh với tác nhân AI
ui-import-tune-note = Tác nhân AI so sánh từng trang chiếu với bản gốc và sửa các chỗ lệch.
ui-import-tune-note-retrofit = Tác nhân AI so sánh từng trang chiếu với bản gốc và thiết kế widget cho các hình mà bố cục của bạn không thể hiện được.
ui-import-tune-unavailable = Không có tác nhân AI nào dùng được: { $reason }
ui-import-submit = Nhập
ui-import-busy = Đang nhập…
ui-import-dismiss-waiting = Bỏ qua các tệp đang chờ ({ $count })
ui-update-available = Oku Slides { $version } đã có sẵn.
ui-update-install = Cài đặt và khởi động lại
ui-update-see-release = Xem bản phát hành
ui-update-later = Để sau
ui-update-notice-close = Đóng
ui-update-installing = Đang tải bản cập nhật… { $percent }%
ui-update-downloading = Đang tải bản cập nhật…
ui-update-up-to-date = Oku Slides đã là bản mới nhất.
ui-update-check = Kiểm tra bản cập nhật…
ui-about = Giới thiệu Oku Slides
ui-about-version = Phiên bản { $version }
ui-about-changelog = Có gì mới
ui-about-breaking = không tương thích
ui-about-close = Đóng

ui-shortcut-theme = chủ đề, giao diện, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = Hướng dẫn cho tác nhân AI
ui-guides-edit = Cách chỉnh sửa
ui-guides-use = Cách sử dụng
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = Tích hợp
ui-guides-origin-local = Của bạn
ui-guides-origin-received = Nhận được
ui-guides-approve = Phê duyệt hướng dẫn này
ui-guides-awaiting = Không gửi cho tác nhân AI cho đến khi bạn phê duyệt.
ui-guides-awaiting-mixed = Để phê duyệt, hãy hoàn tác các chỉnh sửa của bạn trên các hướng dẫn này, hoặc viết lại hay xóa trống hướng dẫn vẫn đang chờ.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = Bản trình bày này kèm gói hoặc chủ đề
ui-received-intro = Hãy kiểm tra nội dung của từng mục. Không có gì vào thư viện của bạn và không hướng dẫn nào đến tác nhân AI cho đến khi bạn xác nhận.
ui-received-offline = Gói và chủ đề không thể đọc tệp của bạn hay truy cập mạng.
ui-received-add = Thêm vào thư viện của tôi
ui-received-approve = Phê duyệt hướng dẫn
ui-received-dismiss = OK
ui-received-later = Để sau
ui-received-install = Sẽ được thêm vào thư viện của bạn
ui-received-kind-widgets = Widget
ui-received-kind-layouts = Bố cục
ui-received-kind-theme = Chủ đề
ui-received-relation-new-pack = Gói mới
ui-received-relation-new-version = Phiên bản mới
ui-received-relation-held = Đã có trong thư viện của bạn
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = Không gian tên: { $namespace }
ui-received-items = Nội dung: { $names }
ui-received-more = { $names } và { $count } mục khác
ui-received-requires = Yêu cầu: { $names }
ui-received-tokens = Token: { $names }
ui-received-fonts = Phông chữ: { $names }
ui-received-profiles = { $count } hồ sơ bố cục
ui-received-code = Mã Typst: { NUMBER($kb) } KB
ui-trace-gone = Phần tử này không còn tồn tại
ui-inspector = Trình kiểm tra
ui-inspector-data = Dữ liệu
ui-inspector-no-theme = Không có chủ đề
ui-inspector-offer = Do tác nhân đề xuất
ui-data-pane = Dữ liệu
ui-data-pane-close = Đóng dữ liệu
ui-data-pane-resize = Đổi kích thước dữ liệu
ui-data-pane-maximize = Phóng to dữ liệu
ui-data-pane-restore = Thu nhỏ dữ liệu
ui-data-shared-by = Được chia sẻ bởi { $count } chế độ xem
ui-data-tab = Dữ liệu
ui-data-add = Thêm dữ liệu
ui-data-rename = Đổi tên
ui-data-remove = Xóa
ui-data-column-type = Kiểu cột
ui-data-type-text = Văn bản
ui-data-type-number = Số
ui-data-type-integer = Số nguyên
ui-data-type-bool = Có/không
ui-data-type-date = Ngày
ui-data-views = { $count } chế độ xem
ui-data-unused = Chưa dùng
ui-data-size = Cột: { $columns } · Hàng: { $rows }
ui-data-page = Hàng { $first }–{ $last } trên { $total }
ui-data-previous = Các hàng trước
ui-data-next = Các hàng sau
ui-data-open = Mở dữ liệu
ui-data-add-query = Thêm truy vấn
ui-data-kind-manual = Nhập tay
ui-data-kind-query = Truy vấn
ui-data-state-pending = Đang tính…
ui-data-state-ready = Sẵn sàng
ui-data-state-failed = Thất bại
ui-data-query-sql = Truy vấn SQL
ui-data-query-apply = Áp dụng
ui-data-query-inputs = Đọc:
ui-data-query-edit = Sửa truy vấn
ui-data-tags-title = Thẻ
ui-data-tags-add = Gắn thẻ phiên bản này
ui-data-tags-name = Tên thẻ
ui-data-tags-remove = Xóa thẻ “{ $name }”
ui-data-tags-previous = PREVIOUS đọc thẻ này
ui-data-tags-unreadable = Không có lịch sử ở đây
ui-themes = Chủ đề
ui-offer-open = Mở: { $title }
ui-offer-settings = Cài đặt được đề xuất: { $title }
ui-knowledge-awaiting = Bản trình bày này chứa { $count } tệp tri thức bạn chưa phê duyệt: tác nhân AI không thể đọc chúng.
ui-knowledge-review = Xem xét…
ui-knowledge-over-limit = Cơ sở tri thức đã vượt quá giới hạn ({ $limits }). Chỉ xóa tệp mới đưa nó trở lại dưới giới hạn: hãy yêu cầu tác nhân AI xóa bớt.
ui-knowledge-limit-too-many-files = quá nhiều tệp
ui-knowledge-limit-file-too-large = một tệp quá lớn
ui-knowledge-limit-total-too-large = tổng dung lượng quá lớn
ui-knowledge-dialog-title = Tri thức đã nhận
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = Hiện
ui-knowledge-hide = Ẩn
ui-knowledge-hidden-chars = { $count } ký tự ẩn được hiển thị dưới dạng ⟨U+…⟩.
ui-knowledge-approve = Phê duyệt
ui-knowledge-too-large = Tệp này quá lớn để phê duyệt: hãy xóa nó.
ui-knowledge-more = Còn { $count } tệp khác không được liệt kê.
ui-knowledge-close = Đóng
ui-knowledge-link-broken = Tệp này không có trong cơ sở tri thức.
ui-knowledge-tree-label = Tệp tri thức
ui-knowledge-empty = Bản trình bày này chưa có tri thức.
ui-knowledge-awaiting-badge = Đang chờ phê duyệt
ui-knowledge-file-gone = { $path } đã bị xóa khỏi cơ sở tri thức.
ui-knowledge-trace-gone = Tệp này không còn trong cơ sở tri thức
ui-knowledge-truncated = Phần còn lại của tệp này ({ NUMBER($kb) } KB) không được hiển thị.
ui-knowledge-in-history = Cơ sở tri thức không khả dụng khi đang xem lịch sử.
ui-knowledge-header-invalid = Không đọc được frontmatter của tệp này: văn bản gốc được hiển thị.
ui-markdown-failed = Không thể hiển thị văn bản này.
ui-markdown-link-blocked = Không thể mở liên kết này từ đây.
ui-knowledge-close-file = Đóng tệp
ui-knowledge-open-files = Tệp đang mở
ui-knowledge-header-type = Loại
ui-knowledge-header-status = Trạng thái
ui-knowledge-header-tags = Thẻ
ui-knowledge-header-generated = Được tạo
ui-knowledge-header-verified = Đã xác minh
ui-knowledge-header-stale = Đã lỗi thời
ui-knowledge-header-sources = Nguồn
ui-knowledge-tab-title = { $name } — Tri thức
ui-data-canvas-tab-title = { $name } — Dữ liệu
ui-knowledge-open = Cơ sở tri thức
ui-knowledge-open-failed = Không thể hiển thị cơ sở tri thức.
ui-tab-open-data-canvas = Bảng dữ liệu
ui-data-canvas-in-history = Bản trình bày đang hiện lịch sử: bảng dữ liệu sẽ trở lại khi đóng lịch sử.
ui-data-canvas-graph-failed = Không thể đọc đồ thị dữ liệu.
ui-data-canvas-reveal-failed = Không thể hiển thị trang chiếu.
ui-data-canvas-previous = phiên bản trước
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = Đồ thị dữ liệu
ui-data-canvas-aria-node = Nhấn Enter hoặc Space để chọn một nút.
ui-data-canvas-aria-edge = Nhấn Enter hoặc Space để chọn một liên kết.
ui-data-canvas-controls = Điều khiển khung vẽ
ui-data-canvas-zoom-in = Phóng to
ui-data-canvas-zoom-out = Thu nhỏ
ui-data-canvas-fit = Vừa khung nhìn
ui-data-canvas-minimap = Bản đồ tổng quan
ui-data-canvas-derive = Dữ liệu dẫn xuất mới
ui-data-canvas-derive-more = Cũng đã chọn: { $count }
ui-data-canvas-expand = Luôn hiện lưới
ui-data-canvas-columns = Cột
ui-data-picker-title = Dữ liệu nào?
ui-data-picker-keys = ↑ ↓ để duyệt · Enter để chọn · Esc để hủy
ui-data-picker-list = Dữ liệu của bản trình bày
ui-data-picker-new = Dữ liệu mới
ui-data-picker-failed = Không đọc được dữ liệu của bản trình bày.
ui-data-picker-old-chart = Gói Base của bản trình bày này cũ hơn dữ liệu: hãy cập nhật nó trong Gói của bản trình bày để chọn dữ liệu cho biểu đồ này.
