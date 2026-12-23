# Part of scripts/e2e-accounts.sh (sourced, after the minute limits; a
# Worker with Mailpit runs): the daily limits of the message form on the
# local D1 (kit crate `forms`, table `form_sends` of migration 0006: 30 a
# client, 60 a network, 200 the site in the last 24 hours, both pages
# together), a refused send that still counts, the cron, and what the
# wrong order looks like (a Worker on a D1 without migration 0004 or
# 0006). Rows that a real request would add are copied with SQL, so that
# no minute limit is waited for. It leaves a Worker with Mailpit running.

rows_now() { sql "SELECT count(*) FROM form_sends WHERE form = 'contact'"; }
# copies N COLUMNS: N more rows like the newest one, each with a stamp
# digest of its own and COLUMNS (client_digest, network_digest) taken from
# it or random.
copies() { sql "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < $1)
  INSERT INTO form_sends SELECT form, randomblob(32), $2, sent_at FROM n, (SELECT * FROM form_sends ORDER BY rowid DESC LIMIT 1)" > /dev/null; }
fill_stamps 10

# --- 6d. one row for each send, and the daily limits -----------------------------
before=$(rows_now)
r=$(message 198.51.100.40 "$SUGGEST" "message=Daily one")
check "a correction adds one row of the daily limits" "200 $((before + 1))" "$(status "$r") $(rows_now)"
check "the row holds the form, three 32-byte digests and the time, nothing else" "5 contact 32 32 32 yes" \
  "$(sql "SELECT count(*) FROM pragma_table_info('form_sends')") $(sql "SELECT form FROM form_sends ORDER BY rowid DESC LIMIT 1") $(sql "SELECT length(stamp_digest) FROM form_sends ORDER BY rowid DESC LIMIT 1") $(sql "SELECT length(client_digest) FROM form_sends ORDER BY rowid DESC LIMIT 1") $(sql "SELECT length(network_digest) FROM form_sends ORDER BY rowid DESC LIMIT 1") $([ "$(sql "SELECT abs(sent_at - unixepoch()) < 60 FROM form_sends ORDER BY rowid DESC LIMIT 1")" = 1 ] && echo yes || echo no)"
copies 29 "client_digest, network_digest"
mails=$(team_mails)
r=$(message 198.51.100.40 /contact "message=Thirty-first")
check "the 31st message of a client in 24 hours is refused, on the other page too" "429 86400 yes" \
  "$(status "$r") $(header retry-after) $(body_has 'Your message is not sent: this site got too many messages in the last 24 hours. Try again tomorrow.')"
check "and sends nothing, stores nothing, keeps the text" "$mails $((before + 30)) yes" "$(team_mails) $(rows_now) $(body_has 'Thirty-first</textarea>')"

r=$(message 2001:db8:99:1::1 /contact "message=Network")
check "a message of an IPv6 client is sent" 200 "$(status "$r")"
copies 59 "randomblob(32), network_digest"
r=$(message 2001:db8:99:2::1 /contact "message=Network")
check "the 61st message of one /48 in 24 hours is refused, from a new /64" 429 "$(status "$r")"
r=$(message 2001:db8:9a:1::1 /contact "message=Network")
check "a client of another /48 still sends" 200 "$(status "$r")"

mark=$(sql "SELECT max(rowid) FROM form_sends")
copies "$((200 - $(rows_now)))" "randomblob(32), randomblob(32)"
r=$(message 198.51.100.41 /contact "message=Site")
check "with 200 messages in 24 hours the site sends no more" "429 200" "$(status "$r") $(rows_now)"
sql "DELETE FROM form_sends WHERE rowid > $mark" > /dev/null
r=$(message 198.51.100.41 /contact "message=Site")
check "below 200 a new client sends again" 200 "$(status "$r")"

# --- 6e. the cron: 7 days of form sends, one day of the old contact limit ------
check "the table of the old limit stays for the Worker of before" 1 \
  "$(sql "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'contact_sends'")"
sql "INSERT INTO form_sends VALUES ('contact', randomblob(32), randomblob(32), randomblob(32), unixepoch() - 8 * 86400),
  ('contact', randomblob(32), randomblob(32), randomblob(32), unixepoch() - 6 * 86400)" > /dev/null
sql "INSERT INTO contact_sends VALUES (randomblob(32), randomblob(32), unixepoch() - 2 * 86400),
  (randomblob(32), randomblob(32), unixepoch() - 3600)" > /dev/null
check "the cron handler runs" 200 "$(curl -sk -o /dev/null -w '%{http_code}' "$ORIGIN/__scheduled?cron=17+3+*+*+*")"
check "it deletes form sends older than 7 days and old contact rows older than a day" "0 1 0 1" \
  "$(sql "SELECT count(*) FROM form_sends WHERE sent_at < unixepoch() - 7 * 86400") $(sql "SELECT count(*) FROM form_sends WHERE sent_at BETWEEN unixepoch() - 6 * 86400 - 60 AND unixepoch() - 6 * 86400 + 60") $(sql "SELECT count(*) FROM contact_sends WHERE sent_at < unixepoch() - 86400") $(sql "SELECT count(*) FROM contact_sends WHERE sent_at > unixepoch() - 7200")"

# --- 6f. the wrong order: a Worker before its migrations -----------------------
sql "DROP INDEX passwordless_sends_network" > /dev/null
sql "ALTER TABLE passwordless_sends DROP COLUMN network_digest" > /dev/null
sql "DROP TABLE form_sends" > /dev/null
before=$(sql "SELECT count(*) FROM passwordless_challenges")
r=$(post order 198.51.100.42 /sign-in email=order@example.org)
check "without migration 0004 sign-in says that email is unavailable" "503 yes no" \
  "$(status "$r") $(body_has 'Email unavailable') $(jar_has order __Host-sign-in-pending)"
check "and stores and sends nothing" "$before 0" "$(sql "SELECT count(*) FROM passwordless_challenges") $(mail order@example.org count)"
mails=$(team_mails)
r=$(message 198.51.100.43 "$SUGGEST" "message=Order")
check "without migration 0006 a correction says not sent, keeps the text, sends nothing" "503 yes yes $mails" \
  "$(status "$r") $(body_has 'Your message is not sent. Try again in a few minutes.') $(body_has 'Order</textarea>') $(team_mails)"
logs=$(cat "$WORK"/wrangler-vars.log)
check "the log names both failed limiters, without a value" "yes yes" \
  "$(grep -qF 'send limit: storage failed' <<< "$logs" && echo yes || echo no) $(grep -qF 'message form: storage failed' <<< "$logs" && echo yes || echo no)"
d1 execute DB --file migrations/0004_passwordless_auth_0_3.sql > "$WORK/order.log" 2>&1
d1 execute DB --file migrations/0006_form_sends.sql >> "$WORK/order.log" 2>&1
r=$(post order 198.51.100.42 /sign-in email=order@example.org)
check "after the migrations sign-in and the message form work again" "303 200" \
  "$(status "$r") $(status "$(message 198.51.100.43 "$SUGGEST" "message=Order")")"

# --- 6g. a message that the provider refused still counts ---------------------
# Mailpit answers 405 on this path: a clear rejection (`Rejected`).
stop_worker
sed "s#^MAILPIT_URL=.*#MAILPIT_URL=${MAILPIT}/refused#" "$WORK/vars" > "$WORK/vars-refused"
start_worker "$WORK/vars-refused"
before=$(rows_now)
r=$(message 198.51.100.44 /contact "message=Refused")
check "a refused send says not sent, keeps the text and still counts" "503 yes yes $((before + 1))" \
  "$(status "$r") $(body_has 'Your message is not sent. Try again in a few minutes.') $(body_has 'Refused</textarea>') $(rows_now)"
stop_worker
# A new name keeps the log of the first Worker for the log search of part 8.
cp "$WORK/vars" "$WORK/vars-again"
start_worker "$WORK/vars-again"
