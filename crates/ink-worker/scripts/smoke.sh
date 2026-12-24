#!/usr/bin/env bash
# Smoke test of a deployed Worker, after each deploy: pages and their
# headers, a search, a job page of the guide, /setup.md, /api/v1, MCP
# initialize and one tool call, one A2A tool call and one A2A text
# message, UTCP, the agent card (with /a2a), llms.txt, OpenAPI, the 401
# of the legacy routes, 404, static files with their cache headers, and
# the origin in canonical links, robots.txt and the sitemap. No key; at
# most 25 requests, in less than one minute. It changes nothing on the
# site.
#
# Usage: bash scripts/smoke.sh <origin> [--noindex]
#   <origin>   the PUBLIC_ORIGIN of the Worker, for example
#              https://inkoranyamuga.mobayilo.com (no path, no slash)
#   --noindex  the preview: every answer of the Worker must carry
#              `X-Robots-Tag: noindex, nofollow`. Without it (production),
#              no answer may carry `nofollow`, and the indexable pages no
#              X-Robots-Tag at all.
# Exit status: 0 when every check passed; 1 at the first failed check.
set -euo pipefail

ORIGIN="${1:-}"
NOINDEX="${2:-}"
case "$ORIGIN" in
  https://*|http://127.0.0.1:*|http://localhost:*) ;;
  *) echo "usage: bash scripts/smoke.sh <https origin> [--noindex]"; exit 2 ;;
esac
[ "${ORIGIN%/}" = "$ORIGIN" ] || { echo "give the origin without a final slash"; exit 2; }
# The self-signed certificate of `wrangler dev --local-protocol https` is
# accepted only for this computer.
INSECURE=()
case "$ORIGIN" in https://127.0.0.1:*|https://localhost:*) INSECURE=(-k) ;; esac
[ -z "$NOINDEX" ] || [ "$NOINDEX" = --noindex ] || { echo "unknown argument: $NOINDEX"; exit 2; }
command -v curl >/dev/null && command -v python3 >/dev/null || { echo "needs curl and python3"; exit 2; }

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
START=$(date +%s)
PASS=0
UA="smoke-check/1.0"

check() { # $1 = name, $2 = expected, $3 = actual
  if [ "$2" = "$3" ]; then PASS=$((PASS + 1)); echo "ok   $1"; else echo "FAIL $1: expected '$2', got '$3'"; exit 1; fi
}
# req METHOD PATH [curl args...]: prints the status; body in $WORK/body,
# headers in $WORK/headers. Every request goes through here; it runs in a
# subshell, so the count is a file.
req() {
  local method="$1" path="$2"; shift 2
  echo >> "$WORK/count"
  curl -s ${INSECURE[@]+"${INSECURE[@]}"} -X "$method" -A "$UA" -o "$WORK/body" -D "$WORK/headers" -w '%{http_code}' \
    --max-time 20 "$@" "$ORIGIN$path"
}
header() { { grep -i "^$1:" "$WORK/headers" || true; } | head -1 | cut -d' ' -f2- | tr -d '\r'; }
has() { grep -qF -- "$1" "$WORK/body" && echo yes || echo no; }
json() { python3 -I -c 'import json, sys; d = json.load(open(sys.argv[1])); print(eval(sys.argv[2], {"d": d}))' "$WORK/body" "$1"; }
# robots NAME INDEXABLE(yes/no): the X-Robots-Tag rule of the mode
robots() {
  local tag; tag=$(header x-robots-tag)
  if [ "$NOINDEX" = --noindex ]; then
    check "$1: noindex, nofollow (preview)" "noindex, nofollow" "$tag"
  elif [ "$2" = yes ]; then
    check "$1: no X-Robots-Tag" "" "$tag"
  else
    check "$1: never nofollow" no "$(grep -qi nofollow <<< "$tag" && echo yes || echo no)"
  fi
}

# --- pages ----------------------------------------------------------------------
check "home page" 200 "$(req GET /)"
check "home: HTML" "text/html; charset=utf-8" "$(header content-type)"
check "home: cache" "public, max-age=300" "$(header cache-control)"
check "home: CSP" yes "$(header content-security-policy | grep -q "default-src 'none'; script-src 'self';" && echo yes || echo no)"
check "home: HSTS" "max-age=31536000; includeSubDomains" "$(header strict-transport-security)"
check "home: nosniff" nosniff "$(header x-content-type-options)"
check "home: canonical link of the origin" yes "$(has "<link rel=\"canonical\" href=\"$ORIGIN/\">")"
robots "home" yes
css=$(grep -o '/assets/css/[a-z]*\.css?v=[0-9a-f]*' "$WORK/body" | head -1)
check "a search page" 200 "$(req GET '/?q=computer')"
check "the search finds Mudasobwa" yes "$(has 'Mudasobwa')"
check "an entry page" 200 "$(req GET /entry/rcha-it-000988)"
check "entry: canonical link" yes "$(has "<link rel=\"canonical\" href=\"$ORIGIN/entry/rcha-it-000988\">")"
robots "entry" yes
check "the key page" 200 "$(req GET /get-api-key)"
check "key page: no-store" no-store "$(header cache-control)"
robots "key page" no
check "a job page of the guide" 200 "$(req GET /guide/jobs/find-a-term)"
check "job page: canonical link" yes "$(has "<link rel=\"canonical\" href=\"$ORIGIN/guide/jobs/find-a-term\">")"
check "job page: the line names setup.md of the origin" yes "$(has "Read $ORIGIN/setup.md and follow it.")"
robots "job page" yes
check "/setup.md" 200 "$(req GET /setup.md)"
check "/setup.md: markdown" "text/markdown; charset=utf-8" "$(header content-type)"
check "/setup.md: the cache of llms.txt" "public, max-age=3600" "$(header cache-control)"
check "/setup.md: the MCP address of the origin" yes "$(has "$ORIGIN/mcp")"
robots "/setup.md" yes
check "a missing page" 404 "$(req GET /no-such-page)"
robots "404 page" no
check "robots.txt names the sitemap of the origin" "200 yes" "$(req GET /robots.txt) $(has "Sitemap: $ORIGIN/sitemap.xml")"
check "the sitemap" 200 "$(req GET /sitemap.xml)"
check "sitemap: entries under the origin" yes "$(has "<loc>$ORIGIN/entry/rcha-it-000988</loc>")"
check "sitemap: no other origin" 0 "$(grep -o '<loc>[^<]*</loc>' "$WORK/body" | grep -vcF "<loc>$ORIGIN/" || true)"
robots "sitemap" yes

# --- static files (served before the Worker: no X-Robots-Tag rule) -------------
check "a style sheet of the page" 200 "$(req GET "$css")"
check "style sheet: one year, immutable" "public, max-age=31536000, immutable" "$(header cache-control)"
check "the icon" 200 "$(req GET /favicon.ico)"
check "icon: one day" "public, max-age=86400" "$(header cache-control)"

# --- agent surface without a key -----------------------------------------------
check "/api/v1/terms" 200 "$(req GET '/api/v1/terms?q=computer&limit=3')"
check "/api/v1/terms: Mudasobwa first" rcha-it-000988 "$(json 'd["data"]["results"][0]["entry_id"]')"
robots "/api/v1/terms" no
init='{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"smoke","version":"1"}}}'
check "MCP initialize" 200 "$(req POST /mcp -H 'Content-Type: application/json' -H 'Accept: application/json, text/event-stream' --data "$init")"
check "MCP: protocol and name" "2025-11-25 yes" "$(json 'd["result"]["protocolVersion"]') $(json '"yes" if d["result"]["serverInfo"]["name"] else "no"')"
call='{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"translate_term","arguments":{"term":"computer"}}}'
check "MCP tools/call translate_term" 200 "$(req POST /mcp -H 'Content-Type: application/json' -H 'Accept: application/json, text/event-stream' -H 'MCP-Protocol-Version: 2025-11-25' --data "$call")"
check "MCP: the translation names Mudasobwa" yes "$(has 'Mudasobwa')"
check "MCP: not an error" False "$(json 'd["result"].get("isError", False)')"
check "UTCP manual" 200 "$(req GET /utcp)"
check "UTCP: tools under the origin" yes "$(has "$ORIGIN/api/v1/")"
check "agent card" 200 "$(req GET /.well-known/agent-card.json)"
check "agent card: the origin" yes "$(has "$ORIGIN")"
check "agent card: A2A at the origin" "$ORIGIN/a2a" "$(json 'd["supportedInterfaces"][0]["url"]')"
a2a_msg() { # $1 = the parts of a SendMessage
  printf '{"jsonrpc":"2.0","id":3,"method":"SendMessage","params":{"message":{"messageId":"smoke","role":"ROLE_USER","parts":%s}}}' "$1"
}
check "A2A SendMessage translate_term" 200 "$(req POST /a2a -H 'Content-Type: application/json' -H 'A2A-Version: 1.0' --data "$(a2a_msg '[{"data":{"skill":"translate_term","input":{"term":"computer"}}}]')")"
check "A2A: a finished task with Mudasobwa" "TASK_STATE_COMPLETED Mudasobwa" "$(json 'd["result"]["task"]["status"]["state"]') $(json 'd["result"]["task"]["artifacts"][0]["parts"][0]["data"]["matches"][0]["headword_kin"]')"
robots "/a2a" no
check "A2A text message" 200 "$(req POST /a2a -H 'Content-Type: application/json' -H 'A2A-Version: 1.0' --data "$(a2a_msg '[{"text":"What can you do?"}]')")"
check "A2A: the answer lists the skills" yes "$(has 'translate_term')"
check "llms.txt" 200 "$(req GET /llms.txt)"
check "llms.txt: the origin" yes "$(has "$ORIGIN/")"
check "OpenAPI" 200 "$(req GET /api/v1/openapi.json)"
check "OpenAPI: server is the origin" "$ORIGIN" "$(json 'd["servers"][0]["url"]')"

# --- legacy routes and other paths -------------------------------------------
required='{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}'
check "/api/terms without a key" "401 yes" "$(req GET '/api/terms?q=computer') $([ "$(cat "$WORK/body")" = "$required" ] && echo yes || echo no)"
robots "/api/terms 401" no
check "/api/domains without a key" 401 "$(req GET /api/domains)"
check "an unknown API path" 404 "$(req GET /api/nothing-here)"

ELAPSED=$(( $(date +%s) - START ))
REQUESTS=$(wc -l < "$WORK/count" | tr -d ' ')
check "at most 25 requests" yes "$([ "$REQUESTS" -le 25 ] && echo yes || echo no)"
check "in less than one minute" yes "$([ "$ELAPSED" -lt 60 ] && echo yes || echo no)"
echo "All $PASS checks passed: $REQUESTS requests in $ELAPSED s."
