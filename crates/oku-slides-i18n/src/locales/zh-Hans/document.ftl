pdf-unreadable = PDF 无法读取
pdf-unsupported-version = 此 PDF 由更新版本的 Oku Slides 写入
pdf-corrupted = 此 PDF 中的源文件已损坏
pdf-write = 无法写入 PDF

render-compile = 无法渲染演示文稿
render-pdf = PDF 导出失败
render-no-page = 此页面不存在
render-image = 无法生成幻灯片的图像

render-setup = 渲染器无法启动
render-missing-image = 缺少图片
diagnostic-error = 错误
diagnostic-warning = 警告
diagnostic = { $level }（{ $place }）：{ $message }
diagnostic-unplaced = { $level }：{ $message }
diagnostic-hint = 提示：{ $hint }
diagnostic-unknown-color = 主题中没有颜色“{ $name }”：改用 ink-muted 绘制
diagnostic-recolor-failed = 无法为图片重新着色（{ $mode }）：按原样绘制
render-chart-failed = 无法绘制图表

registry-bad-pack-id = 包标识符无效: { $id }
registry-base-pack-broken = 内置包已损坏 ({ $file })；请重新安装应用。
registry-duplicate-pack = 演示文稿的两个包共用 { $pack }。
registry-compile = 无法编译包的组件
registry-missing = 包未声明其组件
render-timeout = 渲染耗时超过 { $seconds }秒，已中断
render-out-of-memory = 渲染所需内存超过 { $mib } MiB，已中断
render-worker-lost = 渲染进程已停止：{ $reason }
render-frame = 渲染进程发来的消息无法读取：{ $reason }
render-page-too-large = 此幻灯片过大，无法预览（超过 { $mib } MiB，通常是因为图片过大）。仍可导出为 PDF 或 PNG。
render-stale = 渲染已被替换，请重试
render-pack-disabled = “{ $pack }”包的小组件在本次会话中已停用
render-protocol = 渲染进程属于另一个版本的 Oku Slides，请重新启动应用程序
render-chart-ink = 此深色主题没有可用的颜色“{ $color }”，其图表将无法阅读
render-remote = 渲染进程无法完成该请求：{ $reason }
registry-schema-remote = 小组件注册表无效：{ $message }
probe-not-probed = 尚未检查：分配给该包小组件的时间已用完，将在下次渲染时检查。
probe-too-many-files = 包中的小组件文件超过 { $max }个：此文件未加载。
probe-too-large = 超过 { $max } KiB：未加载。

import-unreadable = 无法读取此演示文稿
import-not-a-presentation = 此文件不是 PowerPoint 演示文稿
import-protected = 此演示文稿已加密或为旧版 .ppt 格式：请先另存为 .pptx
import-too-large = 此演示文稿太大，无法导入
import-output-too-large = 导入后的演示文稿将超过导入允许的大小
import-no-profiles = 所选布局包未提供任何配置。
import-generated-registry = 为此次导入生成的布局无效。
import-generated-pack = 无法写入为此次导入生成的布局清单。
import-plan-refused = 为此次导入构建的演示文稿无效。
import-loss-list-levels = 列表级别已合并为一级
import-loss-merged-cells = 已拆分合并的单元格
import-loss-percent-stacked = 百分比堆积图已显示为堆积图
import-loss-chart-format = 未保留图表的数字格式 { $format }
import-loss-run-style = { $effect ->
    [underline] 下划线已丢失
    [strike] 删除线已丢失
    [baseline] 上标或下标已丢失
    [caps] 大写已丢失
    [font] 部分文字的字体已替换为文本框的字体
    [tracking] 部分文字的字距已替换为文本框的字距
    [weight] 常规文字段按文本框显示为粗体
    [slant] 正体文字段按文本框显示为斜体
   *[highlight] 突出显示已丢失
}
import-loss-transform = 旋转、翻转或裁剪已丢失
import-loss-color-dropped = 颜色 { $color } 在主题中没有相近的颜色：已使用主题颜色
import-loss-text-truncated = 文本已缩短以符合限制
import-loss-table-truncated = 表格已缩短以符合限制
import-loss-chart-truncated = 图表数据已缩短以符合限制
import-loss-opaque = { $reason ->
    [media] 视频或声音未导入（无替代图像）
    [ole] 嵌入对象未导入（无替代图像）
    [math] 公式未导入（无替代图像）
    [smartart] SmartArt 未导入（无替代图像）
   *[unknown] 不支持的对象未导入（无替代图像）
}
import-loss-smartart-layout = 没有绘图的 SmartArt：其文本以卡片排列，图示布局已丢失
import-loss-unsupported-image = { $format } 格式的图像未导入
import-loss-hidden-slide = 隐藏的幻灯片已作为可见幻灯片导入
import-loss-effects = 阴影、映像和三维效果已丢失
import-loss-series-dropped = 饼图只显示一个系列：保留 { $kept }个，舍弃 { $dropped }个
import-loss-repeated-decor = 已省略在 { $slides }张幻灯片上重复的页眉或页脚“{ $text }”：主题会绘制自己的页眉页脚
import-loss-no-slot = 已省略内容：所选版式中没有可放置它的位置
import-loss-moved-to-notes = 文本已移至演讲者备注：封面上没有可放置它的位置
import-loss-items-dropped = 幻灯片上的元素过多：省略了{ $dropped }个元素
import-loss-page-fitted = 源页面（{ $width } × { $height } pt）不是 16:9：内容已缩放并居中
import-loss-paragraph-style = 段落的对齐方式、行距、段间距或缩进已改为文本框的设置
import-loss-shape-style = { $effect ->
    [gradient] 渐变已显示为纯色
    [picture] 填充图片已拉伸至形状的边框
    [dash] 虚线已显示为实线
    [arrow] 未绘制线条箭头
   *[geometry] 未知形状已显示为矩形
}
import-loss-layout-dropped = 一个包中的版式过多：“{ $layout }”没有组件，其幻灯片使用空白组件，并以元素形式获得其装饰
import-loss-decor-truncated = 为适应包文件大小而截断了装饰：省略了{ $omitted }个元素
import-loss-table-style = 表格样式为近似：其自身的单元格背景、边框、列宽、行高或文字大小已丢失
import-loss-overflow = 元素“{ $element }”超出了幻灯片边缘
import-loss-empty-data = 没有数据的表格或图表：未放置任何内容
import-reference-unavailable = 无视觉评分：{ $cause ->
    [timeout] 参考渲染耗时过长
    [memory] 参考渲染占用内存过多
    [pages] 参考渲染有{ $reference }页，而演示文稿有{ $deck }页
    [missing] 未找到 LibreOffice (soffice)；请在 import.soffice 中设置其路径
    [refused] 找到了 LibreOffice，但无法在此运行；请在 import.soffice 中设置其二进制文件（…/LibreOffice.app/Contents/MacOS/soffice），而非脚本
   *[failed] 参考渲染器无法读取该演示文稿
}
import-region-suspect = 已搁置的差异，参考渲染器的已知错误：{ $limit ->
    [autofit] PowerPoint 未保存缩放比例时，它会缩小自动适应文本框的文字
    [tracking] 它把加宽字间距的文字画得更宽
    [chart] 它只能大致绘制图表
    [default_font] 它用自己的后备字体绘制仅由演示文稿默认值指定字体的文本
    [no_substitute] 它没有此字体的替代字体，改用其他字体绘制
    [smart_art_style] 它用自己的样式绘制 SmartArt 文字
   *[smart_art] 它把 SmartArt 文字画得太小
}
import-font-substituted = { $family } 已替换为度量兼容的 { $by }
import-font-missing = 找不到 { $family }：文本使用 { $by }
import-font-restricted = { $family }：其许可证禁止将部分字形嵌入演示文稿；这些样式的文本使用其其他字形
import-font-restricted-substituted = { $family } 不能嵌入演示文稿（许可证）：已替换为度量兼容的 { $by }
import-font-restricted-missing = { $family } 不能嵌入演示文稿（许可证）：文本使用 { $by }
import-font-too-large = { $family }：文件太大，无法嵌入演示文稿；文本使用 { $by }
import-font-missing-no-fallback = 找不到 { $family }，也找不到主题的正文字体：文本以引擎的默认字体显示
import-font-too-large-no-fallback = { $family }：文件太大，无法嵌入演示文稿，主题的正文字体也不可用：文本以引擎的默认字体显示
import-font-restricted-no-fallback = { $family } 不能嵌入演示文稿（许可证），主题的正文字体也不可用：文本以引擎的默认字体显示
import-warning-effect-ignored = 效果未导入：{ $detail }
import-warning-approximated = 近似呈现：{ $detail }
import-warning-unreadable-item = 已跳过无法读取的项目：{ $detail }
import-warning-unreadable-part = 无法读取的部件：{ $detail }
import-warning-missing-part = 缺少部件：{ $detail }
import-warning-unsupported-chart = 不支持的图表：{ $detail }
import-warning-unsupported-image = 不支持的图像格式：{ $detail }
import-warning-oversized-image = 图像过大，无法导入（像素数）：{ $detail }
import-warning-external-image = 文件外链接的图像，未导入：{ $detail }
import-warning-unsafe-svg = SVG 图像已清除不安全内容，或已丢弃：{ $detail }
import-warning-unknown-table-style = 未知的表格样式：{ $detail }
import-warning-unsafe-link = 链接被拒绝：{ $detail }
import-warning-nesting-too-deep = 嵌套过深，已截断：{ $detail }
import-warning-font-embedded-unreadable = 无法读取嵌入的字体：{ $detail }
import-warning-truncated = 警告过多：其余警告已省略
render-chart-too-many-values = 要绘制的值过多（{ $count }，最多{ $max }）

lint-at-slide = 幻灯片 { $number }（{ $slide }）
lint-at-element = 幻灯片 { $number }（{ $slide }）的元素 { $element }
lint-underfilled = { $at }：内容只填满正文区域的 { $fill }%；请添加内容、放大内容或改用更疏朗的版式
lint-empty-body = { $at }： { $kind ->
    [headings] 正文只有标题行，没有内容；请在其下写出内容，或删除该幻灯片
   *[empty] 标题下的正文为空；请写出标题所说明的内容，或删除该幻灯片
}
lint-overflow = { $at }：{ $side ->
    [page] 溢出到另一页；请缩短文字或拆分幻灯片
    [right] 超出右边缘 { $pt } pt；请缩短或收窄
   *[bottom] 超出下边缘 { $pt } pt；请缩短文字或拆分幻灯片
}
lint-overlap = { $at }：其文字压在 { $with } 上（占较小者的 { $pct }%）；请移动其中之一或调整大小
lint-placeholder = { $at }：{ $field } 仍是占位文字“{ $text }”；请写入实际文字
lint-title-count = { $at }：标题宣称 { $said }，但内容中没有任何一组达到这个数目（最大的一组为 { $shown }）；请让标题与幻灯片保持一致
lint-param-weights-count = { $at }：{ $param } 比例有 { $parts }份，但有 { $columns }列，因此各列等宽绘制；请选择 { $columns }份的比例，或 equal
lint-param-zero-total = { $at }：{ $param } 的数值总和为0，因此元素绘制为空；请至少给一个分段设置大于0的值
lint-param-negative-value = { $at }：{ $param } 中有小于0的值，因此元素绘制为空；请使用0或更大的值
lint-param-missing-target = { $at }：进度模式没有 { $param }，因此条形图绘制为空；请填写使条形图填满的值
lint-param-target-not-positive = { $at }：{ $param } 不大于0，因此条形图绘制为空；请设置大于0的目标
lint-param-unknown-endpoint = { $at }：{ $param } 中的一条连线从“{ $from }”指向“{ $to }”，但其中一个键不属于任何条目，因此不绘制；请使用已有条目的键
lint-param-self-link = { $at }：{ $param } 中的一条连线把“{ $key }”连向自身，因此不绘制；请连接两个不同的条目
lint-param-duplicate-link = { $at }：{ $param } 中从“{ $from }”到“{ $to }”的连线出现两次，因此只绘制一次；请删除重复项
lint-param-cycle = { $at }：{ $param } 中从“{ $from }”到“{ $to }”的连线形成闭环，因此不绘制；请让连线保持单一方向
lint-param-duplicate-key = { $at }：{ $param } 中有多个条目的键为“{ $key }”，因此只绘制第一个；请为每个条目设置不同的键
lint-param-missing-cells = { $at }：{ $param } 的某一行有 { $found }个值，而有 { $expected }列，因此缺少的单元格绘制为空；请补上缺少的值
lint-param-extra-cells = { $at }：{ $param } 的某一行有 { $found }个值，而有 { $expected }列，因此多余的值不绘制；请删除多余的值
lint-param-several-recommended = { $at }：{ $param } 中有 { $count }项标记为推荐，因此只突出第一项；请只保留一项
lint-param-span-columns = { $at }：{ $param } 跨 { $span }列，但只有 { $columns }列，因此第一个单元格按单格大小绘制；请增加列，或选择只跨一列的值
lint-unchanged-slides = { $slides }：渲染没有变化，因此用户看到的内容没有任何变化；不要报告为已完成；检查布局或组件是否读取了所设置的内容（流式槽位中的框、其模式忽略的参数）
lint-unchanged-deck = 演示文稿的外观变了，但没有任何幻灯片的渲染变化，因此用户看到的内容没有任何变化；不要报告为已完成；检查是否有幻灯片读取了所设置的内容（没有组件使用的令牌、已生效的主题）
lint-unavailable = 写入已完成，但幻灯片 lint 无法运行（{ $reason }），因此没有报告任何发现：在说演示文稿没有问题之前，请先用 deck_outline 检查。
lint-reason-stale = 演示文稿的上一次渲染未完成
lint-review-unavailable = 演示文稿审查无法运行（{ $reason }），因此不知道它有哪些警告：在说没有问题之前，请先用 deck_outline 检查演示文稿。
review-text-gone = 未经要求从演示文稿中删除：{ $tokens }。请确认这是有意为之。
review-text-gone-more = 未经要求从演示文稿中删除：{ $tokens } 等另外 { $more }项。请确认这是有意为之。
review-text-stale = “{ $old }”在 { $done } 已改为“{ $new }”，但旧措辞仍在 { $left }。如果请求涵盖，请在那里也应用该更改。
review-list-more = { $list } 等另外 { $more }项
lint-count-2 = 两个, 两大, 两项, 两种, 两步, 二大
lint-count-3 = 三个, 三大, 三项, 三种, 三步
lint-count-4 = 四个, 四大, 四项, 四种, 四步
lint-count-5 = 五个, 五大, 五项, 五种, 五步
lint-count-6 = 六个, 六大, 六项, 六种, 六步
lint-count-7 = 七个, 七大, 七项, 七种, 七步
lint-count-8 = 八个, 八大, 八项, 八种, 八步
lint-count-9 = 九个, 九大, 九项, 九种, 九步
lint-count-10 = 十个, 十大, 十项, 十种, 十步
lint-count-measures = 个月, 月, 年, 天, 日, 周, 星期, 小时, 时, 分钟, 分, 秒, 万, 亿, 千, 百, 倍, %, 元, 美元, 欧元, 人, 号, 学
lint-count-labels = 第, 步骤, 阶段, 之
lint-count-ranks = 前, 最佳, 最好
lint-param-short-trend = { $at }：{ $param } 中的趋势只有一个数字，因此不绘制迷你折线；请至少给出两个数字，或删除它
lint-param-gauge-range = { $at }：{ $param } 中的仪表最大值不大于最小值，因此只绘制其轨道；请把最大值设为大于最小值
