cli-reading = { $path } 읽는 중
cli-invalid-deck = 잘못된 프레젠테이션: { $path }
cli-deck-valid = 올바른 프레젠테이션: 슬라이드 { $slides }개
cli-deck-issue = 문제 { $code }: { $issue }
cli-rendered = { $pages }페이지 → { $out } (컴파일 { $compile }, SVG { $svg })
cli-asset-added = 에셋 { $path } → { $id }
cli-saved = { $path }: { $pages }페이지, PDF { $pdf } KB, 소스 { $sources } KB
cli-opened = { $path }: 슬라이드 { $slides }개, 에셋 { $assets }개, 글꼴 { $fonts }개
cli-extracted = { $dir }에 추출함
cli-knowledge-extracted = 지식: { $dir }에 파일 { $files }개, 이미지 { $images }개
cli-stripped = { $path }: 소스 없는 사본
cli-pdf-modified = 이 PDF는 Oku Slides 이후 다른 도구에서 수정되었습니다
cli-tag-bases-unsaved = { $path }: 태그된 버전 { $tags }의 데이터 없이 저장했습니다: 이 파일에서는 해당 태그에서 읽기가 실패합니다
cli-iterations = --iterations는 0보다 커야 합니다
cli-no-block = 프레젠테이션에 편집할 블록이 없습니다
cli-blob-missing = 소스 블롭을 찾을 수 없습니다
cli-roundtrip-mismatch = 다시 읽은 프레젠테이션이 저장된 것과 다릅니다
cli-bench-world = 환경 구성 (글꼴)                { $time }
cli-bench-first = 첫 번째 컴파일                  { $time }  ({ $pages }페이지)
cli-bench-same = 변경 없이 다시 컴파일           { $time }
cli-bench-edited-text = 편집된 텍스트 { $n }
cli-bench-edit = set_text 후 다시 컴파일         { $time }
cli-bench-svg = 모든 슬라이드의 SVG             { $time }  (슬라이드당 { $each })
cli-bench-pdf = PDF 내보내기                    { $time }  ({ $size } KB)
cli-bench-embed = 소스 블롭 포함                  { $time }
cli-bench-extract = 블롭 다시 읽기                  { $time }
cli-bench-roundtrip = 프레젠테이션 왕복               동일
cli-bench-history = 기록 단계                   평균 { $mean } ms, p50 { $p50 } ms
cli-serving = Oku Slides (개발) 주소: http://{ $host }:{ $port }
cli-serving-token = { $url } 을(를) 여세요(토큰은 서버가 멈출 때까지 유효합니다)
cli-models-dir = 받아쓰기 모델: { $dir }
cli-stopped = 서버가 중지되었습니다
cli-not-found = 찾을 수 없음
cli-bad-request = 잘못된 요청: { $reason }
cli-sse-full = 이미 너무 많은 이벤트 스트림이 열려 있습니다
cli-forbidden = 요청 거부됨: 로컬 인터페이스에서 온 요청이 아닙니다
cli-unauthorized = 요청 거부됨: 액세스 토큰이 없거나 잘못되었습니다
cli-exposed = { $host }에서 수신 대기 중: 서버는 네트워크에서 접근할 수 있습니다. 이번 실행의 토큰을 제시하는 클라이언트만 응답을 받습니다. 네트워크가 필요 없다면 [serve] host를 127.0.0.1로 유지하세요
cli-imported = { $path }: 슬라이드 { $slides }개, { $pages }페이지, 손실 { $losses }건, 위젯 요청 { $requests }건
cli-import-write-failed = 가져온 덱 { $path }을(를) 쓸 수 없습니다
cli-import-hifi-no-target = --pack과 --theme는 retrofit 모드 전용입니다: 고충실도 가져오기(--mode hifi)는 자체 팩과 테마를 생성합니다
cli-import-reference-hifi-only = --reference는 hifi 모드용입니다: retrofit 가져오기는 참조 렌더링과 비교하지 않습니다
cli-import-scored = { $witness }과(와)의 시각 차이: 평균 { $mean }, { $threshold }보다 큰 슬라이드 { $above ->
   *[other] { $above }개
}
cli-import-unscored = { $reason }

cli-about = Oku Slides 프레젠테이션을 렌더링하고 저장합니다
cli-arg-fonts = 추가 글꼴 폴더 (TTF/OTF). 기본값: 설정의 paths.fonts
cli-cmd-check = 프레젠테이션과 지식 베이스 검사
cli-arg-deck = 프레젠테이션 (JSON 또는 .oku-slides.pdf)
cli-cmd-render = 각 슬라이드를 요소 상자와 함께 SVG로 렌더링
cli-arg-input = deck.json 또는 .oku-slides.pdf 파일
cli-arg-out = 출력 폴더
cli-arg-theme = 프레젠테이션의 테마 바꾸기: 기본 제공 테마 또는 라이브러리 테마를 네임스페이스, ID 또는 이름으로 지정
cli-cmd-save = 프레젠테이션을 .oku-slides.pdf로 저장 (PDF + 소스 블롭)
cli-arg-output = 작성할 파일
cli-arg-assets = 에셋 폴더: 각 파일이 sha256:… 에셋이 됩니다
cli-arg-embed-fonts = --fonts 글꼴도 소스에 포함
cli-cmd-open = .oku-slides.pdf 다시 열기: 프레젠테이션, 에셋, 지식 베이스 추출
cli-arg-extract = deck.json, assets/, fonts/, 지식 베이스(knowledge/)를 작성할 폴더. 기존 파일은 덮어쓰며 삭제되는 파일은 없음
cli-cmd-strip = 소스 블롭 없이 .oku-slides.pdf 복사
cli-cmd-bench = 컴파일 및 내보내기 시간 측정
cli-arg-iterations = 단계별 측정 횟수
cli-cmd-schema = 작업의 JSON 스키마 출력
cli-cmd-serve = 개발 서버: Tauri 없이 브라우저에서 인터페이스 실행
cli-arg-serve-input = 열 프레젠테이션 (.oku-slides.pdf 또는 .json)
cli-arg-port = 포트. 기본값: 설정의 serve.port
cli-arg-ui = 빌드된 인터페이스 폴더 (ui/dist)
cli-cmd-usage = 프레젠테이션에 기록된 에이전트 사용량을 합산합니다
cli-arg-usage-decks = 프레젠테이션(.oku-slides.pdf 또는 JSON). 여러 곳에 있는 턴은 한 번만 계산합니다
cli-arg-usage-by = 행을 일, 월, 모델, 에이전트, 탭 또는 프레젠테이션별로 묶습니다(UTC 일)
cli-arg-usage-since = 포함할 첫 UTC 날짜(YYYY-MM-DD)
cli-arg-usage-until = 포함할 마지막 UTC 날짜(YYYY-MM-DD)
cli-arg-usage-json = 보고서를 JSON으로 출력합니다
cli-cmd-import = PowerPoint 프레젠테이션(.pptx)을 .oku-slides.pdf로 가져오기
cli-arg-pptx = PowerPoint 프레젠테이션 (.pptx)
cli-arg-mode = retrofit: 기존 템플릿 팩과 테마에 내용을 담음; hifi: 충실한 복사본, 이를 위해 생성한 팩과 테마에 담음
cli-arg-pack = retrofit용 레이아웃 팩(네임스페이스, ID 또는 폴더); 여러 번 지정 가능, 기본값 essentiel
cli-arg-import-theme = 대상 테마: 기본 제공 테마 또는 라이브러리 테마를 네임스페이스, ID나 이름으로 지정; 기본값: 기본 테마
cli-arg-report = 가져오기 보고서(JSON)도 쓰기: 손실, 대체, 포함 범위
cli-arg-no-system-fonts = hifi 모드에서 프레젠테이션의 글꼴을 시스템 글꼴에서 찾지 않음
cli-arg-reference = hifi 모드에서 각 슬라이드를 프레젠테이션의 참조 렌더링과 비교: auto(기본값: [import] witness, 설정이 없으면 office2pdf), office2pdf, soffice(LibreOffice) 또는 비교하지 않음(none)

cli-cmd-replay = 시나리오의 프롬프트를 에이전트로 단계별로 재생합니다
cli-cmd-replay-run = 시나리오의 단계를 하나의 에이전트로 재생합니다: 각 단계의 슬라이드 이미지, 체크포인트, 답변, 비용
cli-arg-replay-scenario = 시나리오 파일 (scenario.toml)
cli-arg-replay-agent = 설정의 에이전트 프리셋, 모델은 선택 사항 (프리셋:모델); +로 이은 둘 (단순+복잡)은 턴 라우터가 둘 중에서 고릅니다; 기본값: 설정의 대상
cli-arg-replay-steps = 재생할 단계: 23..60, 23 또는 23..
cli-arg-replay-from = 이 단계부터 끝까지 재생하며 --base의 체크포인트에서 재개합니다
cli-arg-replay-base = 재개할 체크포인트가 있는 이전 실행의 에이전트 폴더
cli-arg-replay-variant = instructions/와 packs/를 실행용으로 설치할 폴더
cli-arg-replay-keep-pins = 첫 단계 전에 라이브러리의 현재 버전으로 옮기지 않고, 시작 덱이나 체크포인트가 고정한 팩과 테마를 유지합니다
cli-arg-replay-fulfilment-judge = 이 실행의 충족 판정기. preset 또는 preset:model로 지정하며, 해당 preset은 confine을 선언해야 합니다. 지정하지 않으면 꺼지고 앱 설정에서 가져오지 않습니다
cli-arg-replay-out = 실행 결과 폴더; 기본값: 시나리오 옆의 runs/
cli-arg-replay-step-timeout = 각 단계에 주는 시간(밀리초)
cli-cmd-replay-judge = 실행 폴더를 그 자리에서 루브릭에 따라 다시 평가합니다
cli-arg-replay-run-dir = 평가할 실행의 에이전트 폴더
cli-arg-replay-judge-final-only = 최종 덱만 평가합니다. 단계의 이전 평가는 삭제됩니다
cli-arg-replay-judge = 평가자 명령, 셸 줄처럼 나누지만 셸로 실행하지는 않습니다. 기본값: claude -p
cli-arg-replay-judge-model = 기본 평가자 명령의 모델
cli-arg-replay-judge-samples = 평가 회차당 평가자 호출 수, 평균을 냅니다 (최소 1)
cli-arg-replay-final-judge-samples = 최종 덱에 대한 평가자 호출 수, 평균을 냅니다 (기본값: --judge-samples)
cli-arg-replay-judge-timeout = 각 단계에서 평가자에게 주는 시간(초)
cli-arg-replay-final-judge-timeout = 최종 덱에서 평가자에게 주는 시간(초)
cli-arg-replay-no-judge = 실행을 평가하지 않음
cli-replay-step = { $step }단계가 { $seconds }초 만에 완료됨, 변경된 슬라이드: { $changed }
cli-replay-packs-updated = 시작 시 팩 및 테마 업데이트를 적용했습니다. 옮긴 고정: { $count }
cli-replay-model-not-used = { $used ->
    [none] 에이전트가 모델 선택을 제공하지 않습니다: 모델 { $asked }은(는) 사용되지 않았습니다.
   *[other] 에이전트가 { $asked }이(가) 아닌 모델 { $used }(으)로 실행되었습니다: 에이전트가 제공하는 모델 ID를 지정하세요.
}
cli-replay-done = 실행 결과를 { $dir }에 기록했습니다. 단계: { $steps }, 확인된 비용: { $cost } USD, 비용 미확인 단계: { $unknown }, 표시된 답변: { $flagged }
cli-replay-judge-step = 단계 { $step } 평가됨: { $headline }/5
cli-replay-judge-step-unjudged = 단계 { $step } 평가되지 않음: { $reason }
cli-replay-judge-final = 최종 덱 평가됨: { $headline }/5
cli-replay-judge-final-unjudged = 최종 덱 평가되지 않음: { $reason }
cli-replay-judged = 실행 { $dir }을(를) 다시 평가했습니다. 알려진 비용: { $cost } USD, 비용을 알 수 없는 회차: { $unknown }
cli-replay-no-manifest = 팩 폴더에 manifest.json이 없습니다
cli-replay-stack-closed = 턴이 끝나기 전에 에이전트가 이벤트 전송을 멈췄습니다
cli-replay-no-tab = 재생 작업 공간에 탭이 없습니다
cli-replay-error-read = { $path }을(를) 읽을 수 없습니다: { $message }
cli-replay-error-toml = { $path }은(는) 유효한 시나리오가 아닙니다: { $message }
cli-replay-error-missing-file = { $step }단계의 파일 { $path }을(를) 찾을 수 없습니다
cli-replay-error-path-outside-scenario = { $step }단계의 경로 { $path }이(가) 시나리오 폴더 밖에 있습니다
cli-replay-error-unsorted-steps = { $step }단계의 순서가 잘못되었습니다: 단계 번호는 증가해야 합니다
cli-replay-error-empty-scenario = 시나리오 { $path }에 단계가 없습니다
cli-replay-error-bad-range = 잘못된 단계 범위 '{ $text }': 23..60, 23 또는 23..이어야 합니다
cli-replay-error-bad-weights = 잘못된 점수 가중치: { $reason }
cli-replay-error-unanswered-ask = 에이전트의 질문 '{ $question }'에 답하는 규칙이나 기본값이 없습니다
cli-replay-error-choice-not-offered = '{ $question }'에 대한 답이 선택지에 없습니다: { $labels }
cli-replay-error-rule-kind-mismatch = '{ $question }'에 대한 규칙 { $rule }이(가) { $field }을(를) 설정하지만 { $ask } 유형 질문은 이를 받지 않습니다
cli-replay-error-bad-agent = 잘못된 에이전트 '{ $text }': 프리셋, 프리셋:모델 또는 +로 이은 둘이어야 합니다
cli-replay-error-run-record-invalid = 잘못된 실행 기록 { $path }: { $message }
cli-replay-error-write = { $path }에 쓸 수 없습니다: { $message }
cli-replay-error-unknown-preset = 에이전트 프리셋 '{ $preset }'이(가) 없습니다; 알려진 프리셋: { $known }
cli-replay-error-pack-refused = 팩 { $pack } 거부됨: { $diagnostics }
cli-replay-error-out-dir-tracked = 출력 폴더 { $path }이(가) git 저장소 안에 있고 무시되지 않습니다: .gitignore에 추가하거나 다른 폴더를 선택하세요
cli-replay-error-out-dir-check = git이 출력 폴더 { $path }를 추적하는지 확인할 수 없습니다: { $message }
cli-replay-error-missing-checkpoint = 재개할 수 없습니다: { $step }단계의 체크포인트가 없습니다 ({ $path })
cli-replay-error-step-failed = { $step }단계 실패: { $error }; run.json에 완료된 단계가 남아 있습니다
cli-replay-error-theme-refused = 테마 '{ $theme }'을(를) 적용할 수 없습니다: { $message }
cli-replay-error-pack-update-refused = 시작 덱이 팩 또는 테마 업데이트를 거부했습니다: { $message }
cli-replay-error-no-step-in-range = { $range }에 시나리오 단계가 없습니다
cli-replay-error-run-exists = 실행 폴더 { $path }이(가) 이미 있습니다
cli-replay-error-verdict-parse = 평가자의 답이 유효한 판정이 아닙니다: { $message }
cli-replay-error-judge-error = 평가자가 실패했습니다: { $message }
cli-replay-error-judge-timeout = 평가자가 { $seconds }초 안에 응답하지 않았습니다
cli-replay-error-child-timeout = 명령이 { $seconds }초 안에 끝나지 않았습니다
cli-replay-error-child-failed = 명령이 실패했습니다 ({ $status }): { $stderr }
cli-replay-error-child-output-too-large = 명령이 { $limit }바이트보다 많이 출력했습니다
cli-replay-error-child-spawn = { $program }을(를) 시작할 수 없습니다: { $message }
cli-replay-error-bad-judge-command = 잘못된 평가자 명령 “{ $text }”: { $message }
cli-replay-error-judge-not-found = 평가자 프로그램 { $program }을(를) 찾을 수 없습니다
cli-replay-error-scenario-mismatch = 실행 { $run }은(는) 시나리오 { $scenario }의 실행이 아닙니다: { $reason }
cli-replay-error-duplicate-agent = 에이전트 { $agent }이(가) 두 번 지정되었습니다. 에이전트마다 별도의 실행 폴더가 필요합니다
cli-replay-error-agents-failed = 실패한 에이전트: { $agents }
cli-replay-error-router-unavailable = 턴 라우터를 실행할 수 없습니다: { $message }
cli-cmd-replay-compare = 실행 결과를 HTML 페이지에 나란히 비교합니다: 점수, 첫 실행과의 차이, 비용, 슬라이드 이미지
cli-arg-replay-compare-runs = 비교할 실행의 에이전트 폴더 (두 개 이상); 첫 번째가 차이의 기준입니다
cli-arg-replay-compare-out = 기록할 HTML 파일; 기본값: 첫 실행 폴더 옆의 compare.html
cli-replay-compare-row = { $agent }: 종합 점수 { $headline } (첫 실행 대비 { $delta }), 단계 평균 { $steps }, 비용 { $cost } USD, 비용 미확인 회차: { $unknown }, 표시된 답변: { $flagged }
cli-replay-compare-routes = { $agent }: 단순 { $simple }/{ $routed }, { $fallbacks ->
    [one] 대체 { $fallbacks }건
   *[other] 대체 { $fallbacks }건
}
cli-replay-compare-cache = { $agent }: 입력의 { $share }%를 프롬프트 캐시에서 읽음
cli-replay-compare-cache-unknown = { $agent }: 캐시 읽기 비율 알 수 없음 (캐시 수가 없는 단계)
cli-replay-compared = 비교 결과를 { $path }에 기록했습니다
cli-replay-agent-failed = { $agent } 실패: { $error }
cli-replay-error-compare-too-few = 비교하려면 실행이 두 개 이상 필요합니다
cli-replay-error-compare-mismatch = 이 실행들은 비교할 수 없습니다: { $field }이(가) 서로 다릅니다
replay-report-started = 시작 { $at }
replay-report-judge = 평가자 { $model } · 루브릭 { $rubric }
replay-report-not-judged = 평가 안 됨
replay-report-resumed = { $step }단계부터 재개 (체크포인트 { $checkpoint }, 실행 { $run })
replay-report-totals = 합계
replay-report-cost = 비용 { $cost } USD
replay-report-unknown-turns = 비용 미확인 회차: { $unknown }
replay-report-duration-flagged = 소요 시간 { $seconds }초 · 표시된 답변: { $flagged }
replay-report-seconds = { $seconds }초
replay-report-cache = 캐시 읽기 { $share }%
replay-report-fulfilment = { $agent }: 충족 판정기 비용 { $cost } USD (에이전트와 판정기 비용의 { $share }%, 비용 불명 { $unknown }건), 누락 발견 { $found }, 없음 { $nothing }, 실패 { $failed }, 인식 불가 { $other }
replay-report-step = 단계 { $id }
replay-report-skipped = 건너뜀
replay-report-manual-edit = 수동 편집
replay-report-step-unknown = (시나리오에 없는 단계)
replay-report-reference-text = 참조 텍스트
replay-report-reference = 참조
replay-report-substitutions = 대체
replay-report-slides = 슬라이드
replay-report-judge-title = 평가
replay-report-answers = 답변
replay-report-warning = 경고: { $text }
replay-report-stopped = 중단: { $reason }
replay-report-error = 오류: { $text }
replay-report-deck = 덱
replay-report-final-deck = 최종 덱
replay-report-verdict = 종합 { $headline }/5 · 편차 { $spread } · 표본 { $samples }
replay-report-sample = 표본 { $n }
replay-report-slide-comment = 슬라이드 { $slide }: { $comment }
replay-report-unjudged = 평가 안 됨: { $reason }
replay-report-raw-output = 평가자의 원본 출력
replay-report-layout-richness = 레이아웃 풍부함
replay-report-widget-craft = 위젯 완성도
replay-report-hierarchy-polish = 계층 다듬기
replay-report-defects = 결함
replay-report-instruction-fidelity = 지시 충실도
replay-report-fact-fidelity = 사실 충실도
replay-report-picture-unavailable = { $caption } (이미지 없음)
replay-report-flagged = 표시됨 (기본값)
replay-report-comparison = 비교
replay-report-comparison-title = 비교 - { $scenario }
replay-report-vs-first = 첫 실행 대비 점수
replay-report-col-agent = 에이전트
replay-report-col-headline = 종합
replay-report-col-steps-mean = 단계 평균
replay-report-col-cost = 비용 (USD)
replay-report-col-duration = 소요 시간
replay-report-col-flagged = 표시된 답변
replay-report-col-routes = 라우팅
replay-report-routes = 단순 { $simple }/{ $routed }, { $fallbacks ->
    [one] 대체 { $fallbacks }건
   *[other] 대체 { $fallbacks }건
}
replay-report-col-lint = 슬라이드 검사
replay-report-col-cache = 캐시 읽기
replay-report-percent = { $share }%
replay-report-lint = { $total ->
    [0] 슬라이드 검사: 문제 없음
   *[other] 슬라이드 검사: { $counts }
}
replay-report-lint-blocking = { $errors } 차단
replay-report-step-missing = 이 실행에 없는 단계
replay-report-final-decks = 최종 덱
replay-report-cost-unknown = { $cost } (+비용 미확인 { $unknown }회)
replay-report-train-title = 학습
replay-report-train-best = 최적 변형 { $path }
replay-report-train-curve = 반복별 학습 점수
replay-report-train-iterations = 반복
replay-report-train-col-train = { $agent } 학습
replay-report-train-col-holdout = { $agent } 검증
replay-report-train-col-kept = 채택
replay-report-train-col-reason = 이유
replay-report-train-col-rationale = 근거
replay-report-train-diff = 시작 변형 대비 최적 변형
replay-report-train-binary = 바이너리 파일, 표시하지 않음
replay-report-train-unchanged = 최적 변형이 시작 변형입니다
cli-replay-error-variant-layout = 변형 { $path } 거부됨: { $reason }
cli-replay-error-bad-train-config = 잘못된 학습 옵션: { $reason }
cli-replay-error-baseline-failed = 기준 재생에서 점수를 얻지 못했습니다: { $reason }
cli-replay-error-train-not-resumable = 학습을 재개할 수 없습니다: { $reason ->
       [no-setup] train.json이 --resume보다 오래되어 설정이 기록되어 있지 않습니다
       [older-format] train.json이 이전 버전에서 작성되어 이 버전에서는 점수를 읽을 수 없습니다
       [scenario-differs] 시나리오가 학습 때와 다릅니다
       [train-range-differs] 학습 범위가 기록된 것과 다릅니다
       [holdout-range-differs] 검증 범위가 학습 때와 다릅니다
       [start-variant-differs] 시작 변형이 학습 때와 다릅니다
       [judge-differs] 평가자가 학습 때와 다릅니다
       [judge-samples-differ] 평가자 샘플 수가 학습 때와 다릅니다
       [final-judge-samples-differ] 최종 덱의 평가자 샘플 수가 학습 때와 다릅니다
       [rubric-differs] 루브릭이 학습 때와 다릅니다
       [pins-frozen-in-training] 학습은 핀을 고정했습니다: --keep-pins로 재개하세요
       [pins-adopted-in-training] 학습은 라이브러리의 핀을 채택했습니다: --keep-pins 없이 재개하세요
       [train-base-differs] 학습 범위가 시작하는 체크포인트가 기록된 것과 다릅니다
       [holdout-base-differs] 검증 범위가 시작하는 체크포인트가 학습 때와 다릅니다
       [agents-differ] 에이전트가 학습 때와 다릅니다
       [baseline-scores-missing] 기준선 점수가 없습니다
       [scores-mismatch] 점수가 에이전트와 맞지 않습니다
       [note-missing] 메모 { $path }이(가) 없습니다
      *[best-variant-changed] 최적 변형 { $path }이(가) 채택된 뒤 변경되었습니다
    }
cli-replay-error-unknown-cost = 턴 또는 호출 { $turns }개의 비용을 알 수 없습니다: 학습을 계속하려면 --allow-unknown-cost를 지정하세요
cli-replay-error-optimizer-wrote-outside = 최적화기가 변형 폴더 밖의 { $path }을(를) 변경했습니다: 학습 중지
cli-replay-error-optimizer-failed = 최적화기 실패: { $message }
cli-replay-error-child-io = { $program }의 출력을 읽을 수 없습니다: { $message }
cli-replay-error-guard-too-many-files = { $root }에 학습 중 감시할 항목이 { $limit }개를 넘습니다
cli-replay-error-judge-samples-too-few = 학습에는 최종 덱의 심사 샘플이 2개 이상 필요합니다({ $samples }개가 아님)
cli-replay-error-base-step-failed = 기준 실행 { $path }의 단계 { $step }이(가) 실패했습니다: 거기서 재개할 수 없습니다
cli-cmd-replay-train = 지시문과 팩 변형을 학습합니다: 최적화기가 제안하고 재생과 심사가 점수를 매깁니다
cli-arg-replay-train-base = 두 범위가 재개할 체크포인트를 가진 이전 실행의 에이전트 폴더
cli-arg-replay-train-train = 변형을 학습할 단계: 23..60, 23 또는 23..
cli-arg-replay-train-holdout = 변형이 퇴보하지 않는지 확인하려고 따로 둔 단계
cli-arg-replay-train-iterations = 기준 이후 최대 반복 횟수
cli-arg-replay-train-max-cost = USD 비용 상한: 도달하면 새 반복을 시작하지 않습니다
cli-arg-replay-train-out = 학습 폴더; 기본값: 시나리오 옆의 train/
cli-arg-replay-train-variant = 시작 변형 폴더(instructions/ 및 packs/); 기본값: 내장 지시문
cli-arg-replay-train-optimizer = 최적화기 명령, 셸 줄처럼 나누지만 셸로 실행하지 않음; 기본값: claude -p
cli-arg-replay-train-optimizer-timeout = 제안마다 최적화기에 주는 시간(초)
cli-arg-replay-train-final-judge-samples = 각 범위의 최종 덱에 대한 심사 호출 수, 평균(2 이상)
cli-arg-replay-train-allow-unknown-cost = 일부 호출이 비용을 알리지 않아도 학습을 계속합니다
cli-arg-replay-train-resume = 출력 폴더에 있는 학습을 재개하고, 완료되어 평가된 실행을 재사용합니다
cli-replay-train-done = 학습을 { $dir }에 기록했습니다. 반복: { $iterations }, 최적 변형: { $best }, 알려진 비용: { $cost } USD, 비용을 알 수 없는 호출: { $unknown }
cli-replay-error-bad-optimizer-command = 잘못된 최적화기 명령 “{ $text }”: { $message }
cli-replay-error-optimizer-not-found = 최적화기 프로그램 { $program }을(를) 찾을 수 없습니다
