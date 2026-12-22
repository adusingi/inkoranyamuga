# Part of scripts/e2e-accounts.sh (sourced, after the minute limits; a
# Worker with Mailpit runs): the daily limits of ticket 07, step 3, on the
# local D1. The contact limit (10 a client, 30 a network, 200 the site in
# the last 24 hours; src/account/contact_limit.rs), the plan of its counts
# without statistics, a refused send that still counts, and what the
# wrong order looks like (a Worker of kit 0.3.0 on a D1 without the
# migrations 0004 and 0005). Rows that a real request would add are
# copied with SQL, so that no minute limit is waited for. It leaves a
# Worker with Mailpit running.

# --- 6d. the plan of each count, without statistics -------------------------
check "the local D1 has no statistics" 0 "$(sql "SELECT count(*) FROM sqlite_master WHERE name = 'sqlite_stat1'")"
# plan FILE VALUE...: the plan of a statement on the local D1. D1 needs a
# value for each ?N, so the literal VALUEs (?1 first) stand in for them.
plan() {
  local statement
  statement=$(python3 -I -c '
import sys
text = open(sys.argv[1]).read()
for n in range(len(sys.argv) - 1, 1, -1):
    text = text.replace("?%d" % (n - 1), sys.argv[n])
print(text)' "$@")
  d1 execute DB --json --command "EXPLAIN QUERY PLAN $statement" 2>/dev/null | python3 -I -c '
import json, sys
rows = json.load(sys.stdin)[0]["results"]
print("|".join(sorted(r["detail"] for r in rows if "contact_sends" in r["detail"])))'
}
BLOB="x'$(printf '00%.0s' {1..32})'"
check "each count of the contact limit uses its index on D1" \
  "SEARCH contact_sends USING COVERING INDEX contact_sends_client (client_digest=? AND sent_at>?)|SEARCH contact_sends USING COVERING INDEX contact_sends_network (network_digest=? AND sent_at>?)|SEARCH contact_sends USING COVERING INDEX contact_sends_time (sent_at>?)" \
  "$(plan src/account/sql/contact_record.sql "$BLOB" "$BLOB" 1766000000 10 30 200)"
check "the prune uses the time index on D1" "SEARCH contact_sends USING INDEX contact_sends_time (sent_at<?)" \
  "$(plan src/account/sql/contact_prune.sql 1766000000)"

# --- 6e. the daily contact limit ---------------------------------------------
# copies N COLUMNS: N more rows like the newest one, with COLUMNS
# (client_digest, network_digest) taken from it or random.
copies() { sql "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < $1)
  INSERT INTO contact_sends SELECT $2, sent_at FROM n, (SELECT * FROM contact_sends ORDER BY rowid DESC LIMIT 1)" > /dev/null; }
sent_to_team() { mail team@example.org count; }
rows_now() { sql "SELECT count(*) FROM contact_sends"; }

before=$(rows_now)
r=$(contact 198.51.100.40 name=Daily email=a@example.org "$MESSAGE")
check "a contact message adds one row of the daily limit" "200 $((before + 1))" "$(status "$r") $(rows_now)"
check "the row holds two 32-byte digests and the time, nothing else" "3 32 32 yes" \
  "$(sql "SELECT count(*) FROM pragma_table_info('contact_sends')") $(sql "SELECT length(client_digest) FROM contact_sends ORDER BY rowid DESC LIMIT 1") $(sql "SELECT length(network_digest) FROM contact_sends ORDER BY rowid DESC LIMIT 1") $([ "$(sql "SELECT abs(sent_at - unixepoch()) < 60 FROM contact_sends ORDER BY rowid DESC LIMIT 1")" = 1 ] && echo yes || echo no)"
copies 9 "client_digest, network_digest"
mails=$(sent_to_team)
r=$(contact 198.51.100.40 name=Eleventh email=a@example.org "$MESSAGE")
check "the eleventh contact message of a client in 24 hours is refused" "429 86400 yes" \
  "$(status "$r") $(header retry-after) $(body_has 'Too many messages in the last 24 hours, from your network or to this site. Your message was not sent. Try again tomorrow.')"
check "and sends nothing, stores nothing, keeps the text" "$mails $((before + 10)) yes" "$(sent_to_team) $(rows_now) $(body_has 'value="Eleventh"')"

r=$(contact 2001:db8:99:1::1 name=Net email=a@example.org "$MESSAGE")
check "a message of an IPv6 client is sent" 200 "$(status "$r")"
copies 29 "randomblob(32), network_digest"
r=$(contact 2001:db8:99:2::1 name=Net email=a@example.org "$MESSAGE")
check "the 31st message of one /48 in 24 hours is refused, from a new /64" 429 "$(status "$r")"
r=$(contact 2001:db8:9a:1::1 name=Net email=a@example.org "$MESSAGE")
check "a client of another /48 still sends" 200 "$(status "$r")"

mark=$(sql "SELECT max(rowid) FROM contact_sends")
copies "$((200 - $(rows_now)))" "randomblob(32), randomblob(32)"
r=$(contact 198.51.100.41 name=Site email=a@example.org "$MESSAGE")
check "with 200 messages in 24 hours the site sends no more" "429 200" "$(status "$r") $(rows_now)"
sql "DELETE FROM contact_sends WHERE rowid > $mark" > /dev/null
r=$(contact 198.51.100.41 name=Site email=a@example.org "$MESSAGE")
check "below 200 a new client sends again" 200 "$(status "$r")"

# --- 6f. the wrong order: a Worker of 0.3.0 before the migrations -------------
sql "DROP INDEX passwordless_sends_network" > /dev/null
sql "ALTER TABLE passwordless_sends DROP COLUMN network_digest" > /dev/null
sql "DROP TABLE contact_sends" > /dev/null
before=$(sql "SELECT count(*) FROM passwordless_challenges")
r=$(post order 198.51.100.42 /sign-in email=order@example.org)
check "without migration 0004 sign-in says that email is unavailable" "503 yes no" \
  "$(status "$r") $(body_has 'Email unavailable') $(jar_has order __Host-sign-in-pending)"
check "and stores and sends nothing" "$before 0" "$(sql "SELECT count(*) FROM passwordless_challenges") $(mail order@example.org count)"
mails=$(sent_to_team)
r=$(contact 198.51.100.43 name=Order email=a@example.org "$MESSAGE")
check "without migration 0005 contact says that email is unavailable and sends nothing" "503 yes yes $mails" \
  "$(status "$r") $(body_has 'Email is unavailable. Your message was not sent.') $(body_has 'value="Order"') $(sent_to_team)"
logs=$(cat "$WORK"/wrangler-vars.log)
check "the log names both failed limiters, without a value" "yes yes" \
  "$(grep -qF 'send limit: storage failed' <<< "$logs" && echo yes || echo no) $(grep -qF 'contact limit: storage failed' <<< "$logs" && echo yes || echo no)"
d1 execute DB --file migrations/0004_passwordless_auth_0_3.sql > "$WORK/order.log" 2>&1
d1 execute DB --file migrations/0005_contact_sends.sql >> "$WORK/order.log" 2>&1
r=$(post order 198.51.100.42 /sign-in email=order@example.org)
check "after the migrations sign-in and contact work again" "303 200" \
  "$(status "$r") $(status "$(contact 198.51.100.43 name=Order email=a@example.org "$MESSAGE")")"

# --- 6g. a message that the provider refused still counts ---------------------
# Mailpit answers 405 on this path: a clear rejection (`Rejected`).
stop_worker
sed "s#^MAILPIT_URL=.*#MAILPIT_URL=${MAILPIT}/refused#" "$WORK/vars" > "$WORK/vars-refused"
start_worker "$WORK/vars-refused"
before=$(rows_now)
r=$(contact 198.51.100.44 name=Refused email=a@example.org "$MESSAGE")
check "a refused send says so and still counts" "503 yes $((before + 1))" \
  "$(status "$r") $(body_has 'Failed to send message.') $(rows_now)"
stop_worker
# A new name keeps the log of the first Worker for the log search of part 8.
cp "$WORK/vars" "$WORK/vars-again"
start_worker "$WORK/vars-again"
