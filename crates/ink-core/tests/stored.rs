//! The stored form of the index (`Index::to_stored_json`), which the seed
//! writes to D1 and the Worker reads back. The golden test (`golden.rs`)
//! also runs every PostgreSQL case on an index read from this form.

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
    let stored = built().to_stored_json();
    assert_eq!(stored, built().to_stored_json());
    let read = Index::from_stored_json(&stored).unwrap();
    assert_eq!(read.dictionary(), built().dictionary());
    // Written again from the read index: the same text.
    assert_eq!(read.to_stored_json(), stored);
}

#[test]
fn the_stored_form_has_this_layout() {
    let json = r#"[{"entry_id":"x-1","headword_kin":"A","english_terms":["e"],
        "french_terms":[],"domain":"Isakazamakuru.","definition_kin":"d"}]"#;
    let stored = Index::new(Dictionary::from_json(json).unwrap()).to_stored_json();
    // "  a" "  e" " a " " e ": 0x202061 0x202065 0x206120 0x206520.
    assert_eq!(
        stored,
        r#"{"format":1,"domains":[[1,"Isakazamakuru"]],"entries":[[1,"x-1","A",null,null,["e"],[],"d",null,null,1,[2,2,0]]],"trigrams":"ICBhIGEgICBlIGUg"}"#
    );
}

#[test]
fn a_wrong_stored_form_is_an_error() {
    let good = r#"{"format":1,"domains":[[1,"D"]],"entries":[[1,"x-1","A",null,null,[],[],"d",null,null,1,[2,0,0]]],"trigrams":"ICBhIGEg"}"#;
    assert!(Index::from_stored_json(good).is_ok());
    let wrong = [
        good.replace(r#""format":1"#, r#""format":2"#),
        good.replace("[[1,\"D\"]]", "[[2,\"D\"]]"),
        good.replace(",1,[2,0,0]", ",2,[2,0,0]"),
        good.replace("[2,0,0]", "[3,0,0]"),
        good.replace("[2,0,0]", "[1,0,0]"),
        good.replace("ICBhIGEg", "IGEgICBh"),
        good.replace("ICBhIGEg", "ICBhIGE="),
        good.replace("ICBhIGEg", "ICBhIGE"),
        good[..good.len() / 2].to_owned(),
    ];
    for text in wrong {
        assert!(Index::from_stored_json(&text).is_err(), "{text}");
    }
    let two = r#"{"format":1,"domains":[[1,"D"]],"entries":[[2,"x-2","A",null,null,[],[],"d",null,null,1,[0,0,0]],[2,"x-1","B",null,null,[],[],"d",null,null,1,[0,0,0]]],"trigrams":""}"#;
    let err = Index::from_stored_json(two).err().unwrap();
    assert_eq!(
        err.to_string(),
        "invalid stored dictionary: entry ids do not grow"
    );
}
