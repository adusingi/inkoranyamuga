//! The web pages, rendered natively from `data/dictionary.json`: status,
//! headers, the content security policy, escaping, and the numbers on the
//! pages. The pages to browse: tests/browse_pages.rs.

mod page_host;

use std::rc::Rc;

use ink_core::{Dictionary, Index};
use ink_worker::pages::{CSP, terms_count};
use page_host::{ORIGIN, get, get_with, header, index};

/// Every page of the site, with one entry and one search.
const PAGES: [&str; 39] = [
    "/",
    "/?q=mudasobwa",
    "/?letter=K&page=2",
    "/results?q=network",
    "/entry/rcha-it-000988",
    "/about",
    "/contact",
    "/contact?mode=api-key-rotation&email=a%40b.c",
    "/entry/rcha-it-001190/suggest",
    "/get-api-key",
    "/guide",
    "/guide/jobs/check-a-translation-file",
    "/guide/jobs/find-a-term",
    "/guide/jobs/make-a-word-list",
    "/guide/jobs/check-terms-in-ci",
    "/guide/jobs/suggest-terms-in-a-text-field",
    "/guide/jobs/explain-a-concept-to-a-class",
    "/guide/start",
    "/guide/api-key",
    "/guide/rest-api",
    "/guide/connect-an-agent",
    "/guide/check-a-translation",
    "/guide/explain-a-concept",
    "/guide/suggest-while-typing",
    "/api-docs",
    "/api-docs/reference/authentication",
    "/api-docs/reference/rate-limits",
    "/api-docs/reference/errors",
    "/api-docs/reference/changelog",
    "/api-docs/reference/agents",
    "/api-docs/reference/legacy",
    "/api-docs/reference/list-terms",
    "/api-docs/reference/get-term",
    "/api-docs/reference/search-terms",
    "/api-docs/reference/translate-term",
    "/api-docs/reference/find-terms",
    "/api-docs/reference/check-translation",
    "/api-docs/reference/suggest-terms",
];

#[test]
fn every_page_answers_with_the_security_headers_and_no_inline_code() {
    for target in PAGES
        .iter()
        .chain(["/api-docs/reference/list-domains"].iter())
    {
        let reply = get(target);
        assert_eq!(reply.status, 200, "{target}");
        assert_eq!(
            header(&reply, "content-security-policy"),
            Some(CSP),
            "{target}"
        );
        assert_eq!(header(&reply, "x-content-type-options"), Some("nosniff"));
        assert_eq!(
            header(&reply, "content-type"),
            Some("text/html; charset=utf-8")
        );
        let html = reply.body.to_lowercase();
        // The policy allows no inline script and no inline style.
        assert!(!html.contains(" style="), "{target} has a style attribute");
        assert!(!html.contains("<style"), "{target} has a style element");
        assert!(!html.contains("javascript:"), "{target}");
        for (i, _) in html.match_indices("<script") {
            let tag = &html[i..i + html[i..].find('>').unwrap_or(0)];
            assert!(
                tag.contains(" src=\"/assets/js/"),
                "{target}: inline script {tag}"
            );
        }
        for attr in [" onclick=", " onload=", " onerror=", " oninput="] {
            assert!(!html.contains(attr), "{target} has {attr}");
        }
    }
}

#[test]
fn every_full_page_has_title_description_canonical_and_the_start_script_first() {
    for target in PAGES.iter().filter(|t| !t.starts_with("/results")) {
        let html = get(target).body;
        assert!(
            html.starts_with("<!doctype html>\n<html lang=\"en\" data-font-size=\"large\">"),
            "{target}"
        );
        assert!(
            html.contains("<title>") && html.contains("<meta name=\"description\" content=\""),
            "{target}"
        );
        assert!(
            html.contains(&format!("<link rel=\"canonical\" href=\"{ORIGIN}/")),
            "{target}"
        );
        // The start script is blocking and comes before the style sheets
        // and the body: a stored text size never jumps.
        let start = html.find("/assets/js/start.js").unwrap_or(usize::MAX);
        let style = html.find("rel=\"stylesheet\"").unwrap_or(0);
        let body = html.find("<body>").unwrap_or(0);
        assert!(start < style && start < body, "{target}");
        let tag = &html[html[..start].rfind('<').unwrap_or(0)..start];
        assert!(!tag.contains("defer") && !tag.contains("async"), "{target}");
        assert!(
            html.contains("Independent project, not affiliated with RCHA."),
            "{target}"
        );
    }
}

#[test]
fn titles_and_descriptions_follow_the_page() {
    let entry = get("/entry/rcha-it-000988").body;
    assert!(entry.contains("<title>Mudasobwa — Inkoranyamuga</title>"));
    assert!(
        get("/about")
            .body
            .contains("<title>About — Inkoranyamuga</title>")
    );
    assert!(
        get("/api-docs/reference/legacy")
            .body
            .contains("<title>Legacy Routes — Inkoranyamuga API</title>")
    );
}

#[test]
fn data_is_escaped() {
    let json = r#"[{"entry_id":"x-1","headword_kin":"<script>alert(1)</script>",
        "english_terms":["\"><img src=x onerror=alert(2)>"],"french_terms":["l'été & co"],
        "domain":"<b>D</b>","definition_kin":"</p><p>"}]"#;
    let evil = Rc::new(Index::new(
        Dictionary::from_json(json).unwrap_or_else(|e| panic!("{e}")),
    ));
    for target in [
        "/entry/x-1",
        "/?q=alert",
        "/results?q=%3Cscript%3E",
        "/?domain=%3Cb%3E",
    ] {
        let html = get_with("GET", target, Some(&evil)).body;
        assert!(!html.contains("<script>alert"), "{target}");
        assert!(!html.contains("<img src=x"), "{target}");
        assert!(!html.contains("<b>D</b>"), "{target}");
    }
    // The mark of the typed text is made of escaped parts.
    let marked = get_with("GET", "/results?q=%3Cscript%3E", Some(&evil)).body;
    assert!(
        marked.contains("<mark>&#60;script&#62;</mark>")
            || marked.contains("<mark>&lt;script&gt;</mark>"),
        "{marked}"
    );
    let entry = get_with("GET", "/entry/x-1", Some(&evil)).body;
    assert!(
        entry.contains("&#60;script&#62;alert(1)&#60;/script&#62;")
            || entry.contains("&lt;script&gt;")
    );
}

#[test]
fn numbers_on_the_pages_come_from_the_data_and_the_limits() {
    let count = terms_count(&index());
    assert!(get("/about").body.contains(&format!(
        "This dictionary contains {count} Kinyarwanda IT terms"
    )));
    assert!(get("/").body.contains(&format!("{count} terms")));
    let limits = get("/api-docs/reference/rate-limits").body;
    for n in [
        "<strong class=\"strong\">30</strong>",
        "<strong class=\"strong\">120</strong>",
    ] {
        assert!(limits.contains(n), "{n}");
    }
    let domains = get("/api-docs/reference/list-domains").body;
    assert_eq!(
        domains
            .matches("&#34;name&#34;")
            .count()
            .max(domains.matches("&quot;name&quot;").count()),
        19
    );
}
