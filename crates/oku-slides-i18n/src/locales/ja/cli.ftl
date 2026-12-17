cli-reading = { $path } を読み込み中
cli-invalid-deck = 無効なプレゼンテーション：{ $path }
cli-deck-valid = 有効なプレゼンテーション：スライド { $slides }枚
cli-deck-issue = 問題 { $code }：{ $issue }
cli-rendered = { $pages }ページ → { $out }（コンパイル { $compile }、SVG { $svg }）
cli-asset-added = アセット { $path } → { $id }
cli-saved = { $path }：{ $pages }ページ、PDF { $pdf } KB、ソース { $sources } KB
cli-opened = { $path }：スライド { $slides }枚、アセット { $assets }個、フォント { $fonts }個
cli-extracted = { $dir } に展開しました
cli-knowledge-extracted = ナレッジ：{ $dir } に { $files }ファイル、{ $images }画像
cli-stripped = { $path }：ソースなしのコピー
cli-pdf-modified = この PDF は Oku Slides の後に別のツールで変更されています
cli-tag-bases-unsaved = { $path }：タグ付きバージョン { $tags } のデータなしで保存しました：このファイルではそれらのタグでの読み取りに失敗します
cli-iterations = --iterations は 0 より大きくする必要があります
cli-no-block = プレゼンテーションに編集できるブロックがありません
cli-blob-missing = ソースの blob が見つかりません
cli-roundtrip-mismatch = 再読み込みしたプレゼンテーションが保存したものと異なります
cli-bench-world = 環境の構築（フォント）    { $time }
cli-bench-first = 初回コンパイル            { $time }  ({ $pages }ページ)
cli-bench-same = 変更なしの再コンパイル    { $time }
cli-bench-edited-text = 編集済みテキスト { $n }
cli-bench-edit = set_text 後の再コンパイル { $time }
cli-bench-svg = 全スライドの SVG         { $time }  (1枚あたり { $each })
cli-bench-pdf = PDF 書き出し              { $time }  ({ $size } KB)
cli-bench-embed = ソース blob の埋め込み    { $time }
cli-bench-extract = blob の読み戻し           { $time }
cli-bench-roundtrip = プレゼンテーション往復    一致
cli-bench-history = 履歴ステップ            平均 { $mean } ms、p50 { $p50 } ms
cli-serving = Oku Slides（開発）：http://{ $host }:{ $port }
cli-serving-token = { $url } を開いてください（トークンはサーバーが停止するまで有効です）
cli-models-dir = 音声入力モデル：{ $dir }
cli-stopped = サーバーを停止しました
cli-not-found = 見つかりません
cli-bad-request = 無効なリクエスト：{ $reason }
cli-sse-full = イベントストリームが多すぎます（既に開いています）
cli-forbidden = リクエストを拒否しました：ローカルのインターフェースからではありません
cli-unauthorized = リクエストを拒否しました：アクセストークンがないか、誤っています
cli-exposed = { $host } で待ち受け中：サーバーにはネットワークから到達できます。この起動のトークンを提示したクライアントだけに応答します。ネットワークが不要なら [serve] host は 127.0.0.1 のままにしてください
cli-imported = { $path }：スライド { $slides }枚、{ $pages }ページ、損失 { $losses }件、ウィジェット要求 { $requests }件
cli-import-write-failed = インポートしたデッキ { $path } を書き込めませんでした
cli-import-hifi-no-target = --pack と --theme は retrofit モード専用です。高忠実度インポート（--mode hifi）は独自のパックとテーマを生成します
cli-import-reference-hifi-only = --reference は hifi モード用です：retrofit インポートは参照レンダリングと比較されません
cli-import-scored = { $witness } との見た目の差：平均 { $mean }、{ $threshold } を超えるスライド { $above ->
   *[other] { $above }枚
}
cli-import-unscored = { $reason }

cli-about = Oku Slides のプレゼンテーションをレンダリングして保存します
cli-arg-fonts = 追加のフォントフォルダ（TTF/OTF）。デフォルト：設定の paths.fonts
cli-cmd-check = プレゼンテーションとその知識ベースを検証します
cli-arg-deck = プレゼンテーション（JSON または .oku-slides.pdf）
cli-cmd-render = 各スライドを要素の枠付きで SVG にレンダリングします
cli-arg-input = deck.json または .oku-slides.pdf ファイル
cli-arg-out = 出力フォルダ
cli-arg-theme = プレゼンテーションのテーマを置き換えます（組み込みまたはライブラリのテーマを名前空間、ID、名前で指定）
cli-cmd-save = プレゼンテーションを .oku-slides.pdf（PDF + ソース blob）として保存します
cli-arg-output = 書き込むファイル
cli-arg-assets = アセットフォルダ：各ファイルが sha256:… アセットになります
cli-arg-embed-fonts = --fonts のフォントもソースに埋め込みます
cli-cmd-open = プレゼンテーション、アセット、ナレッジベースを展開するため、.oku-slides.pdf を開き直します
cli-arg-extract = deck.json、assets/、fonts/、ナレッジベース（knowledge/）を書き込むフォルダ。既存のファイルは上書きされ、削除されるものはありません
cli-cmd-strip = .oku-slides.pdf をソース blob なしでコピーします
cli-cmd-bench = コンパイルと書き出しの時間を計測します
cli-arg-iterations = ステップごとの計測回数
cli-cmd-schema = 操作の JSON スキーマを出力します
cli-cmd-serve = 開発サーバー：Tauri なしでブラウザ上にインターフェイスを表示します
cli-arg-serve-input = 開くプレゼンテーション（.oku-slides.pdf または .json）
cli-arg-port = ポート。デフォルト：設定の serve.port
cli-arg-ui = ビルド済みインターフェイスのフォルダ（ui/dist）
cli-cmd-usage = プレゼンテーションに記録されたエージェントの使用量を合計します
cli-arg-usage-decks = プレゼンテーション（.oku-slides.pdf または JSON）。複数に含まれるターンは1回だけ数えます
cli-arg-usage-by = 行を日、月、モデル、エージェント、タブ、プレゼンテーションのいずれかでグループ化します（UTC の日）
cli-arg-usage-since = 対象に含める最初の UTC 日（YYYY-MM-DD）
cli-arg-usage-until = 対象に含める最後の UTC 日（YYYY-MM-DD）
cli-arg-usage-json = レポートを JSON で出力します
cli-cmd-import = PowerPoint プレゼンテーション（.pptx）を .oku-slides.pdf としてインポートします
cli-arg-pptx = PowerPoint プレゼンテーション（.pptx）
cli-arg-mode = retrofit：既存のテンプレートパックとテーマに内容を載せます。hifi：忠実なコピー（専用に生成したパックとテーマ）
cli-arg-pack = retrofit 用のレイアウトパック（名前空間、ID、またはフォルダー）。複数指定可、既定は essentiel
cli-arg-import-theme = 対象のテーマ：組み込みまたはライブラリのテーマを名前空間、ID か名前で指定。既定：既定のテーマ
cli-arg-report = インポートレポート（JSON）も書き出します：損失、代替、カバレッジ
cli-arg-no-system-fonts = hifi モードで、プレゼンテーションのフォントをシステムフォントから探しません
cli-arg-reference = hifi モードで、各スライドをプレゼンテーションの参照レンダリングと比較する：auto（既定：[import] witness、未設定なら office2pdf）、office2pdf、soffice（LibreOffice）、またはしない（none）

cli-cmd-replay = シナリオのプロンプトをエージェントで1ステップずつ再生します
cli-cmd-replay-run = シナリオのステップを1つのエージェントで再生します: 各ステップのスライド画像、チェックポイント、回答、コスト
cli-arg-replay-scenario = シナリオファイル (scenario.toml)
cli-arg-replay-agent = 設定のエージェントプリセット、モデルは任意 (プリセット:モデル); + でつないだ 二つ (簡単+複雑) ではターンルーターが両者から選びます; 既定: 設定のターゲット
cli-arg-replay-steps = 再生するステップ: 23..60、23、または 23..
cli-arg-replay-from = このステップから最後まで再生し、--base のチェックポイントから再開します
cli-arg-replay-base = 再開に使うチェックポイントを持つ以前の実行のエージェントフォルダー
cli-arg-replay-variant = instructions/ と packs/ を実行用にインストールするフォルダー
cli-arg-replay-keep-pins = 最初のステップの前にライブラリの現在のバージョンへ更新せず、開始デッキまたはチェックポイントが固定しているパックとテーマを保持する
cli-arg-replay-fulfilment-judge = この実行の充足判定。preset または preset:model で指定します。その preset は confine を宣言している必要があります。指定しない限りオフで、アプリの設定は引き継ぎません
cli-arg-replay-out = 実行結果のフォルダー; 既定: シナリオの隣の runs/
cli-arg-replay-step-timeout = 各ステップに与える時間 (ミリ秒)
cli-cmd-replay-judge = 実行フォルダーをその場でルーブリックに沿って再採点します
cli-arg-replay-run-dir = 採点する実行のエージェントフォルダー
cli-arg-replay-judge-final-only = 最終デッキだけを評価します。ステップの古い評価は削除されます
cli-arg-replay-judge = 採点者のコマンド。シェルの行のように分割しますが、シェルでは実行しません。既定: claude -p
cli-arg-replay-judge-model = 既定の採点者コマンドのモデル
cli-arg-replay-judge-samples = 1回の採点あたりの採点者の呼び出し回数 (平均を取る、1 以上)
cli-arg-replay-final-judge-samples = 最終デッキへの評価者の呼び出し回数、平均を取ります（既定: --judge-samples）
cli-arg-replay-judge-timeout = 各ステップで採点者に与える時間 (秒)
cli-arg-replay-final-judge-timeout = 最終デッキで採点者に与える時間 (秒)
cli-arg-replay-no-judge = 実行を採点しない
cli-replay-step = ステップ { $step } が { $seconds }秒で完了、変更されたスライド: { $changed }
cli-replay-packs-updated = 開始時にパックとテーマの更新を適用しました。移動したピン: { $count }
cli-replay-model-not-used = { $used ->
    [none] エージェントはモデルを選べません：モデル{ $asked }は使われませんでした。
   *[other] エージェントは{ $asked }ではなくモデル{ $used }で動作しました。エージェントが提供するモデル ID を指定してください。
}
cli-replay-done = 実行結果を { $dir } に書き込みました。ステップ: { $steps }、判明したコスト: { $cost } USD、コスト不明のステップ: { $unknown }、フラグ付きの回答: { $flagged }
cli-replay-judge-step = ステップ { $step } を採点しました: { $headline }/5
cli-replay-judge-step-unjudged = ステップ { $step } は採点されていません: { $reason }
cli-replay-judge-final = 最終デッキを採点しました: { $headline }/5
cli-replay-judge-final-unjudged = 最終デッキは採点されていません: { $reason }
cli-replay-judged = 実行 { $dir } を再採点しました。判明したコスト: { $cost } USD、コスト不明の採点: { $unknown }
cli-replay-no-manifest = パックフォルダーに manifest.json がありません
cli-replay-stack-closed = ターンが終わる前にエージェントがイベントの送信を止めました
cli-replay-no-tab = 再生用ワークスペースにタブがありません
cli-replay-error-read = { $path } を読み込めません: { $message }
cli-replay-error-toml = { $path } は有効なシナリオではありません: { $message }
cli-replay-error-missing-file = ステップ { $step } のファイル { $path } が見つかりません
cli-replay-error-path-outside-scenario = ステップ { $step } のパス { $path } がシナリオフォルダーの外にあります
cli-replay-error-unsorted-steps = ステップ { $step } の順序が正しくありません: ステップ番号は増加する必要があります
cli-replay-error-empty-scenario = シナリオ { $path } にステップがありません
cli-replay-error-bad-range = 無効なステップ範囲「{ $text }」: 23..60、23、または 23.. が必要です
cli-replay-error-bad-weights = 無効なスコアの重み: { $reason }
cli-replay-error-unanswered-ask = エージェントの質問「{ $question }」に答えるルールも既定値もありません
cli-replay-error-choice-not-offered = 「{ $question }」への回答が選択肢にありません: { $labels }
cli-replay-error-rule-kind-mismatch = 「{ $question }」に対するルール { $rule } が { $field } を設定していますが、{ $ask } 型の質問はこれを受け付けません
cli-replay-error-bad-agent = 無効なエージェント「{ $text }」: プリセット、プリセット:モデル、またはそれらを + でつないだ 二つが必要です
cli-replay-error-run-record-invalid = 無効な実行記録 { $path }: { $message }
cli-replay-error-write = { $path } に書き込めません: { $message }
cli-replay-error-unknown-preset = エージェントプリセット「{ $preset }」はありません; 既知のプリセット: { $known }
cli-replay-error-pack-refused = パック { $pack } が拒否されました: { $diagnostics }
cli-replay-error-out-dir-tracked = 出力フォルダー { $path } は git リポジトリ内にあり、無視されていません: .gitignore に追加するか、別のフォルダーを選んでください
cli-replay-error-out-dir-check = git が出力フォルダー { $path } を追跡しているか判定できません: { $message }
cli-replay-error-missing-checkpoint = 再開できません: ステップ { $step } のチェックポイントがありません ({ $path })
cli-replay-error-step-failed = ステップ { $step } が失敗しました: { $error }; run.json には完了したステップが残ります
cli-replay-error-theme-refused = テーマ「{ $theme }」を適用できません: { $message }
cli-replay-error-pack-update-refused = 開始デッキがパックまたはテーマの更新を拒否しました: { $message }
cli-replay-error-no-step-in-range = { $range } にシナリオのステップがありません
cli-replay-error-run-exists = 実行フォルダー { $path } は既に存在します
cli-replay-error-verdict-parse = 採点者の回答は有効な判定ではありません: { $message }
cli-replay-error-judge-error = 採点者が失敗しました: { $message }
cli-replay-error-judge-timeout = 採点者が { $seconds }秒以内に応答しませんでした
cli-replay-error-child-timeout = コマンドが { $seconds }秒以内に終了しませんでした
cli-replay-error-child-failed = コマンドが失敗しました ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = コマンドが { $limit } バイトを超えて出力しました
cli-replay-error-child-spawn = { $program } を起動できません: { $message }
cli-replay-error-bad-judge-command = 採点者コマンド「{ $text }」が無効です: { $message }
cli-replay-error-judge-not-found = 採点者プログラム { $program } が見つかりません
cli-replay-error-scenario-mismatch = 実行 { $run } はシナリオ { $scenario } の実行ではありません: { $reason }
cli-replay-error-duplicate-agent = エージェント { $agent } が2回指定されています。エージェントごとに専用の実行フォルダーが必要です
cli-replay-error-agents-failed = 失敗したエージェント: { $agents }
cli-replay-error-router-unavailable = ターンルーターを実行できません: { $message }
cli-cmd-replay-compare = 実行を HTML ページで並べて比較します: スコア、最初の実行との差、コスト、スライド画像
cli-arg-replay-compare-runs = 比較する実行のエージェントフォルダー (2つ以上); 最初のものが差の基準です
cli-arg-replay-compare-out = 書き出す HTML ファイル; 既定: 最初の実行のフォルダーの隣の compare.html
cli-replay-compare-row = { $agent }: 総合スコア { $headline } (最初の実行との差 { $delta })、ステップ平均 { $steps }、コスト { $cost } USD、コスト不明の回: { $unknown }、表示付きの回答: { $flagged }
cli-replay-compare-routes = { $agent }: シンプル { $simple }/{ $routed }、{ $fallbacks ->
    [one] フォールバック { $fallbacks }件
   *[other] フォールバック { $fallbacks }件
}
cli-replay-compare-cache = { $agent }: 入力の { $share }% をプロンプトキャッシュから読み込み
cli-replay-compare-cache-unknown = { $agent }: キャッシュ読み込みの割合は不明 (キャッシュ数のないステップあり)
cli-replay-compared = 比較を { $path } に書き出しました
cli-replay-agent-failed = { $agent } は失敗しました: { $error }
cli-replay-error-compare-too-few = 比較するには 2つ以上の実行が必要です
cli-replay-error-compare-mismatch = これらの実行は比較できません: { $field } が異なります
replay-report-started = 開始 { $at }
replay-report-judge = 採点者 { $model } · ルーブリック { $rubric }
replay-report-not-judged = 未採点
replay-report-resumed = ステップ { $step } から再開 (チェックポイント { $checkpoint }、実行 { $run })
replay-report-totals = 合計
replay-report-cost = コスト { $cost } USD
replay-report-unknown-turns = コスト不明の回: { $unknown }
replay-report-duration-flagged = 所要時間 { $seconds }秒 · 表示付きの回答: { $flagged }
replay-report-seconds = { $seconds }秒
replay-report-cache = キャッシュ読み込み { $share }%
replay-report-fulfilment = { $agent }: 充足判定のコスト { $cost } USD (エージェントと判定のコストの { $share }%、コスト不明 { $unknown }件)、不足あり { $found }、不足なし { $nothing }、失敗 { $failed }、不明な結果 { $other }
replay-report-step = ステップ { $id }
replay-report-skipped = スキップ
replay-report-manual-edit = 手動編集
replay-report-step-unknown = (シナリオにないステップ)
replay-report-reference-text = 参照テキスト
replay-report-reference = 参照
replay-report-substitutions = 置き換え
replay-report-slides = スライド
replay-report-judge-title = 採点
replay-report-answers = 回答
replay-report-warning = 警告: { $text }
replay-report-stopped = 停止: { $reason }
replay-report-error = エラー: { $text }
replay-report-deck = デッキ
replay-report-final-deck = 最終デッキ
replay-report-verdict = 総合 { $headline }/5 · ばらつき { $spread } · サンプル { $samples }
replay-report-sample = サンプル { $n }
replay-report-slide-comment = スライド { $slide }: { $comment }
replay-report-unjudged = 未採点: { $reason }
replay-report-raw-output = 採点者の生の出力
replay-report-layout-richness = レイアウトの豊かさ
replay-report-widget-craft = ウィジェットの出来
replay-report-hierarchy-polish = 階層の仕上げ
replay-report-defects = 欠陥
replay-report-instruction-fidelity = 指示への忠実さ
replay-report-fact-fidelity = 事実への忠実さ
replay-report-picture-unavailable = { $caption } (画像なし)
replay-report-flagged = 表示付き (既定)
replay-report-comparison = 比較
replay-report-comparison-title = 比較 - { $scenario }
replay-report-vs-first = 最初の実行との比較
replay-report-col-agent = エージェント
replay-report-col-headline = 総合
replay-report-col-steps-mean = ステップ平均
replay-report-col-cost = コスト (USD)
replay-report-col-duration = 所要時間
replay-report-col-flagged = 表示付きの回答
replay-report-col-routes = 振り分け
replay-report-routes = シンプル { $simple }/{ $routed }、{ $fallbacks ->
    [one] フォールバック { $fallbacks }件
   *[other] フォールバック { $fallbacks }件
}
replay-report-col-lint = スライド検査
replay-report-col-cache = キャッシュ読み込み
replay-report-percent = { $share }%
replay-report-lint = { $total ->
    [0] スライド検査：指摘なし
   *[other] スライド検査：{ $counts }
}
replay-report-lint-blocking = { $errors } ブロッキング
replay-report-step-missing = この実行にないステップ
replay-report-final-decks = 最終デッキ
replay-report-cost-unknown = { $cost } (+コスト不明の回 { $unknown })
replay-report-train-title = トレーニング
replay-report-train-best = 最良のバリアント { $path }
replay-report-train-curve = 反復ごとのトレーニングスコア
replay-report-train-iterations = 反復
replay-report-train-col-train = { $agent } トレーニング
replay-report-train-col-holdout = { $agent } 検証
replay-report-train-col-kept = 採用
replay-report-train-col-reason = 理由
replay-report-train-col-rationale = 根拠
replay-report-train-diff = 開始バリアントと比べた最良のバリアント
replay-report-train-binary = バイナリファイル(表示しません)
replay-report-train-unchanged = 最良のバリアントは開始バリアントです
cli-replay-error-variant-layout = バリアント { $path } を拒否しました: { $reason }
cli-replay-error-bad-train-config = トレーニングのオプションが無効です: { $reason }
cli-replay-error-baseline-failed = ベースラインの再生でスコアが得られませんでした: { $reason }
cli-replay-error-train-not-resumable = トレーニングを再開できません: { $reason ->
       [no-setup] train.json は --resume より古く、設定が記録されていません
       [older-format] train.json は古いバージョンで書かれており、このバージョンではスコアを読み込めません
       [scenario-differs] シナリオがトレーニング時と異なります
       [train-range-differs] トレーニング範囲が記録と異なります
       [holdout-range-differs] 検証範囲がトレーニング時と異なります
       [start-variant-differs] 開始バリアントがトレーニング時と異なります
       [judge-differs] 採点者がトレーニング時と異なります
       [judge-samples-differ] 採点者のサンプル数がトレーニング時と異なります
       [final-judge-samples-differ] 最終デッキの採点者のサンプル数がトレーニング時と異なります
       [rubric-differs] ルーブリックがトレーニング時と異なります
       [pins-frozen-in-training] トレーニングはピンを固定していました: --keep-pins を付けて再開してください
       [pins-adopted-in-training] トレーニングはライブラリのピンを採用していました: --keep-pins を付けずに再開してください
       [train-base-differs] トレーニング範囲の開始チェックポイントが記録と異なります
       [holdout-base-differs] 検証範囲の開始チェックポイントがトレーニング時と異なります
       [agents-differ] エージェントがトレーニング時と異なります
       [baseline-scores-missing] ベースラインのスコアがありません
       [scores-mismatch] スコアがエージェントと一致しません
       [note-missing] メモ { $path } がありません
      *[best-variant-changed] 最良のバリアント { $path } が採用後に変更されています
    }
cli-replay-error-unknown-cost = { $turns }件のターンまたは呼び出しのコストが不明です。続けるには --allow-unknown-cost を指定してください
cli-replay-error-optimizer-wrote-outside = オプティマイザーがバリアントフォルダーの外の { $path } を変更しました。トレーニングを停止しました
cli-replay-error-optimizer-failed = オプティマイザーが失敗しました: { $message }
cli-replay-error-child-io = { $program } の出力を読み取れません: { $message }
cli-replay-error-guard-too-many-files = { $root } にはトレーニング中に監視する項目が { $limit }件を超えています
cli-replay-error-judge-samples-too-few = 学習には最終デッキの評価サンプルが2つ以上必要です（{ $samples }つではなく）
cli-replay-error-base-step-failed = ベース実行 { $path } のステップ { $step } は失敗しています。そこから再開できません
cli-cmd-replay-train = 指示とパックのバリアントをトレーニングします。オプティマイザーが提案し、再生と審査が採点します
cli-arg-replay-train-base = 両方の範囲が再開に使うチェックポイントを持つ、以前の実行のエージェントフォルダー
cli-arg-replay-train-train = バリアントをトレーニングするステップ: 23..60、23、23..
cli-arg-replay-train-holdout = バリアントが後退しないことを確かめるために取り分けるステップ
cli-arg-replay-train-iterations = ベースライン後の最大反復回数
cli-arg-replay-train-max-cost = USD でのコスト上限。達したら新しい反復を始めません
cli-arg-replay-train-out = トレーニングのフォルダー。既定: シナリオの隣の train/
cli-arg-replay-train-variant = 開始バリアントのフォルダー(instructions/ と packs/)。既定: 組み込みの指示
cli-arg-replay-train-optimizer = オプティマイザーのコマンド。シェルの行のように分割しますが、シェルでは実行しません。既定: claude -p
cli-arg-replay-train-optimizer-timeout = 提案ごとにオプティマイザーに与える時間(秒)
cli-arg-replay-train-final-judge-samples = 各範囲の最終デッキへの評価者の呼び出し回数、平均を取ります（2以上）
cli-arg-replay-train-allow-unknown-cost = 一部の呼び出しがコストを報告しなくてもトレーニングを続ける
cli-arg-replay-train-resume = 出力フォルダーにあるトレーニングを再開し、完了して評価済みの実行を再利用します
cli-replay-train-done = トレーニングを { $dir } に書き込みました。反復: { $iterations }、最良のバリアント: { $best }、既知のコスト: { $cost } USD、コスト不明の呼び出し: { $unknown }
cli-replay-error-bad-optimizer-command = オプティマイザーのコマンド「{ $text }」が無効です: { $message }
cli-replay-error-optimizer-not-found = オプティマイザーのプログラム { $program } が見つかりません
