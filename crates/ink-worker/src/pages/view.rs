//! The page data of the dictionary. This is the ONLY page module that
//! reads `ink_core` types (`Index`, `EntryView`, `Domain`): the templates
//! get plain views, so a change of the stored form of an entry changes
//! this file only.

use ink_core::{EntryView as CoreEntry, Index, Order, SearchOptions};

/// One entry, as the templates show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryView<'a> {
    /// The public id, for example `rcha-it-000001`.
    pub entry_id: &'a str,
    /// The Kinyarwanda headword.
    pub headword: &'a str,
    /// The pronunciation, when the source has one.
    pub pronunciation: Option<&'a str>,
    /// A Kinyarwanda synonym, when the source has one.
    pub synonym: Option<&'a str>,
    /// The English terms, in source order.
    pub english: Vec<&'a str>,
    /// The French terms, in source order.
    pub french: Vec<&'a str>,
    /// The Kinyarwanda definition.
    pub definition: &'a str,
    /// The page of the publication.
    pub source_page: Option<i32>,
    /// The year of the publication.
    pub source_year: Option<i32>,
    /// The name of the domain.
    pub domain: Option<&'a str>,
}

/// One page of search or browse results.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultsView<'a> {
    /// The entries of this page.
    pub entries: Vec<EntryView<'a>>,
    /// The number of results on all pages.
    pub total: usize,
    /// The page number that was used, from 1.
    pub page: u64,
    /// The page size that was used.
    pub limit: u32,
}

/// What a results page asks for. A blank `q` browses; `letter` counts
/// only then.
#[derive(Debug, Clone, Copy, Default)]
pub struct Ask<'q> {
    /// The query.
    pub q: &'q str,
    /// One letter A–Z, or `None` for all.
    pub letter: Option<&'q str>,
    /// The domain name, or `None` for all.
    pub domain: Option<&'q str>,
    /// The page from 1.
    pub page: i64,
    /// The page size.
    pub limit: i64,
}

fn view<'a>(index: &'a Index, entry: CoreEntry<'a>) -> EntryView<'a> {
    EntryView {
        entry_id: entry.entry_id,
        headword: entry.headword_kin,
        pronunciation: entry.pronunciation,
        synonym: entry.synonym_kin,
        english: entry.english_terms.iter().collect(),
        french: entry.french_terms.iter().collect(),
        definition: entry.definition_kin,
        source_page: entry.source_page,
        source_year: entry.source_year,
        domain: index.domain(entry.domain_id).map(|d| &*d.name),
    }
}

fn core<'a>(index: &'a Index, entry_id: &str) -> Option<CoreEntry<'a>> {
    index.entries().find(|e| e.entry_id == entry_id)
}

/// The entry with this public id.
pub fn find<'a>(index: &'a Index, entry_id: &str) -> Option<EntryView<'a>> {
    Some(view(index, core(index, entry_id)?))
}

/// The results of [`Ask`]: the exact term first ([`Order::ExactFirst`]),
/// unlike `/api/internal/terms`.
pub fn search<'a>(index: &'a Index, ask: &Ask<'_>) -> ResultsView<'a> {
    let options = SearchOptions {
        domain: ask.domain,
        letter: ask.letter,
        page: Some(ask.page),
        limit: Some(ask.limit),
        order: Order::ExactFirst,
    };
    let page = index.search(ask.q, &options);
    ResultsView {
        entries: page.hits.iter().map(|h| view(index, h.entry)).collect(),
        total: page.total,
        page: page.page,
        limit: page.limit,
    }
}

/// The domain names in the order of `/api/internal/domains`.
pub fn domain_names(index: &Index) -> Vec<&str> {
    let mut names: Vec<&str> = index.domains().iter().map(|d| &*d.name).collect();
    names.sort_unstable();
    names
}

/// The numbers that the pages state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// Entries.
    pub entries: usize,
    /// Domains.
    pub domains: usize,
}

/// The [`Counts`] of the dictionary.
pub fn counts(index: &Index) -> Counts {
    Counts {
        entries: index.len(),
        domains: index.domains().len(),
    }
}

/// Every public entry id, in source order (for `sitemap.xml`).
pub fn entry_ids(index: &Index) -> Vec<&str> {
    index.entries().map(|e| e.entry_id).collect()
}

/// The first entry in source order (the example of the API pages).
pub fn first(index: &Index) -> Option<EntryView<'_>> {
    Some(view(index, index.entries().next()?))
}

/// Example answers of the API pages, made by the code of the routes
/// ([`crate::body`]), so the docs show what the API sends.
pub mod json {
    use ink_core::{Index, Order, SearchOptions};

    use crate::body;

    /// The body of `/api/terms/{id}` for `entry_id`.
    pub fn entry(index: &Index, entry_id: &str) -> Option<String> {
        Some(body::entry(index, &super::core(index, entry_id)?))
    }

    /// The body of `/api/terms?q={q}&limit={limit}`, in its legacy order.
    pub fn search(index: &Index, q: &str, limit: i64) -> String {
        let options = SearchOptions {
            limit: Some(limit),
            ..SearchOptions::new(Order::Similarity)
        };
        body::search_page(index, &index.search(q, &options))
    }

    /// The body of `/api/domains`.
    pub fn domains(index: &Index) -> String {
        body::domains(index.domains())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::test_index;

    #[test]
    fn an_entry_has_its_fields_and_its_domain_name() {
        let index = test_index();
        let found = find(index, "rcha-it-000988");
        let Some(e) = found else {
            panic!("no entry rcha-it-000988");
        };
        assert_eq!(e.headword, "Mudasobwa");
        assert_eq!(e.english, ["Computer"]);
        assert_eq!(e.french, ["Ordinateur"]);
        assert_eq!(e.pronunciation, Some("mudâsobwâ"));
        assert!(e.domain.is_some());
        assert!(find(index, "rcha-it-999999").is_none());
    }

    #[test]
    fn counts_and_domains_come_from_the_data() {
        let index = test_index();
        assert_eq!(
            counts(index),
            Counts {
                entries: index.entries().count(),
                domains: 19
            }
        );
        let names = domain_names(index);
        assert_eq!(names.len(), 19);
        assert!(names.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(entry_ids(index).len(), index.len());
    }

    #[test]
    fn search_gives_a_page_of_views() {
        let index = test_index();
        let ask = Ask {
            q: "computer",
            page: 1,
            limit: 20,
            ..Ask::default()
        };
        let page = search(index, &ask);
        assert_eq!(page.limit, 20);
        assert!(page.total > 0);
        assert_eq!(page.entries[0].headword, "Mudasobwa");
        let browse = search(
            index,
            &Ask {
                letter: Some("Z"),
                page: 1,
                limit: 20,
                ..Ask::default()
            },
        );
        assert!(browse.entries.iter().all(|e| e.headword.starts_with('Z')));
    }

    /// Ticket 11: the page puts the exact term first; the example body of
    /// the legacy API keeps the order of the old app.
    #[test]
    fn the_page_puts_the_exact_term_first_and_the_legacy_body_does_not() {
        let index = test_index();
        let ask = Ask {
            q: "password",
            page: 1,
            limit: 20,
            ..Ask::default()
        };
        assert_eq!(search(index, &ask).entries[0].headword, "Ijambo banga");
        let legacy = json::search(index, "password", 1);
        assert!(
            !legacy.contains(r#""headword_kin":"Ijambo banga""#),
            "{legacy}"
        );
    }
}
