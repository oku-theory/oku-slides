pdf-unreadable = PDF를 읽을 수 없습니다
pdf-unsupported-version = 더 새로운 버전의 Oku Slides에서 작성된 PDF입니다
pdf-corrupted = 이 PDF의 소스가 손상되었습니다
pdf-write = PDF를 저장할 수 없습니다

render-compile = 프레젠테이션을 렌더링할 수 없습니다
render-pdf = PDF 내보내기에 실패했습니다
render-no-page = 존재하지 않는 페이지입니다
render-image = 슬라이드의 이미지를 생성할 수 없습니다

render-setup = 렌더러를 시작할 수 없습니다
render-missing-image = 이미지 없음
diagnostic-error = 오류
diagnostic-warning = 경고
diagnostic = { $level } ({ $place }): { $message }
diagnostic-unplaced = { $level }: { $message }
diagnostic-hint = 힌트: { $hint }
diagnostic-unknown-color = 테마에 “{ $name }” 색이 없습니다: ink-muted로 그려집니다
diagnostic-recolor-failed = 이미지의 색을 바꿀 수 없습니다({ $mode }): 원본 그대로 그려집니다
render-chart-failed = 차트를 그릴 수 없음

registry-bad-pack-id = 잘못된 팩 식별자: { $id }
registry-base-pack-broken = 기본 제공 팩이 손상되었습니다({ $file }). 앱을 다시 설치하세요.
registry-duplicate-pack = 프레젠테이션의 팩 두 개가 { $pack }을(를) 공유합니다.
registry-compile = 팩의 위젯을 컴파일할 수 없습니다
registry-missing = 팩이 위젯을 선언하지 않았습니다
render-timeout = 렌더링이 { $seconds }초를 넘겨 중단되었습니다
render-out-of-memory = 렌더링에 { $mib } MiB가 넘는 메모리가 필요해 중단되었습니다
render-worker-lost = 렌더링 프로세스가 중지되었습니다: { $reason }
render-frame = 렌더링 프로세스의 메시지를 읽을 수 없습니다: { $reason }
render-page-too-large = 이 슬라이드는 미리 보기에 너무 큽니다({ $mib } MiB 초과, 대개 매우 큰 이미지 때문). PDF 또는 PNG로는 계속 내보낼 수 있습니다.
render-stale = 렌더링이 다른 요청으로 대체되었습니다. 다시 시도하세요
render-pack-disabled = '{ $pack }' 팩의 위젯은 이 세션에서 비활성화되었습니다
render-protocol = 렌더링 프로세스가 다른 버전의 Oku Slides에 속합니다. 애플리케이션을 다시 시작하세요
render-chart-ink = 이 어두운 테마에는 사용할 수 있는 색 “{ $color }”이(가) 없어 차트를 읽을 수 없습니다
render-remote = 렌더링 프로세스가 요청을 완료하지 못했습니다: { $reason }
registry-schema-remote = 위젯 레지스트리가 올바르지 않습니다: { $message }
probe-not-probed = 아직 확인되지 않음: 팩의 위젯에 할당된 시간이 끝났습니다. 다음 렌더링 때 확인합니다.
probe-too-many-files = 팩의 위젯 파일이 { $max }개를 넘습니다: 이 파일은 불러오지 않습니다.
probe-too-large = { $max } KiB를 넘습니다: 불러오지 않습니다.

import-unreadable = 이 프레젠테이션을 읽을 수 없습니다
import-not-a-presentation = 이 파일은 PowerPoint 프레젠테이션이 아닙니다
import-protected = 이 프레젠테이션은 암호화되었거나 이전 .ppt 형식입니다. 먼저 .pptx로 저장하세요
import-too-large = 이 프레젠테이션은 너무 커서 가져올 수 없습니다
import-output-too-large = 가져온 프레젠테이션이 가져오기에 허용되는 크기를 초과합니다
import-no-profiles = 선택한 레이아웃 팩에 프로필이 없습니다.
import-generated-registry = 이 가져오기를 위해 생성된 레이아웃이 올바르지 않습니다.
import-generated-pack = 이 가져오기를 위해 생성된 레이아웃의 매니페스트를 쓸 수 없습니다.
import-plan-refused = 이 가져오기를 위해 만든 덱이 올바르지 않습니다.
import-loss-list-levels = 목록 수준을 한 단계로 합쳤습니다
import-loss-merged-cells = 병합된 셀을 분리했습니다
import-loss-percent-stacked = 100% 누적 차트를 누적 차트로 표시했습니다
import-loss-chart-format = 차트의 숫자 서식 { $format }이(가) 유지되지 않음
import-loss-run-style = { $effect ->
    [underline] 밑줄이 사라졌습니다
    [strike] 취소선이 사라졌습니다
    [baseline] 위 첨자 또는 아래 첨자가 사라졌습니다
    [caps] 대문자 표시가 사라졌습니다
    [font] 일부 글꼴이 상자의 글꼴로 바뀌었습니다
    [tracking] 일부 자간이 상자의 자간으로 바뀌었습니다
    [weight] 일반 부분이 상자처럼 굵게 표시됨
    [slant] 똑바른 부분이 상자처럼 기울임꼴로 표시됨
   *[highlight] 강조 표시가 사라졌습니다
}
import-loss-transform = 회전, 대칭 또는 자르기가 사라졌습니다
import-loss-color-dropped = 색 { $color }에 가까운 테마 색이 없습니다. 테마 색을 사용했습니다
import-loss-text-truncated = 한도에 맞게 텍스트를 줄였습니다
import-loss-table-truncated = 한도에 맞게 표를 줄였습니다
import-loss-chart-truncated = 한도에 맞게 차트 데이터를 줄였습니다
import-loss-opaque = { $reason ->
    [media] 동영상 또는 소리를 가져오지 않았습니다 (대체 이미지 없음)
    [ole] 포함된 개체를 가져오지 않았습니다 (대체 이미지 없음)
    [math] 수식을 가져오지 않았습니다 (대체 이미지 없음)
    [smartart] SmartArt를 가져오지 않았습니다 (대체 이미지 없음)
   *[unknown] 지원되지 않는 개체를 가져오지 않았습니다 (대체 이미지 없음)
}
import-loss-smartart-layout = 그림이 없는 SmartArt: 텍스트를 카드로 배치했으며 다이어그램 레이아웃은 사라졌습니다
import-loss-unsupported-image = { $format } 형식의 이미지를 가져오지 않았습니다
import-loss-hidden-slide = 숨긴 슬라이드를 표시 상태로 가져왔습니다
import-loss-effects = 그림자, 반사, 3D 효과가 사라졌습니다
import-loss-series-dropped = 원형 차트는 계열 하나만 표시합니다. { $kept }개 유지, { $dropped }개 제외
import-loss-repeated-decor = 슬라이드 { $slides }장에서 반복되는 머리글 또는 바닥글 “{ $text }”을(를) 생략했습니다. 테마가 자체적으로 그립니다
import-loss-no-slot = 콘텐츠를 생략했습니다. 선택한 레이아웃에 놓을 자리가 없습니다
import-loss-moved-to-notes = 텍스트를 발표자 노트로 옮겼습니다. 표지에 놓을 자리가 없습니다
import-loss-items-dropped = 슬라이드에 요소가 너무 많습니다: 빠진 요소 { $dropped }개
import-loss-page-fitted = 원본 페이지({ $width } × { $height } pt)가 16:9가 아닙니다. 콘텐츠를 크기 조정하여 가운데에 배치했습니다
import-loss-paragraph-style = 단락 맞춤, 줄 간격, 단락 간격 또는 들여쓰기가 상자에 맞춰졌습니다
import-loss-shape-style = { $effect ->
    [gradient] 그라데이션이 단색으로 표시되었습니다
    [picture] 채우기 그림이 도형의 틀에 맞게 늘어났습니다
    [dash] 파선이 실선으로 표시되었습니다
    [arrow] 선의 화살촉이 그려지지 않음
   *[geometry] 알 수 없는 도형이 사각형으로 표시되었습니다
}
import-loss-layout-dropped = 한 팩에 레이아웃이 너무 많습니다: “{ $layout }”에는 위젯이 없어 해당 슬라이드는 빈 위젯을 쓰고 장식을 요소로 받습니다
import-loss-decor-truncated = 팩 파일 크기에 맞추려고 장식을 잘랐습니다: 빠진 요소 { $omitted }개
import-loss-table-style = 표 스타일을 근사했습니다: 고유한 셀 배경, 테두리, 열 너비, 행 높이 또는 글자 크기가 사라집니다
import-loss-overflow = 요소 “{ $element }”이(가) 슬라이드 가장자리를 벗어납니다
import-loss-empty-data = 데이터가 없는 표 또는 차트: 아무것도 배치하지 않았습니다
import-reference-unavailable = 시각 점수 없음: { $cause ->
    [timeout] 참조 렌더링이 너무 오래 걸렸습니다
    [memory] 참조 렌더링이 메모리를 너무 많이 사용했습니다
    [pages] 참조 렌더링은 { $reference }쪽이고 덱은 { $deck }쪽입니다
    [missing] LibreOffice(soffice)를 찾을 수 없습니다. import.soffice에 경로를 지정하세요
    [refused] LibreOffice를 찾았지만 여기서 실행할 수 없습니다. import.soffice에 스크립트가 아닌 바이너리(…/LibreOffice.app/Contents/MacOS/soffice)를 지정하세요
   *[failed] 참조 렌더러가 프레젠테이션을 읽지 못했습니다
}
import-region-suspect = 참조 렌더러의 알려진 오류로 제외한 차이: { $limit ->
    [autofit] PowerPoint가 배율을 저장하지 않으면 상자에 맞춘 텍스트를 축소합니다
    [tracking] 자간을 넓힌 텍스트를 더 넓게 그립니다
    [chart] 차트를 대략적으로만 그립니다
    [default_font] 프레젠테이션 기본값만 글꼴을 지정한 텍스트를 대체 글꼴로 그립니다
    [no_substitute] 이 글꼴의 대체 글꼴이 없어 다른 글꼴로 그립니다
    [smart_art_style] SmartArt 텍스트를 자체 스타일로 그립니다
   *[smart_art] SmartArt 텍스트를 너무 작게 그립니다
}
import-font-substituted = { $family }을(를) 메트릭이 호환되는 { $by }(으)로 바꿨습니다
import-font-missing = { $family }을(를) 찾을 수 없습니다. 텍스트는 { $by } 글꼴을 사용합니다
import-font-restricted = { $family }: 라이선스상 일부 스타일을 프레젠테이션에 포함할 수 없습니다. 해당 스타일의 텍스트는 다른 스타일을 사용합니다
import-font-restricted-substituted = { $family }은(는) 라이선스상 프레젠테이션에 포함할 수 없습니다. 메트릭이 호환되는 { $by }(으)로 바꿨습니다
import-font-restricted-missing = { $family }은(는) 라이선스상 프레젠테이션에 포함할 수 없습니다. 텍스트는 { $by } 글꼴을 사용합니다
import-font-too-large = { $family }: 파일이 너무 커서 덱에 포함할 수 없습니다. 텍스트는 { $by } 글꼴을 사용합니다
import-font-missing-no-fallback = { $family }도 테마의 본문 글꼴도 찾을 수 없습니다: 텍스트는 엔진의 기본 글꼴로 표시됩니다
import-font-too-large-no-fallback = { $family }: 파일이 너무 커서 덱에 포함할 수 없고 테마의 본문 글꼴도 없습니다: 텍스트는 엔진의 기본 글꼴로 표시됩니다
import-font-restricted-no-fallback = { $family }은(는) 라이선스상 프레젠테이션에 포함할 수 없고 테마의 본문 글꼴도 없습니다: 텍스트는 엔진의 기본 글꼴로 표시됩니다
import-warning-effect-ignored = 효과를 가져오지 못했습니다: { $detail }
import-warning-approximated = 근사치로 표시했습니다: { $detail }
import-warning-unreadable-item = 읽을 수 없는 항목을 건너뛰었습니다: { $detail }
import-warning-unreadable-part = 읽을 수 없는 부분: { $detail }
import-warning-missing-part = 누락된 부분: { $detail }
import-warning-unsupported-chart = 지원되지 않는 차트: { $detail }
import-warning-unsupported-image = 지원되지 않는 이미지 형식: { $detail }
import-warning-oversized-image = 이미지가 너무 커서 가져올 수 없습니다(픽셀 수): { $detail }
import-warning-external-image = 파일 외부에 연결된 이미지는 가져오지 않았습니다: { $detail }
import-warning-unsafe-svg = SVG 이미지에서 안전하지 않은 내용을 제거했거나 이미지를 버렸습니다: { $detail }
import-warning-unknown-table-style = 알 수 없는 표 스타일: { $detail }
import-warning-unsafe-link = 링크가 거부되었습니다: { $detail }
import-warning-nesting-too-deep = 중첩이 너무 깊어 잘렸습니다: { $detail }
import-warning-font-embedded-unreadable = 포함된 글꼴을 읽을 수 없습니다: { $detail }
import-warning-truncated = 경고가 너무 많습니다. 이후 경고는 생략됩니다
render-chart-too-many-values = 그릴 값이 너무 많습니다 ({ $count }개, 최대 { $max }개)

lint-at-slide = 슬라이드 { $number }({ $slide })
lint-at-element = 슬라이드 { $number }({ $slide })의 요소 { $element }
lint-underfilled = { $at }: 내용이 본문 영역의 { $fill }%만 채웁니다. 내용을 추가하거나 키우거나 더 여유 있는 레이아웃을 쓰세요
lint-empty-body = { $at }: { $kind ->
    [headings] 본문에 제목 줄만 있고 내용이 없습니다. 그 아래에 내용을 쓰거나 슬라이드를 삭제하세요
   *[empty] 제목 아래 본문이 비어 있습니다. 제목이 알리는 내용을 쓰거나 슬라이드를 삭제하세요
}
lint-overflow = { $at }: { $side ->
    [page] 다른 페이지로 넘칩니다. 텍스트를 줄이거나 슬라이드를 나누세요
    [right] 오른쪽 가장자리를 { $pt } pt 넘습니다. 줄이거나 폭을 좁히세요
   *[bottom] 아래쪽 가장자리를 { $pt } pt 넘습니다. 텍스트를 줄이거나 슬라이드를 나누세요
}
lint-overlap = { $at }: 텍스트가 { $with } 위에 겹쳐 그려집니다(작은 쪽의 { $pct }%). 둘 중 하나를 옮기거나 크기를 바꾸세요
lint-placeholder = { $at }: { $field }에 아직 자리 표시 텍스트 “{ $text }”가 있습니다. 실제 텍스트를 쓰세요
lint-title-count = { $at }: 제목은 { $said }을(를) 내세우지만 내용의 어떤 그룹도 그만큼 없습니다(가장 큰 그룹은 { $shown }). 제목과 슬라이드를 일치시키세요
lint-param-weights-count = { $at }: { $param } 비율은 { $columns }개 열에 { $parts }개 항이어서 열이 같은 너비로 그려집니다. { $columns }개 항의 비율이나 equal을 고르세요
lint-param-zero-total = { $at }: { $param }의 값 합계가 0이어서 요소가 비어 있는 상태로 그려집니다. 한 구간 이상에 0보다 큰 값을 넣으세요
lint-param-negative-value = { $at }: { $param }에 0보다 작은 값이 있어 요소가 비어 있는 상태로 그려집니다. 0 이상의 값을 사용하세요
lint-param-missing-target = { $at }: 진행 모드에 { $param }이(가) 없어 막대가 비어 있는 상태로 그려집니다. 막대를 채우는 값을 지정하세요
lint-param-target-not-positive = { $at }: { $param }이(가) 0보다 크지 않아 막대가 비어 있는 상태로 그려집니다. 0보다 큰 목표를 지정하세요
lint-param-unknown-endpoint = { $at }: { $param }의 링크가 “{ $from }”에서 “{ $to }”로 가지만 이 키 중 하나가 어떤 항목에도 속하지 않아 그려지지 않습니다. 기존 항목의 키를 쓰세요
lint-param-self-link = { $at }: { $param }의 링크가 “{ $key }”를 자기 자신과 이어 그려지지 않습니다. 서로 다른 두 항목을 이으세요
lint-param-duplicate-link = { $at }: { $param }의 “{ $from }”에서 “{ $to }”로 가는 링크가 두 번 있어 한 번만 그려집니다. 사본을 지우세요
lint-param-cycle = { $at }: { $param }의 “{ $from }”에서 “{ $to }”로 가는 링크가 고리를 닫아 그려지지 않습니다. 링크가 한 방향으로 가게 하세요
lint-param-duplicate-key = { $at }: { $param }의 여러 항목이 키 “{ $key }”를 가져 첫 항목만 그려집니다. 항목마다 고유한 키를 주세요
lint-param-missing-cells = { $at }: { $param }의 한 행에는 값이 { $found }개 있지만 열은 { $expected }개여서 빠진 셀은 비어 있게 그려집니다. 빠진 값을 추가하세요
lint-param-extra-cells = { $at }: { $param }의 한 행에 { $expected }개 열보다 값이 { $found }개로 많아 남는 값은 그려지지 않습니다. 남는 값을 지우세요
lint-param-several-recommended = { $at }: { $param }의 항목 { $count }개가 추천으로 표시되어 첫 번째만 강조됩니다. 하나만 남기세요
lint-param-span-columns = { $at }: { $param } 값은 { $span }개 열에 걸치지만 열이 { $columns }개뿐이어서 첫 번째 셀은 한 칸 크기로 그려집니다. 열을 늘리거나 한 열에 걸치는 값을 고르세요
lint-unchanged-slides = { $slides }: 렌더링이 바뀌지 않았으므로 사용자에게 보이는 것은 아무것도 바뀌지 않았습니다. 완료했다고 보고하지 마세요. 레이아웃이나 위젯이 설정한 값을 읽는지 확인하세요(흐름 슬롯 안의 프레임, 모드가 무시하는 매개변수)
lint-unchanged-deck = 프레젠테이션의 모양은 바뀌었지만 어떤 슬라이드의 렌더링도 바뀌지 않았으므로 사용자에게 보이는 것은 아무것도 바뀌지 않았습니다. 완료했다고 보고하지 마세요. 슬라이드가 설정한 값을 읽는지 확인하세요(어떤 위젯도 쓰지 않는 토큰, 이미 적용된 테마)
lint-unavailable = 쓰기는 완료되었지만 슬라이드 lint를 실행하지 못해({ $reason }) 보고된 발견 사항이 없습니다. 깨끗하다고 말하기 전에 deck_outline으로 덱을 확인하세요.
lint-reason-stale = 덱의 마지막 렌더링이 완료되지 않았습니다
lint-review-unavailable = 덱 검토를 실행하지 못해({ $reason }) 경고에 대해 알 수 없습니다. 깨끗하다고 말하기 전에 deck_outline으로 덱을 확인하세요.
review-text-gone = 요청 없이 프레젠테이션에서 삭제됨: { $tokens }. 의도한 것인지 확인하세요.
review-text-gone-more = 요청 없이 프레젠테이션에서 삭제됨: { $tokens } 외 { $more }개. 의도한 것인지 확인하세요.
review-text-stale = “{ $old }”이(가) { $done }에서 “{ $new }”(으)로 바뀌었지만 이전 표현이 { $left }에 아직 남아 있습니다. 요청에 포함되면 그곳에도 변경을 적용하세요.
review-list-more = { $list } 외 { $more }개
lint-count-2 = 두 가지, 2가지, 두 개, 2개
lint-count-3 = 세 가지, 3가지, 세 개, 3개
lint-count-4 = 네 가지, 4가지, 네 개, 4개
lint-count-5 = 다섯 가지, 5가지, 다섯 개, 5개
lint-count-6 = 여섯 가지, 6가지, 여섯 개, 6개
lint-count-7 = 일곱 가지, 7가지, 일곱 개, 7개
lint-count-8 = 여덟 가지, 8가지, 여덟 개, 8개
lint-count-9 = 아홉 가지, 9가지, 아홉 개, 9개
lint-count-10 = 열 가지, 10가지, 열 개, 10개
lint-count-measures = 년, 개월, 달, 주, 일, 시간, 분, 초, 만, 억, 천, 백, 배, 퍼센트, 원, 달러, 유로, kg, km, gb, usd, krw, 월
lint-count-labels = 단계, 제, 파트, 장, 페이지, 슬라이드, 섹션, 레벨, 라운드, 버전, 분기, 번, 중
lint-count-ranks = 톱, 탑, 베스트, 상위, 최고
lint-param-short-trend = { $at }: { $param }의 추이에 숫자가 하나뿐이어서 스파크라인을 그리지 않습니다. 숫자를 두 개 이상 주거나 삭제하세요
lint-param-gauge-range = { $at }: { $param }의 게이지는 최댓값이 최솟값보다 크지 않아 트랙만 그려집니다. 최솟값보다 큰 최댓값을 설정하세요
