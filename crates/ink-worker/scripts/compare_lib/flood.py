"""The 429 phase of scripts/compare.py: requests with the key, without a
pause, on ONE kept connection for each site, until the first 429.

Why one connection: the rate limits of Cloudflare are approximate. Each
running copy of the Worker counts for itself and shares its count in the
background, so requests on new connections (which can reach other copies)
can pass the limit (docs/rust-migration/reviews/06-comparison.md). A flood
on one connection is what the limit stops.

The bodies of the first 429 of the two sites are compared; the number of
requests before it and Retry-After are an accepted difference (A3). A site
without a 429 is a real difference, named in words. The key goes only
into the Authorization header; no text here holds it. Standard library
only.
"""

import concurrent.futures
import http.client
import urllib.parse

from . import rules

MAX = 60
PATH = "/api/domains"


def _connection(origin):
    parts = urllib.parse.urlsplit(origin)
    kind = http.client.HTTPSConnection if parts.scheme == "https" else http.client.HTTPConnection
    return kind(parts.netloc, timeout=30)


def first_429(origin, headers, limit=MAX):
    """Up to ``limit`` requests on one kept connection: the number of the
    first 429 (None without one), its body, its Retry-After, and the number
    of connections that were opened (1 unless the site closed one)."""
    connection, opened = _connection(origin), 0
    try:
        for n in range(1, limit + 1):
            if connection.sock is None:
                opened += 1
            try:
                connection.request("GET", PATH, headers=headers)
                answer = connection.getresponse()
                body = answer.read().decode("utf-8", "replace")
            except (OSError, http.client.HTTPException) as error:
                return {"count": None, "status": 0, "body": f"no answer: {type(error).__name__}",
                        "retry": "", "connections": opened}
            if answer.status == 429:
                return {"count": n, "status": 429, "body": body,
                        "retry": answer.headers.get("retry-after", ""), "connections": opened}
        return {"count": None, "status": answer.status, "body": body, "retry": "",
                "connections": opened}
    finally:
        connection.close()


def missing(name, result, limit=MAX):
    """The words for a site that gave no 429."""
    if result["status"] == 0:
        return f"the {name} site stopped answering in the 429 phase ({result['body']})"
    return f"the {name} site gave no 429 in {limit} requests on one connection"


def run(old, new, headers_of, limit=MAX):
    """The 429 phase for two sites; ``headers_of(site)`` gives the headers
    of a request with the site's key."""
    with concurrent.futures.ThreadPoolExecutor(2) as pool:
        a, b = pool.map(lambda site: first_429(site.origin, headers_of(site), limit), (old, new))
    gaps = [missing(name, r, limit) for name, r in (("old", a), ("new", b)) if r["count"] is None]
    if gaps:
        verdict = "real difference: " + "; ".join(gaps)
    elif a["body"] == b["body"]:
        verdict = "equal"
    else:
        verdict = "real difference: the bodies differ (" + rules.first_difference(a["body"], b["body"]) + ")"
    return {"old_count": a["count"], "new_count": b["count"], "old_retry": a["retry"],
            "new_retry": b["retry"], "old_connections": a["connections"],
            "new_connections": b["connections"], "limit": limit, "verdict": verdict}
