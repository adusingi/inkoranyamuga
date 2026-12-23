# Part of scripts/e2e-accounts.sh (sourced; a Worker with Mailpit runs):
# the message form of ticket 10 on both pages, the correction page of an
# entry and /contact. The exact email arrives once; every layer of the kit
# crate `forms` refuses, says that nothing was sent, sends nothing and
# keeps the typed text: same origin, size, a field twice, the trap, the
# stamp (changed, too fast, too old), the fields and the link limit, and
# one send for each stamp. The daily limits are in daily.sh.

SUGGEST=/entry/rcha-it-000001/suggest
IPN=0
next_ip() { IPN=$((IPN + 1)); IP="198.51.101.$IPN"; }
: > "$WORK/stamps"
fill_stamps 30

# --- 6. the pages ---------------------------------------------------------------
r=$(request m 198.51.100.60 GET "$SUGGEST")
check "the correction page opens: no-store, noindex, only the origin as referrer" \
  "200 no-store noindex strict-origin" "$(status "$r") $(header cache-control) $(header x-robots-tag) $(header referrer-policy)"
check "it shows the entry, a stamp, the trap and the focus in the one required field" "yes yes yes yes 1" \
  "$(body_has 'Abafatanyabikorwa bifashisha urubuga') $(body_has 'name="form_stamp" value="1.') $(body_has 'class="message-trap" hidden') $(body_has 'aria-describedby="message-text-hint" autofocus>') $(grep -o ' required' "$WORK/body" | wc -l | tr -d ' ')"
r=$(request m 198.51.100.60 GET /entry/rcha-it-999999/suggest)
check "an unknown entry has the 404 page" "404 no-store" "$(status "$r") $(header cache-control)"
r=$(request m 198.51.100.60 PUT "$SUGGEST")
check "another method is a 405 with its allow" "405 GET, HEAD, POST" "$(status "$r") $(header allow)"
check "HEAD answers without a body" "200 0" "$(curl -sk -I -o /dev/null -w '%{http_code} %{size_download}' -H 'CF-Connecting-IP: 198.51.100.60' "$ORIGIN$SUGGEST")"
r=$(request m 198.51.100.60 GET /entry/rcha-it-000001)
check "the entry page links to it and keeps its cache" "yes public, max-age=300" \
  "$(body_has '<a href="/entry/rcha-it-000001/suggest" class="button-outline suggest-link">Suggest a correction</a>') $(header cache-control)"

# --- 6a. a correction and a message: the exact email, once ----------------------
CORRECTION=$'The English term has a typo.\nIt is "affiliate" <b>.'
before=$(team_mails)
next_ip; r=$(message "$IP" "$SUGGEST" "message=$CORRECTION")
check "a correction is sent: thank you and a link back to the entry" "200 yes yes" \
  "$(status "$r") $(body_has '>Thank you</h1>') $(body_has '>Back to Abafatanyabikorwa bifashisha urubuga</a>')"
check "its subject names the headword and the id" "[Inkoranyamuga] Correction: Abafatanyabikorwa bifashisha urubuga (rcha-it-000001)" \
  "$(mail team@example.org subject $((before + 1)))"
expected=$(python3 -I - "$ORIGIN" <<'EOF'
import json, sys
e = next(e for e in json.load(open("../../data/dictionary.json")) if e["entry_id"] == "rcha-it-000001")
print(f"""Inkoranyamuga — Correction of rcha-it-000001
Entry: {sys.argv[1]}/entry/rcha-it-000001
The visitor left no email address.

The visitor's suggestion (each of its lines starts with "> "):
> The English term has a typo.
> It is "affiliate" <b>.

----- The entry today -----
Entry ID: rcha-it-000001
Headword: {e["headword_kin"]}
English: {" · ".join(e["english_terms"])}
Français: {" · ".join(e["french_terms"])}
Definition: {e["definition_kin"]}""")
EOF
)
check "its text part is exact: the link first, the suggestion marked, the facts after it" "$expected" "$(mail team@example.org text)"
html=$(mail team@example.org html)
check "its HTML part frames the escaped suggestion after the link" "yes yes no" \
  "$(grep -qF "href=\"$ORIGIN/entry/rcha-it-000001\"" <<< "$html" && echo yes || echo no) $(grep -qF 'It is &#34;affiliate&#34; &#60;b&#62;.</div>' <<< "$html" && echo yes || echo no) $(grep -qF '<b>.' <<< "$html" && echo yes || echo no)"
check "without an address there is no reply-to" "" "$(mail team@example.org reply-to)"
sleep 2
check "the email arrives once" "$((before + 1))" "$(team_mails)"

next_ip; r=$(message "$IP" /contact message=typo "email= Uwase@Example.ORG ")
check "a message of two words with an address is sent" "200 yes" "$(status "$r") $(body_has 'Your message was sent to the maintainers.')"
check "subject, sender and reply-to in lowercase" "[Inkoranyamuga] Feedback|Inkoranyamuga <noreply@mobayilo.com>|uwase@example.org" \
  "$(mail team@example.org subject $((before + 2)))|$(mail team@example.org from)|$(mail team@example.org reply-to)"
check "its text names the address before the message" "yes" \
  "$(mail team@example.org text | head -4 | tr '\n' '|' | grep -qF 'Reply to: uwase@example.org||The visitor'"'"'s message' && echo yes || echo no)"
next_ip; r=$(message "$IP" "/contact?mode=api-key-rotation" "message=Rotate my key")
check "the rotation form needs the address" "422 yes yes" \
  "$(status "$r") $(body_has 'Enter your email address: we send the answer to it.') $(body_has 'Rotate my key</textarea>')"
next_ip; r=$(message "$IP" "/contact?mode=api-key-rotation" "message=Rotate my key" email=owner@example.org)
check "a rotation request has its subject" "200 [Inkoranyamuga] API key rotation request from owner@example.org" \
  "$(status "$r") $(mail team@example.org subject $((before + 3)))"

# --- 6b. every layer of forms, on both pages: nothing sent, the text kept -------
for path in /contact "$SUGGEST"; do
  mails=$(team_mails)
  next_ip; r=$(request m "$IP" POST "$path" -H "Origin: https://evil.example" -H "Sec-Fetch-Site: cross-site" \
    --data-urlencode "form_stamp=$(take_stamp)" --data-urlencode message=cross)
  check "$path: a POST of another site is refused" "403 yes" "$(status "$r") $(body_has 'Your message is not sent. Write it in this form, then send it from this page.')"
  next_ip; r=$(message "$IP" "$path" "message=$(head -c 30000 /dev/zero | tr '\0' a)")
  check "$path: a body above the limit of the form is refused before it is read" "413 yes" "$(status "$r") $(body_has 'Your message is not sent.')"
  next_ip; r=$(message "$IP" "$path" message=one message=two)
  check "$path: a field twice is refused" "400 yes" "$(status "$r") $(body_has 'Your message is not sent.')"
  next_ip; r=$(post m "$IP" "$path" "form_stamp=$(take_stamp)" extra_details=filled "message=Trapped text")
  check "$path: a filled trap: not sent yet, the text and a new stamp" "400 yes yes yes" \
    "$(status "$r") $(body_has 'Your message is not sent yet. Send it again.') $(body_has 'Trapped text</textarea>') $(body_has 'name="form_stamp" value="1.')"
  stamp=$(take_stamp)
  case "${stamp: -1}" in 0) changed="${stamp%?}1" ;; *) changed="${stamp%?}0" ;; esac
  next_ip; r=$(post m "$IP" "$path" "form_stamp=$changed" extra_details= "message=Changed stamp")
  check "$path: a changed stamp: not sent yet" "400 yes yes" \
    "$(status "$r") $(body_has 'Your message is not sent yet. Send it again.') $(body_has 'Changed stamp</textarea>')"
  next_ip; r=$(post m "$IP" "$path" "form_stamp=$(page_stamp)" extra_details= "message=Too fast")
  check "$path: a send within 3 seconds: not sent yet" "422 yes yes" \
    "$(status "$r") $(body_has 'You sent this very fast, so it is not sent yet.') $(body_has 'Too fast</textarea>')"
  next_ip; r=$(post m "$IP" "$path" "form_stamp=$(old_stamp 86500)" extra_details= "message=Too old")
  check "$path: a page older than 24 hours: not sent yet" "422 yes yes" \
    "$(status "$r") $(body_has 'This page was open for a long time. Your message is not sent yet. Send it again.') $(body_has 'Too old</textarea>')"
  next_ip; r=$(post m "$IP" "$path" "form_stamp=$(old_stamp 600)" extra_details= message=a)
  check "$path: one character is too short; a stamp of stamp.py passes the stamp check" "422 yes" \
    "$(status "$r") $(body_has 'Write at least 2 characters.')"
  next_ip; r=$(message "$IP" "$path" "message=see http://a.example www.b.example https://c.example")
  check "$path: a third link is refused, the text stays" "422 yes yes" \
    "$(status "$r") $(body_has 'Use at most 2 links') $(body_has 'https://c.example</textarea>')"
  next_ip; r=$(message "$IP" "$path" message=typo "email=a@example.org$(printf '\r\nBcc: x@evil.example')")
  check "$path: header injection in the address is refused" "422 yes 0" \
    "$(status "$r") $(body_has 'Enter an email address like name@example.com') $(mail x@evil.example count)"
  check "$path: none of these sent anything" "$mails" "$(team_mails)"
  stamp=$(take_stamp)
  next_ip; r=$(post m "$IP" "$path" "form_stamp=$stamp" extra_details= "message=Once only")
  first=$(status "$r")
  r=$(post m "$IP" "$path" "form_stamp=$stamp" extra_details= "message=Once only")
  check "$path: a stamp sends once; the second POST says so and keeps the text" "200 409 yes yes" \
    "$first $(status "$r") $(body_has 'This form was already sent, so it was not sent again.') $(body_has 'Once only</textarea>')"
  sleep 1
  check "$path: and one email arrived" "$((mails + 1))" "$(team_mails)"
done

# --- 6c. the minute limit, before the body is read --------------------------------
fill_stamps 6
fresh_window
for n in 1 2 3 4 5; do
  r=$(message 198.51.100.50 /contact "message=Minute $n")
  [ "$(status "$r")" = 200 ] || check "message $n of the minute is sent" 200 "$(status "$r")"
done
mails=$(team_mails)
r=$(message 198.51.100.50 /contact "message=Sixth")
check "the sixth message of a client in a minute is refused, sends nothing" "429 60 yes $mails" \
  "$(status "$r") $(header retry-after) $(body_has 'too many messages came from your connection in the last minute. Go back, wait one minute, then send it again.') $(team_mails)"
