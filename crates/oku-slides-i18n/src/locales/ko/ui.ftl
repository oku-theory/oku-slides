# 앱 인터페이스 (React). ui/src/i18n.ts에서 « messages » 요청으로 불러옵니다.
ui-loading = 불러오는 중…

## 문서

ui-brand = Oku Slides
ui-brand-pack = { $kind ->
    [layouts] { $name } · 레이아웃 팩
   *[other] { $name } · 위젯 팩
}
ui-title-rename = 프레젠테이션 이름 바꾸기
ui-title-field = 프레젠테이션 제목
ui-status-unsaved = 저장되지 않은 변경 사항
ui-status-saved = 저장됨
ui-status-never-saved = 아직 저장되지 않음
ui-caption-pack = { $kind ->
    [layouts] { $count ->
       *[other] 레이아웃 { $count }개
    }
   *[other] { $count ->
       *[other] 위젯 { $count }개
    }
} · { $status }
ui-caption-slides = { $count ->
   *[other] 슬라이드 { $count }개
} · { $status }
ui-warnings-count = { $count ->
   *[other] 경고 { $count }개
}
ui-warnings-more = { $count ->
   *[other] 경고 { $count }개 더
}
ui-warnings-entry = { $slide }: { $text }
ui-warnings-entry-deck = 프레젠테이션: { $text }
ui-confirm-quit-pack = 수정한 팩을 저장하지 않고 종료할까요?
ui-confirm-quit-theme = 수정한 테마를 저장하지 않고 종료할까요?
ui-confirm-quit-read-only-theme = { $theme }은(는) 여기서 저장할 수 없습니다. 이 탭을 닫고 변경 사항을 잃을까요?
ui-confirm-update-opener = “{ $deck }”을(를) 팩 “{ $pack }”의 이 버전으로 업데이트할까요?
ui-confirm-update-opener-copy = “{ $deck }”을(를) 사본 “{ $pack }”(으)로 전환할까요?
ui-confirm-update-opener-theme = “{ $deck }”을(를) 테마 “{ $pack }”의 이 버전으로 업데이트할까요?
ui-close-writes-pending = 이 탭은 아직 저장 중입니다. 잠시 후 다시 닫아 주세요.
ui-confirm-close-writes-pending = 이 탭은 아직 저장 중입니다. 그래도 닫고 저장되지 않은 내용을 잃을까요?
ui-confirm-close-writes-pending-linked = 이 탭은 아직 저장 중이며, 다음 팩 탭도 저장되지 않은 채 함께 닫힙니다: { $tabs }. 그래도 닫고 저장되지 않은 내용을 잃을까요?
ui-confirm-close-tab-writes-pending = “{ $tab }” 탭은 아직 저장 중입니다. 그래도 닫고 저장되지 않은 내용을 잃을까요?
ui-confirm-quit-read-only-pack = { $pack }은(는) 여기서 저장할 수 없습니다. 이 탭을 닫고 변경 사항을 잃을까요? 유지하려면 에이전트에게 새 팩으로 저장해 달라고 요청하세요.
ui-confirm-discard-ok = 저장하지 않고 닫기
ui-confirm-update-ok = 업데이트
ui-confirm-update-later = 나중에

## 알림

ui-toast-copied = 사본을 저장했습니다
ui-toast-field-gone = 편집하던 필드가 더 이상 없습니다: 입력한 내용이 사라졌습니다.
ui-toast-edit-replaced = 편집하는 동안 이 텍스트가 변경되었습니다: 내 버전으로 대체되었습니다. 실행 취소하면 다른 버전이 복원됩니다.

## 도구 모음

ui-toolbar-undo = 실행 취소
ui-toolbar-undo-label = 실행 취소: { $label }
ui-toolbar-redo = 다시 실행
ui-toolbar-redo-label = 다시 실행: { $label }
ui-divider-pile = 슬라이드 더미 너비
ui-divider-notes = 에이전트 스레드 너비
ui-toolbar-theme = 테마
ui-toolbar-finish = 완료
ui-pack-deck-only = 이 프레젠테이션에만 저장됨
ui-toolbar-open = 열기
ui-menu = 메뉴
ui-menu-new-widget-pack = 새 위젯 팩
ui-menu-new-layout-pack = 새 레이아웃 팩
ui-menu-new-theme = 새 테마
ui-toolbar-add-label = 슬라이드에 추가
ui-side-packs = 프레젠테이션 팩
ui-side-packs-update = 프레젠테이션 팩 (업데이트 있음)
ui-side-panel = 사이드 패널
ui-side-fold = 사이드 패널 접기
ui-side-unfold = 사이드 패널 펼치기
ui-toolbar-history = 기록 표시
ui-toolbar-thumbs-show = 미리보기 표시
ui-toolbar-thumbs-hide = 미리보기 숨기기
ui-toolbar-remove-slide = 슬라이드 삭제
ui-toolbar-remove-hint = 슬라이드 { $n } · ⌘Z로 실행 취소

## 실행 취소 레이블

ui-undo-add-widget = ‘{ $name }’ 추가
ui-undo-new-slide = 새 슬라이드: { $name }
ui-undo-move-slide = 슬라이드 이동
ui-undo-remove-slide = 슬라이드 삭제
ui-undo-remove = 삭제
ui-undo-paste = 붙여넣기
ui-undo-place-on-grid = 그리드에 배치
ui-undo-move-on-grid = 그리드에서 이동
ui-undo-resize-on-grid = 그리드에서 크기 조정
ui-undo-change-anchor = 고정 위치 변경
ui-undo-move = 이동
ui-undo-resize = 크기 조정
ui-undo-edit-slide = 슬라이드 편집
ui-undo-rename-pack = 팩 이름 바꾸기
ui-undo-rename-deck = 프레젠테이션 이름 바꾸기

## 슬라이드 목록

ui-pile-slides = 슬라이드
ui-pile-layouts = 레이아웃
ui-pile-add-slide = 새 슬라이드
ui-pile-drag-hint = 드래그하여 이동 · ⌥↑ ⌥↓
ui-slide-alt = 슬라이드 { $n }

## 스테이지

ui-stage-rendering = 렌더링 중…
ui-stage-elements = 슬라이드 요소
ui-stage-fields = 슬라이드 필드
ui-stage-edit-text = 텍스트 편집
ui-stage-hint-plain = Enter 또는 Tab으로 다음 · Esc로 취소
ui-stage-hint-rich = Tab으로 다음 · ⌘ Enter로 확인 · 글머리 기호는 “- ” · 제목은 “# ” · ⌘B 굵게, ⌘I 기울임, ⌘K 링크
ui-field = { $kind ->
    [title] 제목
    [subtitle] 부제목
    [kicker] 머리말
    [text] 텍스트
    [body] 본문
    [author] 작성자
    [date] 날짜
    [organization] 조직
   *[other] { $kind }
}
ui-element-kind = { $kind ->
    [text] 텍스트
    [card] 카드
    [image] 이미지
    [shape] 도형
    [chart] 차트
    [table] 표
    [stack] 스택
   *[other] { $kind }
}
ui-grid-cell = { $cols }열 · { $rows }행
ui-ghost-zone = 영역

## 슬라이드 노트

ui-notes = 슬라이드 도구
ui-stepper-less = { $label }: 하나 줄이기
ui-stepper-more = { $label }: 하나 늘리기
ui-list-item = 항목
ui-list-add = { $item } 추가
ui-list-remove = { $item } 삭제
ui-list-move = { $item } 이동
ui-list-full = 목록이 가득 찼습니다({ $max })
ui-list-data-header = 목록 데이터
ui-list-data-shared = 뷰 { $count }개에서 공유
ui-list-data-bind = 데이터
ui-list-data-read-only = 쿼리 결과: 읽기 전용
ui-list-cell-refused = 이 값은 이 필드에 맞지 않아 슬라이드의 이 자리에 아무것도 표시되지 않습니다. 값을 편집해 고치세요.
ui-list-cell-refused-query = 이 값은 이 필드에 맞지 않아 슬라이드의 이 자리에 아무것도 표시되지 않습니다. 값은 쿼리가 정합니다.
ui-list-cell-refused-unread = 이 값은 이 필드에 맞지 않으며 너무 길어 여기에 표시할 수 없습니다.
ui-list-cell-refused-empty = (거부된 값)
ui-list-cell-refused-asset = 이 파일은 이 필드에 맞지 않아 슬라이드의 이 자리에 아무것도 표시되지 않습니다.
ui-list-cells-refused-more = { $count ->
   *[other] 맞지 않는 셀 { $count }개 더 있음
}
ui-undo-list-move = { $item } 이동
ui-agent-color-other = 다른 색
ui-agent-thread = 에이전트
ui-agent-new-conversation = 새 대화
ui-agent-undo-turn = 이 턴 실행 취소
ui-agent-detach = 에이전트를 별도 창에서 열기
ui-agent-attach = 에이전트를 메인 창으로 되돌리기
ui-agent-window-empty = 이 탭에는 에이전트가 없습니다
ui-agent-kept-in-draft = 쓸 곳이 없음: 텍스트를 초안에 보관했습니다
ui-agent-panel-missing = 에이전트가 준비되지 않음: 텍스트를 초안에 보관했습니다
ui-agent-md-table = 스크롤 가능한 표
ui-draft = 초안
ui-draft-send = 에이전트에게 보내기
ui-draft-send-title = 에이전트에게 보내기 (⌘↩)
ui-draft-discard = 버리기
ui-pasted-image = { $type } { $size }
ui-draft-attachments = 첨부 파일
ui-draft-remove-image = 이 이미지 제거
ui-attachment-remove = { $name } 제거
ui-attachment-size = { $unit ->
    [mb] { NUMBER($size) } MB
   *[kb] { NUMBER($size) } KB
}
ui-attach-empty = { $name }이(가) 비어 있습니다.
ui-attach-too-large = { $name }이(가) { NUMBER($mb) }MB 제한을 초과합니다.
ui-attach-too-many-images = 초안에 더 이상 이미지를 추가할 수 없습니다({ $max }).
ui-attach-too-many-documents = 초안에 더 이상 문서를 추가할 수 없습니다({ $max }).
ui-attach-not-ready = 첨부 파일이 아직 준비되지 않았습니다. 잠시 후 다시 시도하세요.
ui-attach-too-many-files = 한 번에 너무 많은 파일을 추가했습니다(최대 { $max }개).
ui-image-drop-insecure = 이 페이지에서는 이미지를 배치할 수 없습니다. 앱이나 로컬 주소에서 여세요.
ui-image-drop-too-large = 이 이미지들의 합계가 { NUMBER($mb) }MB 제한을 초과합니다.
ui-image-drop-no-room = 이 슬라이드에는 이미지를 넣을 공간이 없습니다.
ui-image-drop-not-image = 슬라이드에는 PNG, JPEG, GIF, WebP 이미지만 놓을 수 있습니다.
ui-image-drop-shrunk = 이미지 { $count }개를 크기 제한에 맞게 줄였습니다.
ui-image-drop-animated = { $name }은(는) 애니메이션 이미지이며 { NUMBER($mb) }MB 제한을 초과합니다. 줄이면 첫 프레임만 남습니다.
ui-image-drop-unreadable = { $name }을(를) 이미지로 읽을 수 없습니다.
ui-attach-files = 파일 첨부
ui-draft-send-needs-text = 이미지로 무엇을 할지 말씀해 주세요
ui-agent-state-idle = 에이전트
ui-agent-state-starting = 에이전트 시작 중…
ui-agent-state-working = 에이전트가 작업 중…
ui-agent-dock = 진행 중
ui-agent-jump = ↓ 현재 턴
ui-agent-tool-input = 인수
ui-agent-tool-output = 결과
ui-agent-sheet = 에이전트의 질문
ui-agent-sheet-keys = 1–4 선택 · Enter 확인 · E 편집 · Esc 취소
ui-agent-variants = 변형
ui-agent-drawer-keys = 클릭 또는 1–4 · Esc로 닫기
ui-agent-confirm = 에이전트 확인

## 받아쓰기

ui-dictation = 받아쓰기
ui-dictation-start = 받아쓰기
ui-dictation-start-title = 받아쓰기 (⌘D)
ui-dictation-type = 에이전트에게 쓰기
ui-dictation-type-title = 에이전트에게 쓰기 (⌘K)
ui-dictation-agent-stop = 에이전트 중지 (⌘⇧D 또는 Esc)
ui-dictation-agent-working = 에이전트가 작업 중…
ui-dictation-agent-working-hint = ⌘⇧D 또는 Esc로 중지
ui-dictation-finish = 받아쓰기 종료
ui-dictation-finish-title = 종료 (⌘D)
ui-dictation-finish-send-title = 종료 후 보내기 (⌘D)
ui-dictation-cancel = 취소
ui-dictation-preparing = 받아쓰기 준비 중…
ui-dictation-heard-nothing = 들리지 않았습니다. 마이크에 조금 더 가까이 말씀하세요
ui-dictation-to-cursor = 커서 위치에
ui-dictation-to-draft = 초안으로
ui-dictation-downloading = { $name } 모델 다운로드 중
ui-dictation-download-progress = { $percent }% · { $total } 중 { $received } · 최초 한 번만
ui-dictation-listening = 듣는 중 · { $time }
ui-dictation-transcribing = 마지막 문장을 변환하는 중…
ui-dictation-stop-in = { $duration } 후 중지
ui-dictation-speak = 말씀하세요. 텍스트가 여기에 표시됩니다…
ui-dictation-auto-stop = { $duration } 동안 조용하면 중지
ui-dictation-to-download = { $size } 다운로드 필요
ui-dictation-settings = 설정
ui-dictation-language-auto = 자동 감지
ui-dictation-model-unavailable = 지원되지 않는 언어
ui-dictation-api-key-missing = { $var }이(가) 설정되지 않았습니다
ui-hands-free-on = 핸즈프리로 듣는 중
ui-hands-free-pause = 핸즈프리 듣기 일시 정지 또는 재개 (⌘D)
ui-hands-free-paused = 핸즈프리 일시 정지됨
ui-seconds = { NUMBER($value, maximumFractionDigits: 1) }초
ui-size-gb = { NUMBER($value, maximumFractionDigits: 1) } GB
ui-size-mb = { $value } MB

## 템플릿 선택기

ui-picker-new-slide = 새 슬라이드
ui-picker-set-mine = { $name } · 내 템플릿
ui-picker-set-received = { $name } · 받은 템플릿
ui-picker-keys = ← →로 탐색 · Enter로 추가 · Esc로 닫기
ui-picker-close = 닫기
ui-picker-list = 레이아웃
ui-widget-picker-filter = 이름, 레이블 또는 설명으로 필터
ui-widget-picker-empty = “{ $query }”와(과) 일치하는 위젯이 없습니다.
ui-widget-picker-list = 위젯
ui-widget-picker-keys = 화살표로 탐색 · Enter로 추가 · Esc로 닫기

## 차트

ui-chart-panel = 차트
ui-chart-kinds = 차트 유형
ui-chart-kind = { $kind ->
    [line] 선형
    [pie] 원형
    [scatter] 분산형
    [radar] 방사형
    [waterfall] 폭포형
   *[bar] 막대형
}
ui-chart-no-data = 이 차트에는 데이터 표가 없습니다.
ui-chart-options = 차트 옵션
ui-chart-stack = 누적
ui-chart-waterfall-hint = 합계 막대로 만들려면 「합계」를 선택하세요.
ui-chart-waterfall-hint-colors = 막대 색상은 해당 행 끝에서 고르세요.
ui-chart-colors = 계열 색상
ui-chart-color-of = { $name } 색상
ui-chart-color-auto = 자동
ui-chart-color-pick = 색상 { $n }
ui-chart-row-color-header = 막대 색상
ui-chart-row-color-of = { $row }행 막대의 색상
ui-chart-column-name = { $col }열 이름
ui-chart-remove-column = 열 삭제
ui-chart-cell = { $row }행, { $col }열
ui-chart-remove-row = 행 삭제
ui-chart-add-row = 행
ui-chart-add-column = 열
ui-chart-series = 계열 { $n }

## 표

ui-table-panel = 표
ui-table-options = 표 옵션
ui-table-header-row = 머리글 행
ui-table-header-column = 첫 번째 열을 머리글로
ui-table-striped = 줄무늬 행
ui-table-alignment = 열 정렬
ui-table-align-of = { $name } 정렬
ui-table-align = { $align ->
    [start] 시작
    [center] 가운데
    [end] 끝
   *[auto] 자동
}
ui-table-column = 열 { $n }
ui-table-no-data = 이 표에는 데이터가 없습니다.
ui-show-as = 표시 형식
ui-show-as-table = 표로 표시
ui-show-as-chart = 차트로 표시

## 파일

ui-file-open-prompt = 열 파일의 경로 (.oku-slides.pdf, .json 또는 .pptx)
ui-file-filter-presentations = 프레젠테이션
ui-file-filter-pptx = PowerPoint
ui-file-save-prompt = 다른 이름으로 저장 (전체 경로)

## 탭

ui-tabs = 열린 프레젠테이션
ui-tab-new = 새 탭
ui-tab-close = 탭 닫기
ui-tab-unsaved = 저장하지 않은 변경 사항
ui-tab-kind-pack = { $title }, 팩{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-kind-theme = { $title }, 테마{ $dirty ->
    [yes] , { ui-tab-unsaved }
   *[no] { "" }
}
ui-tab-theme = 테마
ui-preview-theme = 미리보기 테마
ui-preview-label = 미리보기:
ui-preview-span = 미리보기 칸
ui-preview-span-full = 전체 너비
ui-preview-span-half = 절반
ui-preview-span-third = 3분의 1
ui-tab-move-new-window = 새 창으로 이동
ui-tab-move-to = { $n }번 창으로 이동
ui-tab-close-others = 다른 탭 닫기
ui-close-cancel = 취소
ui-disk-replaced-question = { $file }이(가) 디스크에서 다른 프레젠테이션으로 바뀌었습니다.
ui-disk-replaced-overwrite = 덮어쓰기
ui-disk-replaced-save-as = 다른 이름으로 저장…
ui-same-deck-question = { $file }은(는) “{ $title }” 탭에 열려 있는 프레젠테이션의 다른 버전입니다.
ui-same-deck-merge = 그 탭에 병합
ui-same-deck-apart = 따로 열기
ui-history = 기록
ui-history-version = { $date } 버전
ui-history-restore = 복원
ui-history-close = 기록 닫기
ui-history-anonymous = 익명
ui-history-slider = 프레젠테이션 버전
ui-history-removed-since = 이후 삭제됨
ui-history-changed-since = 이후 변경됨
ui-history-added-since = 이후 추가된 슬라이드: { $count }
ui-help = 도움말
ui-help-caption = 슬라이드 { $index } / { $count } · 읽기 전용
ui-slide-previous = 이전 슬라이드
ui-slide-next = 다음 슬라이드
ui-present = 프레젠테이션
ui-present-slide = 슬라이드 { $index } / { $count }
ui-present-screen = 전체 화면으로 발표
ui-help-close = 도움말 닫기
ui-help-search = 도움말 검색
ui-help-search-placeholder = 검색…
ui-help-search-empty = 결과 없음
ui-help-search-count = 결과 { $count }개
ui-widgets-common = 공통
ui-widgets-new = 새 위젯
ui-widgets-name = 위젯 이름(소문자, 숫자, 하이픈)
ui-layouts-name = 레이아웃 이름(소문자, 숫자, 하이픈)
ui-widgets-name-taken = 이미 사용 중인 이름입니다
ui-widgets-name-letter = 이름은 영문자로 시작해야 합니다
ui-widgets-empty = 이 팩에는 아직 위젯이 없습니다.
ui-layouts-new = 새 레이아웃
ui-layouts-empty = 이 팩에는 아직 레이아웃이 없습니다.
ui-confirm-delete-ok = 삭제
ui-widgets-preview = 위젯 미리보기
ui-widgets-no-preview = 미리보기 없음
ui-widgets-field-bound = 프레젠테이션에 연결됨: 여기서는 읽기 전용
ui-widgets-source = 소스 코드
ui-widgets-settings-tab = 설정
ui-widgets-unsaved = 저장되지 않음
ui-widgets-in-error = 오류가 있는 위젯
ui-widgets-none-in-error = 오류가 있는 위젯이 없습니다
ui-widgets-open = 위젯 { $name } 열기
ui-widgets-delete-named = { $name } 삭제
ui-widgets-confirm-delete = 위젯 “{ $name }”을(를) 삭제할까요?
ui-layouts-confirm-delete = 레이아웃 “{ $name }”을(를) 삭제할까요?
ui-pile-menu = { $name } 작업
ui-pile-menu-rename = 이름 바꾸기
ui-pile-menu-delete = 삭제
ui-pile-menu-duplicate = 복제
ui-pack-pile-hint = 드래그하여 이동 · ⌥↑ ⌥↓ · 이름을 바꾸려면 두 번 클릭하거나 F2를 누르세요
ui-theme-name = 테마 이름
ui-theme-unsaved = 테마 변경 사항 저장 안 됨
ui-widgets-removed-by-agent = 에이전트가 위젯 { $name }을(를) 삭제했습니다.
ui-layouts-removed-by-agent = 에이전트가 레이아웃 { $name }을(를) 삭제했습니다.

## 가져오기

ui-import-title = PowerPoint 프레젠테이션 가져오기
ui-import-mode = 가져오기 방식
ui-import-hifi = 원본 그대로 복사
ui-import-hifi-note = 이 프레젠테이션용으로 만든 테마와 레이아웃으로 원본의 모양을 유지합니다.
ui-import-retrofit = 내 레이아웃 사용
ui-import-retrofit-note = 라이브러리의 레이아웃 팩과 테마로 슬라이드를 다시 만듭니다.
ui-import-layout-packs = 레이아웃 팩
ui-import-theme-default = 기본 테마
ui-import-no-packs = 라이브러리에 레이아웃 팩이 없습니다.
ui-import-tune = 에이전트로 미세 조정
ui-import-tune-note = 에이전트가 각 슬라이드를 원본과 비교해 차이를 바로잡습니다.
ui-import-tune-note-retrofit = 에이전트가 각 슬라이드를 원본과 비교하고, 레이아웃으로 표현할 수 없는 도형을 위한 위젯을 만듭니다.
ui-import-tune-unavailable = 사용할 수 있는 에이전트가 없습니다: { $reason }
ui-import-submit = 가져오기
ui-import-busy = 가져오는 중…
ui-import-dismiss-waiting = 대기 중인 파일 건너뛰기({ $count })
ui-update-available = Oku Slides { $version } 버전을 사용할 수 있습니다.
ui-update-install = 설치 후 다시 시작
ui-update-see-release = 릴리스 보기
ui-update-later = 나중에
ui-update-notice-close = 닫기
ui-update-installing = 업데이트 다운로드 중… { $percent }%
ui-update-downloading = 업데이트 다운로드 중…
ui-update-up-to-date = Oku Slides가 최신 버전입니다.
ui-update-check = 업데이트 확인…
ui-about = Oku Slides 정보
ui-about-version = 버전 { $version }
ui-about-changelog = 새로운 기능
ui-about-breaking = 호환되지 않음
ui-about-close = 닫기

ui-shortcut-theme = 테마, theme, themes

# Agent guides: the section of a pack or theme tab.
ui-guides-title = 에이전트 가이드
ui-guides-edit = 편집 방법
ui-guides-use = 사용 방법
ui-guides-count = { $count } / { $max }
ui-guides-origin-builtin = 기본 제공
ui-guides-origin-local = 내 것
ui-guides-origin-received = 받음
ui-guides-approve = 이 가이드 승인
ui-guides-awaiting = 승인하기 전에는 에이전트에 전달되지 않습니다.
ui-guides-awaiting-mixed = 승인하려면 이 가이드에 대한 편집을 취소하거나, 아직 대기 중인 가이드를 다시 쓰거나 비우세요.
# The received dialog: what a deck brings, validated before it enters the library.
ui-received-title = 이 프레젠테이션에는 팩이나 테마가 있습니다
ui-received-intro = 각각의 내용을 확인하세요. 확인하기 전에는 라이브러리에 아무것도 추가되지 않고 가이드도 에이전트에 전달되지 않습니다.
ui-received-offline = 팩과 테마는 파일이나 네트워크를 읽을 수 없습니다.
ui-received-add = 내 라이브러리에 추가
ui-received-approve = 가이드 승인
ui-received-dismiss = 확인
ui-received-later = 나중에
ui-received-install = 라이브러리에 추가됩니다
ui-received-kind-widgets = 위젯
ui-received-kind-layouts = 레이아웃
ui-received-kind-theme = 테마
ui-received-relation-new-pack = 새 팩
ui-received-relation-new-version = 새 버전
ui-received-relation-held = 이미 라이브러리에 있음
ui-received-kind-line = { $kind } · { $relation }
ui-received-namespace = 네임스페이스: { $namespace }
ui-received-items = 내용: { $names }
ui-received-more = { $names } 외 { $count }개
ui-received-requires = 필요: { $names }
ui-received-tokens = 토큰: { $names }
ui-received-fonts = 글꼴: { $names }
ui-received-profiles = 레이아웃 프로필 { $count }개
ui-received-code = Typst 코드: { NUMBER($kb) } KB
ui-trace-gone = 이 요소는 더 이상 존재하지 않습니다
ui-inspector = 인스펙터
ui-inspector-data = 데이터
ui-inspector-no-theme = 테마 없음
ui-inspector-offer = 에이전트가 제안함
ui-data-pane = 데이터
ui-data-pane-close = 데이터 닫기
ui-data-pane-resize = 데이터 크기 조정
ui-data-pane-maximize = 데이터 확대
ui-data-pane-restore = 데이터 축소
ui-data-shared-by = 뷰 { $count }개에서 공유
ui-data-tab = 데이터
ui-data-add = 데이터 추가
ui-data-rename = 이름 바꾸기
ui-data-remove = 삭제
ui-data-column-type = 열 유형
ui-data-type-text = 텍스트
ui-data-type-number = 숫자
ui-data-type-integer = 정수
ui-data-type-bool = 예/아니요
ui-data-type-date = 날짜
ui-data-views = 보기 { $count }개
ui-data-unused = 사용 안 함
ui-data-size = 열: { $columns } · 행: { $rows }
ui-data-page = { $total }행 중 { $first }–{ $last }행
ui-data-previous = 이전 행
ui-data-next = 다음 행
ui-data-open = 데이터 열기
ui-data-add-query = 쿼리 추가
ui-data-kind-manual = 직접 입력
ui-data-kind-query = 쿼리
ui-data-state-pending = 계산 중…
ui-data-state-ready = 준비됨
ui-data-state-failed = 실패
ui-data-query-sql = SQL 쿼리
ui-data-query-apply = 적용
ui-data-query-inputs = 읽는 데이터:
ui-data-query-edit = 쿼리 편집
ui-data-tags-title = 태그
ui-data-tags-add = 이 버전에 태그 지정
ui-data-tags-name = 태그 이름
ui-data-tags-remove = 태그 “{ $name }” 삭제
ui-data-tags-previous = PREVIOUS가 읽음
ui-data-tags-unreadable = 여기에 기록 없음
ui-themes = 테마
ui-offer-open = 열기: { $title }
ui-offer-settings = 제안된 설정: { $title }
ui-knowledge-awaiting = 이 프레젠테이션에는 아직 승인하지 않은 지식 파일이 { $count }개 있습니다: 에이전트는 이 파일을 읽을 수 없습니다.
ui-knowledge-review = 검토…
ui-knowledge-over-limit = 지식 베이스가 한도를 넘었습니다 ({ $limits }). 파일을 삭제해야만 한도 안으로 돌아옵니다: 에이전트에게 일부를 삭제해 달라고 요청하세요.
ui-knowledge-limit-too-many-files = 파일이 너무 많음
ui-knowledge-limit-file-too-large = 너무 큰 파일이 있음
ui-knowledge-limit-total-too-large = 전체 크기가 너무 큼
ui-knowledge-dialog-title = 받은 지식
ui-knowledge-size = { NUMBER($kb) } KB
ui-knowledge-show = 보기
ui-knowledge-hide = 숨기기
ui-knowledge-hidden-chars = 숨겨진 문자 { $count }개를 ⟨U+…⟩ 형태로 표시합니다.
ui-knowledge-approve = 승인
ui-knowledge-too-large = 이 파일은 너무 커서 승인할 수 없습니다. 삭제하세요.
ui-knowledge-more = 파일 { $count }개가 더 있지만 목록에 표시되지 않습니다.
ui-knowledge-close = 닫기
ui-knowledge-link-broken = 이 파일은 지식 베이스에 없습니다.
ui-knowledge-tree-label = 지식 파일
ui-knowledge-empty = 이 프레젠테이션에는 아직 지식이 없습니다.
ui-knowledge-awaiting-badge = 승인 대기 중
ui-knowledge-file-gone = { $path } 파일이 지식 베이스에서 제거되었습니다.
ui-knowledge-trace-gone = 이 파일은 더 이상 지식 베이스에 없습니다
ui-knowledge-truncated = 이 파일의 나머지 부분({ NUMBER($kb) } KB)은 표시되지 않습니다.
ui-knowledge-in-history = 기록을 보는 동안에는 지식 베이스를 사용할 수 없습니다.
ui-knowledge-header-invalid = 이 파일의 프런트매터를 읽을 수 없어 원본 텍스트를 표시합니다.
ui-markdown-failed = 이 텍스트를 표시할 수 없습니다.
ui-markdown-link-blocked = 이 링크는 여기에서 열 수 없습니다.
ui-knowledge-close-file = 파일 닫기
ui-knowledge-open-files = 열린 파일
ui-knowledge-header-type = 유형
ui-knowledge-header-status = 상태
ui-knowledge-header-tags = 태그
ui-knowledge-header-generated = 생성
ui-knowledge-header-verified = 확인됨
ui-knowledge-header-stale = 오래됨
ui-knowledge-header-sources = 출처
ui-knowledge-tab-title = { $name } — 지식
ui-data-canvas-tab-title = { $name } — 데이터
ui-knowledge-open = 지식 베이스
ui-knowledge-open-failed = 지식 베이스를 표시할 수 없습니다.
ui-tab-open-data-canvas = 데이터 캔버스
ui-data-canvas-in-history = 덱이 기록을 표시하고 있습니다. 기록을 닫으면 데이터 캔버스가 돌아옵니다.
ui-data-canvas-graph-failed = 데이터 그래프를 읽을 수 없습니다.
ui-data-canvas-reveal-failed = 슬라이드를 표시할 수 없습니다.
ui-data-canvas-previous = 이전 버전
ui-data-canvas-size = { $rows } × { $columns }
ui-data-canvas-graph = 데이터 그래프
ui-data-canvas-aria-node = Enter 또는 Space 키를 눌러 노드를 선택하세요.
ui-data-canvas-aria-edge = Enter 또는 Space 키를 눌러 링크를 선택하세요.
ui-data-canvas-controls = 캔버스 컨트롤
ui-data-canvas-zoom-in = 확대
ui-data-canvas-zoom-out = 축소
ui-data-canvas-fit = 화면에 맞추기
ui-data-canvas-minimap = 전체 지도
ui-data-canvas-derive = 새 파생 데이터
ui-data-canvas-derive-more = 함께 선택됨: { $count }
ui-data-canvas-expand = 항상 표 표시
ui-data-canvas-columns = 열
ui-data-picker-title = 어떤 데이터?
ui-data-picker-keys = ↑ ↓ 탐색 · Enter 선택 · Esc 취소
ui-data-picker-list = 덱의 데이터
ui-data-picker-new = 새 데이터
ui-data-picker-failed = 덱의 데이터를 읽을 수 없습니다.
ui-data-picker-old-chart = 이 프레젠테이션의 Base 팩은 데이터 기능보다 오래되었습니다. 이 차트의 데이터를 선택하려면 프레젠테이션 팩에서 업데이트하세요.
