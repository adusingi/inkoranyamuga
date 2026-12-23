# Helpers of scripts/e2e-accounts.sh: start and stop, checks, requests
# with one cookie jar per browser, and form fields of the last page.
# Sourced; it uses PORT, ORIGIN, WORK, MAILPIT and PIDS of the script.

start_worker() { # $1 = vars file
  npx wrangler dev --local-protocol https --port "$PORT" --inspector-port "$INSPECTOR_PORT" \
    --env-file "$1" --var "PUBLIC_ORIGIN:$ORIGIN" --persist-to "$WORK/state" --test-scheduled \
    --show-interactive-dev-session=false > "$WORK/wrangler-$(basename "$1").log" 2>&1 &
  PIDS+=("$!")
  for _ in $(seq 1 180); do
    curl -sk -o /dev/null "$ORIGIN/nowhere" && return 0
    sleep 1
  done
  echo "wrangler dev did not start; see $WORK/wrangler-$(basename "$1").log"; exit 1
}

stop_worker() { local pid="${PIDS[${#PIDS[@]}-1]}"; kill -- "-$pid" 2>/dev/null || true; unset 'PIDS[${#PIDS[@]}-1]'; sleep 2; }

PASS=0
check() { # $1 = name, $2 = expected, $3 = actual
  if [ "$2" = "$3" ]; then PASS=$((PASS + 1)); echo "ok   $1"; else echo "FAIL $1: expected '$2', got '$3'"; exit 1; fi
}

# request JAR IP METHOD PATH [curl args...]: prints "<status> <location>";
# body in $WORK/body, headers in $WORK/headers
request() {
  local jar="$WORK/jars/$1" ip="$2" method="$3" path="$4"; shift 4
  curl -sk -X "$method" -b "$jar" -c "$jar" -o "$WORK/body" -D "$WORK/headers" \
    -H "CF-Connecting-IP: $ip" -w '%{http_code} %{redirect_url}' "$@" "$ORIGIN$path"
}
# post JAR IP PATH field=value...: a same-origin form POST
post() {
  local jar="$1" ip="$2" path="$3"; shift 3
  local args=(-H "Origin: $ORIGIN" -H "Sec-Fetch-Site: same-origin")
  for field in "$@"; do args+=(--data-urlencode "$field"); done
  request "$jar" "$ip" POST "$path" "${args[@]}"
}
status() { echo "${1%% *}"; }
body_has() { grep -qF -- "$1" "$WORK/body" && echo yes || echo no; }
header() { grep -i "^$1:" "$WORK/headers" | head -1 | cut -d' ' -f2- | tr -d '\r'; }
jar_has() { grep -q "$2" "$WORK/jars/$1" 2>/dev/null && echo yes || echo no; }
# field NAME: the value of the first input NAME of the last page; with a
# second argument, the input NAME of the form whose action is that path
field() { python3 -I -c '
import html, re, sys
page = open(sys.argv[2]).read()
m = re.search(r"name=\"%s\" value=\"([^\"]*)\"" % sys.argv[1], page)
print(html.unescape(m.group(1)) if m else "")' "$1" "$WORK/body"; }
new_key() { python3 -I -c '
import html, re, sys
m = re.search(r"id=\"new-key\"[^>]*value=\"(ink_live_[A-Za-z0-9_-]{32})\"", open(sys.argv[1]).read())
print(m.group(1) if m else "")' "$WORK/body"; }
mail() { python3 -I scripts/e2e_accounts/mail.py "$MAILPIT" "$@"; }
d1() { CI=true npx wrangler d1 "$@" --local --persist-to "$WORK/state"; }
# sql "SELECT …": the first column of the first row, as JSON text
sql() { d1 execute DB --json --command "$1" 2>/dev/null | python3 -I -c '
import json, sys
rows = json.load(sys.stdin)[0]["results"]
print(list(rows[0].values())[0] if rows else "")'; }
# api KEY PATH: the status of a legacy or v1 request with the key
api() { curl -sk -o /dev/null -w '%{http_code}' -H "CF-Connecting-IP: 198.51.100.200" -H "Authorization: Bearer $1" "$ORIGIN$2"; }
# Waits until the second of the minute is below 40, so that a count of
# the local rate-limit binding stays in one window.
fresh_window() { local s; s=$(date +%S); s=$((10#$s)); [ "$s" -lt 40 ] || sleep $((61 - s)); }
# sign_in JAR IP ADDRESS: code flow to a session
sign_in() {
  post "$1" "$2" /sign-in "email=$3" > /dev/null
  local code; code=$(mail "$(echo "$3" | tr 'A-Z' 'a-z')" code "${4:-1}")
  post "$1" "$2" /sign-in/code "code=$code" next=/get-api-key > /dev/null
}

# --- the message form (scripts/e2e_accounts/messages.sh) ----------------------
# A pool of stamps in $WORK/stamps: `fill_stamps N` takes N pages of
# /contact and waits 3 seconds, the shortest age of a stamp; `take_stamp`
# gives the oldest (a new page and 3 seconds when the pool is empty). A
# stamp is bound to the form, not to a page, so it serves both pages.
page_stamp() { curl -sk -H "CF-Connecting-IP: 198.51.100.250" "$ORIGIN${1:-/contact}" | python3 -I -c '
import html, re, sys
m = re.search(r"name=\"form_stamp\" value=\"([^\"]*)\"", sys.stdin.read())
print(html.unescape(m.group(1)) if m else "")'; }
fill_stamps() { for _ in $(seq 1 "$1"); do page_stamp >> "$WORK/stamps"; done; sleep 3; }
take_stamp() {
  [ -s "$WORK/stamps" ] || fill_stamps 1
  head -1 "$WORK/stamps"
  tail -n +2 "$WORK/stamps" > "$WORK/stamps.rest" && mv "$WORK/stamps.rest" "$WORK/stamps"
}
# message IP PATH field=value...: a same-origin POST of the message form
# with a ripe stamp and an empty trap
message() {
  local ip="$1" path="$2"; shift 2
  post message "$ip" "$path" "form_stamp=$(take_stamp)" extra_details= "$@"
}
# old_stamp SECONDS_AGO: an authentic stamp made that long ago (stamp.py)
old_stamp() {
  local key; key=$(grep '^AUTH_MASTER_KEY=' "$WORK/vars" | cut -d= -f2)
  python3 -I scripts/e2e_accounts/stamp.py "$key" contact "$(( $(date +%s) - $1 ))"
}
team_mails() { mail team@example.org count; }
