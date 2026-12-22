"""The fixed list of requests of scripts/compare.py.

Every request is a dict: ``id`` (stable, for the state file), ``path``,
``auth`` (``key``: the site's key as ``Authorization: Bearer``; ``none``;
``bad``: a made-up key; ``lower``: the real key after ``bearer`` in lower
case), ``kind``, and ``expect`` (``ok``: a key request that must not be
refused; ``401``; ``404``).

The list depends only on ``data/dictionary.json`` and
``tests/recorded/production.json`` (the domain names of production), so
``--plan`` and a run after an interruption give the same list.
"""

import json
import random
import urllib.parse
from pathlib import Path

CRATE = Path(__file__).resolve().parent.parent.parent
DICTIONARY = CRATE.parent.parent / "data" / "dictionary.json"
RECORDED = CRATE / "tests" / "recorded" / "production.json"

ENTRIES = 1356
PAGE = 100
SINGLE_ENTRIES = 60
SEARCHES_FROM_DATA = 260
LETTERS = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"

# Hand-written searches: typing errors, capital letters, accents, quotes,
# French, one letter, empty, very long, and the parameters domain,
# letter, page and limit.
HAND = [
    "q=netwrok", "q=compter", "q=mudasobw", "q=ordinatuer", "q=progam", "q=pasword",
    "q=COMPUTER", "q=Mudasobwa", "q=ORDINATEUR", "q=MuDaSoBwA",
    "q=%C3%A9cran", "q=ecran", "q=r%C3%A9seau", "q=reseau", "q=mud%C3%A2sobwa", "q=%C3%89CRAN",
    "q=carnet+d%27adresses", "q=carnet%20d%E2%80%99adresses", "q=%22computer%22", "q=it%27s",
    "q=%E2%80%98imari", "q=logiciel", "q=mot+de+passe", "q=base+de+donn%C3%A9es",
    "q=a", "q=z", "q=%C3%A9", "q=", "q=%20%20", "q=!!!", "q=%25", "q=_", "q=%5C",
    "q=%27%3B+DROP+TABLE+entries%3B--", "q=" + "a" * 500, "q=" + "computer+" * 60,
    "q=data&q=network", "q=zzzzqqq",
    "q=computer&domain=Ikoranabuhanga+rya+mudasobwa&limit=50", "domain=unknown+domain",
    "domain=%20", "q=network&domain=Isakazamakuru",
    "letter=I", "letter=i", "letter=b&page=2&limit=7", "letter=ab", "letter=%20m%20",
    "letter=1", "letter=%C3%A9", "letter=I&domain=Isakazamakuru", "letter=i&q=network",
    "page=0", "page=-2", "page=999", "page=2.9&limit=3abc", "page=%2B2&limit=%2010",
    "page=68", "page=abc", "page=", "limit=0", "limit=1", "limit=100", "limit=101",
    "limit=500", "limit=", "limit=abc", "q=network&page=2&limit=1", "q=computer&page=abc",
]


def _js_int_is_nan(value):
    """Whether JavaScript ``parseInt(value, 10)`` gives NaN."""
    text = value.lstrip(" \t\n\r\f\v\u00a0\ufeff")
    if text[:1] in "+-":
        text = text[1:]
    return not text[:1].isdigit()


def nan_number(query):
    """Whether ``page`` or ``limit`` of ``query`` is not a number (map N3)."""
    params = urllib.parse.parse_qs(query, keep_blank_values=True)
    return any(name in params and _js_int_is_nan(params[name][0]) for name in ("page", "limit"))


def _domains():
    cases = json.loads(RECORDED.read_text(encoding="utf-8"))["cases"]
    body = next(c["body"] for c in cases if c["path"] == "/api/internal/domains")
    return [d["name"] for d in json.loads(body)["data"]]


def _searches(entries):
    """About 260 searches from the data: headwords, English and French terms."""
    rng = random.Random(6)
    words = set()
    for entry in rng.sample(entries, 110):
        words.add(entry["headword_kin"])
    english = [t for e in entries for t in e.get("english_terms", [])]
    french = [t for e in entries for t in e.get("french_terms", [])]
    words.update(rng.sample(english, 90))
    words.update(rng.sample(french, 70))
    words = sorted(w for w in words if w.strip())[:SEARCHES_FROM_DATA]
    return ["q=" + urllib.parse.quote_plus(w) for w in words]


def build():
    """The requests, in the order in which they are sent."""
    entries = json.loads(DICTIONARY.read_text(encoding="utf-8"))
    out = []

    def add(kind, path, auth="key", expect="ok"):
        out.append({"id": f"{kind} {auth} {path}", "kind": kind, "path": path,
                    "auth": auth, "expect": expect})

    add("domains", "/api/domains")
    for page in range(1, (ENTRIES + PAGE - 1) // PAGE + 1):
        add("entries", f"/api/terms?page={page}&limit={PAGE}")
    step = len(entries) / SINGLE_ENTRIES
    for n in range(SINGLE_ENTRIES):
        entry_id = entries[min(int(n * step), len(entries) - 1)]["entry_id"]
        add("entry", f"/api/terms/{urllib.parse.quote(entry_id)}")
    for query in _searches(entries) + HAND:
        add("search", f"/api/terms?{query}")
    for name in _domains():
        add("domain", f"/api/terms?domain={urllib.parse.quote_plus(name)}&limit={PAGE}")
    for letter in LETTERS:
        add("letter", f"/api/terms?letter={letter}&limit={PAGE}")
    add("404", "/api/terms/rcha-it-999999", expect="404")
    add("404", "/api/terms/no%20such%20entry", expect="404")
    for path in ("/api/terms", "/api/terms?q=computer", "/api/domains", "/api/terms/rcha-it-000988"):
        add("401", path, auth="none", expect="401")
        add("401", path, auth="bad", expect="401")
    add("401", "/api/terms", auth="lower", expect="401")
    return out
