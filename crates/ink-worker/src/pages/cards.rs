//! The result cards of the search page: the headword, the English and the
//! French terms with the typed text marked ([`super::mark`]), and the
//! domain.

use super::mark::{Part, mark};
use super::view::EntryView;

/// The terms that a card shows at most, for each language.
const SHOWN: usize = 3;

/// A domain name longer than this is cut.
const DOMAIN_MAX: usize = 30;

/// The terms of one language on a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Terms<'a> {
    /// At most three terms, each in parts.
    pub items: Vec<Vec<Part<'a>>>,
    /// Whether the entry has more terms (the card shows ` …`).
    pub more: bool,
}

impl Terms<'_> {
    /// Whether there is no term.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// One result card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card<'a> {
    /// The public id, for the link.
    pub entry_id: &'a str,
    /// The headword in parts.
    pub headword: Vec<Part<'a>>,
    /// The English terms.
    pub english: Terms<'a>,
    /// The French terms.
    pub french: Terms<'a>,
    /// The domain name, cut to 28 characters and `…` above 30.
    pub domain: Option<String>,
}

fn terms<'a>(all: &[&'a str], typed: &str) -> Terms<'a> {
    Terms {
        items: all.iter().take(SHOWN).map(|t| mark(t, typed)).collect(),
        more: all.len() > SHOWN,
    }
}

/// The card of `entry`, with `typed` marked (empty: nothing marked).
pub fn card<'a>(entry: &EntryView<'a>, typed: &str) -> Card<'a> {
    let domain = entry.domain.map(|name| {
        if name.chars().count() > DOMAIN_MAX {
            let cut: String = name.chars().take(DOMAIN_MAX - 2).collect();
            cut + "…"
        } else {
            name.to_owned()
        }
    });
    Card {
        entry_id: entry.entry_id,
        headword: mark(entry.headword, typed),
        english: terms(&entry.english, typed),
        french: terms(&entry.french, typed),
        domain,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::{test_index, view};

    fn text(parts: &[Part<'_>]) -> String {
        parts.iter().map(|p| p.text).collect()
    }

    #[test]
    fn cards_cut_long_lists_and_names() {
        let index = test_index();
        let entry = EntryView {
            english: vec!["a", "b", "c", "d"],
            french: vec!["x"],
            domain: Some("Ikoranabuhanga rya mudasobwa n’itumanaho"),
            ..view::find(index, "rcha-it-000988").unwrap_or_else(|| panic!("entry"))
        };
        let long = card(&entry, "");
        let english: Vec<String> = long.english.items.iter().map(|t| text(t)).collect();
        assert_eq!(
            (english, long.english.more),
            (vec!["a".into(), "b".into(), "c".into()], true)
        );
        assert!(!long.french.more && long.french.items.len() == 1);
        assert_eq!(
            long.domain.as_deref(),
            Some("Ikoranabuhanga rya mudasobwa…")
        );
    }

    #[test]
    fn the_typed_text_is_marked_in_the_headword_and_the_terms() {
        let index = test_index();
        let entry = view::find(index, "rcha-it-000988").unwrap_or_else(|| panic!("entry"));
        let c = card(&entry, "ORDINA");
        assert_eq!(c.entry_id, "rcha-it-000988");
        assert!(
            c.headword.iter().all(|p| !p.mark),
            "Mudasobwa has no ORDINA"
        );
        assert_eq!(
            c.french.items[0][0],
            Part {
                text: "Ordina",
                mark: true
            }
        );
        let none = card(&entry, "");
        assert!(
            none.headword
                .iter()
                .chain(none.english.items.iter().flatten())
                .all(|p| !p.mark)
        );
    }
}
