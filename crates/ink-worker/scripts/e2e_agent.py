"""Checks of scripts/e2e-agent.sh against `wrangler dev`.

    python3 -I scripts/e2e_agent.py keys KEYS.json KEYS.sql
    python3 -I scripts/e2e_agent.py run ORIGIN KEYS.json
    python3 -I scripts/e2e_agent.py no-origin ORIGIN KEYS.json

Each check sends its own CF-Connecting-IP (wrangler dev passes it on), so
that the client counters of two checks never meet. No key, address or
query is printed.
"""

import base64
import hashlib
import json
import secrets
import sys
import time
import urllib.error
import urllib.request

APP = "inkoranyamuga"
REQUIRED = '{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}'
INVALID = '{"error":"Unauthorized","message":"Invalid or revoked API key."}'
LIMITED = '{"error":"Too Many Requests","message":"Rate limit exceeded: 30 requests/minute.","retry_after":60}'
PASSED = 0


def new_key():
    return "ink_live_" + base64.urlsafe_b64encode(secrets.token_bytes(24)).decode()


def keys(out_json, out_sql):
    """Active keys of the app, one revoked, one of another app."""
    rows = {f"active{i}": (APP, False) for i in range(1, 10)}
    rows["revoked"] = (APP, True)
    rows["foreign"] = ("another-app", False)
    rows["guide"] = (APP, False)  # scripts/e2e_guide.py
    texts, sql = {}, []
    for name, (app, revoked) in rows.items():
        key = new_key()
        texts[name] = key
        digest = hashlib.sha256(key.encode()).hexdigest()
        sql.append(
            "INSERT INTO api_tokens (app, principal, digest, hint, name, created_at, revoked_at) "
            f"VALUES ('{app}', 'person@example.com', X'{digest}', '{key[:13]}', '{name}', 1, "
            f"{'2' if revoked else 'NULL'});"
        )
    texts["unknown"] = new_key()
    json.dump(texts, open(out_json, "w"))
    open(out_sql, "w").write("\n".join(sql) + "\n")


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


def fresh_window():
    """Wait until a counting window of 60 s has at least 20 s left."""
    second = time.time() % 60
    if second > 40:
        time.sleep(60.5 - second)


def bearer(key):
    return {"Authorization": f"Bearer {key}"}


def limit_of(origin, ip, headers):
    status, body, _ = send(origin, "/api/v1/terms?q=computer&limit=500", ip, headers)
    data = json.loads(body)["data"] if status == 200 else {}
    return status, data.get("limit"), data.get("max_limit"), len(data.get("results", []))


def repeat(origin, path, ip, headers, times, want=200):
    statuses = {send(origin, path, ip, headers)[0] for _ in range(times)}
    return statuses == {want}


def surface_limits(origin, k):
    fresh_window()
    ip = "198.51.100.1"
    check("anonymous: limit 500 is reduced to 20", (200, 20, 20, 20), limit_of(origin, ip, {}))
    check("anonymous: 29 more requests pass", True, repeat(origin, "/api/v1/domains", ip, {}, 29))
    status, _, headers = send(origin, "/api/v1/domains", ip)
    check("anonymous: request 31 is refused", (429, "60"), (status, headers["Retry-After"]))
    check("anonymous: MCP counts at the same level", 429, send(origin, "/mcp", ip, method="POST", body=b"{}")[0])
    check("anonymous: another client passes", 200, send(origin, "/api/v1/domains", "198.51.100.2")[0])

    fresh_window()
    ip, auth = "198.51.100.3", bearer(k["active1"])
    check("key: limit 500 is reduced to 100", (200, 100, 100, 100), limit_of(origin, ip, auth))
    check("key: 119 more requests pass", True, repeat(origin, "/api/v1/domains", ip, auth, 119))
    status, _, headers = send(origin, "/api/v1/domains", ip, auth)
    check("key: request 121 is refused", (429, "60"), (status, headers["Retry-After"]))
    check("key: the key level counts the key, not the client", 429, send(origin, "/api/v1/domains", "198.51.100.4", auth)[0])

    fresh_window()
    ip = "198.51.100.5"
    for name in ["active2", "active3", "active4"]:
        check(f"outer: 100 requests with {name} pass", True, repeat(origin, "/api/v1/domains", ip, bearer(k[name]), 100))
    status, _, headers = send(origin, "/api/v1/domains", ip, bearer(k["active5"]))
    check("outer: request 301 of the client is refused before the key", (429, "60"), (status, headers["Retry-After"]))


def surface_keys(origin, k):
    ip = "198.51.100.6"
    key = k["active6"]
    for name, headers in [
        ("Bearer", {"Authorization": f"Bearer {key}"}),
        ("bearer", {"Authorization": f"bearer {key}"}),
        ("BeArEr", {"Authorization": f"BeArEr {key}"}),
        ("X-API-Key", {"X-API-Key": key}),
    ]:
        check(f"key from {name}", (200, 100, 100, 100), limit_of(origin, ip, headers))
    for name in ["revoked", "unknown", "foreign"]:
        status, _, headers = send(origin, "/api/v1/domains", ip, bearer(k[name]))
        check(f"{name} key: 401 invalid_token", (401, 'Bearer error="invalid_token"'), (status, headers["WWW-Authenticate"]))
    status, _, _ = send(origin, "/api/v1/domains", ip, bearer("ink_live_short"))
    check("malformed key: 401", 401, status)


def legacy(origin, k):
    fresh_window()
    ip, auth = "198.51.100.7", bearer(k["active7"])
    internal = send(origin, "/api/internal/terms?q=computer", ip)[1]
    status, body, _ = send(origin, "/api/terms?q=computer", ip, auth)
    check("legacy: an active key gets the body of today", (200, internal), (status, body))
    check("legacy: X-API-Key", 200, send(origin, "/api/domains", ip, {"X-API-Key": k["active7"]})[0])
    check("legacy: 28 more requests pass", True, repeat(origin, "/api/terms/rcha-it-000988", ip, auth, 28))
    status, body, headers = send(origin, "/api/domains", ip, auth)
    check("legacy: request 31 of the key: the 429 of today", (429, LIMITED, "60"), (status, body, headers["Retry-After"]))
    for name, headers, want in [
        ("no key", {}, REQUIRED),
        ("lower-case bearer (a rule of today)", {"Authorization": f"bearer {k['active8']}"}, REQUIRED),
        ("revoked key", bearer(k["revoked"]), INVALID),
        ("unknown key", {"X-API-Key": k["unknown"]}, INVALID),
        ("key of another app", bearer(k["foreign"]), INVALID),
    ]:
        status, body, _ = send(origin, "/api/terms", ip, headers)
        check(f"legacy: {name}: 401 of today", (401, want), (status, body))

    fresh_window()
    ip = "198.51.100.8"
    check("legacy outer: 300 requests without a key get 401", True, repeat(origin, "/api/domains", ip, {}, 300, 401))
    status, body, _ = send(origin, "/api/domains", ip, bearer(k["active8"]))
    check("legacy outer: request 301 of the client is a 429", (429, LIMITED), (status, body))


def surface_misc(origin):
    ip = "198.51.100.9"
    _, _, headers = send(origin, "/api/v1/domains", ip)
    check("one content type, JSON", ["application/json"], headers.get_all("Content-Type"))
    status, body, _ = send(origin, "/llms.txt", ip, {"Host": "evil.example"})
    check("llms.txt links to the configured origin", (200, True, False), (status, f"{origin}/mcp" in body, "evil.example" in body))
    status, body, _ = send(origin, "/api/v1/translate?term=ordina", ip)
    data = json.loads(body)["data"]
    check("translate without an exact match: empty, with a note", ([], True), (data["matches"], "search_terms" in data["note"]))
    big = b"{" + b" " * (64 * 1024) + b"}"
    status = send(origin, "/mcp", ip, {"Content-Type": "application/json"}, "POST", big)[0]
    check("a body above 64 KiB is a 413", 413, status)


PASSWORD = "rcha-it-000286"  # "Ijambo banga", English term "Password"
MCP = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-11-25"}


def exact_first(origin, k):
    """Ticket 11: the exact term first on the page, /api/v1 and MCP; the legacy order stays."""
    ip = "198.51.100.11"
    body = send(origin, "/results?q=password", ip)[1]
    first_link = body.split('href="/entry/', 1)[1].split('"', 1)[0]
    check("exact first: the page shows Ijambo banga first", PASSWORD, first_link)
    data = json.loads(send(origin, "/api/v1/terms?q=password", ip)[1])["data"]
    check("exact first: /api/v1/terms gives Ijambo banga first", PASSWORD, data["results"][0]["entry_id"])
    call = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "search_terms", "arguments": {"q": "password"}}}
    result = json.loads(send(origin, "/mcp", ip, MCP, "POST", json.dumps(call).encode())[1])["result"]
    check("exact first: MCP search_terms gives Ijambo banga first", PASSWORD, result["structuredContent"]["results"][0]["entry_id"])
    ids = [row["entry_id"] for row in json.loads(send(origin, "/api/terms?q=password", ip, bearer(k["active9"]))[1])["data"]]
    internal = [row["entry_id"] for row in json.loads(send(origin, "/api/internal/terms?q=password", ip)[1])["data"]]
    check("exact first: the legacy route keeps the similarity order (not first)", (internal, True), (ids, ids.index(PASSWORD) > 0))


def jobs(origin):
    """Ticket 14: the three jobs of an agent through REST and MCP, with the examples of the ticket."""
    ip = "198.51.100.12"
    text = "Enter your password to open the file."

    def mcp(name, arguments):
        call = {"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}
        return json.loads(send(origin, "/mcp", ip, MCP, "POST", json.dumps(call).encode())[1])["result"]["structuredContent"]

    def rest(path, body=None):
        if body is None:
            return json.loads(send(origin, path, ip)[1])["data"]
        headers = {"Content-Type": "application/json"}
        return json.loads(send(origin, path, ip, headers, "POST", json.dumps(body).encode())[1])["data"]

    for via, data in [("REST", rest("/api/v1/find-terms", {"text": text})), ("MCP", mcp("find_terms", {"text": text}))]:
        got = [(t["term"], t["entries"][0]["headword_kin"]) for t in data["terms"]]
        check(f"job 1, {via}: find_terms finds Password and File", [("Password", "Ijambo banga"), ("File", "Ifishiye")], got)
    body = {"source": text, "translation": "Andika ijambo banga kugira ngo ufungure dosiye."}
    for via, data in [("REST", rest("/api/v1/check-translation", body)), ("MCP", mcp("check_translation", body))]:
        got = [(t["term"], t["status"]) for t in data["terms"]]
        check(f"job 1, {via}: check_translation", [("Password", "used"), ("File", "not_found")], got)
    for via, data in [("REST", rest("/api/v1/translate?term=firewall")), ("MCP", mcp("translate_term", {"term": "firewall"}))]:
        m = data["matches"][0]
        got = (m["headword_kin"], len(m["definition_kin"]) > 40, m["source_page"] is not None)
        check(f"job 2, {via}: translate_term gives the headword, the definition and the page", ("Indindampuzanzira", True, True), got)
    for via, data in [("REST", rest("/api/v1/suggest?prefix=pass&limit=3")), ("MCP", mcp("suggest_terms", {"prefix": "pass", "limit": 3}))]:
        got = [s["headword_kin"] for s in data["suggestions"]]
        check(f"job 3, {via}: suggest_terms gives Ijambo banga for pass", True, "Ijambo banga" in got)


AGENT_PATHS = ["/mcp", "/a2a", "/utcp", "/.well-known/agent-card.json", "/llms.txt", "/api/v1/openapi.json", "/api/v1/terms", "/api/v1/find-terms"]


def surface_routing(origin):
    for n, path in enumerate(AGENT_PATHS):
        ip = f"198.51.100.{20 + n}"
        for method in ["GET", "POST", "PUT", "DELETE", "OPTIONS", "PATCH"]:
            status, _, headers = send(origin, path, ip, method=method, body=b"{}" if method in ("POST", "PUT", "PATCH") else None)
            html = "text/html" in (headers.get("Content-Type") or "")
            check(f"{method} {path} reaches the agent surface, not a page", (False, True), (html, status < 500))


def page_limit(origin):
    fresh_window()
    ip = "198.51.100.30"
    check("pages: 300 requests of one client pass", True, repeat(origin, "/about", ip, {}, 300))
    for path in ["/", "/results?q=computer"]:
        status, body, h = send(origin, path, ip)
        got = (status, h["Retry-After"], h["Cache-Control"], h["X-Frame-Options"], "default-src" in (h["Content-Security-Policy"] or ""), h["Content-Type"].startswith("text/html"), "Too many requests" in body)
        check(f"pages: {path} over 300 is the HTML 429 page", (429, "60", "no-store", "DENY", True, True, True), got)
    ip = "198.51.100.31"
    check("pages: 310 static files do not count", True, repeat(origin, "/favicon.ico", ip, {}, 310))
    check("pages: a page after them passes", 200, send(origin, "/about", ip)[0])


def no_origin(origin, k):
    ip = "198.51.100.10"
    check("without PUBLIC_ORIGIN the surface is a 500", 500, send(origin, "/llms.txt", ip)[0])
    check("without PUBLIC_ORIGIN the legacy routes work", 200, send(origin, "/api/domains", ip, bearer(k["active8"]))[0])


def main():
    command = sys.argv[1]
    if command == "keys":
        keys(sys.argv[2], sys.argv[3])
        return
    origin, k = sys.argv[2], json.load(open(sys.argv[3]))
    if command == "run":
        surface_keys(origin, k)
        surface_misc(origin)
        exact_first(origin, k)
        jobs(origin)
        surface_routing(origin)
        surface_limits(origin, k)
        page_limit(origin)
        legacy(origin, k)
    else:
        no_origin(origin, k)
    print(f"All {PASSED} checks passed.")


main()
