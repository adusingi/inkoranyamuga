#!/usr/bin/env bash
# Checks before a deploy of the Worker to <env> (preview or production).
# It only reads: the configuration, D1 (SELECT), and the NAMES of the
# secrets (`wrangler secret list`). It changes nothing and prints no
# secret value. Each missing part is named; the exit status is 1 when one
# is missing.
#
# Usage (from crates/ink-worker, logged in with `npx wrangler login`):
#   bash scripts/preflight.sh production
#   PUBLIC_ORIGIN=https://inkoranyamuga-preview.<account>.workers.dev bash scripts/preflight.sh preview
#   … --before-first-deploy   the Worker does not exist yet, so its secrets
#                             cannot be listed; that check is skipped
# Checks: the D1 id is a real id; every migration is applied; the
# dictionary rows (form 3, and form 2 for the Workers before ticket 22)
# are there and are the version of data/dictionary.json;
# the secrets exist by name; PUBLIC_ORIGIN is valid; APP_DEPLOYMENT and
# MAILPIT_* are absent. WRANGLER replaces `npx wrangler` and
# WRANGLER_CONFIG the configuration file (scripts/preflight_test.sh).
set -euo pipefail
cd "$(dirname "$0")/.."

ENV="${1:-}"
FIRST="${2:-}"
case "$ENV" in preview|production) ;; *) echo "usage: bash scripts/preflight.sh <preview|production> [--before-first-deploy]"; exit 2 ;; esac
[ -z "$FIRST" ] || [ "$FIRST" = --before-first-deploy ] || { echo "unknown argument: $FIRST"; exit 2; }
WRANGLER="${WRANGLER:-npx wrangler}"
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
MISSING=0
ok() { echo "ok      $1"; }
missing() { echo "MISSING $1"; MISSING=$((MISSING + 1)); }
# field NAME: one fact of the configuration of $ENV
node scripts/deploy/config.mjs "$ENV" > "$WORK/facts.json"
field() { python3 -I -c 'import json, sys; v = json.load(open(sys.argv[1]))[sys.argv[2]]; print(" ".join(v) if isinstance(v, list) else v)' "$WORK/facts.json" "$1"; }
# remote SQL: the rows of one SELECT as JSON (Wrangler may print lines before the JSON)
remote() { CI=true $WRANGLER d1 execute DB --env "$ENV" --remote --json --command "$1" 2> "$WORK/err" > "$WORK/out" || return 1
  python3 -I -c 'import json, sys; t = open(sys.argv[1]).read(); print(json.dumps(json.loads(t[t.index("["):])[0]["results"]))' "$WORK/out"; }

echo "Preflight of $(field name) ($ENV)"

# --- D1 ------------------------------------------------------------------------
if [ "$(field database_id_real)" = True ]; then
  ok "D1 $(field database_name) has a real id"
  if applied=$(remote "SELECT name FROM d1_migrations ORDER BY id"); then
    for file in "$(field migrations_dir)"/*.sql; do
      name=$(basename "$file")
      if python3 -I -c 'import json, sys; sys.exit(0 if any(r["name"] == sys.argv[2] for r in json.loads(sys.argv[1])) else 1)' "$applied" "$name"; then
        ok "migration $name is applied"
      else
        missing "migration $name is not applied: npx wrangler d1 migrations apply DB --env $ENV --remote"
      fi
    done
  else
    missing "no migration is applied (or D1 cannot be read; log in with npx wrangler login): npx wrangler d1 migrations apply DB --env $ENV --remote"
  fi
  (cd ../.. && cargo xtask seed --out "$WORK/seed.sql") > "$WORK/seed.txt" 2>/dev/null
  want=$(grep -o 'data version [^,]*' "$WORK/seed.txt" | cut -d' ' -f3)
  pieces=$(grep -o '[0-9]* pieces' "$WORK/seed.txt" | cut -d' ' -f1)
  entries=$(grep -o '[0-9]* entries' "$WORK/seed.txt" | cut -d' ' -f1)
  want_2=$(grep -o 'form 2 version [^ ,]*' "$WORK/seed.txt" | cut -d' ' -f4)
  pieces_2=$(grep -o '[0-9]* chunks' "$WORK/seed.txt" | cut -d' ' -f1)
  # Form 2 (dictionary_current) for the Workers before ticket 22, form 3
  # (dictionary_forms) for this one: the seed writes both.
  if row=$(remote "SELECT c.version, c.chunks, (SELECT count(*) FROM dictionary_chunks k WHERE k.version = c.version) AS stored, (SELECT count(*) FROM entries) AS entries, f.version AS version_3, f.chunks AS chunks_3, (SELECT count(*) FROM dictionary_chunks k WHERE k.version = f.version) AS stored_3 FROM dictionary_current c LEFT JOIN dictionary_forms f ON f.form = 3"); then
    got=$(python3 -I -c 'import json, sys; r = json.loads(sys.argv[1]); print(" ".join(str(v) for v in r[0].values()) if r else "none")' "$row")
    if [ "$got" = "$want_2 $pieces_2 $pieces_2 $entries $want $pieces $pieces" ]; then
      ok "the dictionary rows are version $want ($pieces pieces, $entries entries) and its form 2 $want_2 ($pieces_2 pieces)"
    else
      missing "the dictionary is not the current version (want: $want_2 $pieces_2 pieces, $entries entries, form 3 $want $pieces pieces; D1: $got): seed it (docs/RUNBOOK-CLOUDFLARE.md)"
    fi
  else
    missing "the dictionary tables cannot be read: apply the migrations, then seed"
  fi
else
  missing "D1 $(field database_name): database_id is the placeholder; make the database and put its id in wrangler.jsonc"
fi

# --- secrets, by name only ------------------------------------------------------
if [ "$FIRST" = --before-first-deploy ]; then
  echo "skipped secrets: the Worker is not deployed yet; set them right after the first deploy, then run this again"
elif $WRANGLER secret list --env "$ENV" --format json > "$WORK/secrets" 2> "$WORK/err"; then
  names=$(python3 -I -c 'import json, sys; t = open(sys.argv[1]).read(); print(" ".join(s["name"] for s in json.loads(t[t.index("["):])))' "$WORK/secrets")
  for secret in $(field secrets); do
    if [[ " $names " == *" $secret "* ]]; then ok "secret $secret exists"; else missing "secret $secret: npx wrangler secret put $secret --env $ENV"; fi
  done
  for name in $(field local_only_names); do
    if [[ " $names " == *" $name "* ]]; then missing "$name is a secret of the Worker; delete it: npx wrangler secret delete $name --env $ENV"; fi
  done
else
  missing "the secrets cannot be listed (is the Worker deployed? are you logged in?)"
fi

# --- settings -----------------------------------------------------------------
origin=$(field public_origin)
if [ "$ENV" = preview ]; then
  [ -z "$origin" ] || missing "PUBLIC_ORIGIN is in wrangler.jsonc for preview; give it at the deploy instead"
  origin="${PUBLIC_ORIGIN:-}"
  pattern='^https://inkoranyamuga-preview\.[a-z0-9-]+\.workers\.dev$'
else
  pattern='^https://[a-z0-9.-]+$'
fi
if [[ "$origin" =~ $pattern ]]; then
  ok "PUBLIC_ORIGIN $origin"
elif [ "$ENV" = preview ]; then
  missing "PUBLIC_ORIGIN: set it in this shell to https://inkoranyamuga-preview.<account>.workers.dev"
else
  missing "PUBLIC_ORIGIN of production is not an https origin: '$origin'"
fi
bad=$(field local_only_vars)
if [ -z "$bad" ]; then ok "no APP_DEPLOYMENT and no MAILPIT_* in the variables"; else missing "local-only variables in wrangler.jsonc for $ENV: $bad"; fi

if [ "$MISSING" -gt 0 ]; then echo "$MISSING missing; do not deploy."; exit 1; fi
echo "Ready to deploy $ENV."
