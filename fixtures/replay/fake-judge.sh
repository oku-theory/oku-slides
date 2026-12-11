#!/bin/sh
# A judge that reads its prompt and prints a fixed verdict in the claude `-p` JSON envelope.
# With `OKU_TEST_JUDGE_FAIL_ON` set, it fails on a prompt containing that text instead.
prompt=$(cat)
if [ -n "$OKU_TEST_JUDGE_FAIL_ON" ] && printf '%s' "$prompt" | grep -qF -- "$OKU_TEST_JUDGE_FAIL_ON"; then
  echo "fake judge: told to fail" >&2
  exit 1
fi
cat <<'JSON'
{"type":"result","subtype":"success","is_error":false,"total_cost_usd":0.01,"result":"{\"scores\":{\"layout_richness\":4,\"widget_craft\":3,\"hierarchy_polish\":4,\"defects\":5,\"instruction_fidelity\":4,\"fact_fidelity\":5},\"per_slide\":[{\"slide\":1,\"comment\":\"clear title\"}],\"summary\":\"a tidy deck\"}"}
JSON
