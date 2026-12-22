"""The daily limit of the contact form on real SQLite: the migration
0005, and the statements of src/account/sql/ as the Worker binds them
(src/account/contact_limit.rs): ?1 client digest, ?2 network digest,
?3 now, ?4 client limit, ?5 network limit, ?6 site limit.

Checks the limits (10 a client, 30 a network, 200 the site, in the last
24 hours), the window edge, the prune, the column checks, and that every
count uses an index without statistics (D1 runs no ANALYZE by itself).

Usage: python3 -I scripts/contact_limit_test.py   (from crates/ink-worker)
"""

import os
import sqlite3
import sys
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DAY = 86_400
NOW = 1_766_000_000
LIMITS = (10, 30, 200)


def text(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8") as f:
        return f.read()


MIGRATION = text("migrations", "0005_contact_sends.sql")
RECORD = text("src", "account", "sql", "contact_record.sql")
PRUNE = text("src", "account", "sql", "contact_prune.sql")


def digest(kind, n):
    return (kind + str(n)).encode().ljust(32, b"\0")


class ContactLimit(unittest.TestCase):
    def setUp(self):
        self.db = sqlite3.connect(":memory:", isolation_level=None)
        self.db.executescript(MIGRATION)

    def send(self, client, network, now=NOW):
        rows = self.db.execute(
            RECORD, (digest("c", client), digest("n", network), now, *LIMITS)
        ).fetchall()
        return len(rows)

    def count(self):
        return self.db.execute("SELECT count(*) FROM contact_sends").fetchone()[0]

    def test_ten_messages_of_one_client_a_day(self):
        for _ in range(10):
            self.assertEqual(self.send(1, 1), 1)
        self.assertEqual(self.send(1, 1), 0)
        self.assertEqual(self.count(), 10, "a refused message stores nothing")
        self.assertEqual(self.send(2, 1), 1, "another client of the network")

    def test_thirty_messages_of_one_network_a_day(self):
        for n in range(30):
            self.assertEqual(self.send(100 + n, 1), 1)
        self.assertEqual(self.send(999, 1), 0)
        self.assertEqual(self.send(999, 2), 1, "another network")

    def test_two_hundred_messages_of_the_site_a_day(self):
        for n in range(200):
            self.assertEqual(self.send(n, n), 1)
        self.assertEqual(self.send(1000, 1000), 0)
        self.assertEqual(self.count(), 200)

    def test_the_window_is_the_last_24_hours(self):
        for _ in range(10):
            self.assertEqual(self.send(1, 1, NOW - DAY + 1), 1)
        self.assertEqual(self.send(1, 1, NOW), 0, "86 399 s ago still counts")
        self.assertEqual(self.send(1, 1, NOW + 1), 1, "86 400 s ago no longer counts")

    def test_the_prune_deletes_only_rows_that_no_longer_count(self):
        self.send(1, 1, NOW - DAY - 1)
        self.send(1, 1, NOW - DAY)
        self.send(1, 1, NOW - DAY + 1)
        self.db.execute(PRUNE, (NOW - DAY,))
        times = [r[0] for r in self.db.execute("SELECT sent_at FROM contact_sends ORDER BY sent_at")]
        self.assertEqual(times, [NOW - DAY, NOW - DAY + 1])

    def test_the_table_takes_only_digests_and_seconds(self):
        insert = "INSERT INTO contact_sends VALUES (?, ?, ?)"
        for bad in [
            (b"short", digest("n", 1), NOW),
            ("c" * 32, digest("n", 1), NOW),
            (digest("c", 1), "a@example.org".ljust(32), NOW),
            (digest("c", 1), digest("n", 1), "now"),
            (None, digest("n", 1), NOW),
        ]:
            with self.assertRaises(sqlite3.IntegrityError, msg=repr(bad)):
                self.db.execute(insert, bad)

    def test_every_count_uses_an_index_without_statistics(self):
        self.assertIsNone(
            self.db.execute("SELECT name FROM sqlite_master WHERE name = 'sqlite_stat1'").fetchone()
        )
        params = (digest("c", 1), digest("n", 1), NOW, *LIMITS)
        plan = [r[3] for r in self.db.execute("EXPLAIN QUERY PLAN " + RECORD, params)]
        self.assertFalse([line for line in plan if line.startswith("SCAN contact_sends")], plan)
        self.assertEqual(
            sorted(line for line in plan if "contact_sends" in line),
            [
                "SEARCH contact_sends USING COVERING INDEX contact_sends_client (client_digest=? AND sent_at>?)",
                "SEARCH contact_sends USING COVERING INDEX contact_sends_network (network_digest=? AND sent_at>?)",
                "SEARCH contact_sends USING COVERING INDEX contact_sends_time (sent_at>?)",
            ],
            plan,
        )
        prune = [r[3] for r in self.db.execute("EXPLAIN QUERY PLAN " + PRUNE, (NOW,))]
        self.assertEqual(
            prune, ["SEARCH contact_sends USING INDEX contact_sends_time (sent_at<?)"]
        )


if __name__ == "__main__":
    result = unittest.main(exit=False, verbosity=1).result
    sys.exit(0 if result.wasSuccessful() else 1)
