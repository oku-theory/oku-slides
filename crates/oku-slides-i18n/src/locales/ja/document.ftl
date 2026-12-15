pdf-unreadable = PDF を読み込めません
pdf-unsupported-version = この PDF は新しいバージョンの Oku Slides で書き込まれています
pdf-corrupted = この PDF のソースが破損しています
pdf-write = PDF を書き込めませんでした

render-compile = プレゼンテーションをレンダリングできませんでした
render-pdf = PDF の書き出しに失敗しました
render-no-page = このページは存在しません
render-setup = レンダラーを起動できませんでした
render-image = スライドの画像を生成できませんでした
render-missing-image = 画像がありません
diagnostic-error = エラー
diagnostic-warning = 警告
diagnostic = { $level }（{ $place }）：{ $message }
diagnostic-unplaced = { $level }：{ $message }
diagnostic-hint = ヒント：{ $hint }
diagnostic-unknown-color = テーマに色「{ $name }」がありません：ink-muted で描画されます
diagnostic-recolor-failed = 画像の色を変えられません（{ $mode }）：そのまま描画されます
render-chart-failed = グラフを描画できませんでした

registry-bad-pack-id = パックの識別子が無効です: { $id }
registry-base-pack-broken = 組み込みのパックが破損しています ({ $file })。アプリを再インストールしてください。
registry-duplicate-pack = プレゼンテーションの2つのパックが { $pack } を共有しています。
registry-compile = パックのウィジェットをコンパイルできませんでした
registry-missing = パックがウィジェットを宣言していません
render-timeout = レンダリングが { $seconds }秒を超えたため中断しました
render-out-of-memory = レンダリングが { $mib } MiB を超えるメモリを必要としたため中断しました
render-worker-lost = レンダリングプロセスが停止しました：{ $reason }
render-frame = レンダリングプロセスからのメッセージを読み取れません：{ $reason }
render-page-too-large = このスライドはプレビューするには大きすぎます（{ $mib } MiB 超。多くは非常に大きな画像が原因です）。PDF または PNG としては書き出せます。
render-stale = レンダリングは置き換えられました。もう一度お試しください
render-pack-disabled = パック「{ $pack }」のウィジェットはこのセッションでは無効です
render-protocol = レンダリングプロセスは別のバージョンの Oku Slides のものです。アプリケーションを再起動してください
render-chart-ink = このダークテーマには使える色「{ $color }」がないため、グラフが読めなくなります
render-remote = レンダリングプロセスは要求を完了できませんでした：{ $reason }
registry-schema-remote = ウィジェットレジストリが無効です: { $message }
probe-not-probed = 未確認：パックのウィジェットに割り当てられた時間を使い切りました。次の描画時に確認します。
probe-too-many-files = パックのウィジェットファイルが { $max }個を超えています：このファイルは読み込まれません。
probe-too-large = { $max } KiB を超えています：読み込まれません。

import-unreadable = このプレゼンテーションを読み込めません
import-not-a-presentation = このファイルは PowerPoint プレゼンテーションではありません
import-protected = このプレゼンテーションは暗号化されているか旧形式の .ppt です。先に .pptx として保存してください
import-too-large = このプレゼンテーションは大きすぎてインポートできません
import-output-too-large = 変換後のプレゼンテーションがインポートで許可されるサイズを超えます
import-no-profiles = 選択したレイアウトパックにはプロファイルがありません。
import-generated-registry = このインポート用に生成されたレイアウトは無効です。
import-generated-pack = このインポート用に生成されたレイアウトのマニフェストを書き込めません。
import-plan-refused = このインポート用に作成されたデッキは無効です。
import-loss-list-levels = リストの階層を 1 段にまとめました
import-loss-merged-cells = 結合セルを解除しました
import-loss-percent-stacked = 100% 積み上げグラフを積み上げグラフとして表示しました
import-loss-chart-format = グラフの数値書式 { $format } は保持されません
import-loss-run-style = { $effect ->
    [underline] 下線が失われました
    [strike] 取り消し線が失われました
    [baseline] 上付きまたは下付きが失われました
    [caps] 大文字表示が失われました
    [font] 一部のフォントがボックスのフォントに置き換えられました
    [tracking] 一部の文字間隔がボックスの文字間隔に置き換えられました
    [weight] 標準の部分がボックスに合わせて太字で表示されました
    [slant] 斜体でない部分がボックスに合わせて斜体で表示されました
   *[highlight] 蛍光ペンが失われました
}
import-loss-transform = 回転、反転、トリミングが失われました
import-loss-color-dropped = 色 { $color } に近いテーマの色がありません。テーマの色を使用しました
import-loss-text-truncated = 上限に収まるようテキストを短くしました
import-loss-table-truncated = 上限に収まるよう表を短くしました
import-loss-chart-truncated = 上限に収まるようグラフのデータを短くしました
import-loss-opaque = { $reason ->
    [media] 動画または音声はインポートされませんでした (代替画像なし)
    [ole] 埋め込みオブジェクトはインポートされませんでした (代替画像なし)
    [math] 数式はインポートされませんでした (代替画像なし)
    [smartart] SmartArt はインポートされませんでした (代替画像なし)
   *[unknown] 未対応のオブジェクトはインポートされませんでした (代替画像なし)
}
import-loss-smartart-layout = 描画のない SmartArt: テキストをカードとして配置し、図のレイアウトは失われました
import-loss-unsupported-image = { $format } 形式の画像はインポートされませんでした
import-loss-hidden-slide = 非表示のスライドを表示状態でインポートしました
import-loss-effects = 影、反射、3D 効果が失われました
import-loss-series-dropped = 円グラフは 1 系列のみ表示します。{ $kept } 系列を保持、{ $dropped } 系列を除外しました
import-loss-repeated-decor = { $slides }枚のスライドで繰り返されるヘッダーまたはフッター「{ $text }」を省きました。テーマが独自に描画します
import-loss-no-slot = コンテンツを省きました。選んだレイアウトに配置できる場所がありません
import-loss-moved-to-notes = テキストを発表者ノートに移しました。表紙に配置できる場所がありません
import-loss-items-dropped = スライドの要素が多すぎます：{ $dropped }個の要素を省きました
import-loss-page-fitted = 元のページ（{ $width } × { $height } pt）は 16:9 ではありません。内容を拡大縮小して中央に配置しました
import-loss-paragraph-style = 段落の配置、行間、段落間隔、またはインデントがボックスに合わせられました
import-loss-shape-style = { $effect ->
    [gradient] グラデーションが単色で表示されました
    [picture] 塗りつぶしの画像が図形の枠に合わせて引き伸ばされました
    [dash] 破線が実線で表示されました
    [arrow] 線の矢印は描画されません
   *[geometry] 不明な図形が四角形で表示されました
}
import-loss-layout-dropped = 1つのパックにはレイアウトが多すぎます：「{ $layout }」にはウィジェットがなく、そのスライドは空のウィジェットを使い、装飾を要素として受け取ります
import-loss-decor-truncated = パックファイルのサイズに収めるため装飾を切り詰めました：{ $omitted }個の要素を省きました
import-loss-table-style = 表のスタイルを近似しました：独自のセルの背景、罫線、列幅、行の高さ、文字サイズは失われます
import-loss-overflow = 要素「{ $element }」がスライドの端からはみ出しています
import-loss-empty-data = データのない表またはグラフ：何も配置していません
import-reference-unavailable = 見た目の差のスコアなし：{ $cause ->
    [timeout] 参照レンダリングに時間がかかりすぎました
    [memory] 参照レンダリングがメモリを使いすぎました
    [pages] 参照レンダリングは { $reference }ページで、デッキは{ $deck }ページです
    [missing] LibreOffice (soffice) が見つかりません。import.soffice にパスを指定してください
    [refused] LibreOffice は見つかりましたが、ここでは実行できません。import.soffice にはスクリプトではなくバイナリ (…/LibreOffice.app/Contents/MacOS/soffice) を指定してください
   *[failed] 参照レンダラーがプレゼンテーションを読めませんでした
}
import-region-suspect = 参照レンダラーの既知の誤りとして除外した差：{ $limit ->
    [autofit] PowerPoint が倍率を保存していないと、ボックスに合わせたテキストを縮小します
    [tracking] 文字間隔を広げたテキストを幅広く描きます
    [chart] グラフをおおまかにしか描きません
    [default_font] プレゼンテーションの既定値だけがフォントを指定するテキストを代替フォントで描きます
    [no_substitute] このフォントの代替がなく、別のフォントで描きます
    [smart_art_style] SmartArt のテキストを独自のスタイルで描きます
   *[smart_art] SmartArt のテキストを小さく描きすぎます
}
import-font-substituted = { $family } をメトリクス互換の { $by } に置き換えました
import-font-missing = { $family } が見つかりません。テキストは { $by } を使います
import-font-restricted = { $family }：ライセンスにより一部のスタイルをプレゼンテーションに埋め込めません。そのスタイルのテキストは他のスタイルを使います
import-font-restricted-substituted = { $family } はライセンスによりプレゼンテーションに埋め込めません。メトリクス互換の { $by } に置き換えました
import-font-restricted-missing = { $family } はライセンスによりプレゼンテーションに埋め込めません。テキストは { $by } を使います
import-font-too-large = { $family }：ファイルが大きすぎてデッキに埋め込めません。テキストは { $by } を使います
import-font-missing-no-fallback = { $family } もテーマの本文フォントも見つかりません：テキストはエンジンの既定フォントで表示されます
import-font-too-large-no-fallback = { $family }：ファイルが大きすぎてデッキに埋め込めず、テーマの本文フォントもありません：テキストはエンジンの既定フォントで表示されます
import-font-restricted-no-fallback = { $family } はライセンスによりプレゼンテーションに埋め込めず、テーマの本文フォントもありません：テキストはエンジンの既定フォントで表示されます
import-warning-effect-ignored = 効果はインポートされませんでした: { $detail }
import-warning-approximated = 近似して表示しました: { $detail }
import-warning-unreadable-item = 読み取れない項目をスキップしました: { $detail }
import-warning-unreadable-part = 読み取れないパーツ: { $detail }
import-warning-missing-part = パーツがありません: { $detail }
import-warning-unsupported-chart = 未対応のグラフ: { $detail }
import-warning-unsupported-image = 未対応の画像形式: { $detail }
import-warning-oversized-image = 画像が大きすぎてインポートできません（ピクセル数）: { $detail }
import-warning-external-image = ファイル外にリンクされた画像はインポートされません: { $detail }
import-warning-unsafe-svg = SVG 画像から安全でない内容を除去したか、画像を破棄しました: { $detail }
import-warning-unknown-table-style = 不明な表のスタイル: { $detail }
import-warning-unsafe-link = リンクを拒否しました: { $detail }
import-warning-nesting-too-deep = 入れ子が深すぎるため切り詰めました: { $detail }
import-warning-font-embedded-unreadable = 埋め込みフォントを読み取れません: { $detail }
import-warning-truncated = 警告が多すぎます。以降の警告は省略されます
render-chart-too-many-values = 描画する値が多すぎます（{ $count }、最大{ $max }）

lint-at-slide = スライド { $number }（{ $slide }）
lint-at-element = スライド { $number }（{ $slide }）の要素 { $element }
lint-underfilled = { $at }：内容が本文エリアの { $fill }% しか埋めていません。内容を追加するか、拡大するか、余白の多いレイアウトにしてください
lint-empty-body = { $at }： { $kind ->
    [headings] 本文に見出しの行しかなく、内容がありません。その下に内容を書くか、スライドを削除してください
   *[empty] タイトルの下の本文が空です。タイトルが示す内容を書くか、スライドを削除してください
}
lint-overflow = { $at }：{ $side ->
    [page] 別のページにはみ出しています。テキストを短くするかスライドを分けてください
    [right] 右端を { $pt } pt 超えています。短くするか幅を狭めてください
   *[bottom] 下端を { $pt } pt 超えています。テキストを短くするかスライドを分けてください
}
lint-overlap = { $at }：テキストが { $with } に重なっています（小さい方の { $pct }%）。どちらかを移動するかサイズを変えてください
lint-placeholder = { $at }：{ $field } に仮テキスト「{ $text }」が残っています。実際のテキストを書いてください
lint-title-count = { $at }：タイトルは { $said } と示していますが、内容のどのグループにもその数はありません（最大のグループは { $shown }）。タイトルとスライドを一致させてください
lint-param-weights-count = { $at }：{ $param } の比率は { $columns }列に対して { $parts }項なので、列は均等に描かれます。{ $columns }項の比率か equal を選んでください
lint-param-zero-total = { $at }：{ $param } の値の合計が0なので、要素は空で描かれます。1つ以上のセグメントに0より大きい値を設定してください
lint-param-negative-value = { $at }：{ $param } に0未満の値があるので、要素は空で描かれます。0以上の値にしてください
lint-param-missing-target = { $at }：進捗モードに { $param } がないので、バーは空で描かれます。バーを満たす値を設定してください
lint-param-target-not-positive = { $at }：{ $param } が0より大きくないので、バーは空で描かれます。0より大きい目標を設定してください
lint-param-unknown-endpoint = { $at }：{ $param } のリンクが「{ $from }」から「{ $to }」へ向かっていますが、どちらかのキーがどの項目にもないため描かれません。既存の項目のキーを使ってください
lint-param-self-link = { $at }：{ $param } のリンクが「{ $key }」を自分自身につないでいるため描かれません。異なる2つの項目をつないでください
lint-param-duplicate-link = { $at }：{ $param } の「{ $from }」から「{ $to }」へのリンクが2回あるため、1回だけ描かれます。重複を削除してください
lint-param-cycle = { $at }：{ $param } の「{ $from }」から「{ $to }」へのリンクがループを閉じるため描かれません。リンクを一方向にしてください
lint-param-duplicate-key = { $at }：{ $param } の複数の項目がキー「{ $key }」を持つため、最初の項目だけが描かれます。項目ごとに別のキーを付けてください
lint-param-missing-cells = { $at }：{ $param } の行に、{ $expected }列に対して { $found }個の値しかないため、足りないセルは空で描かれます。不足している値を追加してください
lint-param-extra-cells = { $at }：{ $param } の行に、{ $expected }列に対して { $found }個の値があるため、余った値は描かれません。余った値を削除してください
lint-param-several-recommended = { $at }：{ $param } の { $count }個の項目がおすすめになっているため、強調されるのは最初の1つだけです。1つだけにしてください
lint-param-span-columns = { $at }：{ $param } は { $span }列にまたがりますが、列は { $columns }列しかないため、最初のセルは1マス分の大きさで描かれます。列を増やすか、1列に収まる値を選んでください
lint-unchanged-slides = { $slides }: 描画は変わっていないため、ユーザーに見えるものは何も変わっていません。完了と報告しないでください。レイアウトやウィジェットが設定値を読んでいるか確認してください（フロー枠内のフレーム、モードが無視するパラメーター）
lint-unchanged-deck = デッキの外観は変わりましたが、どのスライドの描画も変わっていないため、ユーザーに見えるものは何も変わっていません。完了と報告しないでください。スライドが設定値を読んでいるか確認してください（どのウィジェットも使わないトークン、すでに適用中のテーマ）
lint-unavailable = 書き込みは完了しましたが、スライドの lint を実行できなかったため（{ $reason }）、指摘は報告されません。問題なしと言う前に deck_outline でデッキを確認してください。
lint-reason-stale = デッキの直近の描画が完了しませんでした
lint-review-unavailable = デッキのレビューを実行できなかったため（{ $reason }）、警告の有無は不明です。問題なしと言う前に deck_outline でデッキを確認してください。
review-text-gone = 依頼なしにプレゼンから削除されました: { $tokens }。意図したものか確認してください。
review-text-gone-more = 依頼なしにプレゼンから削除されました: { $tokens } ほか { $more }件。意図したものか確認してください。
review-text-stale = 「{ $old }」は { $done } で「{ $new }」に変わりましたが、古い表現が { $left } にまだ残っています。依頼が含むなら、そこにも変更を適用してください。
review-list-more = { $list } ほか { $more }件
lint-count-2 = 二つ, 二大, 二項目, 二個
lint-count-3 = 三つ, 三大, 三項目, 三個
lint-count-4 = 四つ, 四大, 四項目, 四個
lint-count-5 = 五つ, 五大, 五項目, 五個
lint-count-6 = 六つ, 六大, 六項目, 六個
lint-count-7 = 七つ, 七大, 七項目, 七個
lint-count-8 = 八つ, 八大, 八項目, 八個
lint-count-9 = 九つ, 九大, 九項目, 九個
lint-count-10 = 十大, 十項目, 十個
lint-count-measures = か月, ヶ月, カ月, ケ月, 月, 年, 週, 日, 時間, 時, 分, 秒, 万, 億, 千, 百, 倍, %, 円, ドル, ユーロ, 人, 号, 位, 学
lint-count-labels = 第, ステップ, フェーズ, パート, 章, ページ, スライド, セクション, レベル, ラウンド, バージョン, 四半期, 中
lint-count-ranks = トップ, ベスト, ワースト, 上位
lint-param-short-trend = { $at }：{ $param }の推移は数値が1つのため、スパークラインは描かれません。2つ以上の数値を指定するか、削除してください
lint-param-gauge-range = { $at }：{ $param }のゲージは最大値が最小値以下のため、トラックだけが描かれます。最小値より大きい最大値を設定してください
