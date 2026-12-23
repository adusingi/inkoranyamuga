//! The web pages, rendered natively from `data/dictionary.json`: status,
//! headers, the content security policy, escaping, and the search without
//! script.

use std::rc::Rc;

use ink_core::{Dictionary, Index};
use ink_worker::account::message::{FORM, Typed};
use ink_worker::pages::message_view::{self, Outcome};
use ink_worker::pages::{self, CSP, PageReply, PageRequest};

const ORIGIN: &str = "https://ink.test";

/// The dictionary, built once for each test thread.
fn index() -> Rc<Index> {
    thread_local! {
        static INDEX: Rc<Index> = Rc::new(build());
    }
    INDEX.with(Rc::clone)
}

fn build() -> Index {
    let json = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/dictionary.json"
    ))
    .unwrap_or_else(|e| panic!("data/dictionary.json: {e}"));
    Index::new(Dictionary::from_json(&json).unwrap_or_else(|e| panic!("{e}")))
}

fn get_with(method: &str, target: &str, index: Option<&Rc<Index>>) -> PageReply {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    // The two GET pages of the account handler, as its glue draws them.
    let keys = forms::FormKeys::new(&[7; 32]).unwrap_or_else(|_| panic!("key"));
    let hidden = || {
        let stamp = keys
            .stamp(&FORM, 1_766_000_000)
            .unwrap_or_else(|_| panic!("stamp"));
        Some(message_view::hidden_fields(&stamp))
    };
    if let (Some(id), Some(index)) = (ink_worker::account::suggest_id(path), index) {
        let reply = message_view::suggest_page(
            ORIGIN,
            index,
            &id,
            Typed::default(),
            Outcome::Form,
            hidden(),
        );
        return reply.unwrap_or_else(|| panic!("{target}: no entry"));
    }
    match (method, path) {
        ("GET", "/contact") => {
            let count = index.map(|index| pages::terms_count(index));
            let (rotation, typed) = message_view::typed_from_query(query);
            return message_view::contact_page(
                ORIGIN,
                count,
                rotation,
                typed,
                Outcome::Form,
                hidden(),
            );
        }
        ("GET", "/get-api-key") => {
            return pages::account::sign_in_form(ORIGIN, 200, None, "", "/get-api-key");
        }
        _ => {}
    }
    let page =
        pages::route(method, path, query).unwrap_or_else(|| panic!("{target} is not a page"));
    let req = PageRequest {
        method,
        path,
        query,
        origin: ORIGIN,
    };
    pages::render(&page, &req, index)
}

fn get(target: &str) -> PageReply {
    get_with("GET", target, Some(&index()))
}

fn header<'a>(reply: &'a PageReply, name: &str) -> Option<&'a str> {
    reply
        .headers
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, v)| *v)
}

/// Every page of the site, with one entry and one search.
const PAGES: [&str; 21] = [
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
fn every_full_page_has_title_description_canonical_and_the_theme_script_first() {
    for target in PAGES.iter().filter(|t| !t.starts_with("/results")) {
        let html = get(target).body;
        assert!(
            html.starts_with("<!doctype html>\n<html lang=\"en\" data-theme=\"mobayilo\">"),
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
        // and the body: the theme never flashes.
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
    let entry = get_with("GET", "/entry/x-1", Some(&evil)).body;
    assert!(
        entry.contains("&#60;script&#62;alert(1)&#60;/script&#62;")
            || entry.contains("&lt;script&gt;")
    );
}

#[test]
fn search_works_without_script() {
    let html = get("/?q=mudasobwa").body;
    assert!(html.contains("<form id=\"search-form\" action=\"/\" method=\"get\" role=\"search\""));
    assert!(html.contains("name=\"q\" value=\"mudasobwa\""));
    assert!(html.contains("href=\"/entry/rcha-it-000988\""));
    assert!(html.contains("role=\"status\""), "the count is announced");
    // Letters are links that keep the domain; pages are links.
    let browse = get("/?letter=K&domain=Ikoranabuhanga%20rya%20mudasobwa").body;
    assert!(
        browse.contains("href=\"/?letter=B&#38;domain=Ikoranabuhanga+rya+mudasobwa\"")
            || browse.contains("href=\"/?letter=B&amp;domain=Ikoranabuhanga+rya+mudasobwa\"")
    );
    let all = get("/").body;
    assert!(all.contains("1,356 entries"));
    assert!(all.contains("href=\"/?page=2\" rel=\"next\""));
    let second = get("/?page=2").body;
    assert!(second.contains("2 / 68") && second.contains("rel=\"prev\""));
}

#[test]
fn the_fragment_has_the_result_line_and_is_not_indexed() {
    let reply = get("/results?q=mudasobwa");
    assert_eq!(header(&reply, "x-robots-tag"), Some("noindex"));
    assert!(
        reply
            .body
            .starts_with("<p class=\"results-meta\" data-meta hidden>")
    );
    assert!(!reply.body.contains("<html"));
}

#[test]
fn errors_have_their_pages() {
    let missing = get("/entry/rcha-it-999999");
    assert_eq!(missing.status, 404);
    assert!(missing.body.contains(">404</h1>"));
    assert_eq!(get("/no/such/page").status, 404);
    let post = get_with("POST", "/about", Some(&index()));
    assert_eq!(
        (post.status, header(&post, "allow")),
        (405, Some("GET, HEAD"))
    );
    // Without the dictionary: the pages that need it give 500, the others
    // still work.
    let down = get_with("GET", "/", None);
    assert_eq!(down.status, 500);
    assert!(down.body.contains("Try again"));
    assert_eq!(header(&down, "cache-control"), Some("no-store"));
    assert_eq!(get_with("GET", "/get-api-key", None).status, 200);
    assert_eq!(get_with("GET", "/robots.txt", None).status, 200);
}

#[test]
fn numbers_on_the_pages_come_from_the_data_and_the_limits() {
    assert!(
        get("/about")
            .body
            .contains("This dictionary contains 1,356 Kinyarwanda IT terms")
    );
    assert!(get("/").body.contains("1,356 terms"));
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

#[test]
fn the_sitemap_lists_every_entry() {
    let reply = get("/sitemap.xml");
    assert_eq!(
        header(&reply, "content-type"),
        Some("application/xml; charset=utf-8")
    );
    assert_eq!(reply.body.matches("/entry/").count(), 1356);
    assert!(
        get("/robots.txt")
            .body
            .contains("Sitemap: https://ink.test/sitemap.xml")
    );
}
