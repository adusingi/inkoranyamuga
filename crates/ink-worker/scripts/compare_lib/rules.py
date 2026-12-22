"""The verdict of one pair of answers: equal, an accepted difference, or a
real difference with the first place where the answers differ.

Accepted differences (each one is written down elsewhere):

- ``A1`` Order inside one group of rows with an equal headword and score:
  PostgreSQL gives them in no fixed order, the Worker by entry id
  (docs/rust-migration/log.md, ticket 01; crates/ink-worker/README.md).
- ``A2`` ``page`` or ``limit`` that is not a number gives the default;
  the old site answers 500 ``{"error":"Search failed"}`` (map decision N3;
  README "One change to today").
- ``A3`` The 429 of the legacy routes has a ``Retry-After`` header now, and
  it comes after a different number of requests (a fixed minute per
  Cloudflare location, not a sliding window in one server; README
  "Legacy routes"; map decision N1).
"""

import json
import urllib.parse

from compare_lib.plan import nan_number

RULES = {
    "A1": "order inside a group of equal headword and score",
    "A2": "page or limit that is not a number gives the default; the old site answers 500",
    "A3": "429: Retry-After header, and a different request count before it",
}


def _compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"))


def canonical(text):
    """The body with each run of rows of equal headword and score sorted,
    or None when it is not a list answer in compact form."""
    try:
        doc = json.loads(text)
        rows = doc["data"]
    except (ValueError, KeyError, TypeError):
        return None
    if not isinstance(rows, list):
        return None
    raw = [_compact(r) for r in rows]
    prefix = '{"data":[' + ",".join(raw) + "]"
    if not text.startswith(prefix):
        return None
    out, start = [], 0

    def key(row):
        return (row.get("headword_kin"), repr(row.get("score"))) if isinstance(row, dict) else None

    for i in range(1, len(rows) + 1):
        if i == len(rows) or key(rows[i]) != key(rows[start]):
            out += sorted(raw[start:i])
            start = i
    return '{"data":[' + ",".join(out) + "]" + text[len(prefix):]


def _short(value):
    text = value if isinstance(value, str) else _compact(value)
    return text if len(text) <= 80 else text[:77] + "..."


def first_difference(a, b):
    """Where two bodies differ first, as a JSON path or a text offset."""
    try:
        left, right = json.loads(a), json.loads(b)
    except ValueError:
        left = right = None
    if left is not None or right is not None:
        found = _walk(left, right, "$")
        if found:
            return found
        if a != b:
            return "same JSON, different text (field order, spaces or number format)"
        return "no difference"
    for i, (x, y) in enumerate(zip(a, b)):
        if x != y:
            return f"text differs at character {i}: {_short(a[i:i + 40])!r} / {_short(b[i:i + 40])!r}"
    return f"text length {len(a)} / {len(b)}"


def _walk(left, right, path):
    if type(left) is not type(right):
        return f"{path}: {_short(left)} / {_short(right)}"
    if isinstance(left, dict):
        if list(left) != list(right):
            return f"{path}: fields {list(left)} / {list(right)}"
        for name in left:
            found = _walk(left[name], right[name], f"{path}.{name}")
            if found:
                return found
        return None
    if isinstance(left, list):
        for i, (x, y) in enumerate(zip(left, right)):
            found = _walk(x, y, f"{path}[{i}]")
            if found:
                return found
        if len(left) != len(right):
            return f"{path}: {len(left)} / {len(right)} items"
        return None
    return None if left == right else f"{path}: {_short(left)} / {_short(right)}"


def _media(content_type):
    return (content_type or "").split(";")[0].strip().lower()


def verdict(item, old, new):
    """``(kind, rule, detail)``: kind is ``equal``, ``accepted`` or
    ``different``; rule names an accepted difference; detail says where."""
    same_type = _media(old["type"]) == _media(new["type"])
    if old["status"] == new["status"] and same_type and old["body"] == new["body"]:
        return "equal", "", ""
    if old["status"] == new["status"] and same_type:
        a, b = canonical(old["body"]), canonical(new["body"])
        if a is not None and a == b:
            return "accepted", "A1", ""
    query = urllib.parse.urlsplit(item["path"]).query
    if (nan_number(query) and old["status"] == 500
            and old["body"] == '{"error":"Search failed"}' and new["status"] == 200):
        return "accepted", "A2", ""
    if old["status"] != new["status"]:
        detail = f"status {old['status']} / {new['status']}"
    elif not same_type:
        detail = f"content type {_media(old['type'])} / {_media(new['type'])}"
    else:
        detail = first_difference(old["body"], new["body"])
    return "different", "", detail
