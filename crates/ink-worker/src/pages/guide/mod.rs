//! The guide (`/guide/...`): first the jobs of people who localise
//! software ([`jobs`]: one line for a coding agent, which follows
//! `/setup.md`, and a real answer), then "Do it yourself": numbered pages
//! that take a reader from the first search to an agent that uses the
//! dictionary.
//!
//! [`PAGES`] is the one list of the guide. The jobs, the menu, its
//! numbers, "Back", "Next" and the sitemap all come from it, so a new page
//! is a new entry of [`list`], its module and its template. The boxes are made by the
//! code of the tools ([`boxes`]) and recorded ([`source`]), so a page needs
//! no dictionary; `scripts/e2e_guide.py` runs each command of a page against
//! a local Worker and compares the answer.

mod api_key;
pub(crate) mod boxes;
mod check;
mod connect;
mod cut;
mod explain;
mod job_answers;
mod job_page;
#[cfg(test)]
mod job_tests;
mod jobs;
mod list;
#[cfg(test)]
mod page_tests;
mod programs;
mod recorded;
mod render;
mod rest_api;
pub mod setup;
mod source;
mod start;
mod suggest;

pub use list::{Entry, Guide, PAGES, Part};
pub use render::guide_page;
#[cfg(test)]
use render::guide_page_with;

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

/// The pages of `part`, in order.
pub fn part(part: Part) -> impl Iterator<Item = &'static Entry> {
    PAGES.iter().filter(move |e| e.part == part)
}

/// The menu of the part of `active`, with `active` marked.
pub fn menu(active: Guide) -> Vec<MenuItem> {
    part(entry(active).part)
        .enumerate()
        .map(|(i, e)| MenuItem {
            number: i + 1,
            href: e.href,
            title: e.title,
            active: e.page == active,
        })
        .collect()
}

/// The page before `page` in its part, if any.
pub fn back(page: Guide) -> Option<&'static Entry> {
    let i = place(page);
    i.checked_sub(1)
        .map(|j| &PAGES[j])
        .filter(|e| e.part == PAGES[i].part)
}

/// The page after `page` in its part, if any.
pub fn next(page: Guide) -> Option<&'static Entry> {
    PAGES
        .get(place(page) + 1)
        .filter(|e| e.part == entry(page).part)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_menu_back_and_next_follow_the_one_list_in_each_part() {
        for p in [Part::Job, Part::Own] {
            let all: Vec<Guide> = part(p).map(|e| e.page).collect();
            assert_eq!(all.len(), 7);
            for (i, &page) in all.iter().enumerate() {
                assert_eq!(guide_of(entry(page).href), Some(page));
                let menu = menu(page);
                assert_eq!(menu.len(), 7);
                let active: Vec<usize> =
                    menu.iter().filter(|m| m.active).map(|m| m.number).collect();
                assert_eq!(active, [i + 1]);
                assert_eq!(back(page).map(|e| e.page), i.checked_sub(1).map(|j| all[j]));
                assert_eq!(next(page).map(|e| e.page), all.get(i + 1).copied());
            }
        }
        let jobs: Vec<Part> = PAGES[..7].iter().map(|e| e.part).collect();
        assert_eq!(jobs, [Part::Job; 7], "the jobs come first");
        assert_eq!(PAGES[0].href, "/guide");
        assert_eq!(entry(Guide::Start).href, "/guide/start");
        assert_eq!(
            back(Guide::Start),
            None,
            "Start is the first page of Do it yourself"
        );
        assert_eq!(next(Guide::Class), None);
        assert_eq!(guide_of("/guide/"), None);
        assert_eq!(menu(Guide::Explain)[5].title, "Explain a concept");
    }

    #[test]
    fn every_address_is_unique_and_a_job_has_its_own_address() {
        let mut hrefs: Vec<&str> = PAGES.iter().map(|e| e.href).collect();
        hrefs.sort_unstable();
        hrefs.dedup();
        assert_eq!(hrefs.len(), PAGES.len());
        for e in part(Part::Job).skip(1) {
            assert!(e.href.starts_with("/guide/jobs/"), "{}", e.href);
            assert!(!e.href.contains('?'), "{}", e.href);
        }
    }

    #[test]
    fn a_lead_says_what_the_reader_gets_in_two_sentences_at_most() {
        for e in PAGES {
            assert!(e.lead.matches(". ").count() <= 1, "{}", e.href);
            assert!(e.lead.ends_with('.'), "{}", e.href);
            assert!(e.lead.len() <= 200, "{}: a search engine cuts it", e.href);
            assert_eq!(e.head.is_some(), e.part == Part::Job, "{}", e.href);
        }
        let first = PAGES[0];
        assert!(first.lead.starts_with("Localisation"));
        let american = PAGES
            .iter()
            .filter(|e| e.lead.contains("localization"))
            .count();
        assert_eq!(american, 1, "one mention of the American spelling");
    }
}
