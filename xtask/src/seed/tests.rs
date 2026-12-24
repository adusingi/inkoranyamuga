//! Tests of the seed (`seed.rs`).

use super::*;

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

fn literal_len(text: &str) -> usize {
    let mut out = String::new();
    push(&mut out, &Value::Text(text));
    out.len()
}

fn dictionary() -> Dictionary {
    match Dictionary::from_json(DICTIONARY) {
        Ok(dict) => dict,
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn the_pieces_join_to_the_stored_form_and_fit_d1() {
    let dict = dictionary();
    let seed = seed(&dict);
    assert_eq!(seed.chunks.concat(), Index::new(dict.clone()).to_stored());
    assert!(seed.chunks.concat().starts_with("ink-index/3|"));
    assert_eq!(seed.chunks_2.concat(), dict.to_stored_form_2());
    assert!(seed.chunks_2.concat().starts_with("ink-index/2|"));
    assert!(seed.chunks.len() > 1, "{}", seed.chunks.len());
    assert!(seed.longest_statement() <= MAX_CHUNK_STATEMENT_BYTES);
    assert!(check(&seed).is_ok());
    for chunk in seed.chunks.iter().chain(&seed.chunks_2) {
        assert!(!chunk.is_empty());
        assert!(literal_len(chunk) < MAX_CHUNK_STATEMENT_BYTES);
    }
    // One statement per line: no statement has a line break.
    assert_eq!(seed.sql().lines().count(), seed.statements.len() + 2);
}

#[test]
fn the_same_data_gives_the_same_file() {
    let (a, b) = (seed(&dictionary()), seed(&dictionary()));
    assert_eq!(a.sql(), b.sql());
    assert_eq!(a.version.len(), 16);
    // The domains, the entries, 2 deletes, the pieces of both forms,
    // the two pointers, 1 delete.
    let dict = dictionary();
    let rows = dict.domains.len() + dict.entries.len();
    let pieces = a.chunks.len() + a.chunks_2.len();
    assert_eq!(a.statements.len(), rows + 2 + pieces + 3);
}

#[test]
fn the_pointers_come_after_the_pieces_and_the_delete_keeps_both_forms() {
    let seed = seed(&dictionary());
    let at = |start: &str| seed.statements.iter().position(|s| s.starts_with(start));
    let last_piece = seed
        .statements
        .iter()
        .rposition(|s| s.starts_with("INSERT INTO dictionary_chunks"));
    let current = at("INSERT INTO dictionary_current");
    let forms = at("INSERT INTO dictionary_forms");
    let delete = at("DELETE FROM dictionary_chunks");
    assert!(last_piece < current && current < forms && forms < delete);
    let delete = seed.statements.last().map(String::as_str);
    let keep = format!(
        "DELETE FROM dictionary_chunks WHERE version NOT IN ('{}', '{}');",
        seed.version, seed.version_2
    );
    assert_eq!(delete, Some(keep.as_str()));
    let current = &seed.statements[current.unwrap_or_default()];
    assert!(
        current.contains(&format!("'{}'", seed.version_2)),
        "{current}"
    );
    let forms = &seed.statements[forms.unwrap_or_default()];
    assert!(
        forms.contains(&format!("(3, '{}'", seed.version)),
        "{forms}"
    );
}

#[test]
fn cut_keeps_characters_whole_and_counts_quotes() {
    let pieces = cut("ab’c'd", 2 + 4);
    assert_eq!(pieces.concat(), "ab’c'd");
    assert!(pieces.iter().all(|p| literal_len(p) <= 6), "{pieces:?}");
    assert_eq!(fnv1a(""), "cbf29ce484222325");
    assert_eq!(fnv1a("a"), "af63dc4c8601ec8c");
}
