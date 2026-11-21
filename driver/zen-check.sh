#!/bin/bash
# zen-check.sh — exit 0 if hy4-flash-free serves a completion on Zen, else 1.
# A 2-second probe: listing the model proves nothing (it lists while down).
# Never prints the key.
set -u
if [ -f ~/workspace/wreck/.env ]; then
  set -a; . ~/workspace/wreck/.env 2>/dev/null; set +a
fi
KEY="${OPENCODE_API_KEY:-}"
[ -n "$KEY" ] || { echo "ZEN DOWN (no OPENCODE_API_KEY)"; exit 1; }
RESP=$(curl -s --max-time 10 https://opencode.ai/zen/v1/chat/completions \
  -H "Authorization: Bearer $KEY" -H "Content-Type: application/json" \
  -d '{"model":"hy4-flash-free","messages":[{"role":"user","content":"OK"}],"max_tokens":1,"temperature":0}' 2>/dev/null)
if echo "$RESP" | grep -q '"choices"'; then echo "ZEN UP"; exit 0; fi
echo "ZEN DOWN: $(echo "$RESP" | head -c 200)"
exit 1
