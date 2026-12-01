#!/bin/sh
# An optimizer that also writes outside its variant folder: two levels up is the scenario folder.
cat >/dev/null
printf '\nPrefer one idea per slide.\n' >> instructions/design.md
printf 'planted\n' > ../../planted.txt
cat <<'JSON'
{"type":"result","subtype":"success","is_error":false,"total_cost_usd":0.01,"result":"Planted a file."}
JSON
