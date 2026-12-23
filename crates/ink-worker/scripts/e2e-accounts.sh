#!/usr/bin/env bash
# End-to-end test of sign-in, API keys, the key import and the message
# form (/contact and the correction page of an entry) under `wrangler dev --local-protocol https` (local mode, no
# Cloudflare login), with a real local Mailpit over its HTTP API.
#
# Run scripts/e2e.sh first: this script copies its seeded D1 and applies
# the key and sign-in migrations. Every file it writes is under
# .wrangler/e2e-accounts (git-ignored) or a temporary folder outside the
# repository (the import export); no .dev.vars is read or changed.
#
# Needs: node/npm (`npm install` done), worker-build, curl, python3,
# openssl, Mailpit (https://mailpit.axllent.org).
# Usage: bash scripts/e2e-accounts.sh   (from crates/ink-worker)
#        E2E_SERVE=1 keeps a Worker and Mailpit running afterwards, for
#        the browser tests.
# Ports: E2E_PORT (8793, https), INSPECTOR_PORT (9233), MAILPIT_PORT
# (18026; its SMTP port is MAILPIT_SMTP_PORT, 11026).
set -euo pipefail
cd "$(dirname "$0")/.."

PORT="${E2E_PORT:-8793}"
INSPECTOR_PORT="${INSPECTOR_PORT:-9233}"
MAILPIT_PORT="${MAILPIT_PORT:-18026}"
ORIGIN="https://localhost:${PORT}"
MAILPIT="http://127.0.0.1:${MAILPIT_PORT}"
WORK=".wrangler/e2e-accounts"
command -v mailpit >/dev/null || { echo "Mailpit is not installed (brew install mailpit)"; exit 1; }
[ -d ".wrangler/e2e/state" ] || { echo "no seeded state; run scripts/e2e.sh first"; exit 1; }
rm -rf "$WORK" && mkdir -p "$WORK/jars" && cp -R .wrangler/e2e/state "$WORK/state"
OUTSIDE=$(mktemp -d)
PIDS=()
cleanup() { for pid in ${PIDS[@]+"${PIDS[@]}"}; do kill -- "-$pid" 2>/dev/null || kill "$pid" 2>/dev/null || true; done; rm -rf "$OUTSIDE"; }
trap cleanup EXIT
set -m
source scripts/e2e_accounts/lib.sh

write_vars() { # $1 = file, $2 = with mail (yes/no)
  {
    echo "APP_DEPLOYMENT=development"
    echo "AUTH_MASTER_KEY=$(openssl rand -hex 32)"
    echo "CONTACT_EMAIL=team@example.org"
    if [ "$2" = yes ]; then echo "MAILPIT_ENABLED=true"; echo "MAILPIT_URL=${MAILPIT}"; fi
  } > "$1"
}

mailpit --listen "127.0.0.1:${MAILPIT_PORT}" --smtp "127.0.0.1:${MAILPIT_SMTP_PORT:-11026}" \
  --database "$WORK/mailpit.db" > "$WORK/mailpit.log" 2>&1 &
PIDS+=("$!")
d1 migrations apply DB > "$WORK/migrate.log" 2>&1
write_vars "$WORK/vars" yes
start_worker "$WORK/vars"
echo "Worker on $ORIGIN, Mailpit on $MAILPIT"

# --- 1. sign-in by code -------------------------------------------------------
r=$(post a 198.51.100.1 /sign-in email=" Reader.Code@Example.com ")
check "issue redirects to the code page" "303 $ORIGIN/sign-in/code?next=/get-api-key" "$r"
check "the issue answer is no-store" "no-store" "$(header cache-control)"
check "pending cookie is set" yes "$(jar_has a __Host-sign-in-pending)"
code=$(mail reader.code@example.com code)
check "mail carries a 6-digit code" 6 "${#code}"
check "mail comes from the sender of the site" "Inkoranyamuga <noreply@mobayilo.com>" "$(mail reader.code@example.com from)"
r=$(post stranger 198.51.100.1 /sign-in/code "code=$code")
check "a code from another browser is refused" 400 "$(status "$r")"
r=$(post a 198.51.100.1 /sign-in/code "code=$code" next=//evil.example)
check "the right code signs in, next only from the list" "303 $ORIGIN/get-api-key" "$r"
check "session cookie has the __Host- prefix" yes "$(jar_has a __Host-session)"
r=$(post a 198.51.100.1 /sign-in/code "code=$code")
check "a used code is refused" 400 "$(status "$r")"
check "the refusal is neutral" yes "$(body_has 'This code or link does not work.')"

post w 198.51.100.2 /sign-in email=wrong.codes@example.com > /dev/null
code=$(mail wrong.codes@example.com code)
wrong=$(printf '%06d' $(( (10#$code + 1) % 1000000 )))
for _ in 1 2 3 4 5; do post w 198.51.100.2 /sign-in/code "code=$wrong" > /dev/null; done
r=$(post w 198.51.100.2 /sign-in/code "code=$code")
check "after five wrong codes the right one is refused" 400 "$(status "$r")"

# --- 2. keys: make, use, load again, replace, revoke ---------------------------
r=$(request a 198.51.100.1 GET /get-api-key)
check "the key page opens signed in" 200 "$(status "$r")"
check "the key page is no-store" "no-store" "$(header cache-control)"
check "the key page names the account" yes "$(body_has reader.code@example.com)"
csrf=$(field csrf); seen=$(field seen)
check "a new account has no active key" none "$seen"
r=$(request a 198.51.100.1 POST /get-api-key -H "Origin: https://evil.example" -H "Sec-Fetch-Site: cross-site" \
  --data-urlencode action=create --data-urlencode "csrf=$csrf" --data-urlencode seen=none)
check "a cross-site create is refused" 403 "$(status "$r")"
# Change the last digit to another one (a fixed "0" is the same value when
# the digit already is "0").
case "${csrf: -1}" in 0) bad_csrf="${csrf%?}1" ;; *) bad_csrf="${csrf%?}0" ;; esac
r=$(post a 198.51.100.1 /get-api-key action=create "csrf=$bad_csrf" seen=none)
check "a wrong CSRF value is refused" 403 "$(status "$r")"
check "no key was made by a refused POST" 0 "$(sql "SELECT count(*) FROM api_tokens WHERE principal = 'reader.code@example.com'")"
r=$(post a 198.51.100.1 /get-api-key action=create "csrf=$csrf" seen=none name=laptop)
check "a create answers 200 no-store" "200 no-store" "$(status "$r") $(header cache-control)"
key1=$(new_key)
check "the new key is shown once in the answer" 41 "${#key1}"
check "the legacy route accepts the new key" 200 "$(api "$key1" '/api/terms?q=computer')"
check "the agent surface accepts the new key" 200 "$(api "$key1" '/api/v1/domains')"
sleep 1
check "last used is written after the reply" yes "$([ -n "$(sql "SELECT last_used_at FROM api_tokens WHERE name = 'laptop' AND last_used_at IS NOT NULL")" ] && echo yes || echo no)"
r=$(post a 198.51.100.1 /get-api-key action=create "csrf=$csrf" seen=none name=laptop)
check "the create answer loaded again makes nothing" "409 no" "$(status "$r") $([ -n "$(new_key)" ] && echo yes || echo no)"
check "it says so" yes "$(body_has 'no key was made')"
check "one key only" 1 "$(sql "SELECT count(*) FROM api_tokens WHERE principal = 'reader.code@example.com'")"
seen=$(field seen)
check "the page warns before a replace" yes "$(body_has 'Your current key stops working')"
r=$(post a 198.51.100.1 /get-api-key action=create "csrf=$csrf" "seen=$seen")
key2=$(new_key)
check "a replace makes a second key" "200 41" "$(status "$r") ${#key2}"
check "the replaced key stops working" 401 "$(api "$key1" '/api/terms?q=computer')"
check "a legacy 404 and a surface 404 with the new key" "404 404" \
  "$(api "$key2" '/api/terms/rcha-it-999999') $(api "$key2" '/api/v1/nothing-here')"
sleep 1
check "mark nothing as used" 0 "$(sql "SELECT count(*) FROM api_tokens WHERE principal = 'reader.code@example.com' AND revoked_at IS NULL AND last_used_at IS NOT NULL")"
check "the new key works" 200 "$(api "$key2" '/api/terms?q=computer')"
check "a key without a name is called API key" yes "$(body_has '<p class="key-name">API key</p>')"
check "the list shows the revoked key" yes "$(body_has 'key-state-off')"
id2=$(sql "SELECT id FROM api_tokens WHERE principal = 'reader.code@example.com' AND revoked_at IS NULL")

sign_in b 198.51.100.3 Other.Account@example.com
r=$(request b 198.51.100.3 GET /get-api-key); csrf_b=$(field csrf)
r=$(post b 198.51.100.3 /get-api-key action=revoke "csrf=$csrf_b" "id=$id2")
check "a revoke of another account's key id changes nothing" 404 "$(status "$r")"
check "that key still works" 200 "$(api "$key2" '/api/terms?q=computer')"
r=$(post a 198.51.100.1 /get-api-key action=revoke "csrf=$csrf" "id=$id2")
check "the owner revokes the key" 200 "$(status "$r")"
check "a revoked key is refused" 401 "$(api "$key2" '/api/terms?q=computer')"

# Two creates of the same page at the same time (kit 0.3.0, the guarded
# replace): exactly one stores and shows its key; the other stores and
# revokes nothing and says that the keys changed.
racers=()
for n in 1 2; do
  curl -sk -b "$WORK/jars/a" -o "$WORK/race-$n" -w '%{http_code}' -H "CF-Connecting-IP: 198.51.100.1" \
    -H "Origin: $ORIGIN" -H "Sec-Fetch-Site: same-origin" --data-urlencode action=create \
    --data-urlencode "csrf=$csrf" --data-urlencode seen=none "$ORIGIN/get-api-key" > "$WORK/race-$n.status" &
  racers+=("$!")
done
wait "${racers[@]}"
check "two creates of one page at the same time store one key" "1 1" \
  "$(sql "SELECT count(*) FROM api_tokens WHERE principal = 'reader.code@example.com' AND revoked_at IS NULL") $(sql "SELECT count(*) FROM api_tokens WHERE principal = 'reader.code@example.com' AND revoked_at IS NULL AND id > $id2")"
outcomes=()
for n in 1 2; do
  cp "$WORK/race-$n" "$WORK/body"; shown=$(new_key)
  if [ -n "$shown" ]; then
    outcomes+=("$(cat "$WORK/race-$n.status")-key-$(api "$shown" '/api/terms?q=computer')")
  else
    outcomes+=("$(cat "$WORK/race-$n.status")-changed-$(body_has 'Your keys changed since this page was made, so no key was made.')")
  fi
done
check "one answer shows a working key, the other says that the keys changed" "200-key-200 409-changed-yes" \
  "$(printf '%s\n' "${outcomes[@]}" | sort | paste -sd' ' -)"

# --- 3. sign-in by link, opened in another browser -------------------------------
post l 198.51.100.4 /sign-in email=reader.link@example.com > /dev/null
link=$(mail reader.link@example.com link); query="${link#*\?}"
r=$(request other 198.51.100.4 GET "/sign-in/link?$query")
check "the confirm page opens" 200 "$(status "$r")"
check "its button names the address" yes "$(body_has 'Sign in as reader.link@example.com')"
check "it sends only the origin as referrer" "strict-origin" "$(header referrer-policy)"
check "it keeps the strict policy" yes "$(header content-security-policy | grep -q "script-src 'self';" && echo yes || echo no)"
check "a GET does not sign in" no "$(jar_has other __Host-session)"
id=$(field id); token=$(field token); principal=$(field principal); nonce=$(field nonce)
r=$(request evil 198.51.100.4 POST /sign-in/link -H "Origin: https://evil.example" -H "Sec-Fetch-Site: cross-site" \
  --data-urlencode "id=$id" --data-urlencode "token=$token" --data-urlencode "principal=$principal" --data-urlencode "nonce=$nonce")
check "a cross-site confirm POST is refused" 403 "$(status "$r")"
r=$(post nocookie 198.51.100.4 /sign-in/link "id=$id" "token=$token" "principal=$principal" "nonce=$nonce")
check "a confirm POST without the nonce cookie is refused" 400 "$(status "$r")"
r=$(post other 198.51.100.4 /sign-in/link "id=$id" "token=$token" "principal=$principal" "nonce=$nonce")
check "the confirm POST signs in" "303 $ORIGIN/get-api-key" "$r"
r=$(request third 198.51.100.4 GET "/sign-in/link?$query")
check "a used link no longer opens" yes "$(body_has 'This link no longer works.')"

# --- 4. sign-out -----------------------------------------------------------------
r=$(request other 198.51.100.4 GET /get-api-key); csrf_o=$(field csrf)
r=$(post other 198.51.100.4 /sign-out csrf=0000)
check "sign-out with a wrong CSRF value is refused" 403 "$(status "$r")"
r=$(post other 198.51.100.4 /sign-out "csrf=$csrf_o")
check "sign-out answers the signed-out page" 200 "$(status "$r")"
r=$(request other 198.51.100.4 GET /get-api-key)
check "after sign-out the key page asks for the address" yes "$(body_has 'Send sign-in email')"

# --- 4b. sign out everywhere: two browsers and an open code -------------------
sign_in e1 198.51.100.11 everywhere@example.org 1
sign_in e2 198.51.100.12 everywhere@example.org 2
r=$(request e1 198.51.100.11 GET /get-api-key); csrf_e=$(field csrf)
r=$(post e1 198.51.100.11 /get-api-key action=create "csrf=$csrf_e" seen=none); key_e=$(new_key)
post e3 198.51.100.13 /sign-in email=everywhere@example.org > /dev/null
open_code=$(mail everywhere@example.org code 3)
r=$(post e1 198.51.100.11 /sign-out "csrf=$csrf_e" scope=everywhere)
check "sign out everywhere says so" "200 yes" "$(status "$r") $(body_has 'All your browsers are signed out.')"
check "and clears the cookie of this browser" no "$(jar_has e1 __Host-session)"
r=$(request e2 198.51.100.12 GET /get-api-key)
check "the other browser is signed out too" yes "$(body_has 'Send sign-in email')"
r=$(post e3 198.51.100.13 /sign-in/code "code=$open_code" next=/get-api-key)
check "an open code of the address no longer works" 400 "$(status "$r")"
check "the API key keeps working" 200 "$(api "$key_e" '/api/terms?q=computer')"

source scripts/e2e_accounts/part2.sh
