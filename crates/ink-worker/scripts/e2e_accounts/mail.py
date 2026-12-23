"""Reads the newest mail to one address from Mailpit's HTTP API.

    python3 -I mail.py BASE TO KIND [MIN_COUNT]

KIND: code (the 6-digit code), link (the sign-in link), from (address and
name of the sender), subject, reply-to, text, html, count (messages to TO).
MIN_COUNT (default 1): wait until at least this many messages to TO.
"""
import json
import re
import sys
import time
import urllib.parse
import urllib.request

base, to, kind = sys.argv[1:4]
minimum = int(sys.argv[4]) if len(sys.argv) > 4 else 1


def search():
    query = urllib.parse.quote(f"to:{to}")
    return json.load(urllib.request.urlopen(f"{base}/api/v1/search?query={query}"))


found = search()
if kind == "count":
    sys.exit(print(found.get("messages_count", len(found.get("messages", [])))))
for _ in range(50):
    if len(found.get("messages", [])) >= minimum:
        break
    time.sleep(0.2)
    found = search()
else:
    sys.exit("no mail to " + to)
message = json.load(urllib.request.urlopen(f"{base}/api/v1/message/{found['messages'][0]['ID']}"))
# The MIME text part has CRLF line ends; the Worker writes LF.
text = message["Text"].replace("\r\n", "\n")
if kind == "from":
    print(f'{message["From"]["Name"]} <{message["From"]["Address"]}>')
elif kind == "subject":
    print(message["Subject"])
elif kind == "reply-to":
    print(",".join(r["Address"] for r in message.get("ReplyTo") or []))
elif kind == "text":
    print(text, end="")
elif kind == "html":
    print(message["HTML"], end="")
elif kind == "code":
    match = re.search(r"^(\d{6})$", text, re.M)
    print(match.group(1) if match else "")
elif kind == "link":
    match = re.search(r"(https://\S+/sign-in/link\?id=\S+&token=[0-9a-f]{64})", text)
    print(match.group(1) if match else "")
