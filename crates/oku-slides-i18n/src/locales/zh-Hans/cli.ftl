cli-reading = 正在读取 { $path }
cli-invalid-deck = 演示文稿无效：{ $path }
cli-deck-valid = 演示文稿有效：{ $slides }张幻灯片
cli-deck-issue = 问题 { $code }：{ $issue }
cli-rendered = { $pages }页 → { $out }（编译 { $compile }，SVG { $svg }）
cli-asset-added = 资源 { $path } → { $id }
cli-saved = { $path }：{ $pages }页，PDF { $pdf } KB，源文件 { $sources } KB
cli-opened = { $path }：{ $slides }张幻灯片，{ $assets }个资源，{ $fonts }个字体
cli-extracted = 已提取到 { $dir }
cli-knowledge-extracted = 知识库：在 { $dir } 中写入 { $files }个文件、{ $images }张图片
cli-stripped = { $path }：不含源文件的副本
cli-pdf-modified = 此 PDF 在 Oku Slides 之后被其他工具修改过
cli-tag-bases-unsaved = { $path }：已保存，但不含已标记版本 { $tags } 的数据：在此文件中按这些标签读取将失败
cli-iterations = --iterations 必须大于 0
cli-no-block = 演示文稿中没有可编辑的区块
cli-blob-missing = 未找到源文件数据块
cli-roundtrip-mismatch = 重新读取的演示文稿与保存的不一致
cli-bench-world = 构建环境（字体）          { $time }
cli-bench-first = 首次编译                  { $time }  ({ $pages }页)
cli-bench-same = 无改动重新编译            { $time }
cli-bench-edited-text = 已编辑文本 { $n }
cli-bench-edit = set_text 后重新编译       { $time }
cli-bench-svg = 所有幻灯片的 SVG          { $time }  (每张 { $each })
cli-bench-pdf = PDF 导出                  { $time }  ({ $size } KB)
cli-bench-embed = 嵌入源文件数据块          { $time }
cli-bench-extract = 读回数据块                { $time }
cli-bench-roundtrip = 演示文稿往返              一致
cli-bench-history = 历史步骤                  平均 { $mean } ms，p50 { $p50 } ms
cli-serving = Oku Slides（开发）运行于 http://{ $host }:{ $port }
cli-serving-token = 请打开 { $url }（令牌在服务器停止前有效）
cli-models-dir = 听写模型：{ $dir }
cli-stopped = 服务器已停止
cli-not-found = 未找到
cli-bad-request = 请求无效：{ $reason }
cli-sse-full = 已打开的事件流过多
cli-forbidden = 请求被拒绝：并非来自本地界面
cli-unauthorized = 请求被拒绝：缺少访问令牌或令牌错误
cli-exposed = 正在 { $host } 上监听：服务器可从网络访问；只有出示本次启动令牌的客户端才会得到服务。如不需要网络，请将 [serve] host 保持为 127.0.0.1
cli-imported = { $path }：{ $slides }张幻灯片，{ $pages }页，{ $losses }处损失，{ $requests }个小组件请求
cli-import-write-failed = 无法写入导入的演示文稿 { $path }
cli-import-hifi-no-target = --pack 和 --theme 仅用于 retrofit 模式：高保真导入（--mode hifi）会生成自己的模板包和主题
cli-import-reference-hifi-only = --reference 属于 hifi 模式：retrofit 导入不与参考渲染比较
cli-import-scored = 与 { $witness } 的视觉差异：平均 { $mean }，超过 { $threshold } 的幻灯片 { $above ->
   *[other] { $above }张
}
cli-import-unscored = { $reason }

cli-about = 渲染并存储 Oku Slides 演示文稿
cli-arg-fonts = 额外字体文件夹（TTF/OTF）；默认：设置中的 paths.fonts
cli-cmd-check = 检查演示文稿及其知识库
cli-arg-deck = 演示文稿（JSON 或 .oku-slides.pdf）
cli-cmd-render = 将每张幻灯片渲染为 SVG，并附带元素边框
cli-arg-input = deck.json 或 .oku-slides.pdf 文件
cli-arg-out = 输出文件夹
cli-arg-theme = 替换演示文稿的主题：内置主题或库中的主题，按命名空间、ID 或名称指定
cli-cmd-save = 将演示文稿保存为 .oku-slides.pdf（PDF + 源文件数据块）
cli-arg-output = 要写入的文件
cli-arg-assets = 资源文件夹：每个文件成为一个 sha256:… 资源
cli-arg-embed-fonts = 同时将 --fonts 的字体嵌入源文件
cli-cmd-open = 重新打开 .oku-slides.pdf：提取演示文稿、其资源及知识库
cli-arg-extract = 写入 deck.json、assets/、fonts/ 和知识库（knowledge/）的文件夹；已有文件会被覆盖，不会删除任何文件
cli-cmd-strip = 复制 .oku-slides.pdf，但不含源文件数据块
cli-cmd-bench = 测量编译和导出时间
cli-arg-iterations = 每个步骤的测量次数
cli-cmd-schema = 输出操作的 JSON schema
cli-cmd-serve = 开发服务器：在浏览器中运行界面，无需 Tauri
cli-arg-serve-input = 要打开的演示文稿（.oku-slides.pdf 或 .json）
cli-arg-port = 端口；默认：设置中的 serve.port
cli-arg-ui = 已构建界面的文件夹（ui/dist）
cli-cmd-usage = 汇总演示文稿中记录的智能体用量
cli-arg-usage-decks = 演示文稿（.oku-slides.pdf 或 JSON）；出现在多个文稿中的轮次只计一次
cli-arg-usage-by = 按日期、月份、模型、智能体、标签页或演示文稿分组（UTC 日期）
cli-arg-usage-since = 保留的第一个 UTC 日期（YYYY-MM-DD）
cli-arg-usage-until = 保留的最后一个 UTC 日期（YYYY-MM-DD）
cli-arg-usage-json = 以 JSON 输出报告
cli-cmd-import = 将 PowerPoint 演示文稿（.pptx）导入为 .oku-slides.pdf
cli-arg-pptx = PowerPoint 演示文稿（.pptx）
cli-arg-mode = retrofit：把内容放到现有的模板包和主题上；hifi：忠实副本，使用为其生成的模板包和主题
cli-arg-pack = retrofit 使用的布局包（命名空间、ID 或文件夹）；可重复，默认 essentiel
cli-arg-import-theme = 目标主题：内置主题或库中的主题，按命名空间、ID 或名称指定；默认：默认主题
cli-arg-report = 同时写出导入报告（JSON）：损失、替代、覆盖率
cli-arg-no-system-fonts = 在 hifi 模式下，不在系统字体中查找演示文稿的字体
cli-arg-reference = 在 hifi 模式下，将每张幻灯片与演示文稿的参考渲染比较：auto（默认：[import] witness，未设置则为 office2pdf）、office2pdf、soffice（LibreOffice）或不比较（none）

cli-cmd-replay = 用代理逐步重放场景的提示
cli-cmd-replay-run = 用一个代理重放场景的各个步骤：每一步的幻灯片图片、检查点、回答和费用
cli-arg-replay-scenario = 场景文件 (scenario.toml)
cli-arg-replay-agent = 设置中的代理预设，可附带模型（预设:模型）；用 + 连接两个（简单+复杂）时由轮次路由器在两者间选择；默认：设置中的目标
cli-arg-replay-steps = 要重放的步骤：23..60、23 或 23..
cli-arg-replay-from = 从此步骤重放到结尾，从 --base 的检查点继续
cli-arg-replay-base = 先前运行的代理文件夹，重放从其检查点继续
cli-arg-replay-variant = 其 instructions/ 和 packs/ 将为本次运行安装的文件夹
cli-arg-replay-keep-pins = 保留起始演示文稿或检查点固定的包和主题，不在第一步之前将它们更新到库中的当前版本
cli-arg-replay-fulfilment-judge = 本次运行的需求满足度评判，写作 preset 或 preset:model；其 preset 必须声明 confine；不指定则关闭，绝不沿用应用设置
cli-arg-replay-out = 运行结果文件夹；默认：场景旁的 runs/
cli-arg-replay-step-timeout = 每一步的时限，单位为毫秒
cli-cmd-replay-judge = 按评分标准就地重新评判一个运行文件夹
cli-arg-replay-run-dir = 要评判的运行的代理文件夹
cli-arg-replay-judge-final-only = 只评审最终演示文稿；各步骤的旧评审结果会被删除
cli-arg-replay-judge = 评判命令，按 shell 行拆分，但绝不通过 shell 运行；默认：claude -p
cli-arg-replay-judge-model = 默认评判命令的模型
cli-arg-replay-judge-samples = 每轮评判的调用次数，取平均（至少 1）
cli-arg-replay-final-judge-samples = 对最终演示文稿调用评审的次数，取平均（默认：--judge-samples）
cli-arg-replay-judge-timeout = 每个步骤给评判的时间，单位为秒
cli-arg-replay-final-judge-timeout = 最终演示文稿给评判的时间，单位为秒
cli-arg-replay-no-judge = 不评判本次运行
cli-replay-step = 第 { $step } 步用时 { $seconds }秒完成，改动的幻灯片：{ $changed }
cli-replay-packs-updated = 已在开始时采用包和主题更新，移动的固定版本：{ $count }
cli-replay-model-not-used = { $used ->
    [none] 代理不提供模型选择：未使用模型{ $asked }。
   *[other] 代理使用的是模型{ $used }，而不是{ $asked }：请指定代理提供的模型 ID。
}
cli-replay-done = 运行结果已写入 { $dir }。步骤：{ $steps }，已知费用：{ $cost } USD，费用未知的步骤：{ $unknown }，被标记的回答：{ $flagged }
cli-replay-judge-step = 步骤 { $step } 已评判：{ $headline }/5
cli-replay-judge-step-unjudged = 步骤 { $step } 未评判：{ $reason }
cli-replay-judge-final = 最终演示文稿已评判：{ $headline }/5
cli-replay-judge-final-unjudged = 最终演示文稿未评判：{ $reason }
cli-replay-judged = 已重新评判运行 { $dir }。已知费用：{ $cost } USD，费用未知的评判轮次：{ $unknown }
cli-replay-no-manifest = 包文件夹中没有 manifest.json
cli-replay-stack-closed = 代理在回合结束前停止发送事件
cli-replay-no-tab = 重放工作区没有标签页
cli-replay-error-read = 无法读取 { $path }：{ $message }
cli-replay-error-toml = { $path } 不是有效的场景：{ $message }
cli-replay-error-missing-file = 找不到第 { $step } 步的文件 { $path }
cli-replay-error-path-outside-scenario = 第 { $step } 步的路径 { $path } 位于场景文件夹之外
cli-replay-error-unsorted-steps = 第 { $step } 步顺序错误：步骤编号必须递增
cli-replay-error-empty-scenario = 场景 { $path } 没有任何步骤
cli-replay-error-bad-range = 无效的步骤范围“{ $text }”：应为 23..60、23 或 23..
cli-replay-error-bad-weights = 无效的评分权重：{ $reason }
cli-replay-error-unanswered-ask = 没有规则或默认值能回答代理的问题“{ $question }”
cli-replay-error-choice-not-offered = 对“{ $question }”的回答不在其选项中：{ $labels }
cli-replay-error-rule-kind-mismatch = 针对“{ $question }”的规则 { $rule } 设置了 { $field }，而 { $ask } 类问题不接受它
cli-replay-error-bad-agent = 无效的代理“{ $text }”：应为 预设、预设:模型，或用 + 连接的两个
cli-replay-error-run-record-invalid = 无效的运行记录 { $path }：{ $message }
cli-replay-error-write = 无法写入 { $path }：{ $message }
cli-replay-error-unknown-preset = 没有代理预设“{ $preset }”；已知预设：{ $known }
cli-replay-error-pack-refused = 包 { $pack } 被拒绝：{ $diagnostics }
cli-replay-error-out-dir-tracked = 输出文件夹 { $path } 位于 git 仓库中且未被忽略：请将其加入 .gitignore 或选择其他文件夹
cli-replay-error-out-dir-check = 无法确定 git 是否跟踪输出文件夹 { $path }：{ $message }
cli-replay-error-missing-checkpoint = 无法继续：缺少第 { $step } 步的检查点（{ $path }）
cli-replay-error-step-failed = 第 { $step } 步失败：{ $error }；run.json 保留已完成的步骤
cli-replay-error-theme-refused = 无法应用主题“{ $theme }”：{ $message }
cli-replay-error-pack-update-refused = 起始演示文稿拒绝了包或主题更新：{ $message }
cli-replay-error-no-step-in-range = { $range } 中没有场景的步骤
cli-replay-error-run-exists = 运行文件夹 { $path } 已存在
cli-replay-error-verdict-parse = 评判的回答不是有效的裁决：{ $message }
cli-replay-error-judge-error = 评判失败：{ $message }
cli-replay-error-judge-timeout = 评判未在 { $seconds }秒内回答
cli-replay-error-child-timeout = 命令未在 { $seconds }秒内结束
cli-replay-error-child-failed = 命令失败（{ $status }）：{ $stderr }
cli-replay-error-child-output-too-large = 命令输出超过 { $limit } 字节
cli-replay-error-child-spawn = 无法启动 { $program }：{ $message }
cli-replay-error-bad-judge-command = 无效的评判命令“{ $text }”：{ $message }
cli-replay-error-judge-not-found = 未找到评判程序 { $program }
cli-replay-error-scenario-mismatch = 运行 { $run } 不是场景 { $scenario } 的运行：{ $reason }
cli-replay-error-duplicate-agent = 代理 { $agent } 被指定了两次：每个代理需要各自的运行文件夹
cli-replay-error-agents-failed = 失败的代理：{ $agents }
cli-replay-error-router-unavailable = 轮次路由器无法运行：{ $message }
cli-cmd-replay-compare = 在 HTML 页面中并排比较多次运行：评分、与第一次运行的差异、费用和幻灯片图片
cli-arg-replay-compare-runs = 要比较的运行的代理文件夹（至少两个）；第一个是差异的参照
cli-arg-replay-compare-out = 要写入的 HTML 文件；默认：第一次运行文件夹旁的 compare.html
cli-replay-compare-row = { $agent }：总分 { $headline }（与第一次运行相比 { $delta }），步骤平均 { $steps }，费用 { $cost } USD，费用未知的评判轮次：{ $unknown }，被标记的回答：{ $flagged }
cli-replay-compare-routes = { $agent }：简单 { $simple }/{ $routed }，{ $fallbacks ->
    [one] 回退 { $fallbacks }次
   *[other] 回退 { $fallbacks }次
}
cli-replay-compare-cache = { $agent }：输入的 { $share }% 读自提示词缓存
cli-replay-compare-cache-unknown = { $agent }：缓存读取占比未知（有步骤缺少缓存计数）
cli-replay-compared = 比较结果已写入 { $path }
cli-replay-agent-failed = { $agent } 失败：{ $error }
cli-replay-error-compare-too-few = 至少需要两次运行才能比较
cli-replay-error-compare-mismatch = 这些运行无法比较：它们的 { $field } 不同
replay-report-started = 开始于 { $at }
replay-report-judge = 评判 { $model } · 评分标准 { $rubric }
replay-report-not-judged = 未评判
replay-report-resumed = 从步骤 { $step } 恢复，检查点 { $checkpoint }，来自运行 { $run }
replay-report-totals = 合计
replay-report-cost = 费用 { $cost } USD
replay-report-unknown-turns = 费用未知的评判轮次：{ $unknown }
replay-report-duration-flagged = 时长 { $seconds }秒 · 被标记的回答：{ $flagged }
replay-report-seconds = { $seconds }秒
replay-report-cache = 缓存读取 { $share }%
replay-report-fulfilment = { $agent }：满足度评判成本 { $cost } USD（占代理与评判成本 { $share }%，成本未知 { $unknown }次），发现缺失 { $found }，无缺失 { $nothing }，失败 { $failed }，无法识别 { $other }
replay-report-step = 步骤 { $id }
replay-report-skipped = 已跳过
replay-report-manual-edit = 手动编辑
replay-report-step-unknown = （场景中没有该步骤）
replay-report-reference-text = 参考文本
replay-report-reference = 参考
replay-report-substitutions = 替换
replay-report-slides = 幻灯片
replay-report-judge-title = 评判
replay-report-answers = 回答
replay-report-warning = 警告：{ $text }
replay-report-stopped = 已停止：{ $reason }
replay-report-error = 错误：{ $text }
replay-report-deck = 演示文稿
replay-report-final-deck = 最终演示文稿
replay-report-verdict = 总分 { $headline }/5 · 离散度 { $spread } · 样本 { $samples }
replay-report-sample = 样本 { $n }
replay-report-slide-comment = 幻灯片 { $slide }：{ $comment }
replay-report-unjudged = 未评判：{ $reason }
replay-report-raw-output = 评判的原始输出
replay-report-layout-richness = 版式丰富度
replay-report-widget-craft = 组件质量
replay-report-hierarchy-polish = 层次打磨
replay-report-defects = 缺陷
replay-report-instruction-fidelity = 指令遵循度
replay-report-fact-fidelity = 事实准确度
replay-report-picture-unavailable = { $caption }（无图片）
replay-report-flagged = 已标记（默认）
replay-report-comparison = 比较
replay-report-comparison-title = 比较 - { $scenario }
replay-report-vs-first = 与第一次运行的得分对比
replay-report-col-agent = 代理
replay-report-col-headline = 总分
replay-report-col-steps-mean = 步骤平均
replay-report-col-cost = 费用 (USD)
replay-report-col-duration = 时长
replay-report-col-flagged = 被标记的回答
replay-report-col-routes = 路由
replay-report-routes = 简单 { $simple }/{ $routed }，{ $fallbacks ->
    [one] 回退 { $fallbacks }次
   *[other] 回退 { $fallbacks }次
}
replay-report-col-lint = 幻灯片检查
replay-report-col-cache = 缓存读取
replay-report-percent = { $share }%
replay-report-lint = { $total ->
    [0] 幻灯片检查：无问题
   *[other] 幻灯片检查：{ $counts }
}
replay-report-lint-blocking = { $errors } 阻断
replay-report-step-missing = 此次运行中没有该步骤
replay-report-final-decks = 最终演示文稿
replay-report-cost-unknown = { $cost }（另有费用未知的 { $unknown }轮）
replay-report-train-title = 训练
replay-report-train-best = 最佳变体 { $path }
replay-report-train-curve = 每次迭代的训练得分
replay-report-train-iterations = 迭代
replay-report-train-col-train = { $agent } 训练
replay-report-train-col-holdout = { $agent } 验证
replay-report-train-col-kept = 保留
replay-report-train-col-reason = 原因
replay-report-train-col-rationale = 理由
replay-report-train-diff = 最佳变体与起始变体的对比
replay-report-train-binary = 二进制文件,不显示
replay-report-train-unchanged = 最佳变体就是起始变体
cli-replay-error-variant-layout = 变体 { $path } 被拒绝:{ $reason }
cli-replay-error-bad-train-config = 训练选项无效:{ $reason }
cli-replay-error-baseline-failed = 基线重放没有得到分数:{ $reason }
cli-replay-error-train-not-resumable = 无法恢复训练:{ $reason ->
       [no-setup] train.json 早于 --resume，未记录任何设置
       [older-format] train.json 由旧版本写入，此版本无法读取其分数
       [scenario-differs] 场景与训练时不同
       [train-range-differs] 训练范围与记录的不同
       [holdout-range-differs] 验证范围与训练时不同
       [start-variant-differs] 起始变体与训练时不同
       [judge-differs] 评判与训练时不同
       [judge-samples-differ] 评判样本数与训练时不同
       [final-judge-samples-differ] 最终演示文稿的评判样本数与训练时不同
       [rubric-differs] 评分标准与训练时不同
       [pins-frozen-in-training] 训练冻结了固定版本：请使用 --keep-pins 继续
       [pins-adopted-in-training] 训练采用了库的版本：请不使用 --keep-pins 继续
       [train-base-differs] 训练范围起始的检查点与记录的不同
       [holdout-base-differs] 验证范围起始的检查点与训练时不同
       [agents-differ] 智能体与训练时不同
       [baseline-scores-missing] 缺少基线分数
       [scores-mismatch] 分数与智能体不匹配
       [note-missing] 缺少笔记 { $path }
      *[best-variant-changed] 最佳变体 { $path } 在保留后已被更改
    }
cli-replay-error-unknown-cost = 有 { $turns }个回合或调用的成本未知:传入 --allow-unknown-cost 以继续训练
cli-replay-error-optimizer-wrote-outside = 优化器修改了变体文件夹之外的 { $path }:训练已停止
cli-replay-error-optimizer-failed = 优化器失败:{ $message }
cli-replay-error-child-io = 无法读取 { $program } 的输出:{ $message }
cli-replay-error-guard-too-many-files = { $root } 中需要在训练期间监视的条目超过 { $limit }个
cli-replay-error-judge-samples-too-few = 训练至少需要2个最终演示文稿的评审样本，而不是{ $samples }个
cli-replay-error-base-step-failed = 基础运行 { $path } 的第 { $step } 步失败:无法从那里继续
cli-cmd-replay-train = 训练指令和包的变体:优化器提出变体,重放和评审为其打分
cli-arg-replay-train-base = 先前运行的智能体文件夹,两个范围都从它的检查点继续
cli-arg-replay-train-train = 用于训练变体的步骤:23..60、23 或 23..
cli-arg-replay-train-holdout = 留出的步骤,用于检查变体没有退步
cli-arg-replay-train-iterations = 基线之后的最多迭代次数
cli-arg-replay-train-max-cost = 以美元计的成本上限:达到后不再开始新的迭代
cli-arg-replay-train-out = 训练文件夹;默认:场景旁的 train/
cli-arg-replay-train-variant = 起始变体文件夹(instructions/ 和 packs/);默认:内置指令
cli-arg-replay-train-optimizer = 优化器命令,按 shell 行拆分但从不经由 shell 运行;默认:claude -p
cli-arg-replay-train-optimizer-timeout = 每次提议给优化器的时间,单位为秒
cli-arg-replay-train-final-judge-samples = 对每个范围的最终演示文稿调用评审的次数，取平均（至少2次）
cli-arg-replay-train-allow-unknown-cost = 某些调用未报告成本时继续训练
cli-arg-replay-train-resume = 恢复输出文件夹中已有的训练,复用其已完成并已评审的运行
cli-replay-train-done = 训练已写入 { $dir }。迭代:{ $iterations },最佳变体:{ $best },已知成本:{ $cost } 美元,成本未知的调用:{ $unknown }
cli-replay-error-bad-optimizer-command = 无效的优化器命令“{ $text }”：{ $message }
cli-replay-error-optimizer-not-found = 未找到优化器程序 { $program }
