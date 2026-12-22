#!/usr/bin/env python3
"""Tests of scripts/compare.py against two fake sites on this computer,
with one planted fault of each kind. Run: python3 -I scripts/compare_test.py
"""

import http.server
import json
import os
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
import urllib.parse
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import compare  # noqa: E402
from compare_lib import plan  # noqa: E402

OLD_KEY, NEW_KEY = "ink_live_OLDSECRETOLDSECRETOLDSECRET0001", "ink_live_NEWSECRETNEWSECRETNEWSECRET0002"
REQUIRED = '{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}'
INVALID = '{"error":"Unauthorized","message":"Invalid or revoked API key."}'
TOO_MANY = '{"error":"Too Many Requests","message":"Rate limit exceeded: 30 requests/minute.","retry_after":60}'


class Fake:
    """A legacy site over HTTP/1.1 with kept connections. ``faults`` (new
    site only) plants one fault of each kind; ``mode`` makes it refuse the
    key, fail every request, or never answer 429 (``never429``). Like a copy
    of the Worker on Cloudflare, it counts /api/domains for each connection
    on its own, so a new connection for each request never gets a 429."""

    def __init__(self, name, key, faults=False, mode=""):
        self.name, self.key, self.faults, self.mode = name, key, faults, mode
        self.log, self.domains, self.agents, self.lock = [], 0, set(), threading.Lock()
        self.retried, self.per_connection = set(), {}
        fake = self

        class Handler(http.server.BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, *args):
                pass

            def do_GET(self):
                status, body, extra = fake.answer(self.path, self.headers, self.client_address)
                data = body.encode()
                self.send_response(status)
                self.send_header("content-type", extra.pop("type", "application/json"))
                for name, value in extra.items():
                    self.send_header(name, value)
                self.send_header("content-length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.origin = f"http://127.0.0.1:{self.server.server_address[1]}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def stop(self):
        self.server.shutdown()
        self.server.server_close()

    def answer(self, target, headers, connection=None):
        with self.lock:
            self.log.append((time.monotonic(), (target, headers.get("authorization") or ""), connection))
            self.agents.add(headers.get("user-agent"))
        path, _, query = target.partition("?")
        auth = headers.get("authorization") or ""
        if self.mode == "errors":
            return 500, '{"error":"Search failed"}', {}
        if not auth.startswith("Bearer "):
            return 401, REQUIRED, {}
        if auth != "Bearer " + self.key or self.mode == "refuse":
            return 401, INVALID, {}
        new = self.faults
        if path == "/api/domains":
            with self.lock:
                self.domains += 1
                count = self.per_connection[connection] = self.per_connection.get(connection, 0) + 1
                if count > 30 and self.mode != "never429":
                    return 429, TOO_MANY, ({"retry-after": "60"} if new else {})
            return 200, '{"data":[{"id":1,"name":"A"}]}', {}
        if path.startswith("/api/terms/"):
            entry = urllib.parse.unquote(path[len("/api/terms/"):])
            if entry in ("rcha-it-999999", "no such entry") and not (new and entry == "rcha-it-999999"):
                return 404, '{"error":"Entry not found"}', {}
            return 200, json.dumps({"entry_id": entry, "headword_kin": "X"}, separators=(",", ":")), {}
        if plan.nan_number(query) and not new:
            return 500, '{"error":"Search failed"}', {}
        rows = [{"entry_id": "a1", "headword_kin": "A", "score": 0.5},
                {"entry_id": "a2", "headword_kin": "A", "score": 0.5},
                {"entry_id": "b1", "headword_kin": "B", "score": 0.25}]
        total = len(rows)
        if plan.nan_number(query):
            query = ""
        if new and query == "q=COMPUTER":
            rows[0], rows[1] = rows[1], rows[0]  # accepted: order in a group
        if new and query == "q=netwrok":
            total = 4  # real: a body difference
        doc = {"data": rows, "total": total, "page": 1, "limit": 20, "q": query}
        body = json.dumps(doc, ensure_ascii=False, separators=(",", ":"))
        if new and query == "q=logiciel":
            body = body.replace('"page":1,"limit":20', '"limit":20,"page":1')  # real: field order
        if new and query == "letter=Z&limit=100":
            return 200, body, {"type": "text/plain"}  # real: content type
        if new and query == "q=ecran" and query not in self.retried:
            self.retried.add(query)
            return 429, TOO_MANY, {"retry-after": "1"}  # waited for, then equal
        return 200, body, {}


def run(old, new, *extra, env=None):
    work = Path(tempfile.mkdtemp())
    args = [sys.executable, "-I", str(HERE / "compare.py"), old.origin, new.origin, "--interval", "0.005",
            "--state", str(work / "state.jsonl"), "--report", str(work / "report.md"), *extra]
    keys = {"COMPARE_OLD_KEY": OLD_KEY, "COMPARE_NEW_KEY": NEW_KEY} if env is None else env
    done = subprocess.run(args, capture_output=True, text=True, env={**os.environ, **keys}, timeout=600)
    return done, work


def everything(done, work):
    texts = [done.stdout, done.stderr]
    texts += [p.read_text() for p in work.iterdir()]
    return "\n".join(texts)


class CompareTest(unittest.TestCase):
    def tearDown(self):
        for site in getattr(self, "sites", []):
            site.stop()

    def pair(self, **new):
        self.sites = [Fake("old", OLD_KEY), Fake("new", NEW_KEY, **new)]
        return self.sites

    def test_planted_faults_are_found_and_accepted_differences_are_apart(self):
        old, new = self.pair(faults=True)
        done, work = run(old, new, "--with-429")
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        report = (work / "report.md").read_text()
        self.assertTrue(report.startswith("---\ntype: Report\ntitle: "))
        self.assertIn('generated: { by: "ink-worker/compare.py", at: "', report)
        self.assertIn("| **Real difference** | **4** |", report)
        real = report.split("## Real differences")[1].split("## Accepted")[0]
        for path, where in [("/api/terms?q=netwrok", "$.total: 3 / 4"),
                            ("/api/terms/rcha-it-999999", "status 404 / 200"),
                            ("/api/terms?letter=Z&limit=100", "content type application/json / text/plain"),
                            ("/api/terms?q=logiciel", "$: fields ['data', 'total', 'page'")]:
            self.assertIn(f"`{path}`", real)
            self.assertIn(where, real)
        self.assertNotIn("q=COMPUTER", real)
        self.assertNotIn("q=ecran", real)
        self.assertRegex(report, r"\*\*A1\*\* \([^)]*\): 1: `/api/terms\?q=COMPUTER`")
        nan = sum(plan.nan_number(urllib.parse.urlsplit(i["path"]).query) for i in plan.build())
        self.assertRegex(report, rf"\*\*A2\*\* \([^)]*\): {nan}: ")
        self.assertIn("- Old: 429 after 31 requests; new: after 31.", report)
        self.assertIn("- Retry-After: old none, new 60; it and the count are accepted (A3).", report)
        self.assertIn("(connections opened: old 1, new 1)", report)
        self.assertIn("- Bodies of the first 429: equal.", report)
        # The 429 phase: 31 requests on one kept connection for each site.
        for site in (old, new):
            flood = [c for _, r, c in site.log if r == ("/api/domains", "Bearer " + site.key)][-31:]
            self.assertEqual(len(set(flood)), 1, site.name)
        self.assertIn("## Response times", report)
        # Every request of the plan reached both sites once (and q=ecran
        # twice on the new site, after its 429).
        asked = [r for _, r, _ in old.log if r[0] != "/api/domains" or r[1] == ""]
        self.assertEqual(len(asked), len(set(asked)))
        self.assertEqual(len([r for _, r, _ in new.log if r[0] == "/api/terms?q=ecran"]), 2)
        self.assertEqual(old.agents, {compare.USER_AGENT})
        self.assertEqual(new.agents, {compare.USER_AGENT})
        self.assertNotIn("inkoranyamuga", compare.USER_AGENT.lower())
        for key in (OLD_KEY, NEW_KEY, OLD_KEY[9:20], NEW_KEY[9:20]):
            self.assertNotIn(key, everything(done, work))

    def test_a_site_without_a_429_is_a_real_difference_named_in_words(self):
        old, new = self.pair(mode="never429")
        done, work = run(old, new, "--with-429")
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        words = f"the new site gave no 429 in {compare.FLOOD_MAX} requests on one connection"
        self.assertIn(words, done.stdout)
        report = (work / "report.md").read_text()
        self.assertIn("- Old: 429 after 31 requests; new: no 429 in 60 requests.", report)
        self.assertIn(f"- Bodies of the first 429: real difference: {words}.", report)
        flood = [c for _, r, c in new.log if r == ("/api/domains", "Bearer " + NEW_KEY)][-60:]
        self.assertEqual((compare.FLOOD_MAX, len(set(flood))), (60, 1))
        for key in (OLD_KEY, NEW_KEY, OLD_KEY[9:20], NEW_KEY[9:20]):
            self.assertNotIn(key, everything(done, work))

    def test_a_refused_key_stops_at_the_first_401_and_names_no_key(self):
        old, new = self.pair(mode="refuse")
        done, work = run(old, new)
        self.assertEqual(done.returncode, 2)
        self.assertIn("the new site refused its key (401 on /api/domains): check COMPARE_NEW_KEY", done.stdout)
        self.assertEqual(len(new.log), 1)
        self.assertNotIn(NEW_KEY, everything(done, work))
        self.assertNotIn(OLD_KEY, everything(done, work))

    def test_three_server_errors_in_a_row_stop_the_run(self):
        old, new = self.pair(mode="errors")
        done, work = run(old, new)
        self.assertEqual(done.returncode, 2)
        self.assertIn("three server errors in a row from the new site", done.stdout)
        self.assertEqual(len(new.log), 3)
        self.assertIn("**Stopped:**", (work / "report.md").read_text())

    def test_an_interrupted_run_goes_on_without_asking_again(self):
        old, new = self.pair()
        work = Path(tempfile.mkdtemp())
        args = [sys.executable, "-I", str(HERE / "compare.py"), old.origin, new.origin, "--interval", "0.02",
                "--state", str(work / "state.jsonl"), "--report", str(work / "report.md")]
        env = {**os.environ, "COMPARE_OLD_KEY": OLD_KEY, "COMPARE_NEW_KEY": NEW_KEY}
        child = subprocess.Popen(args, env=env, stdout=subprocess.PIPE, text=True)
        while len(old.log) < 40:
            time.sleep(0.01)
        child.send_signal(signal.SIGINT)
        out, _ = child.communicate(timeout=60)
        self.assertEqual(child.returncode, 2)
        self.assertIn("interrupted; run the same command again to go on", out)
        first = len(old.log)
        done = subprocess.run(args, env=env, capture_output=True, text=True, timeout=600)
        self.assertEqual(done.returncode, 0, done.stdout)
        self.assertIn("done before", done.stdout)
        asked = [r for _, r, _ in old.log]
        self.assertEqual(len(set(asked)), len(plan.build()))
        self.assertLessEqual(len(asked) - len(set(asked)), 1, "at most the request in flight is asked again")
        self.assertGreaterEqual(first, 40)
        self.assertIn("Run: complete.", (work / "report.md").read_text())

    def test_the_plan_sends_nothing_and_needs_no_key(self):
        old, new = self.pair()
        done, _ = run(old, new, "--plan", env={"COMPARE_OLD_KEY": "", "COMPARE_NEW_KEY": ""})
        self.assertEqual(done.returncode, 0)
        self.assertRegex(done.stdout, r"^\d+ requests to each site; about \d+ minutes .* No request was sent\.")
        self.assertEqual((old.log, new.log), ([], []))

    def test_requests_are_paced_and_the_live_pace_stays_under_25_a_minute(self):
        old, new = self.pair()
        run(old, new, "--interval", "0.05")
        times = [t for t, _, _ in old.log]
        # Ten intervals hold at most eleven requests, whatever the jitter.
        spans = [b - a for a, b in zip(times, times[10:])]
        self.assertGreaterEqual(min(spans), 9 * 0.05)
        self.assertGreaterEqual(times[-1] - times[0], (len(times) - 2) * 0.05)
        self.assertLess(60 / compare.INTERVAL, 25)
        with self.assertRaises(SystemExit):
            compare.main(["https://a.example", "https://b.example", "--interval", "1", "--plan"])

    def test_a_missing_key_is_named_without_a_value(self):
        old, new = self.pair()
        done, _ = run(old, new, env={"COMPARE_OLD_KEY": OLD_KEY, "COMPARE_NEW_KEY": ""})
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("COMPARE_NEW_KEY is not set", done.stderr)
        self.assertNotIn(OLD_KEY, done.stderr + done.stdout)
        self.assertEqual(old.log, [])


if __name__ == "__main__":
    unittest.main()
