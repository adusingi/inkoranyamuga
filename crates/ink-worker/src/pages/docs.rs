//! The API pages: their addresses and the side menu. The endpoint pages
//! are in [`super::endpoints`], the drawn parts in [`super::snippets`].

/// One API page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doc {
    /// `/api-docs`.
    Intro,
    /// `/api-docs/reference/authentication`.
    Authentication,
    /// `/api-docs/reference/rate-limits`.
    RateLimits,
    /// `/api-docs/reference/errors`.
    Errors,
    /// `/api-docs/reference/changelog`.
    Changelog,
    /// `/api-docs/reference/agents`: MCP, A2A, UTCP, the card, `llms.txt`.
    Agents,
    /// `/api-docs/reference/legacy`: `/api/terms*` and `/api/domains`.
    Legacy,
    /// One endpoint of `/api/v1`.
    Endpoint(Endpoint),
}

/// The endpoint pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endpoint {
    /// `list-terms`.
    ListTerms,
    /// `get-term`.
    GetTerm,
    /// `search-terms`.
    SearchTerms,
    /// `translate-term`.
    TranslateTerm,
    /// `list-domains`.
    ListDomains,
    /// `find-terms`.
    FindTerms,
    /// `check-translation`.
    CheckTranslation,
    /// `suggest-terms`.
    SuggestTerms,
}

/// One link of the side menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavItem {
    /// The address.
    pub href: &'static str,
    /// The text.
    pub label: &'static str,
    /// The HTTP method badge, for endpoints.
    pub method: Option<&'static str>,
    /// Whether it is the shown page.
    pub active: bool,
}

/// One group of the side menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavGroup {
    /// The title.
    pub title: &'static str,
    /// The links.
    pub items: Vec<NavItem>,
}

/// `(href, label, method, page)` of one API page.
type Item = (&'static str, &'static str, Option<&'static str>, Doc);

/// Every API page, by group.
const MENU: [(&str, &[Item]); 6] = [
    (
        "Getting Started",
        &[
            ("/api-docs", "Introduction", None, Doc::Intro),
            (
                "/api-docs/reference/authentication",
                "Authentication",
                None,
                Doc::Authentication,
            ),
            (
                "/api-docs/reference/rate-limits",
                "Rate Limits",
                None,
                Doc::RateLimits,
            ),
            ("/api-docs/reference/errors", "Errors", None, Doc::Errors),
            (
                "/api-docs/reference/changelog",
                "Changelog",
                None,
                Doc::Changelog,
            ),
        ],
    ),
    (
        "Terms",
        &[
            (
                "/api-docs/reference/list-terms",
                "List Terms",
                Some("GET"),
                Doc::Endpoint(Endpoint::ListTerms),
            ),
            (
                "/api-docs/reference/get-term",
                "Get Term Details",
                Some("GET"),
                Doc::Endpoint(Endpoint::GetTerm),
            ),
            (
                "/api-docs/reference/search-terms",
                "Search Terms",
                Some("GET"),
                Doc::Endpoint(Endpoint::SearchTerms),
            ),
            (
                "/api-docs/reference/translate-term",
                "Translate Term",
                Some("GET"),
                Doc::Endpoint(Endpoint::TranslateTerm),
            ),
        ],
    ),
    (
        "Domains",
        &[(
            "/api-docs/reference/list-domains",
            "List Domains",
            Some("GET"),
            Doc::Endpoint(Endpoint::ListDomains),
        )],
    ),
    (
        "Texts",
        &[
            (
                "/api-docs/reference/find-terms",
                "Find Terms",
                Some("POST"),
                Doc::Endpoint(Endpoint::FindTerms),
            ),
            (
                "/api-docs/reference/check-translation",
                "Check Translation",
                Some("POST"),
                Doc::Endpoint(Endpoint::CheckTranslation),
            ),
            (
                "/api-docs/reference/suggest-terms",
                "Suggest Terms",
                Some("GET"),
                Doc::Endpoint(Endpoint::SuggestTerms),
            ),
        ],
    ),
    (
        "Agents",
        &[(
            "/api-docs/reference/agents",
            "MCP, A2A and UTCP",
            None,
            Doc::Agents,
        )],
    ),
    (
        "Legacy",
        &[(
            "/api-docs/reference/legacy",
            "Legacy Routes",
            None,
            Doc::Legacy,
        )],
    ),
];

/// The page at `path`, if it is an API page.
pub fn doc_of(path: &str) -> Option<Doc> {
    MENU.iter()
        .flat_map(|(_, items)| items.iter())
        .find(|(href, ..)| *href == path)
        .map(|(.., doc)| *doc)
}

/// Every API page address (for `sitemap.xml`).
pub fn paths() -> impl Iterator<Item = &'static str> {
    MENU.iter()
        .flat_map(|(_, items)| items.iter().map(|(href, ..)| *href))
}

/// The side menu with `active` marked.
pub fn nav(active: Doc) -> Vec<NavGroup> {
    MENU.iter()
        .map(|(title, items)| NavGroup {
            title,
            items: items
                .iter()
                .map(|&(href, label, method, doc)| NavItem {
                    href,
                    label,
                    method,
                    active: doc == active,
                })
                .collect(),
        })
        .collect()
}

/// The title of a page, from the menu.
pub fn title(doc: Doc) -> &'static str {
    MENU.iter()
        .flat_map(|(_, items)| items.iter())
        .find(|(.., d)| *d == doc)
        .map_or("API Reference", |(_, label, ..)| *label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_one_address_and_the_old_addresses_stay() {
        let all: Vec<&str> = paths().collect();
        let mut unique = all.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(all.len(), unique.len());
        for old in [
            "/api-docs",
            "/api-docs/reference/authentication",
            "/api-docs/reference/rate-limits",
            "/api-docs/reference/errors",
            "/api-docs/reference/changelog",
            "/api-docs/reference/list-terms",
            "/api-docs/reference/get-term",
            "/api-docs/reference/search-terms",
            "/api-docs/reference/list-domains",
        ] {
            assert!(doc_of(old).is_some(), "{old} is gone");
        }
        assert_eq!(doc_of("/api-docs/reference/nothing"), None);
        let menu = nav(Doc::Legacy);
        let active: Vec<&str> = menu
            .iter()
            .flat_map(|g| &g.items)
            .filter(|i| i.active)
            .map(|i| i.href)
            .collect();
        assert_eq!(active, ["/api-docs/reference/legacy"]);
    }
}
