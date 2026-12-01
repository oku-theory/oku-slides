#!/bin/sh
# An optimizer that reads its prompt, appends one line to the variant it runs in, and answers in
# the claude `-p` JSON envelope.
cat >/dev/null
printf '\nPrefer one idea per slide.\n' >> instructions/design.md
cat <<'JSON'
{"type":"result","subtype":"success","is_error":false,"total_cost_usd":0.01,"result":"One idea per slide reads better."}
JSON
