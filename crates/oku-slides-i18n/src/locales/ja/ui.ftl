# アプリのインターフェイス（React）。ui/src/i18n.ts が「messages」リクエストで読み込む。
ui-loading = 読み込み中…

## ドキュメント

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · レイアウトパック
   *[other] { $name } · ウィジェットパック
}
ui-title-rename = プレゼンテーション名を変更
ui-title-field = プレゼンテーションのタイトル
ui-status-unsaved = 未保存の変更あり
ui-status-saved = 保存済み
ui-status-never-saved = 未保存
ui-caption-pack = { $kind ->
    [layouts] { $count ->
        [one] レイアウト { $count }個
       *[other] レイアウト { $count }個
    }
   *[other] { $count ->
        [one] ウィジェット { $count }個
       *[other] ウィジェット { $count }個
    }
} · { $status }
ui-caption-slides = { $count ->
    [one] スライド { $count }枚
   *[other] スライド { $count }枚
} · { $status }
ui-warnings-count = { $count ->
   *[other] 警告 { $count }件
}
ui-warnings-more = { $count ->
   *[other] ほかに警告 { $count }件
}
ui-warnings-entry = { $slide }：{ $text }
ui-warnings-entry-deck = プレゼンテーション：{ $text }
ui-confirm-quit-pack = 変更したパックを保存せずに終了しますか？
ui-confirm-quit-theme = 変更したテーマを保存せずに終了しますか？
ui-confirm-quit-read-only-theme = { $theme } はここでは保存できません。このタブを閉じて変更を失いますか？
ui-confirm-update-opener = 「{ $deck }」をパック「{ $pack }」のこのバージョンに更新しますか？
ui-confirm-update-opener-copy = 「{ $deck }」をコピー「{ $pack }」に切り替えますか？
ui-confirm-update-opener-theme = 「{ $deck }」をテーマ「{ $pack }」のこのバージョンに更新しますか？
ui-close-writes-pending = このタブはまだ保存中です。少ししてからもう一度閉じてください。
ui-confirm-close-writes-pending = このタブはまだ保存中です。それでも閉じて、保存されていない内容を失いますか？
ui-confirm-close-writes-pending-linked = このタブはまだ保存中です。次のパックのタブも保存されないまま一緒に閉じます: { $tabs }。それでも閉じて、保存されていない内容を失いますか？
ui-confirm-close-tab-writes-pending = 「{ $tab }」はまだ保存中です。それでも閉じて、保存されていない内容を失いますか？
ui-confirm-quit-read-only-pack = { $pack } はここでは保存できません。このタブを閉じて変更を失いますか？変更を残すには、エージェントに新しいパックとして保存するよう依頼してください。
ui-confirm-discard-ok = 保存せずに閉じる
ui-confirm-update-ok = 更新
ui-confirm-update-later = 後で

## トースト

ui-toast-copied = コピーを保存しました
ui-toast-field-gone = 編集中のフィールドはもう存在しません。入力内容は失われました。
ui-toast-edit-replaced = 編集中にこのテキストが変更されました。あなたの版で置き換えました。取り消すと、もう一方に戻ります。

## ツールバー

ui-toolbar-undo = 取り消す
ui-toolbar-undo-label = 取り消す：{ $label }
ui-toolbar-redo = やり直す
ui-toolbar-redo-label = やり直す：{ $label }
ui-divider-pile = スライド一覧の幅
ui-divider-notes = エージェントのスレッドの幅
ui-toolbar-theme = テーマ
ui-toolbar-finish = 完了
ui-pack-deck-only = このプレゼンテーションにのみ保存されます
ui-toolbar-open = 開く
ui-menu = メニュー
ui-menu-new-widget-pack = 新しいウィジェットパック
ui-menu-new-layout-pack = 新しいレイアウトパック
ui-menu-new-theme = 新しいテーマ
ui-toolbar-add-label = スライドに追加
ui-side-packs = プレゼンテーションのパック
ui-side-packs-update = プレゼンテーションのパック（更新があります）
ui-side-panel = サイドパネル
ui-side-fold = サイドパネルを折りたたむ
ui-side-unfold = サイドパネルを展開
ui-toolbar-history = 履歴を表示
ui-toolbar-thumbs-show = サムネイルを表示
ui-toolbar-thumbs-hide = サムネイルを隠す
ui-toolbar-remove-slide = スライドを削除
ui-toolbar-remove-hint = スライド { $n } · ⌘Z で取り消し

## 取り消しラベル

ui-undo-add-widget = 「{ $name }」を追加
ui-undo-new-slide = 新規スライド：{ $name }
ui-undo-move-slide = スライドを移動
ui-undo-remove-slide = スライドを削除
ui-undo-remove = 削除
ui-undo-paste = ペースト
ui-undo-place-on-grid = グリッドに配置
ui-undo-move-on-grid = グリッド上で移動
ui-undo-resize-on-grid = グリッド上でサイズ変更
ui-undo-change-anchor = アンカーを変更
ui-undo-move = 移動
ui-undo-resize = サイズ変更
ui-undo-edit-slide = スライドを編集
ui-undo-rename-pack = パック名を変更
ui-undo-rename-deck = プレゼンテーション名を変更

## スライド一覧

ui-pile-slides = スライド
ui-pile-layouts = レイアウト
ui-pile-add-slide = 新規スライド
ui-pile-drag-hint = ドラッグで移動 · ⌥↑ ⌥↓
ui-slide-alt = スライド { $n }

## ステージ

ui-stage-rendering = レンダリング中…
ui-stage-elements = スライドの要素
ui-stage-fields = スライドのフィールド
ui-stage-edit-text = テキストを編集
ui-stage-hint-plain = Enter または Tab で次へ · Esc でキャンセル
ui-stage-hint-rich = Tab で次へ · ⌘ Enter で確定 · 「- 」で箇条書き · 「# 」で見出し · ⌘B 太字、⌘I 斜体、⌘K リンク
ui-field = { $kind ->
    [title] タイトル
    [subtitle] サブタイトル
    [kicker] キッカー
    [text] テキスト
    [body] 本文
    [author] 著者
    [date] 日付
    [organization] 組織
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] テキスト
    [card] カード
    [image] 画像
    [shape] 図形
    [chart] グラフ
    [table] 表
    [stack] スタック
   *[other] { $kind }
}
ui-grid-cell = 列 { $cols } · 行 { $rows }
ui-ghost-zone = ゾーン

## スライドノート

ui-notes = スライドツール
ui-stepper-less = { $label }：1つ減らす
ui-stepper-more = { $label }：1つ増やす
ui-list-item = 項目
ui-list-add = { $item }を追加
ui-list-remove = { $item }を削除
ui-list-move = { $item }を移動
ui-list-full = リストがいっぱいです（{ $max }）
ui-list-data-header = リストのデータ
ui-list-data-shared = { $count }個のビューで共有
ui-list-data-bind = データ
ui-list-data-read-only = クエリから：読み取り専用
ui-list-cell-refused = この値はこのフィールドに合わないため、スライドのここには何も表示されません。編集して修正してください。
ui-list-cell-refused-query = この値はこのフィールドに合わないため、スライドのここには何も表示されません。値はクエリで決まります。
ui-list-cell-refused-unread = この値はこのフィールドに合わず、長すぎるためここには表示できません。
ui-list-cell-refused-empty = （拒否された値）
ui-list-cell-refused-asset = このファイルはこのフィールドに合わないため、スライドのここには何も表示されません。
ui-list-cells-refused-more = { $count ->
   *[other] ほかに{ $count }個のセルが合いません
}
ui-undo-list-move = { $item }を移動
ui-agent-color-other = その他の色
ui-agent-thread = エージェント
ui-agent-new-conversation = 新しい会話
ui-agent-undo-turn = このターンを取り消す
ui-agent-detach = エージェントを別ウィンドウで開く
ui-agent-attach = エージェントをメインウィンドウに戻す
ui-agent-window-empty = このタブにはエージェントがありません
ui-agent-kept-in-draft = 書き込み先がありません：テキストは下書きに残しました
ui-agent-panel-missing = エージェントの準備ができていません：テキストは下書きに残しました
ui-agent-md-table = スクロールできる表
ui-draft = 下書き
ui-draft-send = エージェントに送信
ui-draft-send-title = エージェントに送信 (⌘↩)
ui-draft-discard = 破棄
ui-pasted-image = { $type } { $size }
ui-draft-attachments = 添付ファイル
ui-draft-remove-image = この画像を削除
ui-attachment-remove = { $name } を削除
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name } は空です。
ui-attach-too-large = { $name } は上限の { NUMBER($mb) }MB を超えています。
ui-attach-too-many-images = 下書きにはこれ以上画像を追加できません（{ $max }）。
ui-attach-too-many-documents = 下書きにはこれ以上文書を追加できません（{ $max }）。
ui-attach-not-ready = 添付の準備がまだできていません。少ししてからもう一度お試しください。
ui-attach-too-many-files = 一度に添付するファイルが多すぎます（上限は{ $max }個）。
ui-image-drop-insecure = このページでは画像を配置できません。アプリまたはローカルアドレスから開いてください。
ui-image-drop-too-large = これらの画像は合計で上限の { NUMBER($mb) }MB を超えています。
ui-image-drop-no-room = このスライドには画像を置く場所がありません。
ui-image-drop-not-image = スライドにドロップできるのは PNG、JPEG、GIF、WebP 画像のみです。
ui-image-drop-shrunk = { $count }枚の画像をサイズ上限に収まるよう縮小しました。
ui-image-drop-animated = { $name } はアニメーション画像で、上限の { NUMBER($mb) }MB を超えています。縮小すると最初のフレームしか残りません。
ui-image-drop-unreadable = { $name } を画像として読み込めません。
ui-attach-files = ファイルを添付
ui-draft-send-needs-text = この画像をどうするか指示してください
ui-agent-state-idle = エージェント
ui-agent-state-starting = エージェントを起動中…
ui-agent-state-working = エージェントが作業中…
ui-agent-dock = 進行中
ui-agent-jump = ↓ 現在のターン
ui-agent-tool-input = 引数
ui-agent-tool-output = 結果
ui-agent-sheet = エージェントの質問
ui-agent-sheet-keys = 1–4 選択 · Enter 確定 · E 編集 · Esc 取り消し
ui-agent-variants = バリエーション
ui-agent-drawer-keys = クリックまたは 1–4 · Esc で閉じる
ui-agent-confirm = エージェントの確認

## 音声入力

ui-dictation = 音声入力
ui-dictation-start = 音声入力
ui-dictation-start-title = 音声入力（⌘D）
ui-dictation-type = エージェントに書く
ui-dictation-type-title = エージェントに書く（⌘K）
ui-dictation-agent-stop = エージェントを停止（⌘⇧D または Esc）
ui-dictation-agent-working = エージェントが作業中…
ui-dictation-agent-working-hint = ⌘⇧D または Esc で停止
ui-dictation-finish = 音声入力を終了
ui-dictation-finish-title = 終了（⌘D）
ui-dictation-finish-send-title = 終了して送信（⌘D）
ui-dictation-cancel = キャンセル
ui-dictation-preparing = 音声入力を準備中…
ui-dictation-heard-nothing = 何も聞き取れませんでした：もう少しマイクに近づいて話してください
ui-dictation-to-cursor = カーソル位置に挿入
ui-dictation-to-draft = 下書きへ
ui-dictation-downloading = { $name } モデルをダウンロード中
ui-dictation-download-progress = { $percent }% · { $total } 中 { $received } · 初回のみ
ui-dictation-listening = 聞き取り中 · { $time }
ui-dictation-transcribing = 最後の文を文字起こし中…
ui-dictation-stop-in = { $duration } 後に停止
ui-dictation-speak = 話してください。ここにテキストが表示されます…
ui-dictation-auto-stop = { $duration } 無音が続くと停止
ui-dictation-to-download = { $size } のダウンロードが必要
ui-dictation-settings = 設定
ui-dictation-language-auto = 自動検出
ui-dictation-model-unavailable = この言語には非対応
ui-dictation-api-key-missing = { $var } が設定されていません
ui-hands-free-on = ハンズフリーで聞き取り中
ui-hands-free-pause = ハンズフリーの聞き取りを一時停止または再開（⌘D）
ui-hands-free-paused = ハンズフリーは一時停止中
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) } 秒
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## テンプレートピッカー

ui-picker-new-slide = 新規スライド
ui-picker-set-mine = { $name } · マイ
ui-picker-set-received = { $name } · 受信
ui-picker-keys = ← → で切り替え · Enter で追加 · Esc で閉じる
ui-picker-close = 閉じる
ui-picker-list = レイアウト
ui-widget-picker-filter = 名前、ラベル、説明で絞り込む
ui-widget-picker-empty = 「{ $query }」に一致するウィジェットはありません。
ui-widget-picker-list = ウィジェット
ui-widget-picker-keys = 矢印キーで移動 · Enter で追加 · Esc で閉じる

## グラフ

ui-chart-panel = グラフ
ui-chart-kinds = グラフの種類
ui-chart-kind = { $kind ->
    [line] 折れ線
    [pie] 円
    [scatter] 散布
    [radar] レーダー
    [waterfall] ウォーターフォール
   *[bar] 棒
}
ui-chart-no-data = このグラフにはデータ表がありません。
ui-chart-options = グラフのオプション
ui-chart-stack = 積み上げ
ui-chart-waterfall-hint = 合計バーにするには「合計」にチェックを入れます。
ui-chart-waterfall-hint-colors = バーの色は行の末尾で選べます。
ui-chart-colors = 系列の色
ui-chart-color-of = { $name } の色
ui-chart-color-auto = 自動
ui-chart-color-pick = 色 { $n }
ui-chart-row-color-header = バーの色
ui-chart-row-color-of = { $row }行目のバーの色
ui-chart-column-name = 列 { $col } の名前
ui-chart-remove-column = 列を削除
ui-chart-cell = 行 { $row }、列 { $col }
ui-chart-remove-row = 行を削除
ui-chart-add-row = 行
ui-chart-add-column = 列
ui-chart-series = 系列 { $n }

## 表

ui-table-panel = 表
ui-table-options = 表のオプション
ui-table-header-row = 見出し行
ui-table-header-column = 最初の列を見出しにする
ui-table-striped = 縞模様の行
ui-table-alignment = 列の配置
ui-table-align-of = { $name }の配置
ui-table-align = { $align ->
    [start] 先頭
    [center] 中央
    [end] 末尾
   *[auto] 自動
}
ui-table-column = 列 { $n }
ui-table-no-data = この表にはデータがありません。
ui-show-as = 表示形式
ui-show-as-table = 表として表示
ui-show-as-chart = グラフとして表示

## ファイル

ui-file-open-prompt = 開くファイルのパス（.oku-slides.pdf、.json または .pptx）
ui-file-filter-presentations = プレゼンテーション
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = 名前を付けて保存（フルパス）

## タブ

ui-tabs = 開いているプレゼンテーション
ui-tab-new = 新しいタブ
ui-tab-close = タブを閉じる
ui-tab-unsaved = 未保存の変更
ui-tab-kind-pack = { $title }, パック{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, テーマ{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = テーマ
ui-preview-theme = プレビューのテーマ
ui-preview-label = プレビュー:
ui-preview-span = プレビューの枠
ui-preview-span-full = 全幅
ui-preview-span-half = 半分
ui-preview-span-third = 3分の1
ui-tab-move-new-window = 新しいウィンドウに移動
ui-tab-move-to = ウィンドウ { $n } に移動
ui-tab-close-others = ほかのタブを閉じる
ui-close-cancel = キャンセル
ui-disk-replaced-question = { $file } はディスク上で別のプレゼンテーションに置き換えられました。
ui-disk-replaced-overwrite = 上書き
ui-disk-replaced-save-as = 名前を付けて保存…
ui-same-deck-question = { $file } は、タブ「{ $title }」で開いているプレゼンテーションの別バージョンです。
ui-same-deck-merge = そのタブに統合
ui-same-deck-apart = 別に開く
ui-history = 履歴
ui-history-version = { $date } のバージョン
ui-history-restore = 復元
ui-history-close = 履歴を閉じる
ui-history-anonymous = 匿名
ui-history-slider = プレゼンテーションのバージョン
ui-history-removed-since = その後削除
ui-history-changed-since = その後変更
ui-history-added-since = その後追加されたスライド: { $count }
ui-help = ヘルプ
ui-help-caption = スライド { $index } / { $count } · 読み取り専用
ui-slide-previous = 前のスライド
ui-slide-next = 次のスライド
ui-present = プレゼンテーション
ui-present-slide = スライド { $index } / { $count }
ui-present-screen = フルスクリーンで発表
ui-help-close = ヘルプを閉じる
ui-help-search = ヘルプを検索
ui-help-search-placeholder = 検索…
ui-help-search-empty = 結果なし
ui-help-search-count = { $count }件
ui-widgets-common = 共通
ui-widgets-new = 新規ウィジェット
ui-widgets-name = ウィジェット名（小文字、数字、ハイフン）
ui-layouts-name = レイアウト名（小文字、数字、ハイフン）
ui-widgets-name-taken = この名前はすでに使われています
ui-widgets-name-letter = 名前は英字で始める必要があります
ui-widgets-empty = このパックにはまだウィジェットがありません。
ui-layouts-new = 新規レイアウト
ui-layouts-empty = このパックにはまだレイアウトがありません。
ui-confirm-delete-ok = 削除
ui-widgets-preview = ウィジェットのプレビュー
ui-widgets-no-preview = プレビューなし
ui-widgets-field-bound = プレゼンテーションにリンク：ここでは読み取り専用
ui-widgets-source = ソースコード
ui-widgets-settings-tab = 設定
ui-widgets-unsaved = 未保存
ui-widgets-in-error = エラーのあるウィジェット
ui-widgets-none-in-error = エラーのあるウィジェットはありません
ui-widgets-open = ウィジェット { $name } を開く
ui-widgets-delete-named = { $name } を削除
ui-widgets-confirm-delete = ウィジェット「{ $name }」を削除しますか?
ui-layouts-confirm-delete = レイアウト「{ $name }」を削除しますか?
ui-pile-menu = { $name } の操作
ui-pile-menu-rename = 名前を変更
ui-pile-menu-delete = 削除
ui-pile-menu-duplicate = 複製
ui-pack-pile-hint = ドラッグで移動 · ⌥↑ ⌥↓ · ダブルクリックまたは F2 で名前を変更
ui-theme-name = テーマ名
ui-theme-unsaved = テーマの変更は未保存
ui-widgets-removed-by-agent = エージェントがウィジェット { $name } を削除しました。
ui-layouts-removed-by-agent = エージェントがレイアウト { $name } を削除しました。

## インポート

ui-import-title = PowerPoint プレゼンテーションをインポート
ui-import-mode = インポート方法
ui-import-hifi = 忠実なコピー
ui-import-hifi-note = このプレゼンテーション用のテーマとレイアウトで、元の見た目を保ちます。
ui-import-retrofit = 自分のレイアウトを使う
ui-import-retrofit-note = ライブラリのレイアウトパックとテーマでスライドを作り直します。
ui-import-layout-packs = レイアウトパック
ui-import-theme-default = 既定のテーマ
ui-import-no-packs = ライブラリにレイアウトパックがありません。
ui-import-tune = エージェントで微調整
ui-import-tune-note = エージェントが各スライドを元のものと比べ、ずれを直します。
ui-import-tune-note-retrofit = エージェントが各スライドを元のものと比べ、レイアウトで表せない図形のためにウィジェットを作ります。
ui-import-tune-unavailable = 使用できるエージェントがありません：{ $reason }
ui-import-submit = インポート
ui-import-busy = インポート中…
ui-import-dismiss-waiting = 待機中のファイルをスキップ（{ $count }）
ui-update-available = Oku Slides { $version } が利用可能です。
ui-update-install = インストールして再起動
ui-update-see-release = リリースを見る
ui-update-later = 後で
ui-update-notice-close = 閉じる
ui-update-installing = アップデートをダウンロード中… { $percent }%
ui-update-downloading = アップデートをダウンロード中…
ui-update-up-to-date = Oku Slides は最新です。
ui-update-check = アップデートを確認…
ui-about = Oku Slides について
ui-about-version = バージョン { $version }
ui-about-changelog = 新機能
ui-about-breaking = 互換性なし
ui-about-close = 閉じる

ui-shortcut-theme = テーマ, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = エージェント向けガイド
ui-guides-edit = 編集のしかた
ui-guides-use = 使い方
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = 内蔵
ui-guides-origin-local = 自分用
ui-guides-origin-received = 受信
ui-guides-approve = このガイドを承認
ui-guides-awaiting = 承認するまでエージェントには送られません。
ui-guides-awaiting-mixed = 承認するには、これらのガイドへの編集を取り消すか、承認待ちのガイドを書き直すか空にしてください。
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = このデッキにはパックまたはテーマが含まれています
ui-received-intro = それぞれの内容を確認してください。確認するまで、ライブラリには何も追加されず、ガイドもエージェントに渡りません。
ui-received-offline = パックとテーマはあなたのファイルやネットワークを読み取れません。
ui-received-add = マイライブラリに追加
ui-received-approve = ガイドを承認
ui-received-dismiss = OK
ui-received-later = あとで
ui-received-install = ライブラリに追加されます
ui-received-kind-widgets = ウィジェット
ui-received-kind-layouts = レイアウト
ui-received-kind-theme = テーマ
ui-received-relation-new-pack = 新しいパック
ui-received-relation-new-version = 新しいバージョン
ui-received-relation-held = すでにライブラリにあります
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = 名前空間: { $namespace }
ui-received-items = 内容: { $names }
ui-received-more = { $names } ほか{ $count }件
ui-received-requires = 必要: { $names }
ui-received-tokens = トークン: { $names }
ui-received-fonts = フォント: { $names }
ui-received-profiles = レイアウトプロファイル{ $count }件
ui-received-code = Typstコード: { NUMBER($kb) } KB
ui-trace-gone = この要素はもう存在しません
ui-inspector = インスペクター
ui-inspector-data = データ
ui-inspector-no-theme = テーマなし
ui-inspector-offer = エージェントからの提案
ui-data-pane = データ
ui-data-pane-close = データを閉じる
ui-data-pane-resize = データのサイズを変更
ui-data-pane-maximize = データを拡大
ui-data-pane-restore = データを縮小
ui-data-shared-by = { $count }個のビューで共有
ui-data-tab = データ
ui-data-add = データを追加
ui-data-rename = 名前を変更
ui-data-remove = 削除
ui-data-column-type = 列の型
ui-data-type-text = テキスト
ui-data-type-number = 数値
ui-data-type-integer = 整数
ui-data-type-bool = はい/いいえ
ui-data-type-date = 日付
ui-data-views = { $count }件のビュー
ui-data-unused = 未使用
ui-data-size = 列: { $columns } · 行: { $rows }
ui-data-page = { $total }行中 { $first }–{ $last }行
ui-data-previous = 前の行
ui-data-next = 次の行
ui-data-open = データを開く
ui-data-add-query = クエリを追加
ui-data-kind-manual = 手入力
ui-data-kind-query = クエリ
ui-data-state-pending = 計算中…
ui-data-state-ready = 完了
ui-data-state-failed = 失敗
ui-data-query-sql = SQL クエリ
ui-data-query-apply = 適用
ui-data-query-inputs = 読み込むデータ:
ui-data-query-edit = クエリを編集
ui-data-tags-title = タグ
ui-data-tags-add = このバージョンにタグを付ける
ui-data-tags-name = タグ名
ui-data-tags-remove = タグ「{ $name }」を削除
ui-data-tags-previous = PREVIOUS が読むタグ
ui-data-tags-unreadable = ここには履歴がありません
ui-themes = テーマ
ui-offer-open = 開く：{ $title }
ui-offer-settings = 提案された設定：{ $title }
ui-knowledge-awaiting = このデッキには、まだ承認していないナレッジファイルが{ $count }件あります: エージェントはそれらを読めません。
ui-knowledge-review = 確認…
ui-knowledge-over-limit = ナレッジベースが上限を超えています ({ $limits })。ファイルを削除することでのみ上限内に戻せます: エージェントにいくつか削除するよう依頼してください。
ui-knowledge-limit-too-many-files = ファイルが多すぎる
ui-knowledge-limit-file-too-large = 大きすぎるファイルがある
ui-knowledge-limit-total-too-large = 合計サイズが大きすぎる
ui-knowledge-dialog-title = 受信したナレッジ
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = 表示
ui-knowledge-hide = 非表示
ui-knowledge-hidden-chars = 隠し文字{ $count }個を ⟨U+…⟩ の形で表示しています。
ui-knowledge-approve = 承認
ui-knowledge-too-large = このファイルは大きすぎて承認できません。削除してください。
ui-knowledge-more = ほかに{ $count }件のファイルが一覧に表示されていません。
ui-knowledge-close = 閉じる
ui-knowledge-link-broken = このファイルはナレッジベースにありません。
ui-knowledge-tree-label = ナレッジファイル
ui-knowledge-empty = このプレゼンテーションにはまだナレッジがありません。
ui-knowledge-awaiting-badge = 承認待ち
ui-knowledge-file-gone = { $path } はナレッジベースから削除されました。
ui-knowledge-trace-gone = このファイルはもうナレッジベースにありません
ui-knowledge-truncated = このファイルの残り（{ NUMBER($kb) } KB）は表示されていません。
ui-knowledge-in-history = 履歴の閲覧中はナレッジベースを利用できません。
ui-knowledge-header-invalid = このファイルのフロントマターを読み取れません。元のテキストを表示しています。
ui-markdown-failed = このテキストを表示できませんでした。
ui-markdown-link-blocked = このリンクはここからは開けません。
ui-knowledge-close-file = ファイルを閉じる
ui-knowledge-open-files = 開いているファイル
ui-knowledge-header-type = 種類
ui-knowledge-header-status = ステータス
ui-knowledge-header-tags = タグ
ui-knowledge-header-generated = 生成
ui-knowledge-header-verified = 検証済み
ui-knowledge-header-stale = 古い情報
ui-knowledge-header-sources = ソース
ui-knowledge-tab-title = { $name } — ナレッジ
ui-data-canvas-tab-title = { $name } — データ
ui-knowledge-open = ナレッジベース
ui-knowledge-open-failed = ナレッジベースを表示できませんでした。
ui-tab-open-data-canvas = データキャンバス
ui-data-canvas-in-history = デッキは履歴を表示中です。履歴を閉じるとデータキャンバスが戻ります。
ui-data-canvas-graph-failed = データグラフを読み込めませんでした。
ui-data-canvas-reveal-failed = スライドを表示できませんでした。
ui-data-canvas-previous = 前のバージョン
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = データグラフ
ui-data-canvas-aria-node = Enter または Space キーでノードを選択します。
ui-data-canvas-aria-edge = Enter または Space キーでリンクを選択します。
ui-data-canvas-controls = キャンバスの操作
ui-data-canvas-zoom-in = 拡大
ui-data-canvas-zoom-out = 縮小
ui-data-canvas-fit = 全体を表示
ui-data-canvas-minimap = 全体マップ
ui-data-canvas-derive = 新しい派生データ
ui-data-canvas-derive-more = ほかに選択中: { $count }
ui-data-canvas-expand = グリッドを常に表示
ui-data-canvas-columns = 列
ui-data-picker-title = どのデータ?
ui-data-picker-keys = ↑ ↓ で移動 · Enter で選択 · Esc でキャンセル
ui-data-picker-list = デッキのデータ
ui-data-picker-new = 新しいデータ
ui-data-picker-failed = デッキのデータを読み込めませんでした。
ui-data-picker-old-chart = このプレゼンテーションの Base パックはデータより古いバージョンです。このグラフのデータを選ぶには、プレゼンテーションのパックで更新してください。
