//! The guide (`/guide/...`): numbered pages that take a reader from the
//! first search to an agent that uses the dictionary.
//!
//! [`PAGES`] is the one list of the guide. The menu, its numbers, "Back",
//! "Next" and the sitemap all come from it, so a new page is a new entry
//! here, its module of boxes and its template. The boxes are made by the
//! code of the tools ([`boxes`]) and recorded ([`source`]), so a page needs
//! no dictionary; `scripts/e2e_guide.py` runs each command of a page against
//! a local Worker and compares the answer.

mod api_key;
pub(crate) mod boxes;
mod check;
mod connect;
mod cut;
mod explain;
#[cfg(test)]
mod page_tests;
mod programs;
mod recorded;
mod render;
mod rest_api;
mod source;
mod start;
mod suggest;

pub use render::guide_page;
#[cfg(test)]
use render::guide_page_with;

/// One page of the guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guide {
    /// `/guide`.
    Start,
    /// `/guide/api-key`.
    ApiKey,
    /// `/guide/rest-api`.
    RestApi,
    /// `/guide/connect-an-agent`.
    Connect,
    /// `/guide/check-a-translation`.
    Check,
    /// `/guide/explain-a-concept`.
    Explain,
    /// `/guide/suggest-while-typing`.
    Suggest,
}

/// What the list says about one page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The page.
    pub page: Guide,
    /// The address.
    pub href: &'static str,
    /// The title: the menu, the `<h1>` and "Next".
    pub title: &'static str,
    /// The lead under the title: what the reader gets and how long it takes.
    pub lead: &'static str,
}

/// The pages of the guide, in order.
pub const PAGES: [Entry; 7] = [
    Entry {
        page: Guide::Start,
        href: "/guide",
        title: "Start",
        lead: "Find a word, read its entry, and get the same entry from a program. It takes five minutes, and you need no account.",
    },
    Entry {
        page: Guide::ApiKey,
        href: "/guide/api-key",
        title: "Get an API key",
        lead: "Sign in with your email address, make a free key, and keep it safe. It takes two minutes.",
    },
    Entry {
        page: Guide::RestApi,
        href: "/guide/rest-api",
        title: "Use the REST API",
        lead: "Search, translate and read an entry from a program in JavaScript or Python. It takes ten minutes.",
    },
    Entry {
        page: Guide::Connect,
        href: "/guide/connect-an-agent",
        title: "Connect your agent",
        lead: "Add the dictionary to your AI agent and ask it a first question. It takes five minutes, and you need no key to try it.",
    },
    Entry {
        page: Guide::Check,
        href: "/guide/check-a-translation",
        title: "Check a translation",
        lead: "Find the official terms in a text, and check them in its Kinyarwanda translation, with an agent or a program. It takes ten minutes.",
    },
    Entry {
        page: Guide::Explain,
        href: "/guide/explain-a-concept",
        title: "Explain a concept",
        lead: "Let an agent teach an IT concept with the official Kinyarwanda term, its definition and the page of the book. It takes five minutes.",
    },
    Entry {
        page: Guide::Suggest,
        href: "/guide/suggest-while-typing",
        title: "Suggest terms while a person types",
        lead: "Show official terms in a list under a text field while a person types. It takes ten minutes.",
    },
];

/// One link of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    /// The number of the page, from 1.
    pub number: usize,
    /// The address.
    pub href: &'static str,
    /// The title.
    pub title: &'static str,
    /// Whether it is the shown page.
    pub active: bool,
}

/// The page at `path`, if it is a page of the guide.
pub fn guide_of(path: &str) -> Option<Guide> {
    PAGES.iter().find(|e| e.href == path).map(|e| e.page)
}

/// Every address of the guide, in order (for `sitemap.xml`).
pub fn paths() -> impl Iterator<Item = &'static str> {
    PAGES.iter().map(|e| e.href)
}

/// The place of `page` in [`PAGES`]. Every [`Guide`] is in the list (a
/// test checks it).
fn place(page: Guide) -> usize {
    PAGES.iter().position(|e| e.page == page).unwrap_or(0)
}

/// The entry of `page`.
pub fn entry(page: Guide) -> &'static Entry {
    &PAGES[place(page)]
}

/// The menu with `active` marked.
pub fn menu(active: Guide) -> Vec<MenuItem> {
    PAGES
        .iter()
        .enumerate()
        .map(|(i, e)| MenuItem {
            number: i + 1,
            href: e.href,
            title: e.title,
            active: e.page == active,
        })
        .collect()
}

/// The page before `page`, if any.
pub fn back(page: Guide) -> Option<&'static Entry> {
    place(page).checked_sub(1).map(|i| &PAGES[i])
}

/// The page after `page`, if any.
pub fn next(page: Guide) -> Option<&'static Entry> {
    PAGES.get(place(page) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_back_and_next_follow_the_one_list() {
        let all = [
            Guide::Start,
            Guide::ApiKey,
            Guide::RestApi,
            Guide::Connect,
            Guide::Check,
            Guide::Explain,
            Guide::Suggest,
        ];
        assert_eq!(all.len(), PAGES.len());
        for (i, page) in all.into_iter().enumerate() {
            assert_eq!(PAGES[i].page, page, "every page once, in order");
            assert_eq!(guide_of(PAGES[i].href), Some(page));
            let menu = menu(page);
            let active: Vec<usize> = menu.iter().filter(|m| m.active).map(|m| m.number).collect();
            assert_eq!(active, [i + 1]);
            assert_eq!(back(page).map(|e| e.page), i.checked_sub(1).map(|j| all[j]));
            assert_eq!(next(page).map(|e| e.page), all.get(i + 1).copied());
        }
        assert_eq!(guide_of("/guide/"), None);
        assert_eq!(entry(Guide::Explain).title, "Explain a concept");
        assert_eq!(menu(Guide::Explain)[5].title, "Explain a concept");
    }

    #[test]
    fn a_lead_says_what_the_reader_gets_in_two_sentences_at_most() {
        for e in PAGES {
            assert!(e.lead.matches(". ").count() <= 1, "{}", e.href);
            assert!(e.lead.ends_with('.'), "{}", e.href);
        }
    }
}
