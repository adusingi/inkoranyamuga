//! Damaged stored texts: the reader gives an error or an index whose every
//! read works, and never panics.
//!
//! The damage is random but repeatable (a fixed seed): cut, characters
//! changed, put in, taken out, repeated or moved, on a small text (20
//! entries, so that most damage hits the numbers) and on the whole
//! dictionary. `cargo test` runs a few hundred texts; for a longer run:
//!
//! ```text
//! INK_FUZZ_SECONDS=60 cargo test --release -p ink-core --test damaged -- --nocapture
//! ```

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use std::time::{Duration, Instant};

use ink_core::{Dictionary, Index, Order, SearchOptions};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

/// xorshift64*: enough for repeatable damage.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// A number below `n` (`n > 0`).
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// Characters that damage puts in: digits, the separator, ASCII and
/// multibyte letters.
const NEW: [char; 10] = ['A', 'B', 'g', 'h', '/', '|', '=', 'é', '’', '\u{10348}'];

fn damage(text: &str, random: &mut Random) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = chars.clone();
    for _ in 0..=random.below(3) {
        let len = out.len().max(1);
        let at = random.below(len).min(out.len());
        let span = (1 + random.below(8)).min(out.len() - at);
        match random.below(6) {
            0 => out.truncate(at),
            1 => {
                if at < out.len() {
                    out[at] = NEW[random.below(NEW.len())];
                }
            }
            2 => out.insert(at, NEW[random.below(NEW.len())]),
            3 => drop(out.drain(at..at + span)),
            4 => {
                let piece: Vec<char> = out[at..at + span].to_vec();
                out.splice(at..at, piece);
            }
            _ => {
                // A piece of the good text at another place: a mixed text.
                let from = random.below(chars.len());
                let piece = &chars[from..(from + span).min(chars.len())];
                out.splice(at..at + span, piece.iter().copied());
            }
        }
    }
    out.into_iter().collect()
}

/// Every read of the index.
fn use_all(index: &Index) {
    for entry in index.entries() {
        let owned = entry.to_entry();
        assert_eq!(owned.english_terms.len(), entry.english_terms.len());
        let _ = index.domain(entry.domain_id).unwrap();
    }
    let orders = [Order::Similarity, Order::ExactFirst];
    for q in ["computer", "a", "ikoranabuhanga", "", "é’", "?"] {
        for (letter, order) in [None, Some("a")]
            .into_iter()
            .flat_map(|l| orders.map(|o| (l, o)))
        {
            let options = SearchOptions {
                letter,
                limit: Some(100),
                ..SearchOptions::new(order)
            };
            let page = index.search(q, &options);
            assert!(page.hits.len() <= page.total);
        }
    }
    let first = index.entries().next();
    if let Some(term) = first.and_then(|e| e.english_terms.get(0)) {
        assert!(!index.translate(term).is_empty());
    }
    let _ = index.translate("computer");
    let _ = index.to_stored();
}

fn run(text: &str, random: &mut Random, cases: usize, until: Instant) -> (usize, usize) {
    let (mut tried, mut read) = (0, 0);
    while tried < cases || Instant::now() < until {
        let damaged = damage(text, random);
        tried += 1;
        if let Ok(index) = Index::from_stored(damaged) {
            read += 1;
            use_all(&index);
        }
    }
    (tried, read)
}

#[test]
fn damaged_texts_give_an_error_or_a_working_index() {
    let seconds = std::env::var("INK_FUZZ_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let until = Instant::now() + Duration::from_secs(seconds);
    let mut dict = Dictionary::from_json(DICTIONARY).unwrap();
    let whole = Index::new(dict.clone()).to_stored();
    dict.entries.truncate(20);
    let small = Index::new(dict).to_stored();
    let mut random = Random(0x9E37_79B9_7F4A_7C15);
    // Nine tenths of the time on the small text.
    let small_until = Instant::now() + Duration::from_secs(seconds * 9 / 10);
    let (tried, read) = run(&small, &mut random, 600, small_until);
    let (tried_whole, read_whole) = run(&whole, &mut random, 20, until);
    println!(
        "small text: {tried} damaged, {read} read; whole text: {tried_whole} damaged, {read_whole} read"
    );
    assert!(tried >= 600 && tried_whole >= 20);
}
