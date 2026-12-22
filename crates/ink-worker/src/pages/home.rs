//! The data of the search page and of its result fragment: letters,
//! domains, the result line, the cards and the pages.

use super::facts::DEFAULT_LIMIT;
use super::query::SearchQuery;
use super::view::{self, Ask, EntryView, ResultsView};
use ink_core::Index;

/// One letter button (or "All").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LetterLink {
    /// `A`–`Z`, or `All`.
    pub label: String,
    /// The value of `data-letter`: the letter, or empty for "All".
    pub value: String,
    /// The address of the browse.
    pub href: String,
    /// Whether this letter is the shown browse.
    pub active: bool,
}

/// One option of the domain select.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DomainOption<'a> {
    /// The domain name.
    pub name: &'a str,
    /// Whether it is the chosen domain.
    pub selected: bool,
}

/// One result card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card<'a> {
    /// The entry.
    pub entry: EntryView<'a>,
    /// At most three English terms, joined with ` · `, and ` …` after
    /// them when there are more.
    pub english: String,
    /// The domain name, cut to 28 characters and `…` above 30.
    pub domain: Option<String>,
}

/// The pages under the results.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pager {
    /// The address of the previous page, if there is one.
    pub prev: Option<String>,
    /// The address of the next page, if there is one.
    pub next: Option<String>,
    /// `3 / 14`.
    pub label: String,
}

/// The result fragment: the line above the cards, the cards, the pages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Results<'a> {
    /// `12 entries for "x" · Domain`, or `no results`.
    pub meta: String,
    /// The cards of this page.
    pub cards: Vec<Card<'a>>,
    /// `No terms found for "x".` when there are no cards.
    pub empty: Option<String>,
    /// Shown when there is more than one page.
    pub pager: Option<Pager>,
}

/// The whole search page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Home<'a> {
    /// The state of the address.
    pub state: SearchQuery,
    /// "All", then A–Z (the order of the mobile row).
    pub letters: Vec<LetterLink>,
    /// The domains in name order.
    pub domains: Vec<DomainOption<'a>>,
    /// The results.
    pub results: Results<'a>,
}

/// A number as `toLocaleString("en-US")` writes it: `1,356`.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

fn card<'a>(entry: EntryView<'a>) -> Card<'a> {
    let mut english = entry
        .english
        .iter()
        .take(3)
        .copied()
        .collect::<Vec<_>>()
        .join(" · ");
    if entry.english.len() > 3 {
        english.push_str(" …");
    }
    let domain = entry.domain.map(|name| {
        if name.chars().count() > 30 {
            let cut: String = name.chars().take(28).collect();
            cut + "…"
        } else {
            name.to_owned()
        }
    });
    Card {
        entry,
        english,
        domain,
    }
}

/// The results of a state.
pub fn results<'a>(index: &'a Index, state: &SearchQuery) -> Results<'a> {
    let letter = state.active_letter().map(String::from);
    let ask = Ask {
        q: &state.q,
        letter: letter.as_deref(),
        domain: Some(state.domain.as_str()).filter(|d| !d.is_empty()),
        page: state.page,
        limit: i64::from(DEFAULT_LIMIT),
    };
    let ResultsView {
        entries,
        total,
        page,
        limit,
    } = view::search(index, &ask);

    let mut meta = match total {
        0 => "no results".to_owned(),
        1 => "1 entry".to_owned(),
        n => format!("{} entries", thousands(n)),
    };
    if state.searching() {
        meta.push_str(&format!(" for \"{}\"", state.q));
    } else if let Some(l) = letter.as_deref() {
        meta.push_str(&format!(" · {l}"));
    }
    if !state.domain.is_empty() {
        meta.push_str(&format!(" · {}", state.domain));
    }

    let pages = total.div_ceil(limit as usize) as u64;
    // A page after the last (any number in the address): back to the last.
    let after = pages > 0 && page > pages;
    let empty = entries.is_empty().then(|| match () {
        _ if after => format!("No terms on this page. The last page is {pages}."),
        _ if state.q.is_empty() => "No terms found.".to_owned(),
        _ => format!("No terms found for \"{}\".", state.q),
    });
    let pager = (pages > 1 || after).then(|| {
        let at = |p: u64| state.with_page(i64::try_from(p).unwrap_or(1)).href("/");
        Pager {
            prev: (page > 1).then(|| at(page.min(pages + 1) - 1)),
            next: (page < pages).then(|| at(page + 1)),
            label: match after {
                true => format!("– / {pages}"),
                false => format!("{page} / {pages}"),
            },
        }
    });
    Results {
        meta,
        cards: entries.into_iter().map(card).collect(),
        empty,
        pager,
    }
}

/// The search page of a state.
pub fn home<'a>(index: &'a Index, state: SearchQuery) -> Home<'a> {
    let active = state.active_letter();
    let letters = std::iter::once(None)
        .chain(('A'..='Z').map(Some))
        .map(|l| LetterLink {
            label: l.map_or_else(|| "All".to_owned(), String::from),
            value: l.map(String::from).unwrap_or_default(),
            href: state.with_letter(l).href("/"),
            active: l == active,
        })
        .collect();
    let domains = view::domain_names(index)
        .into_iter()
        .map(|name| DomainOption {
            name,
            selected: name == state.domain,
        })
        .collect();
    let results = results(index, &state);
    Home {
        state,
        letters,
        domains,
        results,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::test_index;

    #[test]
    fn numbers_have_thousands_separators() {
        let cases = [
            (0, "0"),
            (999, "999"),
            (1356, "1,356"),
            (1_234_567, "1,234,567"),
        ];
        for (n, want) in cases {
            assert_eq!(thousands(n), want);
        }
    }

    #[test]
    fn the_result_line_says_what_is_shown() {
        let index = test_index();
        let all = results(index, &SearchQuery::parse(""));
        assert_eq!(all.meta, "1,356 entries");
        let pager = all.pager.clone().unwrap_or_else(|| panic!("no pager"));
        assert_eq!(pager.label, "1 / 68");
        assert_eq!(
            (pager.prev, pager.next.as_deref()),
            (None, Some("/?page=2"))
        );
        let search = results(index, &SearchQuery::parse("q=computer"));
        assert!(
            search.meta.ends_with(" for \"computer\""),
            "{}",
            search.meta
        );
        let browse = results(index, &SearchQuery::parse("letter=k&page=2"));
        assert!(browse.meta.ends_with(" · K"), "{}", browse.meta);
        let none = results(index, &SearchQuery::parse("q=%21%21%21"));
        assert_eq!(none.meta, "no results for \"!!!\"");
        assert_eq!(none.empty.as_deref(), Some("No terms found for \"!!!\"."));
        assert!(none.pager.is_none() && none.cards.is_empty());
    }

    #[test]
    fn a_page_after_the_last_leads_back_to_the_last() {
        let index = test_index();
        for (query, prev, last) in [
            ("page=99999999999999999999", "/?page=68", 68),
            ("letter=b&page=3", "/?letter=B", 1),
        ] {
            let r = results(index, &SearchQuery::parse(query));
            let pager = r.pager.unwrap_or_else(|| panic!("no pager for {query}"));
            assert_eq!(pager.prev.as_deref(), Some(prev), "{query}");
            assert_eq!((pager.next, pager.label), (None, format!("– / {last}")));
            let empty = format!("No terms on this page. The last page is {last}.");
            assert_eq!(r.empty, Some(empty));
        }
    }

    #[test]
    fn cards_cut_long_lists_and_names() {
        let index = test_index();
        let all = results(index, &SearchQuery::parse(""));
        for c in &all.cards {
            assert!(c.english.split(" · ").count() <= 3);
            if let Some(d) = &c.domain {
                assert!(d.chars().count() <= 30);
            }
        }
        let long = card(EntryView {
            english: vec!["a", "b", "c", "d"],
            domain: Some("Ikoranabuhanga rya mudasobwa n’itumanaho"),
            ..view::find(index, "rcha-it-000988").unwrap_or_else(|| panic!("entry"))
        });
        assert_eq!(long.english, "a · b · c …");
        assert_eq!(
            long.domain.as_deref(),
            Some("Ikoranabuhanga rya mudasobwa…")
        );
    }

    #[test]
    fn letters_keep_the_domain_and_clear_the_query() {
        let index = test_index();
        let page = home(index, SearchQuery::parse("q=x&domain=D&letter=B"));
        assert_eq!(page.letters.len(), 27);
        assert_eq!(page.letters[0].label, "All");
        assert!(page.letters[0].active, "a search shows All as active");
        assert_eq!(page.letters[2].href, "/?letter=B&domain=D");
        let browse = home(index, SearchQuery::parse("letter=B"));
        assert!(browse.letters[2].active && !browse.letters[0].active);
        assert!(page.domains.iter().all(|d| !d.selected));
    }
}
