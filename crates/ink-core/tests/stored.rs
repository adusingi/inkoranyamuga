//! The stored form of the index (`Index::to_stored`), which the seed
//! writes to D1 and the Worker reads back. The golden test (`golden.rs`)
//! also runs every PostgreSQL case on an index read from this form, and
//! `damaged.rs` reads damaged texts.

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use ink_core::{Dictionary, Index};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

fn built() -> Index {
    Index::new(Dictionary::from_json(DICTIONARY).unwrap())
}

#[test]
fn the_stored_form_is_deterministic_and_reads_back() {
    let stored = built().to_stored();
    assert_eq!(stored, built().to_stored());
    let read = Index::from_stored(stored.clone()).unwrap();
    assert!(read.entries().eq(built().entries()));
    assert_eq!(read.domains(), built().domains());
    let dict = Dictionary::from_json(DICTIONARY).unwrap();
    let entries: Vec<_> = read.entries().map(|e| e.to_entry()).collect();
    assert_eq!(entries, dict.entries);
    assert_eq!(read.to_stored(), stored);
}

const GOOD: &str = "ink-index/3|BBBNBBAADBAABBABAAF|EigojBBABDBBBwlaBAB/fBBB|Isakazamakurux-1Aed";

#[test]
fn the_stored_form_has_this_layout() {
    let json = r#"[{"entry_id":"x-1","headword_kin":"A","english_terms":["e"],
        "french_terms":[],"domain":"Isakazamakuru.","definition_kin":"d"}]"#;
    let stored = Index::new(Dictionary::from_json(json).unwrap()).to_stored();
    // Numbers: 1 domain, 1 entry; domain 1, 13 bytes; entry 1, domain 1,
    // no page, no year, 3, 1, no pronunciation, no synonym, 1 English term
    // of 1 byte, 0 French terms, definition 1, 0 synonyms; headword order
    // 0; term order: string 5 (after the domain and 4 entry strings).
    // Postings: 4 trigrams, each with 1 field, its first field and width
    // 1 (no gaps follow): "  a" (0x202061, "igojB") in field 0 (the
    // headword); "  e" (gap 3) in field 1 (English); " a " (0x206120, gap
    // 16,570 "wla") in field 0; " e " (gap 1,023 "/f") in field 1.
    assert_eq!(stored, GOOD);
}

fn error(text: String) -> String {
    match Index::from_stored(text) {
        Ok(_) => "no error".to_owned(),
        Err(e) => e.to_string(),
    }
}

#[test]
fn a_wrong_stored_form_is_an_error() {
    assert!(Index::from_stored(GOOD.to_owned()).is_ok());
    let cases = [
        // A text of form 2: this crate reads only form 3.
        ("ink-index/3|", "ink-index/2|", "unknown format"),
        ("|Isak", "Isak", "the text is cut"),
        ("|BBBN", "|BBCN", "domain ids are not 1, 2, 3 …"),
        ("NBBAAD", "NABAAD", "entry ids do not grow"),
        ("NBBAAD", "NBCAAD", "an entry names an unknown domain"),
        // A headword of 2 bytes: the last string ends after the text.
        ("AADBAA", "AADCAA", "a string does not end inside the text"),
        // A headword of 1 byte that is "é", 2 bytes.
        ("x-1Aed", "x-1éd", "a string does not end inside the text"),
        // A definition of 0 bytes: one byte is left over.
        (
            "BABAAF|",
            "BAAAAF|",
            "the strings do not end at the end of the text",
        ),
        (
            "Aed",
            "Aedx",
            "the strings do not end at the end of the text",
        ),
        // One synonym, but no synonym text.
        (
            "BABAAF|",
            "BABBAF|",
            "an entry has more synonyms than its synonym text has bytes",
        ),
        ("BAAF|", "BAA|", "the numbers are cut or not varints"),
        ("BAAF|", "B=AF|", "the numbers are cut or not varints"),
        // A number with a leading zero group: "gB" is 1 in two digits.
        ("|BBBN", "|gBBBN", "the numbers are cut or not varints"),
        ("|BBBN", "|B//////////BBN", "a number does not fit"),
        (
            "BAAF|",
            "BABF|",
            "the headword order is not each entry once",
        ),
        // String 4 is the synonym, not a term.
        ("BAAF|", "BAAE|", "the term order is not each term once"),
        (
            "BAAF|",
            "BAAFA|",
            "the numbers do not end after the term order",
        ),
        ("|Eigoj", "|Figoj", "the postings are cut or not digits"),
        ("|Eigoj", "|Ei=oj", "the postings are cut or not digits"),
        // 2 to the power 25: above three bytes.
        ("|EigojB", "|EhggggAB", "a trigram does not fit"),
        (
            "|EigojBBAB",
            "|EigojAAAB",
            "a trigram has no field or a wrong width",
        ),
        (
            "|EigojBBAB",
            "|EigojBBAH",
            "a trigram has no field or a wrong width",
        ),
        // Field 3 of an index with 3 fields (headword, English, French).
        ("/fBBB|", "/fBDB|", "a posting names an unknown field"),
        (
            "/fBBB|",
            "/fBBBA|",
            "the postings do not end after the last trigram",
        ),
    ];
    for (from, to, rule) in cases {
        assert!(GOOD.contains(from), "{from}");
        let text = GOOD.replacen(from, to, 1);
        let want = format!("invalid stored dictionary: {rule}");
        assert_eq!(error(text.clone()), want, "{text}");
    }
    assert_eq!(
        error(String::new()),
        "invalid stored dictionary: unknown format"
    );
}

#[test]
fn the_headword_order_is_checked() {
    let json = r#"[{"entry_id":"x-1","headword_kin":"B","english_terms":[],
        "french_terms":[],"domain":"Isakazamakuru.","definition_kin":"d"},
        {"entry_id":"x-2","headword_kin":"A","english_terms":[],
        "french_terms":[],"domain":"Isakazamakuru.","definition_kin":"d"}]"#;
    let stored = Index::new(Dictionary::from_json(json).unwrap()).to_stored();
    let body = stored.strip_prefix("ink-index/3|").unwrap();
    let (numbers, rest) = body.split_once('|').unwrap();
    // The order is the last two numbers: entry 2 ("A"), then entry 1.
    assert!(numbers.ends_with("BA"), "{numbers}");
    let swapped = format!("ink-index/3|{}AB|{rest}", &numbers[..numbers.len() - 2]);
    assert_eq!(
        error(swapped),
        "invalid stored dictionary: the headword order is not the order of the headwords"
    );
}
