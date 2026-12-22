use super::write::optional_number;
use super::*;
use crate::dictionary::Dictionary;

const DICTIONARY: &str = include_str!("../../../../data/dictionary.json");

fn dictionary() -> Dictionary {
    match Dictionary::from_json(DICTIONARY) {
        Ok(dict) => dict,
        Err(e) => panic!("{e}"),
    }
}

#[test]
fn the_reader_gives_the_parts_of_the_writer() {
    let written = write(&dictionary());
    let Ok(read) = read(written.text.clone()) else {
        panic!("the stored form reads back");
    };
    assert_eq!(read, written);
    let index = Index::from_parts(read);
    let built = Index::new(dictionary());
    assert_eq!(index.rank, built.rank);
    assert_eq!(index.first_lower, built.first_lower);
    assert!(index.translate("computer") == built.translate("computer"));
    let entries: Vec<_> = index.entries().map(|e| e.to_entry()).collect();
    assert_eq!(entries, dictionary().entries);
    assert_eq!(index.domains(), dictionary().domains);
}

#[test]
fn source_numbers_round_trip() {
    let numbers = [
        None,
        Some(0),
        Some(-1),
        Some(1),
        Some(i32::MIN),
        Some(i32::MAX),
    ];
    let codes: Vec<u64> = numbers.into_iter().map(optional_number).collect();
    assert_eq!(&codes[..4], [0, 1, 2, 3]);
    assert_eq!(codes[4], u64::from(u32::MAX) + 1);
    assert_eq!(codes[5], u64::from(u32::MAX));
    for (code, n) in codes.iter().zip(numbers) {
        assert_eq!(super::read::optional_number(*code).ok(), Some(n));
    }
    assert!(super::read::optional_number(u64::from(u32::MAX) + 2).is_err());
}

#[test]
fn the_stored_term_order_is_used_and_a_wrong_one_is_built_again() {
    let parts = write(&dictionary());
    let good = Index::from_parts(parts.clone());
    assert!(!good.translate("computer").is_empty());
    assert_eq!(
        good.term_order.get(),
        Some(&None),
        "the stored order is used"
    );

    let mut swapped = parts.clone();
    swapped.term_order.reverse();
    let wrong = Index::from_parts(swapped);
    let ids = |index: &Index, term: &str| -> Vec<u32> {
        index.translate(term).iter().map(|e| e.id).collect()
    };
    for entry in good.entries().take(300) {
        for term in entry.english_terms.iter().chain(entry.french_terms.iter()) {
            assert_eq!(ids(&wrong, term), ids(&good, term), "{term}");
        }
    }
    assert_eq!(wrong.term_order.get(), Some(&Some(parts.term_order)));
}
