#!/usr/bin/env bash
# The official MCP TypeScript client, the official A2A SDKs (Python and
# JavaScript) and python-utcp call all seven tools of the Worker under
# `wrangler dev`. Run scripts/e2e-agent.sh first: this script uses its D1
# (dictionary and test keys).
#
# Needs: node/npm, uv. Usage: bash scripts/conformance.sh (from crates/ink-worker)
# Ports: E2E_PORT (default 8791), INSPECTOR_PORT (default 9229).
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${E2E_PORT:-8791}"
ORIGIN="http://127.0.0.1:${PORT}"
STATE=".wrangler/e2e-agent/state"
[ -d "$STATE" ] || { echo "no state; run scripts/e2e-agent.sh first"; exit 1; }

PID=""
cleanup() { [ -z "$PID" ] || kill -- "-$PID" 2>/dev/null || true; }
trap cleanup EXIT
set -m

(cd scripts/conformance && npm ci --silent)
npx wrangler dev --port "$PORT" --ip 127.0.0.1 --inspector-port "${INSPECTOR_PORT:-9229}" \
  --persist-to "$STATE" --var "PUBLIC_ORIGIN:$ORIGIN" --show-interactive-dev-session=false \
  > .wrangler/e2e-agent/wrangler-conformance.log 2>&1 &
PID="$!"
for _ in $(seq 1 180); do curl -s -o /dev/null "$ORIGIN/nowhere" && break; sleep 1; done

# The anonymous calls share one client (no CF-Connecting-IP), 30 a minute;
# the local counters keep their minute across restarts, so start in a new one.
sleep $((61 - $(date +%s) % 60))
KEY=$(python3 -I -c 'import json,sys; print(json.load(open(sys.argv[1]))["active8"])' .wrangler/e2e-agent/keys.json)
node scripts/conformance/mcp_client.mjs "$ORIGIN" "$KEY"
sleep $((61 - $(date +%s) % 60))
uv run --quiet scripts/conformance/utcp_client.py "$ORIGIN"
# A2A (ticket 16): each client sends about 14 anonymous requests.
sleep $((61 - $(date +%s) % 60))
uv run --quiet scripts/conformance/a2a_client.py "$ORIGIN" "$KEY"
sleep $((61 - $(date +%s) % 60))
node scripts/conformance/a2a_client.mjs "$ORIGIN" "$KEY"
