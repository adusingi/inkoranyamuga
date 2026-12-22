//! The web pages: server-rendered HTML with askama, the same look as the
//! Next.js app, and a small script (`public/assets/js`).
//!
//! | Path | Page |
//! | --- | --- |
//! | `/` | search and browse; works without script (GET form, links) |
//! | `/results` | the result part of `/`, which the search script fetches |
//! | `/entry/{id}` | one entry |
//! | `/about`, `/contact`, `/get-api-key` | text pages; the forms work in ticket 05 |
//! | `/api-docs`, `/api-docs/reference/{page}` | the API pages |
//! | `/sitemap.xml`, `/robots.txt` | for search engines |
//! | any other path outside `/api/` and the agent surface | the 404 page |
//!
//! Like [`crate::routes`], a request is first planned ([`route`]); the
//! glue loads the dictionary only when [`Page::needs_index`] says so,
//! then [`render`] makes the answer.

pub mod account;
mod answers;
mod assets;
pub mod contact_view;
#[cfg(test)]
pub(crate) mod contrast;
mod doc_render;
mod docs;
mod endpoints;
mod facts;
mod headers;
mod home;
pub mod keys_view;
mod layout;
mod legacy_prose;
mod notice_view;
mod pretty;
mod prose;
mod query;
mod render;
mod seo;
mod snippets;
mod templates;
mod themes;
mod view;

pub use headers::CSP;
pub use render::{render, terms_count, too_many};

/// A page that a path names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    /// `/` with its query string.
    Home(String),
    /// `/results` with its query string.
    Results(String),
    /// `/entry/{id}`, the id decoded.
    Entry(String),
    /// `/about`.
    About,
    /// `/contact` with its query string.
    Contact(String),
    /// `/get-api-key`.
    GetApiKey,
    /// An API page.
    Doc(docs::Doc),
    /// `/sitemap.xml`.
    Sitemap,
    /// `/robots.txt`.
    Robots,
    /// Any other path: 404.
    NotFound,
    /// A method other than GET and HEAD: 405.
    MethodNotAllowed,
}

impl Page {
    /// Whether the page shows data of the dictionary.
    pub fn needs_index(&self) -> bool {
        !matches!(
            self,
            Self::GetApiKey | Self::Robots | Self::NotFound | Self::MethodNotAllowed
        )
    }
}

/// The parts of a request that the pages read.
#[derive(Debug, Clone, Copy)]
pub struct PageRequest<'a> {
    /// The method as the client sent it.
    pub method: &'a str,
    /// The path, percent-encoded as in the URL.
    pub path: &'a str,
    /// The query string without `?`.
    pub query: &'a str,
    /// The site address, `https://host` (the base of absolute links).
    pub origin: &'a str,
}

/// A page answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageReply {
    /// The HTTP status.
    pub status: u16,
    /// The headers, security headers included.
    pub headers: Vec<(&'static str, &'static str)>,
    /// The body.
    pub body: String,
}

/// The page of a request, or `None` for a path of the API (`/api/…`),
/// which [`crate::routes`] answers, or of the agent surface (`/mcp`,
/// `/llms.txt`, …), which [`crate::surface`] answers for every method.
pub fn route(method: &str, path: &str, query: &str) -> Option<Page> {
    if path == "/api" || path.starts_with("/api/") || crate::surface::is_surface(path) {
        return None;
    }
    if method != "GET" && method != "HEAD" {
        return Some(Page::MethodNotAllowed);
    }
    let page = match path {
        "/" => Page::Home(query.to_owned()),
        "/results" => Page::Results(query.to_owned()),
        "/about" => Page::About,
        "/contact" => Page::Contact(query.to_owned()),
        "/get-api-key" => Page::GetApiKey,
        "/sitemap.xml" => Page::Sitemap,
        "/robots.txt" => Page::Robots,
        path => {
            if let Some(doc) = docs::doc_of(path) {
                Page::Doc(doc)
            } else if let Some(id) = path
                .strip_prefix("/entry/")
                .filter(|id| !id.is_empty() && !id.contains('/'))
            {
                let id = percent_encoding::percent_decode_str(id).decode_utf8_lossy();
                Page::Entry(id.into_owned())
            } else {
                Page::NotFound
            }
        }
    };
    Some(page)
}

/// The dictionary of `data/dictionary.json`, built once for the tests.
#[cfg(test)]
pub(crate) fn test_index() -> &'static ink_core::Index {
    use std::sync::OnceLock;
    static INDEX: OnceLock<ink_core::Index> = OnceLock::new();
    INDEX.get_or_init(test_build)
}

/// The dictionary of `data/dictionary.json` as the glue gives it, built
/// once for each test thread.
#[cfg(test)]
pub(crate) fn test_shared() -> std::rc::Rc<ink_core::Index> {
    thread_local! {
        static SHARED: std::rc::Rc<ink_core::Index> = std::rc::Rc::new(test_build());
    }
    SHARED.with(std::rc::Rc::clone)
}

#[cfg(test)]
fn test_build() -> ink_core::Index {
    let json = include_str!("../../../../data/dictionary.json");
    match ink_core::Dictionary::from_json(json) {
        Ok(dict) => ink_core::Index::new(dict),
        Err(e) => panic!("data/dictionary.json: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_name_pages_and_leave_the_api_alone() {
        assert_eq!(route("GET", "/api/terms", ""), None);
        assert_eq!(route("POST", "/api", ""), None);
        assert_eq!(route("GET", "/", "q=x"), Some(Page::Home("q=x".to_owned())));
        assert_eq!(route("HEAD", "/about", ""), Some(Page::About));
        assert_eq!(route("POST", "/contact", ""), Some(Page::MethodNotAllowed));
        assert_eq!(
            route("GET", "/entry/rcha%2Dit-000001", ""),
            Some(Page::Entry("rcha-it-000001".to_owned()))
        );
        for missing in [
            "/entry/",
            "/entry/a/b",
            "/nothing",
            "/api-docs/reference/x",
            "/about/",
        ] {
            assert_eq!(route("GET", missing, ""), Some(Page::NotFound), "{missing}");
        }
        assert!(matches!(route("GET", "/api-docs", ""), Some(Page::Doc(_))));
        assert!(!Page::GetApiKey.needs_index() && Page::About.needs_index());
    }
}
