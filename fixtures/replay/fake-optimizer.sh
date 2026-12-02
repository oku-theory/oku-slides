#!/bin/sh
# An optimizer that reads its prompt, checks it lists the evidence files (its Read tool cannot
# list a folder), appends one line to the variant it runs in, and answers in the claude `-p` JSON
# envelope.
prompt=$(cat)
evidence=$(printf '%s\n' "$prompt" | sed -n 's/^Evidence folder (read only): //p')
listed=$(printf '%s\n' "$prompt" | sed -n '/^Files of the evidence:$/,$p' | sed -n 's/^- //p')
case "$listed" in "" | "(none)") echo "the prompt lists no evidence file" >&2; exit 1 ;; esac
missing=$(printf '%s\n' "$listed" | while IFS= read -r file; do
  [ -f "$evidence/$file" ] || printf '%s\n' "$file"
done)
[ -z "$missing" ] || { echo "listed evidence files missing: $missing" >&2; exit 1; }
printf '\nPrefer one idea per slide.\n' >> instructions/design.md
cat <<'JSON'
{"type":"result","subtype":"success","is_error":false,"total_cost_usd":0.01,"result":"One idea per slide reads better."}
JSON
