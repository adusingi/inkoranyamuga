# Part of scripts/e2e-accounts.sh (sourced, after the first import): the
# check file of `import-keys` and the revokes of a second export, on the
# local D1 (docs/RUNBOOK-CUTOVER.md, Part C).

# new_key_text: a made-up key in the old format; key_hash KEY: its SHA-256
new_key_text() { python3 -I -c 'import base64, os; print("ink_live_" + base64.urlsafe_b64encode(os.urandom(24)).decode())'; }
key_hash() { printf '%s' "$1" | openssl dgst -sha256 -r | cut -d' ' -f1; }
# run_check FILE: "<col1> <col2> <col3>" of the one row of a check file,
# run with --command as the runbook does (a remote --file returns no rows)
run_check() { d1 execute DB --json --command "$(cat "$1")" 2>/dev/null | python3 -I -c '
import json, sys
row = json.load(sys.stdin)[0]["results"][0]
print(" ".join(str(v) for v in row.values()))'; }
# export_row KEY EMAIL [REVOKED_AT]
export_row() { echo "$(key_hash "$1"),${1:0:16},old,$2,2026-03-01 12:00:00,${3:-}"; }

# Three rows: row 1 is skipped (its line is taken out of the SQL, as if D1
# had not taken it), row 2 has the digest of a key that the Worker made
# before the import (key_e, for another address), row 3 is new.
skipped=$(new_key_text); fine=$(new_key_text)
{
  echo "key_hash,key_prefix,name,email,created_at,revoked_at"
  export_row "$skipped" skipped@example.org
  export_row "$key_e" not.the.owner@example.org
  export_row "$fine" fine@example.org
} > "$OUTSIDE/second.csv"
cargo xtask import-keys "$OUTSIDE/second.csv" "$OUTSIDE/second.sql" > /dev/null 2>&1
# The mode through Python: `stat` takes other options on macOS and Linux.
check "the check file is a new file of mode 0600" 600 \
  "$(python3 -I -c 'import os, sys; print(format(os.stat(sys.argv[1]).st_mode & 0o777, "o"))' "$OUTSIDE/second.check.sql")"
before=$(sql "SELECT count(*) FROM api_tokens WHERE app = 'inkoranyamuga'")
check "the count before the import is not 0 here, so the runbook stops" yes "$([ "$before" -gt 0 ] && echo yes || echo no)"
grep -v "$(key_hash "$skipped")" "$OUTSIDE/second.sql" > "$OUTSIDE/second-partial.sql"
d1 execute DB --file "$OUTSIDE/second-partial.sql" >> "$WORK/import.log" 2>&1
after=$(sql "SELECT count(*) FROM api_tokens WHERE app = 'inkoranyamuga'")
echo "info the old count rule: $((after - before)) new rows of 3 statements"
result=$(run_check "$OUTSIDE/second.check.sql")
check "the check names the skipped row and the row under another address" "3 1 1 2" "$result"
check "the check shows no address, hint or hash" no \
  "$(grep -qE '@|ink_live|[0-9a-f]{64}' <<< "$result" && echo yes || echo no)"
check "the key made before the import keeps its owner" 0 \
  "$(sql "SELECT count(*) FROM api_tokens WHERE principal = 'not.the.owner@example.org'")"
d1 execute DB --file "$OUTSIDE/second.sql" >> "$WORK/import.log" 2>&1
check "after the full import only the row under another address fails" "3 2 2" "$(run_check "$OUTSIDE/second.check.sql")"

# The export after the switch: row 3 was revoked in the old app, row 4 is
# a key made there between the two exports.
late=$(new_key_text)
{
  echo "key_hash,key_prefix,name,email,created_at,revoked_at"
  export_row "$skipped" skipped@example.org
  export_row "$key_e" not.the.owner@example.org
  export_row "$fine" fine@example.org "2026-12-01 10:00:00"
  export_row "$late" late@example.org
} > "$OUTSIDE/after.csv"
check "the revoked key works before the revokes" 200 "$(api "$fine" '/api/terms?q=computer')"
cargo xtask import-keys "$OUTSIDE/after.csv" "$OUTSIDE/after.sql" > /dev/null 2>&1
report=$(cargo xtask import-keys --revokes "$OUTSIDE/after.csv" "$OUTSIDE/revokes.sql" 2>/dev/null | head -1)
check "the revoke report holds counts only" "4 rows read, 1 revoke statements written, 3 active rows not touched" "${report#*: }"
check "the revoke check sees the active key first" "1 1 3" "$(run_check "$OUTSIDE/revokes.check.sql")"
d1 execute DB --file "$OUTSIDE/after.sql" >> "$WORK/import.log" 2>&1
d1 execute DB --file "$OUTSIDE/revokes.sql" >> "$WORK/import.log" 2>&1
d1 execute DB --file "$OUTSIDE/revokes.sql" >> "$WORK/import.log" 2>&1
check "after the revokes no revoked key is active" "1 0 " "$(run_check "$OUTSIDE/revokes.check.sql")"
check "the key revoked in the old app is refused" 401 "$(api "$fine" '/api/terms?q=computer')"
check "it keeps the time of the old revoke" "$(python3 -I -c 'import datetime; print(int(datetime.datetime(2026,12,1,10,tzinfo=datetime.timezone.utc).timestamp()))')" \
  "$(sql "SELECT revoked_at FROM api_tokens WHERE principal = 'fine@example.org'")"
check "the key made between the exports works" 200 "$(api "$late" '/api/terms?q=computer')"
check "the import check of the second export names only the foreign row" "3 2 2" "$(run_check "$OUTSIDE/after.check.sql")"
