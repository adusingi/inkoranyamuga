# Second part of scripts/e2e-accounts.sh (sourced): the key import, the
# message form (messages.sh), the sign-in limit, the daily limits
# (daily.sh), a Worker
# without a mail provider and one whose sends have an unknown outcome, the
# cron, and a search of the Worker logs for secrets and personal data.

# --- 5. import of an old key -------------------------------------------------
imported=$(python3 -I -c 'import base64, os; print("ink_live_" + base64.urlsafe_b64encode(os.urandom(24)).decode())')
hash=$(printf '%s' "$imported" | openssl dgst -sha256 -r | cut -d' ' -f1)
{
  echo "key_hash,key_prefix,name,email,created_at,revoked_at"
  echo "$hash,${imported:0:16},\"Old key, laptop\", Owner.Import@Example.ORG ,2026-03-01 12:00:00.123456,"
  echo "$(printf 'x%.0s' {1..64}),ink_live_aaaaaaa,gone,owner.import@example.org,2026-03-01 12:00:00,2026-04-01 00:00:00"
} > "$OUTSIDE/export.csv"
report=$(cargo xtask import-keys "$OUTSIDE/export.csv" "$OUTSIDE/import.sql" 2>/dev/null | head -2)
check "the import reports counts only" "2 rows read, 1 statements written (0 with the default name)|refused, revoked: 1" \
  "$(echo "$report" | sed '1s/^[^:]*: //' | paste -sd'|' -)"
inside=$(cargo xtask import-keys "$OUTSIDE/export.csv" "$WORK/import.sql" 2>&1 || true)
check "the import refuses a file in the repository" yes \
  "$(grep -q 'refused inside the repository' <<< "$inside" && [ ! -e "$WORK/import.sql" ] && echo yes || echo no)"
d1 execute DB --file "$OUTSIDE/import.sql" > "$WORK/import.log" 2>&1
d1 execute DB --file "$OUTSIDE/import.sql" >> "$WORK/import.log" 2>&1
check "a second import changes nothing" 1 "$(sql "SELECT count(*) FROM api_tokens WHERE principal = 'owner.import@example.org'")"
check "the imported key works on /api/terms" 200 "$(api "$imported" '/api/terms?q=computer')"
sign_in owner 198.51.100.5 owner.import@example.org
r=$(request owner 198.51.100.5 GET /get-api-key)
check "its owner sees it after sign-in" "yes yes" "$(body_has "${imported:0:13}…") $(body_has 'Old key, laptop')"
check "its creation date is the old one, in UTC" yes "$(body_has '2026-03-01 12:00 UTC')"
r=$(request b 198.51.100.3 GET /get-api-key)
check "another address does not see it" no "$(body_has "${imported:0:13}")"
source scripts/e2e_accounts/import_check.sh

source scripts/e2e_accounts/messages.sh

# --- 6a. every answer of an account path: strict-origin and no-store ---------
rules() { echo "$(status "$1") $(header referrer-policy) $(header cache-control)"; }
r=$(request rules 198.51.100.90 GET /sign-out)
check "a 405 sends only the origin as referrer" "405 strict-origin no-store" "$(rules "$r")"
r=$(post rules 198.51.100.90 /sign-in "email=$(head -c 5000 /dev/zero | tr '\0' a)@example.org")
check "a 413 sends only the origin as referrer" "413 strict-origin no-store" "$(rules "$r")"
r=$(request rules 198.51.100.90 GET "/contact?email=a%40example.org")
check "the contact page sends only the origin as referrer" "200 strict-origin no-store" "$(rules "$r")"
check "and keeps the address of its query" yes "$(body_has 'value="a@example.org"')"

# --- 6b. the sign-in limit of one client --------------------------------------
fresh_window
for n in $(seq 1 10); do
  r=$(post limit 198.51.100.80 /sign-in "email=limit$n@example.org")
  [ "$(status "$r")" = 303 ] || check "sign-in request $n of the minute is taken" 303 "$(status "$r")"
done
before=$(sql "SELECT count(*) FROM passwordless_challenges")
r=$(post limit 198.51.100.80 /sign-in email=limit11@example.org)
check "the eleventh sign-in request of a client in a minute is refused" "429 60 yes" \
  "$(status "$r") $(header retry-after) $(body_has 'Too many sign-in requests')"
cp "$WORK/body" "$WORK/limit-a"
r=$(post limit 198.51.100.80 /sign-in email=not-an-address)
check "the refusal does not depend on the typed address" "429 same" \
  "$(status "$r") $(cmp -s "$WORK/body" "$WORK/limit-a" && echo same || echo different)"
check "and stores nothing" "$before" "$(sql "SELECT count(*) FROM passwordless_challenges")"

# --- 6c. the network limit: one IPv6 /48 -----------------------------------------
fresh_window
for n in $(seq 1 30); do
  r=$(post net 2001:db8:77:$(printf '%x' "$n")::1 /sign-in "email=net$n@example.org")
  [ "$(status "$r")" = 303 ] || check "sign-in $n of one /48 is taken" 303 "$(status "$r")"
done
r=$(post net 2001:db8:77:ff::1 /sign-in email=net31@example.org)
check "the 31st sign-in of 31 /64s of one /48 in a minute is refused" "429 60" "$(status "$r") $(header retry-after)"
r=$(message 2001:db8:77:fe::1 /contact "message=Shared")
check "the message form shares that limit" 429 "$(status "$r")"
r=$(post net 2001:db8:78:1::1 /sign-in email=net32@example.org)
check "a client of another /48 still passes" 303 "$(status "$r")"
source scripts/e2e_accounts/daily.sh

# --- 7. no mail provider ------------------------------------------------------
stop_worker
write_vars "$WORK/vars-nomail" no
start_worker "$WORK/vars-nomail"
before=$(sql "SELECT count(*) FROM passwordless_challenges")
r=$(post nomail 198.51.100.70 /sign-in email=nomail@example.com)
check "without a mail provider sign-in answers 503" 503 "$(status "$r")"
check "and sets no cookie" no "$(jar_has nomail __Host-sign-in-pending)"
check "and stores nothing" "$before" "$(sql "SELECT count(*) FROM passwordless_challenges")"
# This Worker has another master key: the stamps of the pool no longer pass.
: > "$WORK/stamps"
r=$(message 198.51.100.71 "$SUGGEST" "message=No provider")
check "without a mail provider a correction answers 503, not sent, and keeps the text" "503 yes yes" \
  "$(status "$r") $(body_has 'Your message is not sent. Try again in a few minutes.') $(body_has 'No provider</textarea>')"
stop_worker

# --- 7b. a send whose outcome is unknown ---------------------------------------
# The mail URL is the SMTP port of Mailpit: the HTTP request gets no HTTP
# answer, which `mail-delivery` reads as Unknown (the mail maybe left).
sed "s#^MAILPIT_URL=.*#MAILPIT_URL=http://127.0.0.1:${MAILPIT_SMTP_PORT:-11026}#" "$WORK/vars" > "$WORK/vars-unsure"
start_worker "$WORK/vars-unsure"
: > "$WORK/stamps"
before=$(sql "SELECT count(*) FROM passwordless_challenges")
r=$(post unsure 198.51.100.72 /sign-in email=unsure@example.com)
check "an unknown sign-in send keeps the code form and says so" "202 yes" "$(status "$r") $(body_has 'may not arrive')"
check "and sets the pending cookie, so a code that arrives works" yes "$(jar_has unsure __Host-sign-in-pending)"
check "and keeps the challenge" "$((before + 1))" "$(sql "SELECT count(*) FROM passwordless_challenges")"
r=$(message 198.51.100.73 /contact "message=Unsure" email=unsure@example.org)
check "an unknown send of a message says maybe sent and keeps the text" "202 yes yes" \
  "$(status "$r") $(body_has 'two copies') $(body_has 'Unsure</textarea>')"
stop_worker

# --- 8. the Worker logs hold no secret and no personal data -------------------
logs=$(cat "$WORK"/wrangler-*.log)
leaks=0
for secret in "$key1" "$key2" "$imported" "$token" "$code" "@example" "token=" "?id=" "?next" "ink_live_" \
  "affiliate" "Trapped text" "Once only" "form_stamp"; do
  if grep -qF -- "$secret" <<< "$logs"; then echo "the log holds: ${secret:0:12}…"; leaks=$((leaks + 1)); fi
done
check "the Worker log holds no code, token, key, address, message, stamp or query string" 0 "$leaks"
check "the log names the missing provider" yes "$(grep -q 'sign-in: no mail provider' <<< "$logs" && echo yes || echo no)"
check "the log names an unknown send" yes "$(grep -q 'sign-in: the send outcome is unknown' <<< "$logs" && echo yes || echo no)"

echo "All $PASS checks passed."

# E2E_SERVE=1: keep a Worker with Mailpit running for the browser tests
# (`BASE_URL=https://localhost:8793 npm run test:browser`) until stopped.
if [ "${E2E_SERVE:-0}" = 1 ]; then
  start_worker "$WORK/vars"
  echo "Serving $ORIGIN with Mailpit on $MAILPIT; stop with Ctrl-C."
  wait
fi
