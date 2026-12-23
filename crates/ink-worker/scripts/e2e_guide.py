"""Runs every box of the guide against a local Worker, and compares each
answer with the page (ticket 15). scripts/e2e-agent.sh calls it.

    python3 -I scripts/e2e_guide.py ORIGIN KEYS.json

The pages come from the sitemap of the Worker, so a new page is tested
without a change here. Each box is the exact text of the page:

- sh: run by bash. The box that reads the key gets an active test key on
  its standard input; the boxes after it have the key in INK_API_KEY. A
  box that starts with `claude` runs in one new home folder for the
  page, in order, when Claude Code is installed; else it is skipped.
- js, py: saved as a file and run by node and python3, without a key and
  with one; both give the answer of the page.
- plain: an address; it must start with the origin.
- ask: a sentence for an agent; it must name the dictionary.
- html: a web page, saved as `<box id>.html`; it must call the origin.
  tests/browser/guide-suggest.test.mjs runs it in a browser.
- server: a Node.js server, saved next to the web page, which gets the
  change of the address line that the page asks for. It runs with the
  key on a free port; its `/suggest` must give the answer of the box
  `call` of the page, `/` the changed web page, and it must refuse a
  connection on an address of this computer that is not loopback.

Answers: `json` is compared without the spaces between tokens, and each
`…` line of the page may stand for any part of the real answer; `text` is
compared as it is; `line` must be one line of the output. No key is
printed.
"""

import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time
import urllib.request
from html.parser import HTMLParser

KEY_VAR = "INK_API_KEY"
PASSED = 0
SKIPPED = []


class Boxes(HTMLParser):
    """The boxes (`data-run`) and the answers (`data-answer`) of a page."""

    def __init__(self):
        super().__init__(convert_charrefs=True)
        self.boxes, self.answers = [], {}
        self.box = self.answer = None
        self.depth = 0

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if self.box is not None or self.answer is not None:
            self.depth += 1
            if self.answer is not None and "answer-line" in (a.get("class") or "").split():
                self.answer["lines"].append("")
            return
        if "data-run" in a:
            self.box = {"id": a["data-box"], "run": a["data-run"], "text": ""}
            self.depth = 1
        elif "data-answer" in a:
            self.answer = {"for": a["data-for"], "kind": a["data-answer"], "lines": []}
            self.depth = 1

    def handle_endtag(self, tag):
        if self.box is None and self.answer is None:
            return
        self.depth -= 1
        if self.depth > 0:
            return
        if self.box is not None:
            self.boxes.append(self.box)
            self.box = None
        else:
            self.answers[self.answer["for"]] = self.answer
            self.answer = None

    def handle_data(self, data):
        if self.box is not None:
            self.box["text"] += data
        elif self.answer is not None and self.answer["lines"]:
            self.answer["lines"][-1] += data


def check(name, ok, detail=""):
    global PASSED
    if not ok:
        sys.exit(f"FAIL {name}: {detail[:600]}")
    PASSED += 1
    print(f"ok   {name}")


def squeeze(text):
    """JSON text without the white space outside strings."""
    out, in_string, escaped = [], False, False
    for c in text:
        if in_string:
            out.append(c)
            if escaped:
                escaped = False
            elif c == "\\":
                escaped = True
            elif c == '"':
                in_string = False
        elif c == '"':
            in_string = True
            out.append(c)
        elif not c.isspace():
            out.append(c)
    return "".join(out)


def json_shown_in(lines, real):
    """The rule of src/pages/guide/cut.rs (`shown_in`)."""
    full = squeeze(real)
    parts, part = [], []
    for line in lines:
        if line.strip() == "…":
            parts.append(squeeze("\n".join(part)))
            part = []
        else:
            part.append(line)
    parts.append(squeeze("\n".join(part)))
    if len(parts) == 1:
        return parts[0] == full
    if not (full.startswith(parts[0]) and full.endswith(parts[-1])):
        return False
    at = len(parts[0])
    for p in parts[1:-1]:
        found = full.find(p, at)
        if found < 0:
            return False
        at = found + len(p)
    return at <= len(full) - len(parts[-1])


def same(answer, out):
    lines = answer["lines"]
    if answer["kind"] == "json":
        return json_shown_in(lines, out)
    if answer["kind"] == "line":
        return lines[0] in out.splitlines()
    return "\n".join(lines) == out.rstrip("\n")


def run(args, env, cwd, stdin=""):
    done = subprocess.run(args, env=env, cwd=cwd, input=stdin, capture_output=True, text=True, timeout=120)
    if done.returncode != 0:
        sys.exit(f"FAIL {args[0]} ended with {done.returncode}: {done.stderr[-400:]}")
    return done.stdout


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def fetch(url, tries=50):
    for _ in range(tries):
        try:
            with urllib.request.urlopen(url) as res:
                return res.read().decode()
        except OSError:
            time.sleep(0.2)
    sys.exit(f"FAIL no answer from {url}")


def answers_elsewhere(port):
    """An address of this computer, not loopback, where `port` answers."""
    try:
        with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as s:
            s.connect(("192.0.2.1", 9))  # a UDP connect sends no packet
            address = s.getsockname()[0]
        if not address.startswith("127."):
            socket.create_connection((address, port), timeout=2).close()
            return address
    except OSError:
        pass
    return None


API_ADDRESS = 'const address = origin + "/api/v1/suggest";'
OWN_ADDRESS = 'const address = "/suggest";'


def serve(name, text, html, answer, env, work):
    """Runs the server of the page with the changed web page."""
    check(name + ": the page has one address line", html.count(API_ADDRESS) == 1)
    with open(os.path.join(work, "suggest.html"), "w") as f:
        f.write(html.replace(API_ADDRESS, OWN_ADDRESS))
    with open(os.path.join(work, "server.mjs"), "w") as f:
        f.write(text)
    port = free_port()
    proc = subprocess.Popen(["node", "server.mjs"], env=dict(env, PORT=str(port)), cwd=work,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    try:
        base = f"http://127.0.0.1:{port}"
        out = fetch(base + "/suggest?prefix=pass&limit=3")
        check(name + ": /suggest", answer is not None and same(answer, out), out)
        check(name + ": / sends the page", OWN_ADDRESS in fetch(base + "/"))
        # It adds the key, so it must answer only this computer.
        elsewhere = answers_elsewhere(port)
        check(name + ": answers only this computer", elsewhere is None, str(elsewhere))
    finally:
        proc.terminate()
        proc.wait(timeout=10)


def page(origin, path, key, state):
    parser = Boxes()
    with urllib.request.urlopen(origin + path) as res:
        parser.feed(res.read().decode())
    check(f"{path}: has boxes", bool(parser.boxes))
    ids = [b["id"] for b in parser.boxes]
    check(f"{path}: every answer has its box", set(parser.answers) <= set(ids), str(parser.answers.keys()))
    base = {k: v for k, v in os.environ.items() if k != KEY_VAR}
    work = tempfile.mkdtemp(prefix="guide-")
    try:
        for box in parser.boxes:
            name, text, answer = f"{path} {box['id']} ({box['run']})", box["text"], parser.answers.get(box["id"])
            env = dict(base, **({KEY_VAR: key} if state["key"] else {}))
            if box["run"] == "ask":
                check(name, "Inkoranyamuga" in text, text)
                continue
            if box["run"] == "plain":
                check(name, text.startswith(origin), text)
                continue
            if box["run"] == "html":
                check(name, f'const origin = "{origin}";' in text, text)
                state["html"] = text
                continue
            if box["run"] == "server":
                if not state["key"]:
                    sys.exit(f"FAIL {name}: no key yet")
                serve(name, text, state.get("html", ""), parser.answers.get("call"), env, work)
                continue
            if box["run"] == "sh" and f"read -rs {KEY_VAR}" in text:
                out = run(["bash", "-c", f'{text}; printf %s "${KEY_VAR}"'], base, work, key + "\n")
                check(name + ": the key is in the variable", out == key, "the variable differs")
                state["key"] = True
                continue
            if box["run"] == "sh" and text.startswith("claude "):
                if shutil.which("claude") is None:
                    SKIPPED.append(name)
                    print(f"skip {name}: Claude Code is not installed")
                    continue
                # The Claude Code boxes of a page run in one new home folder,
                # in order, as a reader runs them; after each `add`, the list
                # must say connected.
                home = state.setdefault("claude", tempfile.mkdtemp(prefix="claude-", dir=work))
                out = run(["bash", "-c", text], dict(env, HOME=home), home)
                if text.startswith("claude mcp add"):
                    out = run(["bash", "-c", "claude mcp list"], dict(env, HOME=home), home)
                    check(name + ": the server is connected", f"{origin}/mcp (HTTP) - ✔ Connected" in out, out)
                elif answer is not None:
                    check(name, same(answer, out), out)
                else:
                    check(name, True)
                continue
            if box["run"] == "sh":
                out = run(["bash", "-c", text], env, work)
                check(name, answer is not None and same(answer, out), out)
                continue
            suffix, program = {"js": (".mjs", ["node"]), "py": (".py", ["python3", "-I"])}[box["run"]]
            file = os.path.join(work, box["id"] + suffix)
            with open(file, "w") as f:
                f.write(text)
            for label, with_key in [("without a key", {}), ("with a key", {KEY_VAR: key})]:
                out = run(program + [file], dict(base, **with_key), work)
                check(f"{name} {label}", answer is not None and same(answer, out), out)
    finally:
        state.pop("claude", None)
        shutil.rmtree(work, ignore_errors=True)


def main():
    origin, keys = sys.argv[1], json.load(open(sys.argv[2]))
    with urllib.request.urlopen(origin + "/sitemap.xml") as res:
        sitemap = res.read().decode()
    paths = [loc.split("</loc>")[0][len(origin):] for loc in sitemap.split("<loc>")[1:]]
    paths = [p for p in paths if p == "/guide" or p.startswith("/guide/")]
    check("the sitemap lists the guide", len(paths) >= 5, str(paths))
    state = {"key": False}
    for path in paths:
        page(origin, path, keys["guide"], state)
    note = f", {len(SKIPPED)} skipped" if SKIPPED else ""
    print(f"Guide: all {PASSED} checks passed{note}.")


main()
