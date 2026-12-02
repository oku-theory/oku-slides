# 应用界面（React）。由 ui/src/i18n.ts 通过 “messages” 请求加载。
ui-loading = 正在加载…

## 文档

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · 版式包
   *[other] { $name } · 小组件包
}
ui-title-rename = 重命名演示文稿
ui-title-field = 演示文稿标题
ui-status-unsaved = 有未保存的更改
ui-status-saved = 已保存
ui-status-never-saved = 尚未保存
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] { $count }个版式
       *[other] { $count }个版式
    }
   *[other] { $count ->
        [one] { $count }个小组件
       *[other] { $count }个小组件
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] { $count }张幻灯片
   *[other] { $count }张幻灯片
} · { $status }
ui-warnings-count = { $count ->
   *[other] { $count }条警告
}
ui-warnings-more = { $count ->
   *[other] 另外{ $count }条警告
}
ui-warnings-entry = { $slide }：{ $text }
ui-warnings-entry-deck = 演示文稿：{ $text }
ui-confirm-quit-pack = 不保存已修改的包就退出吗？
ui-confirm-quit-theme = 不保存已修改的主题就退出吗？
ui-confirm-quit-read-only-theme = 无法在此保存 { $theme }。要关闭此标签页并丢失其更改吗？
ui-confirm-update-opener = 要将“{ $deck }”更新到包“{ $pack }”的此版本吗？
ui-confirm-update-opener-copy = 要将“{ $deck }”切换到副本“{ $pack }”吗？
ui-confirm-update-opener-theme = 要将“{ $deck }”更新到主题“{ $pack }”的此版本吗？
ui-close-writes-pending = 此标签页仍在保存：请稍后再次关闭。
ui-confirm-close-writes-pending = 此标签页仍在保存。仍要关闭并丢失尚未保存的内容吗？
ui-confirm-close-writes-pending-linked = 此标签页仍在保存，以下包标签页将随之关闭且不会保存：{ $tabs }。仍要关闭并丢失尚未保存的内容吗？
ui-confirm-close-tab-writes-pending = “{ $tab }”仍在保存。仍要关闭并丢失尚未保存的内容吗？
ui-confirm-quit-read-only-pack = 无法在此保存 { $pack }。要关闭此标签页并丢失其更改吗？若要保留，请让智能体将其另存为新包。
ui-confirm-discard-ok = 不保存并关闭
ui-confirm-update-ok = 更新
ui-confirm-update-later = 以后再说

## 提示消息

ui-toast-copied = 副本已保存
ui-toast-field-gone = 正在编辑的字段已不存在：输入的内容已丢失。
ui-toast-edit-replaced = 此文本在你编辑期间被更改：你的版本已替换它。撤销可恢复另一个版本。

## 工具栏

ui-toolbar-undo = 撤销
ui-toolbar-undo-label = 撤销：{ $label }
ui-toolbar-redo = 重做
ui-toolbar-redo-label = 重做：{ $label }
ui-divider-pile = 幻灯片堆宽度
ui-divider-notes = 智能体对话宽度
ui-toolbar-theme = 主题
ui-toolbar-finish = 完成
ui-pack-deck-only = 仅保存在此演示文稿中
ui-toolbar-open = 打开
ui-menu = 菜单
ui-menu-new-widget-pack = 新建小组件包
ui-menu-new-layout-pack = 新建版式包
ui-menu-new-theme = 新建主题
ui-toolbar-add-label = 添加到幻灯片
ui-side-packs = 演示文稿的包
ui-side-packs-update = 演示文稿的包（有可用更新）
ui-side-panel = 侧边栏
ui-side-fold = 收起侧边栏
ui-side-unfold = 展开侧边栏
ui-toolbar-history = 显示历史记录
ui-toolbar-thumbs-show = 显示缩略图
ui-toolbar-thumbs-hide = 隐藏缩略图
ui-toolbar-remove-slide = 删除幻灯片
ui-toolbar-remove-hint = 幻灯片 { $n } · 按 ⌘Z 撤销

## 撤销标签

ui-undo-add-widget = 添加“{ $name }”
ui-undo-new-slide = 新幻灯片：{ $name }
ui-undo-move-slide = 移动幻灯片
ui-undo-remove-slide = 删除幻灯片
ui-undo-remove = 删除
ui-undo-paste = 粘贴
ui-undo-place-on-grid = 放到网格上
ui-undo-move-on-grid = 在网格上移动
ui-undo-resize-on-grid = 在网格上调整大小
ui-undo-change-anchor = 更改锚定
ui-undo-move = 移动
ui-undo-resize = 调整大小
ui-undo-edit-slide = 编辑幻灯片
ui-undo-rename-pack = 重命名包
ui-undo-rename-deck = 重命名演示文稿

## 幻灯片列表

ui-pile-slides = 幻灯片
ui-pile-layouts = 版式
ui-pile-add-slide = 新幻灯片
ui-pile-drag-hint = 拖动以移动 · ⌥↑ ⌥↓
ui-slide-alt = 幻灯片 { $n }

## 舞台

ui-stage-rendering = 正在渲染…
ui-stage-elements = 幻灯片元素
ui-stage-fields = 幻灯片字段
ui-stage-edit-text = 编辑文本
ui-stage-hint-plain = Enter 或 Tab 转到下一个 · Esc 取消
ui-stage-hint-rich = Tab 转到下一个 · ⌘ Enter 确认 · “- ” 表示项目符号 · “# ” 表示标题 · ⌘B 粗体，⌘I 斜体，⌘K 链接
ui-field = { $kind ->
    [title] 标题
    [subtitle] 副标题
    [kicker] 眉题
    [text] 文本
    [body] 正文
    [author] 作者
    [date] 日期
    [organization] 组织
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] 文本
    [card] 卡片
    [image] 图片
    [shape] 形状
    [chart] 图表
    [table] 表格
    [stack] 堆叠
   *[other] { $kind }
}
ui-grid-cell = 列 { $cols } · 行 { $rows }
ui-ghost-zone = 区域

## 幻灯片备注

ui-notes = 幻灯片工具
ui-stepper-less = { $label }：减少一个
ui-stepper-more = { $label }：增加一个
ui-list-item = 项目
ui-list-add = 添加{ $item }
ui-list-remove = 删除{ $item }
ui-list-move = 移动{ $item }
ui-list-full = 列表已满（{ $max }）
ui-list-data-header = 列表数据
ui-list-data-shared = 由 { $count }个视图共享
ui-list-data-bind = 数据
ui-list-data-read-only = 来自查询：只读
ui-list-cell-refused = 此值不符合该字段，因此幻灯片在此处不显示任何内容。请编辑以修正。
ui-list-cell-refused-query = 此值不符合该字段，因此幻灯片在此处不显示任何内容。该值由查询决定。
ui-list-cell-refused-unread = 此值不符合该字段，且过长，无法在此显示。
ui-list-cell-refused-empty = （被拒绝的值）
ui-list-cell-refused-asset = 此文件不符合该字段，因此幻灯片在此处不显示任何内容。
ui-list-cells-refused-more = { $count ->
   *[other] 另有{ $count }个单元格不符合
}
ui-undo-list-move = 移动{ $item }
ui-agent-color-other = 其他颜色
ui-agent-thread = 智能体
ui-agent-new-conversation = 新对话
ui-agent-undo-turn = 撤销本轮
ui-agent-detach = 在单独的窗口中打开智能体
ui-agent-attach = 将智能体放回主窗口
ui-agent-window-empty = 此标签页没有智能体
ui-agent-kept-in-draft = 没有可写入的位置：文本已保留在草稿中
ui-agent-panel-missing = 智能体尚未就绪：文本已保留在草稿中
ui-agent-md-table = 可滚动表格
ui-draft = 草稿
ui-draft-send = 发送给智能体
ui-draft-send-title = 发送给智能体 (⌘↩)
ui-draft-discard = 丢弃
ui-pasted-image = { $type } { $size }
ui-draft-attachments = 附件
ui-draft-remove-image = 移除此图片
ui-attachment-remove = 移除 { $name }
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } 是空文件。
ui-attach-too-large = { $name } 超过了 { NUMBER($mb) }MB 的上限。
ui-attach-too-many-images = 草稿中的图片已达上限（{ $max }）。
ui-attach-too-many-documents = 草稿中的文档已达上限（{ $max }）。
ui-attach-not-ready = 附件尚未就绪：请稍后再试。
ui-attach-too-many-files = 一次添加的文件太多：上限为{ $max }个。
ui-image-drop-insecure = 此页面无法放置图片：请在应用中或通过本地地址打开。
ui-image-drop-too-large = 这些图片合计超过了 { NUMBER($mb) }MB 的上限。
ui-image-drop-no-room = 此幻灯片没有放置图片的空间。
ui-image-drop-not-image = 只能将 PNG、JPEG、GIF 和 WebP 图片拖放到幻灯片上。
ui-image-drop-shrunk = 已缩小{ $count }张图片以符合大小上限。
ui-image-drop-animated = { $name } 是动图，超过了 { NUMBER($mb) }MB 的上限：缩小后只会保留第一帧。
ui-image-drop-unreadable = 无法将 { $name } 读取为图片。
ui-attach-files = 附加文件
ui-draft-send-needs-text = 请说明要如何处理它
ui-agent-state-idle = 智能体
ui-agent-state-starting = 智能体正在启动…
ui-agent-state-working = 智能体正在工作…
ui-agent-dock = 进行中
ui-agent-jump = ↓ 本轮
ui-agent-tool-input = 参数
ui-agent-tool-output = 结果
ui-agent-sheet = 智能体的问题
ui-agent-sheet-keys = 1–4 选择 · Enter 确认 · E 修改 · Esc 取消
ui-agent-variants = 变体
ui-agent-drawer-keys = 点击或 1–4 · Esc 关闭
ui-agent-confirm = 智能体的确认

## 听写

ui-dictation = 听写
ui-dictation-start = 听写
ui-dictation-start-title = 听写（⌘D）
ui-dictation-type = 给智能体写消息
ui-dictation-type-title = 给智能体写消息（⌘K）
ui-dictation-agent-stop = 停止智能体（⌘⇧D 或 Esc）
ui-dictation-agent-working = 智能体正在工作…
ui-dictation-agent-working-hint = ⌘⇧D 或 Esc 可停止
ui-dictation-finish = 结束听写
ui-dictation-finish-title = 结束（⌘D）
ui-dictation-finish-send-title = 结束并发送（⌘D）
ui-dictation-cancel = 取消
ui-dictation-preparing = 正在准备听写…
ui-dictation-heard-nothing = 没有听到声音：请靠近麦克风一些再说
ui-dictation-to-cursor = 插入到光标处
ui-dictation-to-draft = 到草稿
ui-dictation-downloading = 正在下载 { $name } 模型
ui-dictation-download-progress = { $percent }% · { $received } / { $total } · 仅需一次
ui-dictation-listening = 正在聆听 · { $time }
ui-dictation-transcribing = 正在转写最后一句…
ui-dictation-stop-in = { $duration } 后停止
ui-dictation-speak = 请说话，文字将显示在这里…
ui-dictation-auto-stop = 静音 { $duration } 后停止
ui-dictation-to-download = 需下载 { $size }
ui-dictation-settings = 设置
ui-dictation-language-auto = 自动检测
ui-dictation-model-unavailable = 不支持该语言
ui-dictation-api-key-missing = 未设置 { $var }
ui-hands-free-on = 正在免提聆听
ui-hands-free-pause = 暂停或继续免提聆听（⌘D）
ui-hands-free-paused = 免提聆听已暂停
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } 秒
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## 模板选择器

ui-picker-new-slide = 新幻灯片
ui-picker-set-mine = { $name } · 我的
ui-picker-set-received = { $name } · 收到的
ui-picker-keys = ← → 浏览 · Enter 添加 · Esc 关闭
ui-picker-close = 关闭
ui-picker-list = 版式
ui-widget-picker-filter = 按名称、标签或描述筛选
ui-widget-picker-empty = 没有与“{ $query }”匹配的小组件。
ui-widget-picker-list = 小组件
ui-widget-picker-keys = 方向键浏览 · Enter 添加 · Esc 关闭

## 图表

ui-chart-panel = 图表
ui-chart-kinds = 图表类型
ui-chart-kind = { $kind ->
    [line] 折线图
    [pie] 饼图
    [scatter] 散点图
    [radar] 雷达图
    [waterfall] 瀑布图
   *[bar] 柱形图
}
ui-chart-no-data = 此图表没有数据表。
ui-chart-options = 图表选项
ui-chart-stack = 堆叠
ui-chart-waterfall-hint = 勾选「合计」即为合计柱。
ui-chart-waterfall-hint-colors = 在行末选择柱子的颜色。
ui-chart-colors = 系列颜色
ui-chart-color-of = { $name } 的颜色
ui-chart-color-auto = 自动
ui-chart-color-pick = 颜色 { $n }
ui-chart-row-color-header = 柱子颜色
ui-chart-row-color-of = 第{ $row }行柱子的颜色
ui-chart-column-name = 第 { $col } 列的名称
ui-chart-remove-column = 删除列
ui-chart-cell = 第 { $row } 行，第 { $col } 列
ui-chart-remove-row = 删除行
ui-chart-add-row = 行
ui-chart-add-column = 列
ui-chart-series = 系列 { $n }

## 表格

ui-table-panel = 表格
ui-table-options = 表格选项
ui-table-header-row = 标题行
ui-table-header-column = 首列作标题
ui-table-striped = 斑马纹行
ui-table-alignment = 列对齐
ui-table-align-of = { $name }的对齐方式
ui-table-align = { $align ->
    [start] 起始
    [center] 居中
    [end] 末尾
   *[auto] 自动
}
ui-table-column = 列 { $n }
ui-table-no-data = 此表格没有数据。
ui-show-as = 显示为
ui-show-as-table = 显示为表格
ui-show-as-chart = 显示为图表

## 文件

ui-file-open-prompt = 要打开的文件路径（.oku-slides.pdf、.json 或 .pptx）
ui-file-filter-presentations = 演示文稿
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = 另存为（完整路径）

## 标签页

ui-tabs = 已打开的演示文稿
ui-tab-new = 新建标签页
ui-tab-close = 关闭标签页
ui-tab-unsaved = 未保存的更改
ui-tab-kind-pack = { $title }, 包{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, 主题{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = 主题
ui-preview-theme = 预览主题
ui-preview-label = 预览：
ui-preview-span = 预览位置
ui-preview-span-full = 整宽
ui-preview-span-half = 一半
ui-preview-span-third = 三分之一
ui-tab-move-new-window = 移到新窗口
ui-tab-move-to = 移到窗口 { $n }
ui-tab-close-others = 关闭其他标签页
ui-close-cancel = 取消
ui-disk-replaced-question = 磁盘上的 { $file } 已被另一个演示文稿替换。
ui-disk-replaced-overwrite = 覆盖
ui-disk-replaced-save-as = 另存为…
ui-same-deck-question = { $file } 是标签页“{ $title }”中已打开演示文稿的一个版本。
ui-same-deck-merge = 合并到该标签页
ui-same-deck-apart = 单独打开
ui-history = 历史记录
ui-history-version = { $date } 的版本
ui-history-restore = 恢复
ui-history-close = 关闭历史记录
ui-history-anonymous = 匿名
ui-history-slider = 演示文稿的版本
ui-history-removed-since = 此后已删除
ui-history-changed-since = 此后已修改
ui-history-added-since = 此后新增的幻灯片：{ $count }
ui-help = 帮助
ui-help-caption = 第{ $index }张，共 { $count }张 · 只读
ui-slide-previous = 上一张幻灯片
ui-slide-next = 下一张幻灯片
ui-present = 演示
ui-present-slide = 第{ $index }张，共 { $count }张
ui-present-screen = 全屏演示
ui-help-close = 关闭帮助
ui-help-search = 搜索帮助
ui-help-search-placeholder = 搜索…
ui-help-search-empty = 无结果
ui-help-search-count = { $count }个结果
ui-widgets-common = 共用
ui-widgets-new = 新建小组件
ui-widgets-name = 小组件名称（小写字母、数字和连字符）
ui-layouts-name = 版式名称（小写字母、数字和连字符）
ui-widgets-name-taken = 此名称已被使用
ui-widgets-name-letter = 名称必须以字母开头
ui-widgets-empty = 此包还没有小组件。
ui-layouts-new = 新建版式
ui-layouts-empty = 此包还没有版式。
ui-confirm-delete-ok = 删除
ui-widgets-preview = 小组件预览
ui-widgets-no-preview = 无预览
ui-widgets-field-bound = 已关联到演示文稿：此处只读
ui-widgets-source = 源代码
ui-widgets-settings-tab = 设置
ui-widgets-unsaved = 未保存
ui-widgets-in-error = 有错误的小组件
ui-widgets-none-in-error = 没有小组件有错误
ui-widgets-open = 打开小组件 { $name }
ui-widgets-delete-named = 删除 { $name }
ui-widgets-confirm-delete = 删除小组件“{ $name }”?
ui-layouts-confirm-delete = 删除版式“{ $name }”?
ui-pile-menu = { $name } 的操作
ui-pile-menu-rename = 重命名
ui-pile-menu-delete = 删除
ui-pile-menu-duplicate = 复制
ui-pack-pile-hint = 拖动以移动 · ⌥↑ ⌥↓ · 双击或按 F2 重命名
ui-theme-name = 主题名称
ui-theme-unsaved = 主题更改未保存
ui-widgets-removed-by-agent = 智能体删除了小组件 { $name }。
ui-layouts-removed-by-agent = 智能体删除了版式 { $name }。

## 导入

ui-import-title = 导入 PowerPoint 演示文稿
ui-import-mode = 导入方式
ui-import-hifi = 忠实副本
ui-import-hifi-note = 保留原稿的外观，使用为此演示文稿生成的主题和版式。
ui-import-retrofit = 使用我的版式
ui-import-retrofit-note = 用库中的版式包和主题重建幻灯片。
ui-import-layout-packs = 版式包
ui-import-theme-default = 默认主题
ui-import-no-packs = 库中没有版式包。
ui-import-tune = 由智能体微调
ui-import-tune-note = 智能体将每张幻灯片与原稿比较并修正差异。
ui-import-tune-note-retrofit = 智能体将每张幻灯片与原稿比较，并为版式无法呈现的形状设计小组件。
ui-import-tune-unavailable = 没有可用的智能体：{ $reason }
ui-import-submit = 导入
ui-import-busy = 正在导入…
ui-import-dismiss-waiting = 跳过等待中的文件（{ $count }）
ui-update-available = Oku Slides { $version } 现已推出。
ui-update-install = 安装并重新启动
ui-update-see-release = 查看发行版
ui-update-later = 稍后
ui-update-notice-close = 关闭
ui-update-installing = 正在下载更新… { $percent }%
ui-update-downloading = 正在下载更新…
ui-update-up-to-date = Oku Slides 已是最新版本。
ui-update-check = 检查更新…
ui-about = 关于 Oku Slides
ui-about-version = 版本 { $version }
ui-about-changelog = 新功能
ui-about-breaking = 不兼容
ui-about-close = 关闭

ui-shortcut-theme = 主题, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = 智能体指南
ui-guides-edit = 如何编辑
ui-guides-use = 如何使用
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = 内置
ui-guides-origin-local = 自有
ui-guides-origin-received = 已接收
ui-guides-approve = 批准此指南
ui-guides-awaiting = 在你批准之前不会发送给智能体。
ui-guides-awaiting-mixed = 要批准，请撤销你对这些指南的修改，或重写或清空仍在等待的指南。
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = 此演示文稿附带包或主题
ui-received-intro = 请查看每一项的内容。在你确认之前，任何内容都不会进入你的库，也没有指南会交给智能体。
ui-received-offline = 包和主题无法读取你的文件或访问网络。
ui-received-add = 添加到我的库
ui-received-approve = 批准指南
ui-received-dismiss = 好
ui-received-later = 稍后
ui-received-install = 将添加到你的库
ui-received-kind-widgets = 小组件
ui-received-kind-layouts = 版式
ui-received-kind-theme = 主题
ui-received-relation-new-pack = 新包
ui-received-relation-new-version = 新版本
ui-received-relation-held = 已在你的库中
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = 命名空间：{ $namespace }
ui-received-items = 内容：{ $names }
ui-received-more = { $names } 等另外{ $count }项
ui-received-requires = 需要：{ $names }
ui-received-tokens = 令牌：{ $names }
ui-received-fonts = 字体：{ $names }
ui-received-profiles = 版式配置{ $count }个
ui-received-code = Typst 代码：{ NUMBER($kb) } KB
ui-trace-gone = 此元素已不存在
ui-inspector = 检查器
ui-inspector-data = 数据
ui-inspector-no-theme = 无主题
ui-inspector-offer = 由智能体提供
ui-data-pane = 数据
ui-data-pane-close = 关闭数据
ui-data-pane-resize = 调整数据大小
ui-data-pane-maximize = 放大数据
ui-data-pane-restore = 缩小数据
ui-data-shared-by = 由 { $count }个视图共享
ui-data-tab = 数据
ui-data-add = 添加数据
ui-data-rename = 重命名
ui-data-remove = 删除
ui-data-column-type = 列类型
ui-data-type-text = 文本
ui-data-type-number = 数字
ui-data-type-integer = 整数
ui-data-type-bool = 是/否
ui-data-type-date = 日期
ui-data-views = { $count }个视图
ui-data-unused = 未使用
ui-data-size = 列：{ $columns } · 行：{ $rows }
ui-data-page = 第 { $first }–{ $last }行，共 { $total }行
ui-data-previous = 上一页
ui-data-next = 下一页
ui-data-open = 打开数据
ui-data-add-query = 添加查询
ui-data-kind-manual = 手动输入
ui-data-kind-query = 查询
ui-data-state-pending = 正在计算…
ui-data-state-ready = 就绪
ui-data-state-failed = 失败
ui-data-query-sql = SQL 查询
ui-data-query-apply = 应用
ui-data-query-inputs = 读取：
ui-data-query-edit = 编辑查询
ui-data-tags-title = 标签
ui-data-tags-add = 为此版本添加标签
ui-data-tags-name = 标签名称
ui-data-tags-remove = 删除标签“{ $name }”
ui-data-tags-previous = PREVIOUS 读取此标签
ui-data-tags-unreadable = 此处缺少历史记录
ui-themes = 主题
ui-offer-open = 打开：{ $title }
ui-offer-settings = 建议的设置：{ $title }
ui-knowledge-awaiting = 此演示文稿包含{ $count }个您尚未批准的知识文件：智能体无法读取它们。
ui-knowledge-review = 审阅…
ui-knowledge-over-limit = 知识库已超出其限制（{ $limits }）。只有删除文件才能使其回到限制以内：请让智能体删除一些文件。
ui-knowledge-limit-too-many-files = 文件过多
ui-knowledge-limit-file-too-large = 有文件过大
ui-knowledge-limit-total-too-large = 总大小过大
ui-knowledge-dialog-title = 收到的知识
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = 显示
ui-knowledge-hide = 隐藏
ui-knowledge-hidden-chars = { $count }个隐藏字符以 ⟨U+…⟩ 形式显示。
ui-knowledge-approve = 批准
ui-knowledge-too-large = 此文件太大，无法批准：请删除它。
ui-knowledge-more = 还有{ $count }个文件未列出。
ui-knowledge-close = 关闭
ui-knowledge-link-broken = 此文件不在知识库中。
ui-knowledge-tree-label = 知识文件
ui-knowledge-empty = 此演示文稿还没有知识。
ui-knowledge-awaiting-badge = 等待批准
ui-knowledge-file-gone = { $path } 已从知识库中移除。
ui-knowledge-trace-gone = 此文件已不在知识库中
ui-knowledge-truncated = 此文件的其余部分（{ NUMBER($kb) } KB）未显示。
ui-knowledge-in-history = 浏览历史记录时无法使用知识库。
ui-knowledge-header-invalid = 无法读取此文件的前置元数据：显示其原始文本。
ui-markdown-failed = 无法显示此文本。
ui-markdown-link-blocked = 无法从此处打开此链接。
ui-knowledge-close-file = 关闭文件
ui-knowledge-open-files = 打开的文件
ui-knowledge-header-type = 类型
ui-knowledge-header-status = 状态
ui-knowledge-header-tags = 标签
ui-knowledge-header-generated = 生成
ui-knowledge-header-verified = 已验证
ui-knowledge-header-stale = 已过时
ui-knowledge-header-sources = 来源
ui-knowledge-tab-title = { $name } — 知识
ui-data-canvas-tab-title = { $name } — 数据
ui-knowledge-open = 知识库
ui-knowledge-open-failed = 无法显示知识库。
ui-tab-open-data-canvas = 数据画布
ui-data-canvas-in-history = 演示文稿正在显示历史记录：关闭历史记录后数据画布会回来。
ui-data-canvas-graph-failed = 无法读取数据图。
ui-data-canvas-reveal-failed = 无法显示该幻灯片。
ui-data-canvas-previous = 上一版本
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = 数据图
ui-data-canvas-aria-node = 按 Enter 或空格键选择节点。
ui-data-canvas-aria-edge = 按 Enter 或空格键选择连线。
ui-data-canvas-controls = 画布控件
ui-data-canvas-zoom-in = 放大
ui-data-canvas-zoom-out = 缩小
ui-data-canvas-fit = 适应视图
ui-data-canvas-minimap = 概览图
ui-data-canvas-derive = 新的派生数据
ui-data-canvas-derive-more = 另外选中：{ $count }
ui-data-canvas-expand = 始终显示表格
ui-data-canvas-columns = 列
ui-data-picker-title = 哪份数据？
ui-data-picker-keys = ↑ ↓ 浏览 · Enter 选择 · Esc 取消
ui-data-picker-list = 演示文稿的数据
ui-data-picker-new = 新数据
ui-data-picker-failed = 无法读取演示文稿的数据。
ui-data-picker-old-chart = 此演示文稿的 Base 包早于数据功能：请在“演示文稿的包”中更新它，以选择此图表的数据。
