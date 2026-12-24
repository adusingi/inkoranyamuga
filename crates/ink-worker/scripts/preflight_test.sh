#!/usr/bin/env bash
# Tests of scripts/preflight.sh with a fake `wrangler` that answers from
# made-up JSON and logs each call: every missing part is named, and only
# reading commands run. No Cloudflare account is needed.
# Usage: bash scripts/preflight_test.sh   (from crates/ink-worker)
set -euo pipefail
cd "$(dirname "$0")/.."

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
PASS=0
check() { # $1 = name, $2 = expected, $3 = actual
  if [ "$2" = "$3" ]; then PASS=$((PASS + 1)); echo "ok   $1"; else echo "FAIL $1: expected '$2', got '$3'"; exit 1; fi
}

# The fake: answers `d1 execute … --command` and `secret list` from the
# FAKE_* variables, logs every call, and fails on anything else.
cat > "$WORK/wrangler" <<'FAKE'
#!/usr/bin/env bash
echo "$*" >> "$FAKE_LOG"
case "$*" in
  "d1 execute DB --env "*" --remote --json --command SELECT name FROM d1_migrations"*)
    echo "some line before the JSON"; echo "[{\"results\": $FAKE_MIGRATIONS, \"success\": true}]" ;;
  "d1 execute DB --env "*" --remote --json --command SELECT c.version"*)
    echo "[{\"results\": $FAKE_CURRENT, \"success\": true}]" ;;
  "secret list --env "*" --format json") echo "$FAKE_SECRETS" ;;
  *) echo "unexpected call" >&2; exit 9 ;;
esac
FAKE
chmod +x "$WORK/wrangler"
export WRANGLER="$WORK/wrangler" FAKE_LOG="$WORK/calls"

# with_ids OUT PREVIEW_ID PRODUCTION_ID: a copy of wrangler.jsonc with these
# D1 ids, whatever ids the repository holds (placeholders or real ones).
with_ids() { python3 -I -c '
import re, sys
out, ids = sys.argv[1], {"inkoranyamuga-preview": sys.argv[2], "inkoranyamuga": sys.argv[3]}
text = open("wrangler.jsonc", encoding="utf-8").read()
for name, new in ids.items():
    pattern = r"(\"database_name\": \"%s\",\s*(?://[^\n]*\n\s*)*\"database_id\": \")[^\"]*" % re.escape(name)
    text, n = re.subn(pattern, lambda m: m.group(1) + new, text)
    if n != 1: sys.exit("wrangler.jsonc: %d database_id lines for %s" % (n, name))
open(out, "w", encoding="utf-8").write(text)' "$@"; }
with_ids "$WORK/wrangler.jsonc" 11111111-2222-4333-8444-555555555555 66666666-7777-4888-9999-000000000000
with_ids "$WORK/placeholder.jsonc" 11111111-2222-4333-8444-555555555555 REPLACE-WITH-THE-PRODUCTION-D1-ID
check "the copies hold the synthetic ids" "2 1" \
  "$(grep -cE '"database_id": "(11111111-2222-4333-8444-555555555555|66666666-7777-4888-9999-000000000000)"' "$WORK/wrangler.jsonc") $(grep -c '"database_id": "REPLACE-WITH-THE-PRODUCTION-D1-ID"' "$WORK/placeholder.jsonc")"
(cd ../.. && cargo xtask seed --out "$WORK/seed.sql") > "$WORK/seed.txt" 2>/dev/null
version=$(grep -o 'data version [^,]*' "$WORK/seed.txt" | cut -d' ' -f3)
pieces=$(grep -o '[0-9]* pieces' "$WORK/seed.txt" | cut -d' ' -f1)
entries=$(grep -o '[0-9]* entries' "$WORK/seed.txt" | cut -d' ' -f1)
version_2=$(grep -o 'form 2 version [^ ,]*' "$WORK/seed.txt" | cut -d' ' -f4)
pieces_2=$(grep -o '[0-9]* chunks' "$WORK/seed.txt" | cut -d' ' -f1)
all_migrations=$(python3 -I -c 'import json, os, sys; print(json.dumps([{"name": n} for n in sorted(os.listdir("migrations")) if n.endswith(".sql")]))')
# row ENTRIES VERSION_3 CHUNKS_3: the row of the dictionary query.
row() { echo "[{\"version\": \"$version_2\", \"chunks\": $pieces_2, \"stored\": $pieces_2, \"entries\": $1, \"version_3\": $2, \"chunks_3\": $3, \"stored_3\": $3}]"; }
good_current=$(row "$entries" "\"$version\"" "$pieces")
good_secrets='[{"name":"AUTH_MASTER_KEY","type":"secret_text"},{"name":"CONTACT_EMAIL","type":"secret_text"},{"name":"ZEPTOMAIL_SEND_MAIL_TOKEN","type":"secret_text"}]'

run() { # $@ = preflight arguments; output in $WORK/out, status printed
  : > "$FAKE_LOG"
  set +e
  bash scripts/preflight.sh "$@" > "$WORK/out" 2>&1
  echo $?
  set -e
}
has() { grep -qF -- "$1" "$WORK/out" && echo yes || echo no; }

export WRANGLER_CONFIG="$WORK/wrangler.jsonc" FAKE_MIGRATIONS="$all_migrations" FAKE_CURRENT="$good_current" FAKE_SECRETS="$good_secrets"
check "production: all present" 0 "$(run production)"
check "it says ready" yes "$(has 'Ready to deploy production.')"
check "only reading calls" 3 "$(grep -cE '^(d1 execute DB --env production --remote --json --command SELECT|secret list --env production --format json$)' "$FAKE_LOG")"
check "no other call" 3 "$(wc -l < "$FAKE_LOG" | tr -d ' ')"

check "a missing migration" 1 "$(FAKE_MIGRATIONS='[{"name":"0001_dictionary.sql"}]' run production)"
check "it is named with its command" yes "$(has 'MISSING migration 0003_passwordless_auth.sql is not applied: npx wrangler d1 migrations apply DB --env production --remote')"
check "an old dictionary" 1 "$(FAKE_CURRENT='[{"version":"old","chunks":8,"stored":8,"entries":1356}]' run production)"
check "it is named" yes "$(has 'MISSING the dictionary is not the current version')"
check "the current version without all its entries" 1 "$(FAKE_CURRENT="$(row $((entries - 1)) "\"$version\"" "$pieces")" run production)"
check "it is named" yes "$(has "D1: $version_2 $pieces_2 $pieces_2 $((entries - 1)) $version $pieces $pieces")"
check "no row of form 3 (the seed before ticket 22)" 1 "$(FAKE_CURRENT="$(row "$entries" null 0)" run production)"
check "it is named" yes "$(has "form 3 $version $pieces pieces; D1: $version_2 $pieces_2 $pieces_2 $entries None 0 0")"
check "no dictionary row" 1 "$(FAKE_CURRENT='[]' run production)"
check "it is named" yes "$(has 'D1: none')"
check "missing secrets and a Mailpit secret" 1 "$(FAKE_SECRETS='[{"name":"AUTH_MASTER_KEY","type":"secret_text"},{"name":"MAILPIT_URL","type":"secret_text"}]' run production)"
check "each missing secret is named" "yes yes" "$(has 'MISSING secret CONTACT_EMAIL') $(has 'MISSING secret ZEPTOMAIL_SEND_MAIL_TOKEN')"
check "the Mailpit secret is named" yes "$(has 'MISSING MAILPIT_URL is a secret of the Worker')"
check "the first deploy skips the secrets" 0 "$(FAKE_SECRETS=x run production --before-first-deploy)"
check "and says so" yes "$(has 'skipped secrets')"

check "preview without PUBLIC_ORIGIN" 1 "$(run preview)"
check "it is named" yes "$(has 'MISSING PUBLIC_ORIGIN: set it in this shell')"
check "preview with a wrong origin" 1 "$(PUBLIC_ORIGIN=https://evil.example run preview)"
check "preview with its origin" 0 "$(PUBLIC_ORIGIN=https://inkoranyamuga-preview.example-account.workers.dev run preview)"
check "preview reads its own environment" 3 "$(grep -c -- '--env preview' "$FAKE_LOG")"

sed 's/"EMAIL_FROM_NAME": "Inkoranyamuga",$/"EMAIL_FROM_NAME": "Inkoranyamuga", "MAILPIT_ENABLED": "true",/' "$WORK/wrangler.jsonc" > "$WORK/mailpit.jsonc"
check "a Mailpit variable in the configuration" 1 "$(WRANGLER_CONFIG="$WORK/mailpit.jsonc" run production)"
check "it is named" yes "$(has 'MISSING local-only variables in wrangler.jsonc for production: MAILPIT_ENABLED')"

export WRANGLER_CONFIG="$WORK/placeholder.jsonc"
check "a placeholder id" 1 "$(run production)"
check "it is named" yes "$(has 'MISSING D1 inkoranyamuga: database_id is the placeholder')"
check "D1 is not asked" 0 "$(grep -c 'd1 execute' "$FAKE_LOG" || true)"
echo "All $PASS checks passed."
