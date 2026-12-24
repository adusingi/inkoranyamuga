#!/usr/bin/env bash
# End-to-end test of the Worker under `wrangler dev` (local mode, no
# Cloudflare login) with a fresh local D1: migration, seed (twice), every
# route, the recorded production answers, a load before the seed, and
# parallel first requests.
#
# Needs: Rust with worker-build, node/npm (`npm install` done), curl,
# python3. Every file it writes is under .wrangler/e2e (git-ignored).
#
# Usage: bash scripts/e2e.sh        (from crates/ink-worker)
#        E2E_PORT and E2E_INSPECTOR_PORT change the ports (8791, 9229).
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${E2E_PORT:-8791}"
INSPECTOR_PORT="${E2E_INSPECTOR_PORT:-9229}"
ORIGIN="http://127.0.0.1:${PORT}"
WORK=".wrangler/e2e"
STATE="$WORK/state"
RECORDED="tests/recorded/production.json"

rm -rf "$WORK" && mkdir -p "$WORK"
PIDS=()
cleanup() { for pid in ${PIDS[@]+"${PIDS[@]}"}; do kill -- "-$pid" 2>/dev/null || kill "$pid" 2>/dev/null || true; done; }
trap cleanup EXIT
set -m # each background job gets its own process group, so cleanup stops its children

PASS=0
check() { # $1 = name, $2 = expected, $3 = actual
  if [ "$2" = "$3" ]; then PASS=$((PASS + 1)); echo "ok   $1"; else echo "FAIL $1: expected '$2', got '$3'"; exit 1; fi
}

d1() { CI=true npx wrangler d1 "$@" --local --persist-to "$STATE"; }

start_worker() { # $1 = log name
  npx wrangler dev --port "$PORT" --inspector-port "$INSPECTOR_PORT" --ip 127.0.0.1 --persist-to "$STATE" \
    --var "PUBLIC_ORIGIN:$ORIGIN" --show-interactive-dev-session=false > "$WORK/wrangler-$1.log" 2>&1 &
  PIDS+=("$!")
  for _ in $(seq 1 180); do
    curl -s -o /dev/null "$ORIGIN/nowhere" && return 0
    sleep 1
  done
  echo "wrangler dev did not start; see $WORK/wrangler-$1.log"; exit 1
}

stop_worker() { local pid="${PIDS[${#PIDS[@]}-1]}"; kill -- "-$pid" 2>/dev/null || true; unset 'PIDS[${#PIDS[@]}-1]'; sleep 2; }

# request PATH [curl args...]: prints "<status> <seconds>", body in $WORK/body
request() {
  local path="$1"; shift
  curl -s -o "$WORK/body" -w '%{http_code} %{time_total}' "$@" "$ORIGIN$path"
}
status() { request "$@" | cut -d' ' -f1; }
body() { cat "$WORK/body"; }

# --- 1. schema, and a load before the seed ------------------------------------
d1 migrations apply DB > "$WORK/migrate.log" 2>&1
start_worker first
check "no data yet: generic error 500" "500" "$(status /api/internal/terms)"
check "no data yet: the body names no detail" '{"error":"Search failed"}' "$(body)"

# --- 2. seed twice: the second run changes nothing ------------------------------
(cd ../.. && cargo xtask seed --out "crates/ink-worker/$WORK/seed.sql") > "$WORK/seed-report.txt"
cp "$WORK/seed.sql" "$WORK/seed-first.sql"
(cd ../.. && cargo xtask seed --out "crates/ink-worker/$WORK/seed.sql") > /dev/null
check "xtask seed writes the same file twice" yes "$(cmp -s "$WORK/seed.sql" "$WORK/seed-first.sql" && echo yes || echo no)"
# snapshot FILE: every row of the five tables, in key order (`d1 export` has no --persist-to)
snapshot() {
  for query in "SELECT * FROM domains ORDER BY id" "SELECT * FROM entries ORDER BY id" \
    "SELECT * FROM dictionary_chunks ORDER BY version, seq" "SELECT * FROM dictionary_current" \
    "SELECT * FROM dictionary_forms ORDER BY form"; do
    d1 execute DB --json --command "$query" 2>/dev/null | python3 -I -c 'import json,sys; print(json.dumps(json.load(sys.stdin)[0]["results"], ensure_ascii=False))'
  done > "$1"
}
d1 execute DB --file "$WORK/seed.sql" > "$WORK/seed-1.log" 2>&1
snapshot "$WORK/rows-1.json"
d1 execute DB --file "$WORK/seed.sql" > "$WORK/seed-2.log" 2>&1
snapshot "$WORK/rows-2.json"
check "the snapshot has every table" 5 "$(grep -c '^\[{' "$WORK/rows-1.json")"
check "a second seed changes no row" yes "$(cmp -s "$WORK/rows-1.json" "$WORK/rows-2.json" && echo yes || echo no)"
counts=$(d1 execute DB --json --command "SELECT (SELECT count(*) FROM entries) AS e, (SELECT count(*) FROM domains) AS d, (SELECT count(*) FROM dictionary_chunks) AS c" 2>/dev/null \
  | python3 -I -c 'import json,sys; r=json.load(sys.stdin)[0]["results"][0]; print(r["e"], r["d"], r["c"])')
# The pieces of both stored forms: form 3 for this Worker, form 2 for the Workers before ticket 22.
pieces=$(( $(grep -o '[0-9]* pieces' "$WORK/seed-report.txt" | cut -d' ' -f1) + $(grep -o '[0-9]* chunks' "$WORK/seed-report.txt" | cut -d' ' -f1) ))
check "rows: entries, domains, pieces" "$(grep -o '[0-9]* entries' "$WORK/seed-report.txt" | cut -d' ' -f1) 19 $pieces" "$counts"

# --- 3. the failed load was not kept: the same isolate now answers ------------------
check "after the seed, the same Worker answers" "200" "$(status /api/internal/domains)"
stop_worker

# --- 4. a new isolate: parallel first requests ---------------------------------------
start_worker parallel
CURLS=()
for i in $(seq 1 8); do
  curl -s -o "$WORK/parallel-$i.json" -w '%{http_code}\n' "$ORIGIN/api/internal/terms?q=computer" > "$WORK/parallel-$i.status" &
  CURLS+=("$!")
done
wait "${CURLS[@]}"
for i in $(seq 1 8); do
  check "parallel first request $i" "200" "$(cat "$WORK/parallel-$i.status")"
  check "parallel first request $i: same body" yes "$(cmp -s "$WORK/parallel-1.json" "$WORK/parallel-$i.json" && echo yes || echo no)"
done
stop_worker

# --- 5. every recorded production answer ----------------------------------------------
start_worker routes
first=$(request /api/internal/terms?q=ikoranabuhanga | cut -d' ' -f2)
python3 -I - "$ORIGIN" "$RECORDED" "$WORK/times.tsv" <<'PY'
import json, sys, time, urllib.error, urllib.request

origin, recorded, times = sys.argv[1:4]

def get(path):
    start = time.perf_counter()
    try:
        with urllib.request.urlopen(origin + path) as r:
            out = r.status, r.read().decode(), r.headers["content-type"]
    except urllib.error.HTTPError as e:
        out = e.code, e.read().decode(), e.headers["content-type"]
    return out + (time.perf_counter() - start,)

def canonical(text):
    """Rows with an equal headword and score, sorted: production gives them in no fixed order."""
    try:
        rows = json.loads(text)["data"]
    except (ValueError, KeyError, TypeError):
        return text
    raw = [json.dumps(r, ensure_ascii=False, separators=(",", ":")) for r in rows]
    prefix = '{"data":[' + ",".join(raw) + "]"
    assert text.startswith(prefix), "field order or format differs: " + text[:200]
    out, start = [], 0
    key = lambda r: (r.get("headword_kin"), repr(r.get("score")))
    for i in range(1, len(rows) + 1):
        if i == len(rows) or key(rows[i]) != key(rows[start]):
            out += sorted(raw[start:i])
            start = i
    return '{"data":[' + ",".join(out) + "]" + text[len(prefix):]

cases = json.load(open(recorded))["cases"]
default = get("/api/internal/terms")[1]
with open(times, "w") as t:
    for case in cases:
        status, body, kind, seconds = get(case["path"])
        t.write(f"{case['path']}\t{seconds * 1000:.1f}\n")
        if case["changed"]:
            ok = status == 200 and body == default
        else:
            ok = status == case["status"] and canonical(body) == canonical(case["body"])
        ok = ok and kind == "application/json"
        print(("ok   " if ok else "FAIL ") + "recorded " + case["path"])
        if not ok:
            sys.exit(f"  got {status} {body[:300]}")
print(f"RECORDED {len(cases)}")
PY
PASS=$((PASS + $(python3 -I -c 'import json,sys; print(len(json.load(open(sys.argv[1]))["cases"]))' "$RECORDED")))

# --- 6. key routes, other paths and methods -------------------------------------
required='{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}'
invalid='{"error":"Unauthorized","message":"Invalid or revoked API key."}'
for path in /api/terms /api/domains /api/terms/rcha-it-000988; do
  check "$path without a key: 401" 401 "$(status "$path")"
  check "$path without a key: body" "$required" "$(body)"
  check "$path with a key: 401" 401 "$(status "$path" -H 'Authorization: Bearer ink_live_x')"
  check "$path with a key: body" "$invalid" "$(body)"
done
check "unknown path: 404" 404 "$(status /api/nothing)"
check "POST: 405" 405 "$(status /api/internal/terms -X POST)"
check "HEAD: 200" 200 "$(status /api/internal/domains -I)"
check "warm request" 200 "$(status /api/internal/terms?q=ordinateur)"
stop_worker

echo "First request of a new isolate (wall time, local D1): ${first} s"
echo "Wall times of the recorded cases (ms): $WORK/times.tsv"
echo "All $PASS checks passed."
