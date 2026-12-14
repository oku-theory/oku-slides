op-slide-not-found = スライドが見つかりません：{ $subject }
op-element-not-found = 要素が見つかりません：{ $subject }
op-duplicate-id = 識別子はすでに使用されています：{ $subject }
op-index-out-of-range = 位置が範囲外です
op-invalid-value = { $subject } の値が無効です
op-invalid-value-because = { $subject } の値が無効です：{ $reason }
op-value-no-value = パラメーターに値がありません
op-value-grid-tracks = グリッドの列と行は 1～24 です
op-value-bad-item-id = 項目 ID は「/」を含まない空でないテキストです
op-value-missing-item-id = 各項目には ID が必要です
op-value-too-deep = 要素の入れ子が深すぎます
op-value-empty-path = パスが空です
op-value-not-text = テキストまたは null が必要です
op-value-empty-frame = 幅と高さは 0 より大きくなければなりません
op-value-blocks-off-grid = フロースロットはスライドが配置するため、グリッドを使うと隠れてしまいます。先に各要素を空いているスロットへ移してください
op-value-outside-grid = セルがグリッドの外にあります
op-value-not-tokens = オブジェクトまたは null が必要です
op-value-not-a-slot = このパラメーターはスロットではありません
op-value-out-of-bounds = 数値が許容範囲外です
op-value-unreadable = 値が想定された形式ではありません
op-value-valign = top、middle、bottom のいずれかが必要です
op-value-weight = 100 から 900 までの整数が必要です
op-value-path = パスは M、L、C、Q、Z の各コマンドとその数値で構成され、M で始まります
knowledge-path-empty = パスが空です
knowledge-path-not-absolute = パスは / で始める必要があります
knowledge-path-bad-segment = 空のセグメント、ドットで終わるセグメント、または a-z、0-9、ドット、アンダースコア、ハイフン以外の文字を使うセグメントがあります
knowledge-path-dot-segment = セグメントをドットで始めることはできません
knowledge-path-reserved = セグメントがシステムの予約名です
knowledge-path-too-deep = パスのセグメントが多すぎます
knowledge-path-too-long = パスが長すぎます
knowledge-path-not-markdown = ファイル名は .md で終わる必要があります
knowledge-frontmatter-missing = ファイルは --- で囲まれたヘッダーブロックで始まる必要があります
knowledge-frontmatter-unterminated = ヘッダーブロックに閉じの --- がありません
knowledge-frontmatter-too-large = ヘッダーブロックが大きすぎます
knowledge-frontmatter-not-yaml = ヘッダーが有効な YAML ではありません
knowledge-frontmatter-not-mapping = ヘッダーは文字列キーのマッピングである必要があります
knowledge-frontmatter-duplicate-key = ヘッダーにキー「{ $key }」が2回現れています
knowledge-frontmatter-alias = ヘッダーでは YAML のアンカーとエイリアスを使えません
knowledge-frontmatter-tag = ヘッダーでは YAML のタグを使えません
knowledge-frontmatter-too-deep = ヘッダーの入れ子が深すぎます
knowledge-frontmatter-after-document-end = ヘッダーの YAML 文書終端 ... の後にテキストがあります
knowledge-frontmatter-flow-mapping = ヘッダーは1行に1キーのブロックマッピング1つで、`...` 終端を含まない必要があります
knowledge-frontmatter-type-missing = ヘッダーには空でない type が必要です
knowledge-frontmatter-bad-timestamp = ヘッダーの値「{ $key }」はオフセット付きの RFC 3339 日時である必要があります
knowledge-frontmatter-not-allowed = キー「{ $key }」はこのファイルのヘッダーでは使えません
knowledge-reason-not-found = このパスにファイルがありません
knowledge-reason-exists = このパスにはすでにファイルがあります
knowledge-reason-id-missing = 新しいファイルには ID が必要です
knowledge-reason-id-invalid = ファイル ID は小文字の16進数32桁です
knowledge-reason-id-taken = この ID はすでに別のファイルが使っています
knowledge-reason-id-mismatch = このパスのファイルは別の ID を持っています
knowledge-reason-edit-empty-old = 置換する文字列は空にできません
knowledge-reason-edit-no-match = 置換する文字列がファイルにありません
knowledge-reason-edit-ambiguous = 置換する文字列がファイル内に複数あります
knowledge-reason-too-many-files = バンドルのファイルが多すぎます
knowledge-reason-file-too-large = ファイルが大きすぎます
knowledge-reason-total-too-large = バンドルが大きすぎます
knowledge-reason-over-limit = ナレッジベースが上限を超えています: ファイルを削除することでのみ上限内に戻せます
knowledge-no-text-layer = このPDFにはテキストレイヤーがありません（スキャン画像です）: テキスト付きで書き出すか、テキストを貼り付けてください
knowledge-legacy-format = この古いOffice形式は読み込めません: .pptx、.docx、.xlsxで保存してください
knowledge-document-encrypted = この文書はパスワードで保護されています: 保護されていないコピーを保存してください
knowledge-unsupported-document = この種類の文書は取り込めません: PDF、DOCX、PPTX、XLSX、ODS、Markdown、テキストのいずれかです
knowledge-document-damaged = この文書は破損していて読み込めません
knowledge-document-type-mismatch = このファイルの内容は名前と一致しません
knowledge-document-too-large = この文書は大きすぎて取り込めません
op-knowledge = ナレッジファイル { $path }: { $reason }
op-unknown-widget = 不明なウィジェット：{ $subject }
op-unknown-namespace = このデッキにはパック { $pack } がありません。
op-pack-required = パック { $pack } は { $by } に必要です。先にそちらを削除してください。
op-pack-in-use = パック { $pack } はまだ { $count }個の項目で使われています。
op-pack-requirement-missing = パック { $pack } には { $required } が必要ですが、このデッキにはありません。
op-base-required = すべてのデッキは基本のウィジェットパックを保持します。
op-pack-kind-conflict = このデッキには、もう一方の種類（ウィジェットまたはレイアウト）のパック { $pack } がすでにあります。
op-theme-cycle = テーマが循環して互いを拡張しています：{ $chain }。
op-theme-closure = このデッキに固定されたテーマが、そのテーマと親テーマに正確に一致しません（{ $namespace }）。
op-unknown-param = 不明なパラメーター：{ $subject }
op-param-type-because = { $subject } の値が無効です：{ $reason }
op-param-shape-text = { $nullable ->
    [yes] テキストまたは null が必要です
   *[no] テキストが必要です
}
op-param-shape-choice = { $nullable ->
    [yes] その値のいずれかまたは null が必要です
   *[no] その値のいずれかが必要です
}
op-param-shape-paragraphs = { $nullable ->
    [yes] 段落のリストまたは null が必要です
   *[no] 段落のリストが必要です
}
op-param-shape-elements = { $nullable ->
    [yes] 要素のリストまたは null が必要です
   *[no] 要素のリストが必要です
}
op-param-shape-flag = { $nullable ->
    [yes] 真偽値または null が必要です
   *[no] 真偽値が必要です
}
op-param-shape-number = { $nullable ->
    [yes] 数値または null が必要です
   *[no] 数値が必要です
}
op-param-shape-bounded-number = { $nullable ->
    [yes] 範囲内の数値または null が必要です
   *[no] 範囲内の数値が必要です
}
op-param-shape-grid = { $nullable ->
    [yes] グリッドまたは null が必要です
   *[no] グリッドが必要です
}
op-param-shape-chart-option = { $nullable ->
    [yes] グラフのオプションまたは null が必要です
   *[no] グラフのオプションが必要です
}
op-param-shape-table-option = { $nullable ->
    [yes] 表のオプションまたは null が必要です
   *[no] 表のオプションが必要です
}
op-param-shape-chart-or-table-option = { $nullable ->
    [yes] グラフまたは表のオプションまたは null が必要です
   *[no] グラフまたは表のオプションが必要です
}
op-param-shape-items = { $nullable ->
    [yes] 項目のリストまたは null が必要です
   *[no] 項目のリストが必要です
}
op-param-shape-list = { $nullable ->
    [yes] リストまたは null が必要です
   *[no] リストが必要です
}
op-param-shape-add-element-only = { $nullable ->
    [yes] 要素は add_element で追加します、または null
   *[no] 要素は add_element で追加します
}
op-param-shape-set-param-only = { $nullable ->
    [yes] 値は set_param で設定します、または null
   *[no] 値は set_param で設定します
}
op-param-shape-path-option = { $nullable ->
    [yes] 図形のパス（キー d を持つオブジェクト）または null が必要です
   *[no] 図形のパス（キー d を持つオブジェクト）が必要です
}
op-item-not-found = 項目 { $subject } がありません
op-list-full = リスト { $subject } がいっぱいです（最大 { $max }項目）
op-list-minimum = リスト { $subject } には少なくとも { $min }項目が必要です
op-list-cell-too-long = リスト { $subject } のセルが長すぎます（列 { $column }）
op-list-id-too-long = リスト { $subject } の項目 ID が長すぎます
op-list-too-many-items = リスト { $subject } の項目が多すぎます（最大 { $max }）
op-list-too-many-fields = リスト { $subject } の項目のフィールドが多すぎます（最大 { $max }）
op-list-field-name-invalid = リスト { $subject } の項目に無効なフィールド名があります
op-slot-rejects = { $subject } はここでは使用できません
op-wrong-category = { $subject } はここでは使えません
op-choice-out-of-range = { $subject } に許可されていない値です
transaction-refused = 操作 { $index } が拒否されました：{ $reason }

sources-unreadable = ソースを読み込めません
deck-inline-data = 要素 { $element } はデータをオプション内に保存しています：このデッキファイルは現在の形式ではありません
sources-not-sources = Oku Slides のソースアーカイブではありません
sources-unsupported-version = このソースは新しいバージョンの Oku Slides で書き込まれています。開くにはアプリを更新してください
sources-bad-name = ソース内のファイル名が拒否されました
sources-missing-deck = ソースにプレゼンテーションがありません
sources-too-large = このファイルのソースは大きすぎて開けません
sources-too-deep = このデッキは要素の入れ子が深すぎます
sources-base-refused = このデッキのデータファイルが破損しているか、保存できませんでした

issue-empty-slide-id = スライドの識別子が空です
issue-duplicate-slide-id = スライドの識別子が重複しています
issue-duplicate-element-id = 要素の識別子が重複しています
issue-empty-element-id = 識別子が空です
issue-cell-outside-grid = セルがグリッドの外にあります
issue-empty-frame = フレームのサイズがゼロです
issue-free-without-frame = 自由配置の要素にフレームがありません
issue-unknown-widget = 不明なウィジェット: { $kind }
issue-wrong-category = { $kind } はここでは使えません
issue-unknown-param = 不明なパラメーター: { $param }
issue-param-type = { $param } の値が無効です
issue-choice-out-of-range = { $param } に許可されていない値です
issue-slot-rejects = { $kind } はここでは受け付けられません
issue-placed-in-flow = レイアウトされたリストに枠付きで配置された要素
issue-unknown-bind = { $param } は不明なデッキ設定に紐付いています
issue-slot-too-deep = 要素の入れ子が深すぎます
issue-invalid-style = 無効なスタイル値: { $field }（{ $reason ->
        [valign] { op-value-valign }
        [weight] { op-value-weight }
        [out-of-bounds] { op-value-out-of-bounds }
       *[other] { op-value-unreadable }
    }）
issue-missing-asset = アセットがありません：{ $asset }
issue-pack-version-mismatch = 改変されたパックのバージョンを破棄しました：{ $version }
issue-pack-version-missing = パックのバージョンがソースにありません：{ $version }
issue-pack-pin-mismatch = 埋め込まれたパック { $pack } は、デッキが想定する内容と一致しません。
issue-pack-tokens-invalid = 埋め込まれたパック { $pack } に無効なコンポーネントトークンがあります: { $reason }
issue-pack-kind-mismatch = 埋め込まれたパック { $pack } は、デッキが想定する種類（ウィジェットまたはレイアウト）ではありません。
issue-pack-kind-conflict = 名前空間 { $pack } がウィジェットパックとレイアウトパックの両方として固定されています。使えるのは一方だけです。
issue-pack-requirement-missing = パック { $pack } には { $required } が必要ですが、このデッキにはありません。
issue-theme-version-mismatch = 改変されたテーマのバージョンを破棄しました：{ $version }
issue-theme-version-missing = テーマのバージョンがソースにありません：{ $version }
issue-theme-pin-mismatch = 埋め込まれたテーマ { $namespace } は、デッキが想定する内容と一致しません。
issue-theme-closure = このデッキに固定されたテーマが、そのテーマと親テーマに正確に一致しません（{ $namespace }）。
issue-usage-line-invalid = 使用状況ログの{ $line }行目を読み取れないため破棄しました
issue-usage-line-forged = 使用ターン { $turn } が異なる内容で2回記録されていたため、一方を破棄しました
issue-usage-too-large = 使用状況ログが大きすぎるため破棄しました
issue-usage-unreadable = 使用状況ログを読み取れないため破棄しました
issue-usage-lines-dropped = { $count ->
   *[other] 使用状況ログのさらに{ $count }行を破棄しました
}
usage-range-bad-date = 「{ $date }」は日付ではありません。YYYY-MM-DD 形式で指定してください。
usage-range-reversed = 開始日 { $since } が終了日 { $until } より後になっています。
pack-token-entry-invalid = パックのマニフェストにあるコンポーネントトークン「{ $path }」が無効です。
pack-manifest-json = パックのマニフェストを読み込めません: { $reason }
pack-manifest-order = パックの項目の順序が「{ $name }」で無効です。
pack-manifest-data-count = パックのデータは { $count }件です（最大 { $max }件）。
pack-manifest-data-base = パックのデータ「{ $data }」は外部ファイルを参照しています。パックのデータは自身のセルを持つ必要があります。
pack-manifest-data-cells = パックのデータのセルは { $count }個です（最大 { $max }個）。
issue-unsupported-link = サポートされていないリンク：{ $link }
issue-highlight-zero = ハイライトの色番号は 1 から始まります
-figure-advice = 語や順位には、見出しとテキスト、カード、または比較を使ってください
issue-key-figure-not-number = 主要数値 { $where ->
    [item] { $param } ({ $item } / { $column })
    [row] { $param } (データ表: { $item } / { $column })
   *[param] { $param }
  }：「{ $value }」は数値ではありません。{ -figure-advice }
issue-key-figure-not-number-more = 主要数値 { $param }：{ $count ->
   *[other] 数値ではない値がほかに{ $count }件あり、一覧にはありません
}
issue-unreadable-element = 読み取れない要素を除外しました
issue-slot-repaired = 既知のスロットがない要素を { $slot } に配置しました
issue-unreadable-item = 読み取れないリスト項目を除外しました
issue-unreadable-row = 読み取れない表の行を除外しました
issue-data-truncated = データ「{ $data }」が大きすぎるため、読み込み時に切り詰めて読み取り専用にしました
issue-data-name-taken = データ名「{ $data }」はすでに使われています
issue-data-cell-type = データ「{ $data }」: 列「{ $column }」に { $type } 型でない値があります
issue-data-too-many = デッキのデータが多すぎます（{ $count }）。読み込まなかったもの: { $dropped }
issue-data-base-missing = データ「{ $data }」: ベースファイルがないため、読み取り専用にしました
issue-data-edits-lost = データ「{ $data }」: 置き換えられた表への編集がマージで失われました
issue-data-inline-dropped = 要素 { $element }：古いバージョンがグラフや表のデータをオプション内に保存していました。削除しました
issue-data-kind-unknown = データ「{ $data }」: 不明な種類「{ $kind }」です。新しいバージョンのものかもしれません。読み込みませんでした
issue-data-query-cycle = データ「{ $data }」: クエリが直接、または他のクエリを通じて自分自身を読み返します。計算しませんでした
issue-data-query-missing-input = データ「{ $data }」: クエリがデッキにない「{ $input }」を読みます。計算しませんでした
issue-data-query-invalid = データ「{ $data }」: クエリが無効です（{ $reason }）。計算しませんでした
issue-data-query-failed = データ「{ $data }」: クエリが失敗しました（{ $reason }）。結果はありません
issue-more = 表示していない問題があと{ $count }件あります
op-data-deck-full = デッキのデータが上限を超えます: { $what ->
    [row-ids] 行 ID
    [overlay] 編集済みセル
    [text] テキストのバイト数
   *[data] データ
} は最大 { $max } です
op-data-missing = データ「{ $data }」が見つかりません
op-data-name-taken = データ名「{ $name }」はすでに使われています
op-data-column-in-use = 列「{ $column }」は { $views } が表示しています。先にそれらを別の列に紐付けてください（columns を指定した bind_data）
op-data-in-use = このデータは { $views }{ $more ->
    [0] {""}
   *[other] {" "}ほか { $more }件のビュー
}{" "}が表示しています。先にそれらを削除するか、別のデータに紐付けてください
op-data-column-missing = データ「{ $data }」に列「{ $column }」はありません
op-data-not-view = パラメーター「{ $param }」はデータを表示できません。表示できるのはグラフまたは表のオプション、またはリストだけです
op-data-list-nested = リストの列「{ $column }」自体がリストです。入れ子のリストを持つリストはデータを表示できず、その場で編集されます
op-data-list-column = データに適切な型の列「{ $column }」がありません（期待される型: { $expected ->
    [text-or-date] テキストまたは日付
    [bool] 真偽
    [number] 数値
   *[text] テキスト
}）
op-data-list-inline = リスト「{ $param }」はインライン項目を持てません。データに紐付けてから edit_list で編集してください
op-data-list-too-large = インラインリストが { $max }項目を超えています
op-data-truncated = データ「{ $data }」は読み込み時に切り詰められ、読み取り専用です。編集するには表全体を置き換えてください
op-data-rebind = 要素 { $subject } はすでに別のデータを表示しています。変更するには bind_data を使ってください
op-data-internal = バッチでは表のベースやオーバーレイを設定できません
op-data-batch-too-large = バッチが大きすぎます: セル数 { $count }、上限 { $max }
op-data-inline = 要素 { $subject } はデータをオプション内に持っています。add_data でデッキのデータとして追加し、bind_data で結び付けてください
op-data-derived = データ「{ $data }」はクエリから派生しています。行ではなくクエリを編集してください
op-data-source = データには表かクエリ（sql）のどちらか一方だけを指定してください
op-data-cycle = データ「{ $data }」がクエリを通じて自分自身を読み返します。ループを解消してください
op-data-unknown-input = クエリが読む「{ $name }」はデッキのデータではありません
op-data-not-query = データ「{ $data }」はクエリではありません。表は edit_data で編集してください
op-data-read-by-queries = このデータはクエリ { $queries }{ $shown ->
    [0] {""}
   *[other] {"、"}ビュー { $views }
}{ $more ->
    [0] {""}
   *[other] {"、"}ほか{ $more }件
}が使用しています。先にそれらを編集または削除してください
op-data-rename-captured = 「{ $reader }」のクエリは、すでに自身のテーブルの一つを「{ $name }」と呼んでいます。クエリ内でそのテーブル名を変えるか（set_query）、別の名前を選んでください
op-data-name-ambiguous = 「{ $name }」という名前のデータが複数あり、クエリがこの名前を読むため、どれを読むか不明です。先にそれらのクエリを編集してください（set_query）
rich-markdown-invalid = 無効なリッチテキスト：{ $reason ->
    [link] リンクのアドレスはエンコードして書きます（%20、%28、%29、%5C、%3C）
    [highlight] ハイライトの色は 0 から 255 の数値です
   *[size] テキストが長すぎます
}
issue-tag-malformed = 読み取れないタグ { $tag } を除外しました
issue-tag-unreadable = タグ { $tag } は、このデッキのコピーにないバージョンを指しています
issue-tag-duplicate = 「{ $tag }」という名前のタグが複数あります
issue-tags-dropped = 読まずに破棄したタグ: { $count }
op-not-a-figure = 主要数値 { $subject }：「{ $value }」は数値ではありません。{ -figure-advice }
op-tag-name = タグ名は 1〜100 文字で、制御文字を含めることはできません
op-tag-duplicate = 「{ $name }」という名前のタグはすでにあります。別の名前を選んでください
op-tag-too-many = デッキにはすでに上限の{ $max }個のタグがあります。先に1つ削除してください (remove_tag)
op-tag-not-alone = tag_version はバッチ内の唯一の操作でなければなりません
op-tag-in-use = タグ「{ $tag }」はクエリ { $data }{ $more ->
    [0] {""}
   *[other] {"、"}ほか{ $more }件
}が読んでいます。先にそれらを編集してください (set_query)
op-tag-stamp-external = tag_version 操作はスタンプを指定できません。アプリが設定します
op-tag-unstamped = この tag_version 操作はアプリが準備したものではないため、スタンプがありません
op-tag-too-large = デッキの履歴が大きすぎてタグを付けられません
op-tag-missing = デッキにタグ「{ $tag }」はありません
op-data-query-unknown-tag = クエリがタグ「{ $tag }」の時点を読みますが、その名前のタグはデッキにありません
op-data-query-ambiguous-tag = クエリがタグ「{ $tag }」の時点を読みますが、その名前のタグが複数あります
op-data-query-no-previous = クエリが PREVIOUS を読みますが、デッキにはまだタグがありません
issue-data-query-unknown-tag = データ「{ $data }」: クエリがデッキにないタグ「{ $tag }」の時点を読みます。計算しませんでした
issue-data-query-ambiguous-tag = データ「{ $data }」: クエリが複数あるタグ「{ $tag }」の時点を読みます。計算しませんでした
issue-data-query-no-previous = データ「{ $data }」: クエリが PREVIOUS を読みますが、デッキにタグがありません。計算しませんでした
issue-unreadable-slide = 読み取れないスライドを除外しました
issue-unreadable-field = 読み取れないデッキ項目 { $field } をリセットしました
issue-knowledge-unreadable = 読み取れないナレッジ項目 { $id } を除外しました
issue-knowledge-entries-dropped = 読み取らずに除外したナレッジ項目: { $count }件（{ $cause ->
        [files] 読み取れるファイル数を超過
        [file-bytes] ファイルが読み取れるサイズを超過
        [total-bytes] 全体が読み取れるサイズを超過
       *[unreadable] その他の読み取れない項目
    }）
issue-knowledge-over-limit = ナレッジコレクションが上限を超えています: { $limit ->
        [knowledge-reason-too-many-files] { knowledge-reason-too-many-files }
        [knowledge-reason-file-too-large] { knowledge-reason-file-too-large }
       *[knowledge-reason-total-too-large] { knowledge-reason-total-too-large }
    }（該当ファイル: { $count }、最初は { $id }）。すべてのファイルは保持されます。ファイルを削除することでのみ上限内に戻せます（それまで書き込みと編集は拒否されます）
issue-knowledge-path-invalid = ナレッジファイル { $id } を /recovered に移動しました: { $reason ->
        [knowledge-path-empty] { knowledge-path-empty }
        [knowledge-path-not-absolute] { knowledge-path-not-absolute }
        [knowledge-path-bad-segment] { knowledge-path-bad-segment }
        [knowledge-path-dot-segment] { knowledge-path-dot-segment }
        [knowledge-path-reserved] { knowledge-path-reserved }
        [knowledge-path-too-deep] { knowledge-path-too-deep }
        [knowledge-path-too-long] { knowledge-path-too-long }
       *[knowledge-path-not-markdown] { knowledge-path-not-markdown }
    }
issue-knowledge-path-collision = { $path } に複数のナレッジファイルがありました: 他のファイルの名前を変更しました
issue-knowledge-invalid = ナレッジファイル { $path } は無効です: { $reason ->
        [knowledge-frontmatter-missing] { knowledge-frontmatter-missing }
        [knowledge-frontmatter-unterminated] { knowledge-frontmatter-unterminated }
        [knowledge-frontmatter-too-large] { knowledge-frontmatter-too-large }
        [knowledge-frontmatter-not-yaml] { knowledge-frontmatter-not-yaml }
        [knowledge-frontmatter-not-mapping] { knowledge-frontmatter-not-mapping }
        [knowledge-frontmatter-duplicate-key] { knowledge-frontmatter-duplicate-key }
        [knowledge-frontmatter-alias] { knowledge-frontmatter-alias }
        [knowledge-frontmatter-tag] { knowledge-frontmatter-tag }
        [knowledge-frontmatter-too-deep] { knowledge-frontmatter-too-deep }
        [knowledge-frontmatter-after-document-end] { knowledge-frontmatter-after-document-end }
        [knowledge-frontmatter-flow-mapping] { knowledge-frontmatter-flow-mapping }
        [knowledge-frontmatter-type-missing] { knowledge-frontmatter-type-missing }
        [knowledge-frontmatter-bad-timestamp] { knowledge-frontmatter-bad-timestamp }
       *[knowledge-frontmatter-not-allowed] { knowledge-frontmatter-not-allowed }
    }
issue-knowledge-link-broken = ナレッジファイル { $path } のリンク先 { $target } はバンドルにありません{ $reason ->
        [not-image] （画像ではありません）
        [asset-missing] （アセットがデッキにありません）
       *[missing] {""}
    }
op-invalid-chart = グラフ { $subject }：{ $reason }
op-invalid-table = テーブル { $subject }：{ $reason }

replica-corrupted = このファイル内のプレゼンテーション履歴が破損しています
replica-too-large = このファイル内のプレゼンテーション履歴は大きすぎて開けません
replica-write = プレゼンテーション履歴を更新できませんでした
replica-unrelated = この2つのプレゼンテーションには共通の起源がありません
replica-unsupported-version = このプレゼンテーションは、このバージョンの Oku Slides では読み込めない形式を使用しています
replica-newer-version = このプレゼンテーションは新しいバージョンの Oku Slides で作成されました。開くにはアプリを更新してください。
replica-too-deep = このプレゼンテーションは保存できません：削除された要素が履歴の中で深く入れ子になりすぎています。直前の移動を取り消してから、もう一度保存してください。

widget-unreadable = ウィジェットの宣言を読み取れませんでした
widget-fault-empty-name = ウィジェット { $widget }：ウィジェットまたはパラメーターに名前がありません
widget-fault-duplicate-widget = ウィジェット { $widget } が二重に宣言されています
widget-fault-duplicate-param = ウィジェット { $widget } が同じパラメーターを二重に宣言しています
widget-fault-empty-choice = ウィジェット { $widget }：選択肢に値がありません
widget-fault-default-not-in-choice = ウィジェット { $widget }：選択肢の既定値がその値に含まれていません
widget-fault-default-wrong-type = ウィジェット { $widget }：既定値がパラメーターの型と一致していません
widget-fault-bind-not-plain = ウィジェット { $widget }：プレーンテキストのパラメーターのみプレゼンテーションに紐付けできます
widget-fault-unknown-slot-kind = ウィジェット { $widget }：スロットが未知の要素ウィジェットを受け入れています
widget-fault-empty-list = ウィジェット { $widget }：リストには少なくとも 1つの列が必要です
widget-fault-column-type = ウィジェット { $widget }：リストの列は plain、rich、number、flag、choice、asset（または入れ子の p.list、一階層まで） のいずれかです。項目ごとに自由な内容が必要な場合は、子ウィジェットを持つ p.slot を使ってください
widget-fault-reserved-name = ウィジェット { $widget }：予約された名前：id、kind、または / を含む名前
widget-fault-list-bounds = ウィジェット { $widget }：リストの最大値が最小値を下回っています
widget-fault-list-default-too-large = ウィジェット { $widget }：リストの既定値がリストのサイズ上限を超えています
widget-fault-list-depth = ウィジェット { $widget }：入れ子のリストにはリストの列を含められません。リストの入れ子は一階層までです
widget-fault-list-default-below-min = ウィジェット { $widget }：入れ子のリストの既定値の項目数が最小数に足りません
widget-fault-slide-sizing = ウィジェット { $widget }：スライドです。grow と typography を宣言できるのは要素のウィジェットだけです
widget-fault-pack-category = ウィジェット { $widget }：パックの種類と合いません。レイアウトパックにはスライドのウィジェット、ウィジェットパックには要素のウィジェットを入れます
widget-fault-unqualified = ウィジェット { $widget }：パックの名前空間がありません
widget-fault-too-long = ウィジェット { $widget }：名前、ラベル、値、説明、またはリストが上限を超えています
widget-fault-figure-not-plain = ウィジェット { $widget }：主要数値にできるのは、紐付けのないプレーンテキストのパラメーター（トップレベル、または入れ子でないリストの列）だけです
widget-fault-figure-default = ウィジェット { $widget }：主要数値の既定値は数値でなければなりません
issue-empty-item-id = リスト { $param } に識別子のない項目があります
issue-duplicate-item-id = リスト { $param } に識別子が重複した項目があります
issue-invalid-item-id = リスト { $param } にスラッシュを含む項目の識別子があります
issue-list-bounds = リスト { $param } の項目数が少なすぎるか多すぎます
issue-view-truncated = { $element }はデータの一部だけを表示しています（{ $what ->
    [rows] 行
   *[columns] 列
}：{ $total }中{ $shown }）
issue-render-budget = { $element }は描画されません：デッキのビューが1回の描画で許される量を超えるデータを読み込みます
issue-data-missing = { $element }はデータ「{ $data }」を指定していますが、デッキにありません
issue-view-column-missing = { $element }は列「{ $column }」を読み込みますが、そのデータにはありません
issue-view-unreadable = { $element }は描画されません：オプションを読み取れません
issue-chart-row-color-stale = { $element }を描画できません：系列の rowColors が、データにもうない行「{ $id }」を指しています（古いキー：{ $count }件）。rowColors から削除するか、data_read で行 ID を読んでください
issue-list-cut = { $element }はデータの一部のみを一覧表示します（行：{ $rows }件中{ $shown }件）
issue-list-cell-invalid = { $element }は{ $count }行でフィールド「{ $column }」を省きます（最初の行：{ $row }）：セルがこのフィールドに合いません
issue-list-pending = { $element }はデータの読み込みを待っています：項目は次の描画後に表示されます
issue-list-inline-kept = リスト「{ $param }」をデータに変換できませんでした。独自の項目を保持し、読み取り専用で表示します
issue-list-lift-column-kept = リスト「{ $param }」には、ウィジェットにもう無い列「{ $column }」があります。データに保持しました
issue-list-lift-column-text = リスト「{ $param }」：フィールドに合わない「{ $column }」の値はテキストとして「{ $kept }」に保持しました
issue-list-lift-ids-redrawn = リスト「{ $param }」：{ $count ->
   *[other] 項目IDを{ $count }件置き換えました
}
op-replica-full = プレゼンテーションの履歴が再び開ける上限の { $max } MiB に近づいています：追加する前に内容を削除してください。
issue-chart-annotation-stale = { $element }は描画できません。系列の注釈が指す行「{ $id }」はデータにありません（古いキー：{ $count }）。削除するか、data_readで行IDを確認してください
