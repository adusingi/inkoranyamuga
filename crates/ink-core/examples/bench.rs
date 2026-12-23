//! Times the index build and one search, natively or as Wasm.
//!
//! ```text
//! cargo run --release -p ink-core --example bench
//! cargo build --release -p ink-core --example bench --target wasm32-wasip1
//! node scripts/bench-wasm.mjs
//! ```

use std::time::{Duration, Instant};

use ink_core::{Dictionary, Index, Order, SearchOptions};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");
const QUERIES: [&str; 5] = ["computer", "ordinateur", "ikoranabuhanga", "netwrok", "a"];
const ROUNDS: usize = 200;

/// The median of `rounds` runs of `f`.
fn median(rounds: usize, mut f: impl FnMut()) -> Duration {
    let mut times: Vec<Duration> = (0..rounds)
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed()
        })
        .collect();
    times.sort_unstable();
    times[times.len() / 2]
}

fn main() -> Result<(), ink_core::LoadError> {
    // The first load of a new Worker isolate: one run, before any warm-up,
    // from the stored form that the Worker reads from D1.
    let stored = Index::new(Dictionary::from_json(DICTIONARY)?).to_stored();
    let start = Instant::now();
    let cold = Index::from_stored(stored.clone())?;
    let first = start.elapsed();
    std::hint::black_box(&cold);
    println!(
        "first load, cold (stored form, {} bytes): {:>7.3} ms",
        stored.len(),
        first.as_secs_f64() * 1e3
    );
    let parse_stored = median(20, || {
        std::hint::black_box(Index::from_stored(stored.clone()).ok());
    });
    println!(
        "read stored form: {:>4.3} ms (median of 20)",
        parse_stored.as_secs_f64() * 1e3
    );
    let bytes = stored.clone().into_bytes();
    let utf8 = median(20, || {
        std::hint::black_box(String::from_utf8(bytes.clone()).ok());
    });
    println!(
        "check UTF-8 of the stored form (with a copy): {:>4.3} ms (median of 20)",
        utf8.as_secs_f64() * 1e3
    );
    // The first `translate` of an isolate builds the term list.
    let start = Instant::now();
    std::hint::black_box(cold.translate("computer"));
    println!(
        "first translate, cold: {:>7.3} ms",
        start.elapsed().as_secs_f64() * 1e3
    );
    let with_list = median(20, || {
        let index = Index::from_stored(stored.clone()).ok();
        std::hint::black_box(index.map(|i| i.translate("computer").len()));
    });
    println!(
        "read stored form + first translate: {:>4.3} ms (median of 20)",
        with_list.as_secs_f64() * 1e3
    );
    let parse = median(20, || {
        std::hint::black_box(Dictionary::from_json(DICTIONARY).ok());
    });
    let dictionary = Dictionary::from_json(DICTIONARY)?;
    let build = median(20, || {
        std::hint::black_box(Index::new(dictionary.clone()));
    });
    let index = Index::new(dictionary);
    println!("entries: {}", index.len());
    println!(
        "parse JSON: {:>9.3} ms (median of 20)",
        parse.as_secs_f64() * 1e3
    );
    println!(
        "build index: {:>8.3} ms (median of 20)",
        build.as_secs_f64() * 1e3
    );
    for order in [Order::Similarity, Order::ExactFirst] {
        let options = SearchOptions::new(order);
        for q in QUERIES {
            let total = index.search(q, &options).total;
            let time = median(ROUNDS, || {
                std::hint::black_box(index.search(std::hint::black_box(q), &options));
            });
            println!(
                "search {q:>16} {order:?}: {:>7.3} ms, {total} results (median of {ROUNDS})",
                time.as_secs_f64() * 1e3
            );
        }
    }
    let options = SearchOptions::new(Order::Similarity);
    let time = median(ROUNDS, || {
        std::hint::black_box(index.search(
            "",
            &SearchOptions {
                letter: Some("I"),
                ..options
            },
        ));
    });
    println!(
        "browse letter I: {:>7.3} ms (median of {ROUNDS})",
        time.as_secs_f64() * 1e3
    );
    Ok(())
}
