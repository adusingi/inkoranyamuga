#!/usr/bin/env bash
# End-to-end test of the API keys, the rate limits and the agent surface
# under `wrangler dev` (local mode, local D1 and the local rate-limit
# bindings). Run scripts/e2e.sh first: this script copies its seeded D1,
# applies the key migration, stores test keys (active, revoked, of
# another app) and runs scripts/e2e_agent.py, scripts/e2e_a2a.py and
# scripts/e2e_guide.py against the Worker.
#
# The local bindings count in windows aligned to the wall clock; each
# limit check starts in the first 40 seconds of a minute, so it can wait
# up to 20 seconds.
#
# Last, scripts/smoke.sh runs against this Worker in both modes.
#
# Usage: bash scripts/e2e-agent.sh   (from crates/ink-worker)
# Ports: E2E_PORT (default 8791), INSPECTOR_PORT (default 9229).
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${E2E_PORT:-8791}"
ORIGIN="http://127.0.0.1:${PORT}"
WORK=".wrangler/e2e-agent"
[ -d ".wrangler/e2e/state" ] || { echo "no seeded state; run scripts/e2e.sh first"; exit 1; }
rm -rf "$WORK" && mkdir -p "$WORK" && cp -R .wrangler/e2e/state "$WORK/state"

PID=""
cleanup() { [ -z "$PID" ] || kill -- "-$PID" 2>/dev/null || true; }
trap cleanup EXIT
set -m

d1() { CI=true npx wrangler d1 "$@" --local --persist-to "$WORK/state"; }
d1 migrations apply DB > "$WORK/migrate.log" 2>&1
# The keys: their text for the checks, their SHA-256 for D1 (never the text).
python3 -I scripts/e2e_agent.py keys "$WORK/keys.json" "$WORK/keys.sql"
d1 execute DB --file "$WORK/keys.sql" > "$WORK/keys.log" 2>&1

start() { # $@ = extra wrangler arguments
  npx wrangler dev --port "$PORT" --ip 127.0.0.1 --inspector-port "${INSPECTOR_PORT:-9229}" \
    --persist-to "$WORK/state" --show-interactive-dev-session=false "$@" > "$WORK/wrangler.log" 2>&1 &
  PID="$!"
  for _ in $(seq 1 180); do curl -s -o /dev/null "$ORIGIN/nowhere" && return 0; sleep 1; done
  echo "wrangler dev did not start; see $WORK/wrangler.log"; exit 1
}
stop() { kill -- "-$PID" 2>/dev/null || true; PID=""; sleep 2; }

start --var "PUBLIC_ORIGIN:$ORIGIN"
python3 -I scripts/e2e_agent.py run "$ORIGIN" "$WORK/keys.json"
# A2A at /a2a (ticket 16).
python3 -I scripts/e2e_a2a.py "$ORIGIN" "$WORK/keys.json"
# Every command of the guide, against this Worker (ticket 15).
python3 -I scripts/e2e_guide.py "$ORIGIN" "$WORK/keys.json"
stop

# Without PUBLIC_ORIGIN: the surface answers 500 (never an origin from
# Host); the legacy routes still work.
start
python3 -I scripts/e2e_agent.py no-origin "$ORIGIN" "$WORK/keys.json"
stop
grep -q "PUBLIC_ORIGIN: Missing" "$WORK/wrangler.log" && echo "ok   the log names the missing variable"

# The smoke test of a deploy (scripts/smoke.sh) against this Worker over
# https: production mode, then preview mode (ROBOTS_NOINDEX). Each mode
# must also fail the other mode's rule.
SMOKE="https://localhost:${PORT}"
smoke_worker() { # $@ = extra wrangler arguments
  npx wrangler dev --local-protocol https --port "$PORT" --ip 127.0.0.1 --inspector-port "${INSPECTOR_PORT:-9229}" \
    --persist-to "$WORK/state" --show-interactive-dev-session=false --var "PUBLIC_ORIGIN:$SMOKE" "$@" \
    > "$WORK/wrangler-smoke.log" 2>&1 &
  PID="$!"
  for _ in $(seq 1 180); do curl -sk -o /dev/null "$SMOKE/nowhere" && return 0; sleep 1; done
  echo "wrangler dev did not start; see $WORK/wrangler-smoke.log"; exit 1
}
# Each run sends 9 requests at the anonymous level (30 a minute) from one
# client, and the local counters keep their minute across restarts and
# after the checks above: each run starts in a new minute.
fresh_minute() { sleep $((61 - $(date +%s) % 60)); }
smoke_worker
fresh_minute
bash scripts/smoke.sh "$SMOKE" > "$WORK/smoke-production.log" || { cat "$WORK/smoke-production.log"; exit 1; }
tail -1 "$WORK/smoke-production.log"
if bash scripts/smoke.sh "$SMOKE" --noindex > "$WORK/smoke-wrong.log"; then echo "FAIL the production Worker passed the preview rule"; exit 1; fi
echo "ok   production never sends noindex, nofollow"
stop
smoke_worker --var ROBOTS_NOINDEX:true
fresh_minute
bash scripts/smoke.sh "$SMOKE" --noindex > "$WORK/smoke-preview.log" || { cat "$WORK/smoke-preview.log"; exit 1; }
tail -1 "$WORK/smoke-preview.log"
if bash scripts/smoke.sh "$SMOKE" > "$WORK/smoke-wrong.log"; then echo "FAIL the preview Worker passed the production rule"; exit 1; fi
echo "ok   the preview sends noindex, nofollow on every answer of the Worker"
stop
