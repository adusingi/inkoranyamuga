//! The web pages: server-rendered HTML with askama, the same look as the
//! Next.js app, and a small script (`public/assets/js`).
//!
//! | Path | Page |
//! | --- | --- |
//! | `/` | search and browse; works without script (GET form, links) |
//! | `/results` | the result part of `/`, which the search script fetches |
//! | `/entry/{id}` | one entry |
//! | `/about` | a text page |
//! | `/contact`, `/entry/{id}/suggest`, `/get-api-key` | forms of the account handler ([`crate::account`]) |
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
mod message_outcome;
pub mod message_view;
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

/// A page that a path names. Its `Debug` shows the kind and the length of
/// a query or id, never the text.
#[derive(Clone, PartialEq, Eq)]
pub enum Page {
    /// `/` with its query string.
    Home(String),
    /// `/results` with its query string.
    Results(String),
    /// `/entry/{id}`, the id decoded.
    Entry(String),
    /// `/about`.
    About,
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
        !matches!(self, Self::Robots | Self::NotFound | Self::MethodNotAllowed)
    }
}

/// The parts of a request that the pages read. Its `Debug` shows the
/// method, the path and the length of the query only: a query can hold an
/// address or a sign-in token.
#[derive(Clone, Copy)]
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

/// A page answer. Its `Debug` shows the status, the header names and the
/// length of the body only: the body of the key page holds a new key.
#[derive(Clone, PartialEq, Eq)]
pub struct PageReply {
    /// The HTTP status.
    pub status: u16,
    /// The headers, security headers included.
    pub headers: Vec<(&'static str, &'static str)>,
    /// The body.
    pub body: String,
}

impl std::fmt::Debug for Page {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (kind, bytes) = match self {
            Self::Home(query) => ("Home", Some(query.len())),
            Self::Results(query) => ("Results", Some(query.len())),
            Self::Entry(id) => ("Entry", Some(id.len())),
            Self::About => ("About", None),
            Self::Doc(_) => ("Doc", None),
            Self::Sitemap => ("Sitemap", None),
            Self::Robots => ("Robots", None),
            Self::NotFound => ("NotFound", None),
            Self::MethodNotAllowed => ("MethodNotAllowed", None),
        };
        let mut out = f.debug_struct(kind);
        if let Some(bytes) = bytes {
            out.field("bytes", &bytes);
        }
        out.finish()
    }
}

impl std::fmt::Debug for PageRequest<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PageRequest")
            .field("method", &self.method)
            .field("path_bytes", &self.path.len())
            .field("query_bytes", &self.query.len())
            .field("origin", &self.origin)
            .finish()
    }
}

impl std::fmt::Debug for PageReply {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.headers.iter().map(|(name, _)| *name).collect();
        f.debug_struct("PageReply")
            .field("status", &self.status)
            .field("headers", &names)
            .field("body_bytes", &self.body.len())
            .finish()
    }
}

/// The page of a request, or `None` for a path of the API (`/api/…`),
/// which [`crate::routes`] answers, of the agent surface (`/mcp`,
/// `/llms.txt`, …), which [`crate::surface`] answers for every method, or
/// of the account handler (`/contact`, `/get-api-key`, `/sign-in…`), which
/// [`crate::account::route`] names for every method.
pub fn route(method: &str, path: &str, query: &str) -> Option<Page> {
    let api = path == "/api" || path.starts_with("/api/");
    if api || crate::surface::is_surface(path) || crate::account::route(method, path).is_some() {
        return None;
    }
    if method != "GET" && method != "HEAD" {
        return Some(Page::MethodNotAllowed);
    }
    let page = match path {
        "/" => Page::Home(query.to_owned()),
        "/results" => Page::Results(query.to_owned()),
        "/about" => Page::About,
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

/// The bytes that stay as they are in a path segment: the unreserved
/// characters of RFC 3986 (letters, digits, `-`, `.`, `_`, `~`).
const SEGMENT: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// The path of the page of entry `id`, `/entry/{id}`, with the id
/// percent-encoded, so that [`route`] gives the same id back.
pub fn entry_path(id: &str) -> String {
    format!(
        "/entry/{}",
        percent_encoding::utf8_percent_encode(id, SEGMENT)
    )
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
    fn debug_shows_no_query_no_id_and_no_body() {
        let secret = "ink_live_SECRETSECRETSECRETSECRETSECRET12";
        let query = format!("email=a%40example.org&token={secret}");
        let request = PageRequest {
            method: "GET",
            path: "/entry/x",
            query: &query,
            origin: "https://ink.test",
        };
        let reply = PageReply {
            status: 200,
            headers: vec![("cache-control", "no-store")],
            body: format!("<input value=\"{secret}\">"),
        };
        let page = Page::Home(query.clone());
        let entry = Page::Entry(secret.to_owned());
        for text in [
            format!("{request:?}"),
            format!("{reply:?}"),
            format!("{page:?}"),
            format!("{entry:?}"),
        ] {
            assert!(
                !text.contains("SECRET") && !text.contains("example"),
                "{text}"
            );
        }
        assert!(format!("{reply:?}").contains("cache-control"));
    }

    #[test]
    fn an_entry_path_gives_its_id_back() {
        assert_eq!(entry_path("rcha-it-000001"), "/entry/rcha-it-000001");
        for id in ["a\"><b>x</b>&'", "a b?c#d/e", "ü-1.2_3~"] {
            let path = entry_path(id);
            assert!(
                !path[7..].contains(['/', '?', '#', ' ', '<', '"']),
                "{path}"
            );
            assert_eq!(
                route("GET", &path, ""),
                Some(Page::Entry(id.to_owned())),
                "{path}"
            );
            let suggest = format!("{path}/suggest");
            assert_eq!(
                crate::account::suggest_id(&suggest).as_deref(),
                Some(id),
                "{suggest}"
            );
        }
    }

    #[test]
    fn paths_name_pages_and_leave_the_api_alone() {
        assert_eq!(route("GET", "/api/terms", ""), None);
        assert_eq!(route("POST", "/api", ""), None);
        assert_eq!(route("GET", "/", "q=x"), Some(Page::Home("q=x".to_owned())));
        assert_eq!(route("HEAD", "/about", ""), Some(Page::About));
        for (method, path) in [
            ("GET", "/contact"),
            ("POST", "/contact"),
            ("GET", "/get-api-key"),
            ("PUT", "/sign-in"),
        ] {
            assert_eq!(route(method, path, ""), None, "{method} {path}");
        }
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
        assert!(!Page::Robots.needs_index() && Page::About.needs_index());
    }
}
