"""Records answers of the live site for the Worker tests.

The live site serves /api/internal/terms and /api/internal/domains without
a key. This script asks it once for each case below, slowly (one request
every 2 seconds, at most 60), and writes the status and the exact body text
to crates/ink-worker/tests/recorded/production.json.

Usage: python3 -I scripts/recorded/record.py   (from the repository root)
"""

import json
import sys
import time
import urllib.error
import urllib.request

SITE = "https://inkoranyamuga.mobayilo.com"
OUT = "crates/ink-worker/tests/recorded/production.json"

# Query strings of /api/internal/terms, already percent-encoded.
TERMS = [
    "",
    "q=computer",
    "q=ordinateur",
    "q=ikoranabuhanga&page=3",
    "q=netwrok&limit=5",
    "q=a",
    "q=mudasobwa&limit=100",
    "q=carnet+d%27adresses",
    "q=carnet%20d%E2%80%99adresses",
    "q=%C3%A9cran",
    "q=%20%20",
    "q=!!!",
    "q=zzzzqqq",
    "q=Computer&domain=Ikoranabuhanga+rya+mudasobwa&limit=50",
    "domain=Ubwenge+buhangano",
    "domain=Ibikoresho+by%E2%80%99itangazamakuru&page=2&limit=5",
    "domain=unknown+domain",
    "domain=%20",
    "letter=I",
    "letter=b&page=2&limit=7",
    "letter=%20m%20",
    "letter=ab",
    "letter=I&domain=Isakazamakuru",
    "letter=i&q=network",
    "page=68",
    "page=14&limit=100",
    "page=0&limit=0",
    "page=-2&limit=500",
    "page=2.9&limit=3abc",
    "page=%2B2&limit=%2010",
    "q=network&page=2&limit=1",
    "q=data&q=network",
]

# Kept apart: today these give error 500; the Worker gives the default.
CHANGED = [
    "page=abc",
    "limit=",
]


def get(path):
    request = urllib.request.Request(SITE + path, headers={"User-Agent": "recorder"})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            return response.status, response.read().decode("utf-8")
    except urllib.error.HTTPError as error:
        return error.code, error.read().decode("utf-8")


def main():
    paths = ["/api/internal/domains"]
    paths += ["/api/internal/terms" + ("?" + q if q else "") for q in TERMS + CHANGED]
    if len(paths) > 60:
        sys.exit(f"{len(paths)} requests; the budget is 60")
    cases = []
    for i, path in enumerate(paths):
        if i:
            time.sleep(2)
        status, body = get(path)
        changed = path.split("?", 1)[-1] in CHANGED
        cases.append({"path": path, "status": status, "body": body, "changed": changed})
        print(status, path, file=sys.stderr)
    with open(OUT, "w", encoding="utf-8") as out:
        json.dump(
            {"site": SITE, "recorded": time.strftime("%Y-%m-%d"), "cases": cases},
            out,
            ensure_ascii=False,
            indent=1,
        )
        out.write("\n")


main()
