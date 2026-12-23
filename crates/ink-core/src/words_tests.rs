use super::*;

fn key(text: &str) -> String {
    Words::new(text).chars().iter().collect()
}

#[test]
fn the_key_is_that_of_translate_with_the_rules_for_text() {
    assert_eq!(key("  Mot   DE passe "), "mot de passe");
    assert_eq!(key("Carnet d'adresses"), "carnet d’adresses");
    // A combining accent joins its letter, as the dictionary writes it.
    assert_eq!(key("E\u{301}CRAN"), "écran");
    assert_eq!(key("pare- feu"), "pare-feu");
    assert_eq!(key("pare‑feu"), "pare-feu");
    assert_eq!(key("Neill– Concelman"), "neill–concelman");
    // A hyphen after a space is a dash of a sentence: the spaces stay.
    assert_eq!(key("lists - files"), "lists - files");
}

#[test]
fn a_span_is_the_text_as_it_stands() {
    let text = "Open the İnternet  E\u{301}cran, now";
    let words = Words::new(text);
    let at = |word: &str| {
        let key: Vec<char> = Words::new(word).chars().to_vec();
        words.find(&key).map(|(a, b)| words.span(a, b))
    };
    // The lower case of İ has two characters; the bytes still line up.
    assert_eq!(at("\u{130}NTERNET"), Some("İnternet"));
    assert_eq!(at("écran"), Some("E\u{301}cran"));
    assert_eq!(at("open the"), Some("Open the"));
    assert_eq!(at("ecran"), None);
}

#[test]
fn whole_words_only() {
    let words = Words::new("business e-mail 2.0 C++ d’adresses W3C");
    let has = |phrase: &str| {
        let key: Vec<char> = phrase.chars().collect();
        words.find(&key).is_some()
    };
    assert!(!has("bus"));
    assert!(has("e-mail"));
    assert!(!has("mail"), "a hyphen joins the parts of a word");
    assert!(has("2.0") && !has("0"));
    assert!(has("c++"));
    assert!(has("adresses"), "an apostrophe ends a word");
    assert!(!has("w3"));
}

#[test]
fn the_end_marks_of_some_terms_are_trimmed() {
    let trimmed = |t: &str| -> String { Words::new(t).trimmed().iter().collect() };
    assert_eq!(trimmed("Tripod,"), "tripod");
    assert_eq!(trimmed("Ambient AI:"), "ambient ai");
    assert_eq!(
        trimmed("Digital Versatile Disk drive)"),
        "digital versatile disk drive"
    );
    assert_eq!(
        trimmed("Local area network (LAN)"),
        "local area network (lan)"
    );
    assert_eq!(trimmed("C++"), "c++");
}

#[test]
fn a_loose_key_only_where_it_differs() {
    assert_eq!(loose_key("Password"), None);
    assert_eq!(loose_key("2.0"), None);
    assert_eq!(loose_key("Local area network (LAN)"), None);
    let pare: Vec<char> = "pare-feu".chars().collect();
    assert_eq!(loose_key("Pare- feu"), Some(pare));
    assert!(loose_key("Tripod,").is_some());
}

#[test]
fn synonyms_without_their_pronunciation() {
    let all = |raw| synonyms(raw).collect::<Vec<_>>();
    assert_eq!(all("Pake (paâke)"), ["Pake"]);
    assert_eq!(all("Ekuteri."), ["Ekuteri"]);
    assert_eq!(
        all("Imbarutso (imbârutso); buto yo kwatsa (buto yô kwaatsa), incanyi (incâanyi)."),
        ["Imbarutso", "buto yo kwatsa", "incanyi"]
    );
    assert_eq!(
        all("Isi baringa ((isî bariînga); ihuzanzira"),
        ["Isi baringa", "ihuzanzira"]
    );
    assert!(all("(indeebero nkôranabûhaânga).").is_empty());
}
