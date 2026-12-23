//! The data of the search page and of its result fragment: the words to
//! try, letters, domains, the result line, the cards and the pages.

use super::cards::{Card, card};
use super::facts::DEFAULT_LIMIT;
use super::query::SearchQuery;
use super::view::{self, Ask, ResultsView};
use ink_core::Index;

/// The words below the search bar ("Try:"). Each has an exact entry
/// (`every_word_to_try_has_an_exact_entry`).
pub const TRY: [&str; 7] = [
    "computer",
    "password",
    "software",
    "mot de passe",
    "logiciel",
    "mudasobwa",
    "blockchain",
];

/// One word to try: the word and the address of its search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TryLink {
    /// The word.
    pub word: &'static str,
    /// `/?q=…`.
    pub href: String,
}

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
    /// The words below the search bar.
    pub try_links: Vec<TryLink>,
    /// "All", then A–Z (the order of the mobile row).
    pub letters: Vec<LetterLink>,
    /// The domains in name order.
    pub domains: Vec<DomainOption<'a>>,
    /// The results.
    pub results: Results<'a>,
}

/// A number as `toLocaleString("en-US")` writes it: `12,345`.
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
        cards: entries.iter().map(|e| card(e, &state.q)).collect(),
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
    let try_links = TRY
        .iter()
        .map(|&word| TryLink {
            word,
            href: SearchQuery {
                q: word.to_owned(),
                page: 1,
                ..SearchQuery::default()
            }
            .href("/"),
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
        try_links,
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
            (12_345, "12,345"),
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
        assert_eq!(all.meta, format!("{} entries", thousands(index.len())));
        let pager = all.pager.clone().unwrap_or_else(|| panic!("no pager"));
        assert_eq!(pager.label, format!("1 / {}", index.len().div_ceil(20)));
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
        let pages = index.len().div_ceil(20);
        let last_page = format!("/?page={pages}");
        for (query, prev, last) in [
            ("page=99999999999999999999", last_page.as_str(), pages),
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
    fn every_word_to_try_has_an_exact_entry() {
        let index = test_index();
        let page = home(index, SearchQuery::parse(""));
        assert_eq!(page.try_links[3].href, "/?q=mot+de+passe");
        for word in TRY {
            let first = results(index, &SearchQuery::parse(&format!("q={word}")));
            let card = first
                .cards
                .first()
                .unwrap_or_else(|| panic!("{word}: no result"));
            let terms = std::iter::once(&card.headword)
                .chain(&card.english.items)
                .chain(&card.french.items);
            let exact = terms.into_iter().any(|parts| {
                let text: String = parts.iter().map(|p| p.text).collect();
                text.to_lowercase() == word && parts.iter().all(|p| p.mark)
            });
            assert!(exact, "{word}: the first result has no exact term");
        }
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
