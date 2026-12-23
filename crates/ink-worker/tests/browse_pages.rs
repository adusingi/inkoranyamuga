//! The pages to browse, rendered natively from `data/dictionary.json`:
//! the search without script, the result fragment, the error pages and the
//! sitemap.

mod page_host;

use ink_worker::pages::terms_count;
use page_host::{get, get_with, header, index};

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
    let entries = index().len();
    let all = get("/").body;
    assert!(all.contains(&format!("{} entries", terms_count(&index()))));
    assert!(all.contains("href=\"/?page=2\" rel=\"next\""));
    let second = get("/?page=2").body;
    let label = format!("2 / {}", entries.div_ceil(20));
    assert!(second.contains(&label) && second.contains("rel=\"prev\""));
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
fn the_sitemap_lists_every_entry() {
    let reply = get("/sitemap.xml");
    assert_eq!(
        header(&reply, "content-type"),
        Some("application/xml; charset=utf-8")
    );
    assert_eq!(reply.body.matches("/entry/").count(), index().len());
    assert!(
        get("/robots.txt")
            .body
            .contains("Sitemap: https://ink.test/sitemap.xml")
    );
}
