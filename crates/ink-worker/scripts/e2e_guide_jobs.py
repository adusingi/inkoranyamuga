"""The checks of the job pages and of /setup.md for scripts/e2e_guide.py
(ticket 20), against a local Worker.

- A job page: each call of its real answer (`data-tool`, `data-args`) is
  made again with MCP `tools/call`, with the test key (the same answer,
  and the limit of a key: the calls of all the pages need more than 30 a
  minute); every term and entry ID of its rows,
  and its quoted definition, must be in these answers.
- /setup.md: text/markdown with the cache rule of llms.txt, for GET and
  HEAD; every address is of the origin; each `curl` command in it runs in
  bash and gives what the text says (200 for the ping, the proof of
  "password", the text itself). llms.txt names /setup.md.
"""

import json
import re
import subprocess
import urllib.request
from html.parser import HTMLParser

MCP_HEADERS = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}


class Answer(HTMLParser):
    """The calls, the rows and the quote of the real answer of a job."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.calls, self.rows, self.quote, self.in_quote = [], [], "", False

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if "data-tool" in a:
            self.calls.append((a["data-tool"], json.loads(a["data-args"])))
        if "data-id" in a and "data-kin" in a:
            self.rows.append((a["data-id"], a["data-kin"]))
        self.in_quote = self.in_quote or "data-quote" in a

    def handle_endtag(self, tag):
        if tag == "blockquote":
            self.in_quote = False

    def handle_data(self, data):
        if self.in_quote:
            self.quote += data


def call(origin, key, tool, args):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                       "params": {"name": tool, "arguments": args}}).encode()
    headers = dict(MCP_HEADERS, Authorization=f"Bearer {key}")
    req = urllib.request.Request(origin + "/mcp", data=body, headers=headers, method="POST")
    with urllib.request.urlopen(req) as res:
        return json.loads(res.read().decode())["result"]["structuredContent"]


def job(origin, key, path, html, check):
    """Checks the real answer of the job page `path`."""
    parser = Answer()
    parser.feed(html)
    if not parser.calls:
        return
    check(f"{path}: the answer has rows", bool(parser.rows))
    answers = json.dumps([call(origin, key, t, a) for t, a in parser.calls], ensure_ascii=False)
    for entry_id, kin in parser.rows:
        check(f"{path}: {entry_id} is in the answer of the tools",
              f'"entry_id": "{entry_id}"' in answers and json.dumps(kin, ensure_ascii=False) in answers, kin)
    if parser.quote:
        check(f"{path}: the quote is the definition of the answer",
              json.dumps(parser.quote.strip(), ensure_ascii=False)[1:-1] in answers, parser.quote[:80])


def fetch(origin, path, method="GET"):
    req = urllib.request.Request(origin + path, method=method)
    with urllib.request.urlopen(req) as res:
        return res.status, dict(res.headers), res.read().decode()


def setup_md(origin, check):
    status, headers, text = fetch(origin, "/setup.md")
    check("/setup.md", status == 200 and headers.get("Content-Type") == "text/markdown; charset=utf-8",
          str((status, headers.get("Content-Type"))))
    check("/setup.md: the cache of llms.txt", headers.get("Cache-Control") == "public, max-age=3600",
          str(headers.get("Cache-Control")))
    status, _, body = fetch(origin, "/setup.md", "HEAD")
    check("/setup.md: HEAD", status == 200 and body == "", str(status))
    others = [u for u in re.findall(r"https?://[^\s`'\")]+", text) if not u.startswith(origin)]
    check("/setup.md: every address is of the origin", not others, str(others))
    commands = [c for c in re.findall(r"`(curl [^`]+)`", text)]
    check("/setup.md: three curl commands", len(commands) == 3, str(commands))
    for command in commands:
        out = subprocess.run(["bash", "-c", command], capture_output=True, text=True, timeout=60).stdout
        if "/setup.md" in command:
            check("/setup.md: the command gets the text", out == text, out[:200])
        elif "ping" in command:
            check("/setup.md: the ping prints 200", out.strip() == "200", out)
        else:
            shown = re.findall(r'`("(?:headword_kin|entry_id)":"[^"]+")`', text)
            check("/setup.md: the proof", len(shown) == 2 and all(s in out for s in shown), out[:300])
    _, _, llms = fetch(origin, "/llms.txt")
    check("llms.txt names /setup.md", "follows /setup.md." in llms)
