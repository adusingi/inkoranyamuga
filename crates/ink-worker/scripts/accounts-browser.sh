#!/usr/bin/env bash
# Runs every check of scripts/e2e-accounts.sh, then the browser tests
# against the Worker and Mailpit that it keeps running (E2E_SERVE=1), then
# stops them. Needs scripts/e2e.sh first (the local D1) and Chromium for
# Playwright. Used by CI; the same works on a laptop. The ports are those
# of e2e-accounts.sh (E2E_PORT, MAILPIT_PORT, ...).
set -euo pipefail
cd "$(dirname "$0")/.."

log="$(mktemp)"
set -m
E2E_SERVE=1 bash scripts/e2e-accounts.sh > "$log" 2>&1 &
serve=$!
stop() { kill -- "-$serve" 2>/dev/null || true; wait "$serve" 2>/dev/null || true; rm -f "$log"; }
trap stop EXIT

for _ in $(seq 1 900); do
  grep -q '^Serving' "$log" && break
  kill -0 "$serve" 2>/dev/null || { cat "$log"; echo "e2e-accounts.sh failed"; exit 1; }
  sleep 1
done
cat "$log"
grep -q '^Serving' "$log" || { echo "e2e-accounts.sh did not finish"; exit 1; }

BASE_URL="https://localhost:${E2E_PORT:-8793}" MAILPIT_URL="http://127.0.0.1:${MAILPIT_PORT:-18026}" npm run test:browser
