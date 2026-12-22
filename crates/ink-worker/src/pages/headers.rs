//! The headers of every page: content type, cache, and the security
//! headers with a strict content security policy.
//!
//! The policy allows scripts, styles and fonts from this site only. No
//! page has an inline script or an inline style (the tests of
//! `tests/pages.rs` check every page), so the policy needs neither
//! `'unsafe-inline'` nor a nonce.

/// The content security policy of every page.
pub const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
     font-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; \
     base-uri 'none'; frame-ancestors 'none'";

/// How long a browser or the edge may keep a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cache {
    /// Pages from the dictionary: five minutes. A new data version comes
    /// with a deploy (crate README), so a short time is enough.
    Public,
    /// Error pages, and pages with a form.
    NoStore,
}

/// The type of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `text/html`.
    Html,
    /// `application/xml` (`sitemap.xml`).
    Xml,
    /// `text/plain` (`robots.txt`).
    Text,
}

/// The headers of a page, as name and value.
pub fn headers(kind: Kind, cache: Cache, indexable: bool) -> Vec<(&'static str, &'static str)> {
    let mut out = vec![
        (
            "content-type",
            match kind {
                Kind::Html => "text/html; charset=utf-8",
                Kind::Xml => "application/xml; charset=utf-8",
                Kind::Text => "text/plain; charset=utf-8",
            },
        ),
        (
            "cache-control",
            match cache {
                Cache::Public => "public, max-age=300",
                Cache::NoStore => "no-store",
            },
        ),
        ("content-security-policy", CSP),
        ("x-content-type-options", "nosniff"),
        ("referrer-policy", "strict-origin-when-cross-origin"),
        ("x-frame-options", "DENY"),
        ("cross-origin-opener-policy", "same-origin"),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=()",
        ),
        (
            "strict-transport-security",
            "max-age=31536000; includeSubDomains",
        ),
    ];
    if !indexable {
        out.push(("x-robots-tag", "noindex"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policy_allows_no_inline_code_and_nothing_from_elsewhere() {
        assert!(!CSP.contains("unsafe"));
        assert!(!CSP.contains("http"));
        assert!(!CSP.contains('*'));
        for directive in ["default-src 'none'", "script-src 'self'", "base-uri 'none'"] {
            assert!(CSP.contains(directive), "{directive}");
        }
    }

    #[test]
    fn every_page_has_the_security_headers() {
        let h = headers(Kind::Html, Cache::Public, true);
        let get = |name: &str| h.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        assert_eq!(get("content-security-policy"), Some(CSP));
        assert_eq!(get("x-content-type-options"), Some("nosniff"));
        assert_eq!(get("content-type"), Some("text/html; charset=utf-8"));
        assert_eq!(get("x-robots-tag"), None);
        let hidden = headers(Kind::Html, Cache::NoStore, false);
        assert!(hidden.contains(&("x-robots-tag", "noindex")));
        assert!(hidden.contains(&("cache-control", "no-store")));
    }
}
