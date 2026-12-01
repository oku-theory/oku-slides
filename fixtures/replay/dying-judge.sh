#!/bin/sh
# A judge that answers once, then kills the `replay judge` that called it: an interrupted
# re-judge. `OKU_TEST_JUDGE_MARK` names the file recording the first answer.
cat >/dev/null
if [ -e "$OKU_TEST_JUDGE_MARK" ]; then
  kill -9 "$PPID"
  exit 1
fi
: >"$OKU_TEST_JUDGE_MARK"
cat <<'JSON'
{"type":"result","subtype":"success","is_error":false,"total_cost_usd":0.01,"result":"{\"scores\":{\"layout_richness\":2,\"widget_craft\":2,\"hierarchy_polish\":2,\"defects\":2,\"instruction_fidelity\":2,\"fact_fidelity\":2},\"per_slide\":[{\"slide\":1,\"comment\":\"plain\"}],\"summary\":\"the second judge\"}"}
JSON
