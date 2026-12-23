"""A2A at /a2a against `wrangler dev` (ticket 16), after scripts/e2e_agent.py.

    python3 -I scripts/e2e_a2a.py ORIGIN KEYS.json

Each of the seven tools, the request of the page for agents, a text
message, an unknown skill, a wrong version, GetTask, a body that is too
large, keys that are not valid, a foreign browser origin and a caller over
the limit. Each check has its own CF-Connecting-IP (198.51.100.40-49). No
key, address or query is printed.
"""

import html
import json
import re
import sys
import time
import urllib.error
import urllib.request

PASSED = 0
A2A = {"Content-Type": "application/json", "A2A-Version": "1.0"}
MCP = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-11-25"}
TEXT = "Enter your password to open the file."
CHECK = {"source": TEXT, "translation": "Andika ijambo banga kugira ngo ufungure dosiye."}
# skill, input, REST path, REST body
TOOLS = [
    ("search_terms", {"q": "ordinateur"}, "/api/v1/terms?q=ordinateur", None),
    ("get_term", {"id": "rcha-it-000988"}, "/api/v1/terms/rcha-it-000988", None),
    ("list_domains", {}, "/api/v1/domains", None),
    ("translate_term", {"term": "computer"}, "/api/v1/translate?term=computer", None),
    ("find_terms", {"text": TEXT}, "/api/v1/find-terms", {"text": TEXT}),
    ("check_translation", CHECK, "/api/v1/check-translation", CHECK),
    ("suggest_terms", {"prefix": "pass"}, "/api/v1/suggest?prefix=pass", None),
]


def send(origin, path, ip, headers=None, method="GET", body=None):
    req = urllib.request.Request(origin + path, data=body, method=method)
    req.add_header("CF-Connecting-IP", ip)
    for name, value in (headers or {}).items():
        req.add_header(name, value)
    try:
        with urllib.request.urlopen(req) as r:
            return r.status, r.read().decode(errors="replace"), r.headers
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode(errors="replace"), e.headers


def check(name, want, got):
    global PASSED
    if want != got:
        sys.exit(f"FAIL {name}: expected {want!r}, got {str(got)[:300]!r}")
    PASSED += 1
    print(f"ok   {name}")


def message(parts):
    return {"jsonrpc": "2.0", "id": 1, "method": "SendMessage",
            "params": {"message": {"messageId": "e2e-1", "role": "ROLE_USER", "parts": parts}}}


def call(skill, data):
    return message([{"data": {"skill": skill, "input": data}}])


def a2a(origin, ip, body, headers=None):
    raw = body if isinstance(body, bytes) else json.dumps(body).encode()
    status, text, h = send(origin, "/a2a", ip, {**A2A, **(headers or {})}, "POST", raw)
    try:
        return status, json.loads(text), h
    except ValueError:
        return status, text, h


def artifact(answer):
    task = answer["result"]["task"]
    return task["status"]["state"], task["artifacts"][0]["parts"][0]["data"]


def tools(origin):
    for n, (skill, data, path, body) in enumerate(TOOLS):
        ip = f"198.51.100.{40 + n % 3}"
        status, answer, _ = a2a(origin, ip, call(skill, data))
        state, out = artifact(answer)
        if body is None:
            rest = json.loads(send(origin, path, ip)[1])["data"]
        else:
            rest = json.loads(send(origin, path, ip, {"Content-Type": "application/json"}, "POST", json.dumps(body).encode())[1])["data"]
        rpc = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": skill, "arguments": data}}
        mcp = json.loads(send(origin, "/mcp", ip, MCP, "POST", json.dumps(rpc).encode())[1])["result"]["structuredContent"]
        check(f"A2A {skill}: a finished task with the JSON of REST and MCP", (200, "TASK_STATE_COMPLETED", True, True), (status, state, out == rest, out == mcp))


def page_example(origin):
    ip = "198.51.100.43"
    page = html.unescape(send(origin, "/api-docs/reference/agents", ip)[1])
    body = re.search(r"--data '(\{.*?\})'", page).group(1)
    status, answer, _ = a2a(origin, ip, body.encode())
    state, out = artifact(answer)
    check("the request of the page gets Mudasobwa", (200, "TASK_STATE_COMPLETED", "Mudasobwa"), (status, state, out["matches"][0]["headword_kin"]))
    check("the page shows that answer", True, '"headword_kin": "Mudasobwa"' in page and f"{origin}/a2a" in page)
    card = json.loads(send(origin, "/.well-known/agent-card.json", ip)[1])
    check("the card lists /a2a at the origin", [f"{origin}/a2a"], [i["url"] for i in card["supportedInterfaces"]])


def errors(origin, k):
    ip = "198.51.100.44"
    _, answer, _ = a2a(origin, ip, message([{"text": "What can you do?"}]))
    text = answer["result"]["message"]["parts"][0]["text"]
    check("a text message gets the seven skills", True, all(skill in text for skill, *_ in TOOLS))
    _, answer, _ = a2a(origin, ip, call("delete_terms", {}))
    check("an unknown skill is -32602 with the names", (-32602, True), (answer["error"]["code"], "translate_term" in answer["error"]["message"]))
    _, answer, _ = a2a(origin, ip, call("search_terms", {"q": 7}))
    check("input that does not fit is -32602", -32602, answer["error"]["code"])
    _, answer, _ = a2a(origin, ip, call("get_term", {"id": "no-such-id"}))
    check("a tool error is a failed task", "TASK_STATE_FAILED", answer["result"]["task"]["status"]["state"])
    _, answer, _ = a2a(origin, ip, call("list_domains", {}), {"A2A-Version": "0.3"})
    check("a wrong version is -32009", -32009, answer["error"]["code"])
    _, answer, _ = a2a(origin, ip, {"jsonrpc": "2.0", "id": 2, "method": "GetTask", "params": {"id": "t-1"}})
    check("GetTask finds no task: nothing is stored", -32001, answer["error"]["code"])
    status, _, _ = a2a(origin, ip, b"{" + b" " * (64 * 1024) + b"}")
    check("a body above 64 KiB is a 413", 413, status)
    status, _, _ = a2a(origin, ip, call("list_domains", {}), {"Origin": "https://evil.example"})
    check("a foreign browser origin is a 403", 403, status)
    for name in ["revoked", "unknown", "foreign"]:
        status, _, h = a2a(origin, ip, call("list_domains", {}), {"Authorization": f"Bearer {k[name]}"})
        check(f"{name} key: 401 invalid_token", (401, 'Bearer error="invalid_token"'), (status, h["WWW-Authenticate"]))
    _, answer, _ = a2a(origin, ip, call("search_terms", {"q": "computer", "limit": 100}), {"X-API-Key": k["active9"]})
    check("an active key gets 100 results", 100, artifact(answer)[1]["limit"])


def limit(origin):
    second = time.time() % 60
    if second > 40:
        time.sleep(60.5 - second)
    ip = "198.51.100.45"
    statuses = {a2a(origin, ip, call("list_domains", {}))[0] for _ in range(30)}
    check("30 A2A calls of one client pass", {200}, statuses)
    status, _, h = a2a(origin, ip, call("list_domains", {}))
    check("call 31 is a 429 with Retry-After", (429, "60"), (status, h["Retry-After"]))
    check("REST counts at the same level", 429, send(origin, "/api/v1/domains", ip)[0])


def main():
    origin, k = sys.argv[1], json.load(open(sys.argv[2]))
    tools(origin)
    page_example(origin)
    errors(origin, k)
    limit(origin)
    print(f"All {PASSED} A2A checks passed.")


main()
