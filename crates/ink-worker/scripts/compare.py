#!/usr/bin/env python3
"""Compare the legacy routes (/api/terms, /api/terms/{id}, /api/domains) of
two sites, slowly, and write an OKF Markdown report.

Usage (from crates/ink-worker):

    python3 -I scripts/compare.py --plan OLD_ORIGIN NEW_ORIGIN
    COMPARE_OLD_KEY=… COMPARE_NEW_KEY=… python3 -I scripts/compare.py OLD_ORIGIN NEW_ORIGIN
    … scripts/compare.py --with-429 OLD_ORIGIN NEW_ORIGIN    (adds the 429 phase at the end)

The keys come only from the environment variables COMPARE_OLD_KEY and
COMPARE_NEW_KEY; they go only into the Authorization header and are never
printed, logged or written. Both sites get each request at the same time,
one request every 2.5 seconds (at most 24 a minute for each site), with a
fixed User-Agent. The run stops at the first 401 of a request with a key,
or after three server errors in a row from one site; on a 429 it waits.
After an interruption, the same command goes on where it stopped (state
in .wrangler/compare/). Exit status: 0 no real difference, 1 real
differences, 2 stopped or usage error. Standard library only.
"""

import argparse
import concurrent.futures
import hashlib
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from compare_lib import plan, report, rules  # noqa: E402

USER_AGENT = "legacy-route-compare/1.0"
INTERVAL = 2.5
FLOOD_MAX = 40
BAD_KEY = "ink_live_" + "A" * 32
WORK = Path(__file__).resolve().parent.parent / ".wrangler" / "compare"


class Stop(Exception):
    """A reason to stop the run; the text names no key."""


class NoRedirect(urllib.request.HTTPRedirectHandler):
    """A redirect is an answer to compare, never followed: a followed
    redirect could carry the key to another host."""

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


OPENER = urllib.request.build_opener(NoRedirect)


def fetch(origin, item, key):
    """One request: status, body, content type, Retry-After, time in ms."""
    headers = {"User-Agent": USER_AGENT, "Accept": "application/json"}
    if item["auth"] == "key":
        headers["Authorization"] = "Bearer " + key
    elif item["auth"] == "bad":
        headers["Authorization"] = "Bearer " + BAD_KEY
    elif item["auth"] == "lower":
        headers["Authorization"] = "bearer " + key
    request = urllib.request.Request(origin + item["path"], headers=headers)
    start = time.perf_counter()
    try:
        with OPENER.open(request, timeout=30) as answer:
            status, raw, head = answer.status, answer.read(), answer.headers
    except urllib.error.HTTPError as error:
        status, raw, head = error.code, error.read(), error.headers
    except (urllib.error.URLError, TimeoutError, OSError) as error:
        reason = getattr(error, "reason", error)
        return {"status": 0, "body": f"no answer: {type(reason).__name__}", "type": "",
                "retry": "", "ms": (time.perf_counter() - start) * 1000}
    return {"status": status, "body": raw.decode("utf-8", "replace"),
            "type": head.get("content-type", ""), "retry": head.get("retry-after", ""),
            "ms": (time.perf_counter() - start) * 1000}


class Site:
    """One site: its origin, its key, and its count of server errors."""

    def __init__(self, name, origin, key):
        self.name, self.origin, self.key, self.errors = name, origin, key, 0

    def ask(self, item):
        """The answer, after waits on a 429; Stop on a refused key or on
        three server errors in a row."""
        for _ in range(4):
            answer = fetch(self.origin, item, self.key)
            if answer["status"] != 429:
                break
            wait = min(int(answer["retry"]) if answer["retry"].isdigit() else 60, 120)
            print(f"{self.name} site: 429, waiting {wait} s", flush=True)
            time.sleep(wait)
        else:
            raise Stop(f"the {self.name} site answered 429 four times for {item['path']}")
        if answer["status"] == 401 and item["expect"] != "401":
            raise Stop(f"the {self.name} site refused its key (401 on {item['path']}): "
                       f"check COMPARE_{self.name.upper()}_KEY")
        expected_500 = (self.name == "old" and answer["status"] == 500
                        and plan.nan_number(urllib.parse.urlsplit(item["path"]).query))
        if (answer["status"] >= 500 or answer["status"] == 0) and not expected_500:
            self.errors += 1
            if self.errors >= 3:
                raise Stop(f"three server errors in a row from the {self.name} site "
                           f"(last: {answer['status']} on {item['path']})")
        else:
            self.errors = 0
        return answer


def flood(old, new):
    """The 429 phase: requests with the key without a pause, until a 429."""
    item = {"path": "/api/domains", "auth": "key", "expect": "ok", "kind": "429"}

    def run(site):
        for n in range(1, FLOOD_MAX + 1):
            answer = fetch(site.origin, item, site.key)
            if answer["status"] == 429:
                return n, answer
        return FLOOD_MAX, answer

    with concurrent.futures.ThreadPoolExecutor(2) as pool:
        (old_n, a), (new_n, b) = pool.map(run, (old, new))
    same = a["status"] == b["status"] == 429 and a["body"] == b["body"]
    return {"old_count": old_n, "new_count": new_n, "old_retry": a["retry"], "new_retry": b["retry"],
            "verdict": "equal" if same else f"different ({a['status']} / {b['status']}: "
            f"{rules.first_difference(a['body'], b['body'])})"}


def origin(text):
    parts = urllib.parse.urlsplit(text)
    local = parts.hostname in ("127.0.0.1", "localhost", "::1")
    if parts.scheme not in ("https", "http") or (parts.scheme == "http" and not local) \
            or not parts.netloc or parts.path not in ("", "/") or parts.query:
        raise SystemExit(f"not an origin (https://host, or http:// on this computer): {text}")
    return f"{parts.scheme}://{parts.netloc}", local


def load_state(path, meta, fresh):
    if fresh or not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"meta": meta}) + "\n", encoding="utf-8")
        return {}
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or json.loads(lines[0]).get("meta") != meta:
        raise SystemExit(f"{path}: the state of another run; give --fresh or another --state")
    done = {}
    for line in lines[1:]:
        try:
            record = json.loads(line)
        except ValueError:
            continue  # a line cut by an interruption
        done[record["id"]] = record
    return done


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("old_origin")
    parser.add_argument("new_origin")
    parser.add_argument("--plan", action="store_true", help="print the count and the time; send nothing")
    parser.add_argument("--with-429", action="store_true", help="end with the 429 phase (no pause)")
    parser.add_argument("--fresh", action="store_true", help="forget the state of an earlier run")
    parser.add_argument("--state", type=Path, default=WORK / "state.jsonl")
    parser.add_argument("--report", type=Path, default=WORK / "report.md")
    parser.add_argument("--interval", type=float, default=INTERVAL,
                        help="seconds between requests; below 2.5 only for sites on this computer")
    args = parser.parse_args(argv)
    (old_origin, old_local), (new_origin, new_local) = origin(args.old_origin), origin(args.new_origin)
    if args.interval < INTERVAL and not (old_local and new_local):
        raise SystemExit("--interval below 2.5 is only for sites on this computer")
    items = plan.build()
    if args.plan:
        extra = f", and up to {FLOOD_MAX} more without a pause for --with-429" if args.with_429 else ""
        minutes = len(items) * args.interval / 60 + (1 if args.with_429 else 0)
        print(f"{len(items)} requests to each site{extra}; about {minutes:.0f} minutes at one request "
              f"every {args.interval} s. No request was sent.")
        return 0
    keys = {}
    for name in ("COMPARE_OLD_KEY", "COMPARE_NEW_KEY"):
        keys[name] = os.environ.get(name, "")
        if not keys[name]:
            raise SystemExit(f"{name} is not set")
    old = Site("old", old_origin, keys["COMPARE_OLD_KEY"])
    new = Site("new", new_origin, keys["COMPARE_NEW_KEY"])
    digest = hashlib.sha256("\n".join(i["id"] for i in items).encode()).hexdigest()
    meta = {"old": old_origin, "new": new_origin, "plan": digest}
    done = load_state(args.state, meta, args.fresh)
    stopped, flood_result = None, done.get("429 phase", {}).get("flood")
    records = [done[i["id"]] for i in items if i["id"] in done]
    print(f"{len(items)} requests to each site; {len(records)} done before.", flush=True)
    try:
        with args.state.open("a", encoding="utf-8") as state, \
                concurrent.futures.ThreadPoolExecutor(2) as pool:
            for item in (i for i in items if i["id"] not in done):
                start = time.monotonic()
                a, b = pool.map(lambda site: site.ask(item), (old, new))
                kind, rule, detail = rules.verdict(item, a, b)
                record = {"id": item["id"], "path": item["path"], "auth": item["auth"],
                          "kind": item["kind"], "verdict": kind, "rule": rule, "detail": detail,
                          "old_status": a["status"], "new_status": b["status"],
                          "old_ms": round(a["ms"], 1), "new_ms": round(b["ms"], 1)}
                state.write(json.dumps(record, ensure_ascii=False) + "\n")
                state.flush()
                records.append(record)
                if len(records) % 25 == 0:
                    real = sum(r["verdict"] == "different" for r in records)
                    print(f"{len(records)}/{len(items)}, real differences: {real}", flush=True)
                time.sleep(max(0.0, args.interval - (time.monotonic() - start)))
            if args.with_429 and flood_result is None:
                print("429 phase: waiting 61 s for a new minute, then no pause", flush=True)
                time.sleep(61 if args.interval >= INTERVAL else 0)
                flood_result = flood(old, new)
                state.write(json.dumps({"id": "429 phase", "flood": flood_result}) + "\n")
    except Stop as reason:
        stopped = str(reason)
    except KeyboardInterrupt:
        stopped = "interrupted; run the same command again to go on"
    meta["planned"] = len(items)
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(report.render(meta, records, flood_result, stopped), encoding="utf-8")
    real = sum(r["verdict"] == "different" for r in records)
    print(f"{'Stopped: ' + stopped if stopped else 'Done'}. Real differences: {real}. Report: {args.report}")
    if stopped:
        return 2
    return 1 if real or (flood_result and flood_result["verdict"] != "equal") else 0


if __name__ == "__main__":
    sys.exit(main())
