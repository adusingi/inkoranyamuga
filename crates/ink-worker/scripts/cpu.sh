#!/usr/bin/env bash
# CPU time of the first request of a new isolate and of warm requests,
# under `wrangler dev` (local mode), with the CPU profiler of its devtools
# inspector (scripts/cpu-profile.mjs). Run scripts/e2e.sh first: it leaves
# a seeded local D1 in .wrangler/e2e/state.
#
# Usage: bash scripts/cpu.sh [rounds]     (from crates/ink-worker)
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${E2E_PORT:-8791}"
ORIGIN="http://127.0.0.1:${PORT}"
STATE=".wrangler/e2e/state"
ROUNDS="${1:-5}"
[ -d "$STATE" ] || { echo "no seeded state; run scripts/e2e.sh first"; exit 1; }

PID=""
cleanup() { [ -z "$PID" ] || kill -- "-$PID" 2>/dev/null || true; }
trap cleanup EXIT
set -m

for round in $(seq 1 "$ROUNDS"); do
  npx wrangler dev --port "$PORT" --ip 127.0.0.1 --persist-to "$STATE" \
    --show-interactive-dev-session=false > .wrangler/e2e/wrangler-cpu.log 2>&1 &
  PID="$!"
  # /nowhere answers 404 without loading the dictionary.
  for _ in $(seq 1 180); do curl -s -o /dev/null "$ORIGIN/nowhere" && break; sleep 1; done
  inspector=""
  for _ in $(seq 1 30); do
    inspector=$(curl -s http://127.0.0.1:9229/json | python3 -I -c 'import json,sys; print(json.load(sys.stdin)[0]["webSocketDebuggerUrl"])' 2>/dev/null) && break
    sleep 1
  done
  [ -n "$inspector" ] || { echo "no inspector on port 9229"; exit 1; }
  echo "round $round (new isolate)"
  timeout 60 node scripts/cpu-profile.mjs "$inspector" \
    "$ORIGIN/api/internal/terms?q=computer" \
    "$ORIGIN/api/internal/terms?q=computer" \
    "$ORIGIN/api/internal/terms?q=ikoranabuhanga&limit=100" \
    "$ORIGIN/api/internal/terms?page=14&limit=100" \
    "$ORIGIN/api/internal/domains"
  kill -- "-$PID" 2>/dev/null || true
  PID=""
  sleep 2
done
