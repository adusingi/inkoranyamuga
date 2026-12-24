#!/usr/bin/env bash
# Proves that the Worker that is live reads the seed of this checkout.
#
# A release writes the seed to D1 first and deploys the new Worker some
# minutes later; in that time the live Worker reads the new data. This
# script writes the seed of this checkout (`cargo xtask seed`), takes the
# stored text out of its pieces, and reads it with the ink-core of another
# git ref (default origin/main, the code of the live Worker): every entry,
# every Entry ID, and some searches must work. The seed has two stored
# forms (ticket 22); the script takes the one that the Worker of that ref
# asks D1 for: its row of `dictionary_forms`, or `dictionary_current`
# (form 2) for a Worker before ticket 22.
#
# Usage: bash scripts/live-reads-seed.sh [git ref]     (from the repository root)
# It writes only under target/live-reader (git-ignored) and removes its
# temporary worktree at the end. It does not touch Cloudflare.
set -euo pipefail
cd "$(dirname "$0")/.."

REF="${1:-origin/main}"
WORK="$PWD/target/live-reader"
TREE="$WORK/tree"

cleanup() { git worktree remove --force "$TREE" 2>/dev/null || true; }
trap cleanup EXIT
cleanup
rm -rf "$WORK" && mkdir -p "$WORK"

cargo xtask seed --out "$WORK/seed.sql"

# The pieces of the version that the Worker of the ref reads, in their
# order, with each '' of a SQL literal as one '.
git show "$REF:crates/ink-worker/src/chunks.rs" > "$WORK/chunks.rs"
python3 -I - "$WORK/seed.sql" "$WORK/stored.txt" "$WORK/chunks.rs" <<'PY'
import re, sys
sql = open(sys.argv[1], encoding="utf-8").read()
reader = open(sys.argv[3], encoding="utf-8").read()
form = re.search(r"WHERE f\.form = (\d+) ", reader)
assert form or "FROM dictionary_current d JOIN" in reader, "the statement of the Worker of the ref is not known"
table, key = ("dictionary_forms", form.group(1)) if form else ("dictionary_current", "1")
current = re.search(rf"^INSERT INTO {table} \(\w+, version, chunks, bytes\) VALUES \({key}, '([0-9a-f]+)'", sql, re.M)
assert current, f"the seed has no row {key} of {table}, which the Worker of the ref reads"
piece = re.compile(r"^INSERT INTO dictionary_chunks \(version, seq, body\) VALUES \('([0-9a-f]+)', (\d+), '((?:[^']|'')*)'\)", re.M)
pieces = sorted((int(m.group(2)), m.group(3).replace("''", "'")) for m in piece.finditer(sql) if m.group(1) == current.group(1))
assert pieces and [n for n, _ in pieces] == list(range(len(pieces))), "the pieces are not 0, 1, 2 …"
open(sys.argv[2], "w", encoding="utf-8").write("".join(body for _, body in pieces))
print(f"{table}: version {current.group(1)}, {len(pieces)} pieces")
PY

ENTRIES=$(python3 -I -c 'import json,sys; print(len(json.load(open(sys.argv[1]))))' data/dictionary.json)
python3 -I -c 'import json,sys; print("\n".join(e["entry_id"] for e in json.load(open(sys.argv[1]))))' \
  data/dictionary.json > "$WORK/entry_ids.txt"

git worktree add --detach "$TREE" "$REF" > /dev/null
echo "reader: $(git -C "$TREE" log --oneline -1)"
cat > "$TREE/crates/ink-core/tests/live_reader.rs" <<'RS'
//! Written by scripts/live-reads-seed.sh: the reader of this ref reads the
//! stored text of the new seed.
#![allow(clippy::unwrap_used, missing_docs, reason = "a check")]
use ink_core::{Index, Order, SearchOptions};

#[test]
fn the_new_seed_is_read() {
    let text = std::fs::read_to_string(std::env::var("INK_STORED").unwrap()).unwrap();
    let index = Index::from_stored(text).unwrap();
    let want: usize = std::env::var("INK_ENTRIES").unwrap().parse().unwrap();
    assert_eq!(index.len(), want);
    let ids = std::fs::read_to_string(std::env::var("INK_IDS").unwrap()).unwrap();
    let got: Vec<&str> = index.entries().map(|e| e.entry_id).collect();
    assert_eq!(got, ids.lines().collect::<Vec<_>>());
    for q in ["computer", "amakuru", "chatbot", "intranet", "cloud computing"] {
        let page = index.search(q, &SearchOptions::new(Order::ExactFirst));
        assert!(page.total > 0, "{q}");
        println!("{q}: {} results, first {}", page.total, page.hits[0].entry.headword_kin);
    }
    assert!(!index.translate("data").is_empty());
    println!("{} entries, {} domains", index.len(), index.domains().len());
}
RS
INK_STORED="$WORK/stored.txt" INK_ENTRIES="$ENTRIES" INK_IDS="$WORK/entry_ids.txt" \
  CARGO_TARGET_DIR="$WORK/target" \
  cargo test --manifest-path "$TREE/Cargo.toml" -q -p ink-core --test live_reader -- --nocapture
echo "The ink-core of $REF reads the seed of this checkout: $ENTRIES entries."
