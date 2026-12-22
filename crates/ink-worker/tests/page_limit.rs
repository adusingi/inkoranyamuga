//! The site limit of the web pages (map decision N2): 300 requests a
//! minute for one client, and the 429 page.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;

use fakes::{Limiter, block_on};
use ink_worker::caller;
use ink_worker::pages::{self, CSP, PageRequest};

fn request(path: &str) -> PageRequest<'_> {
    PageRequest {
        method: "GET",
        path,
        query: "",
        origin: "http://localhost:8791",
    }
}

#[test]
fn a_client_has_300_page_requests_a_minute() {
    let counter = Limiter::default();
    for _ in 0..300 {
        assert_eq!(
            block_on(caller::page(&counter, Some("203.0.113.1"))),
            Ok(())
        );
    }
    assert_eq!(
        block_on(caller::page(&counter, Some("203.0.113.1"))),
        Err(60)
    );
    assert_eq!(
        block_on(caller::page(&counter, Some("203.0.113.2"))),
        Ok(())
    );
    // The pages count at the outer level of the API: one budget per client.
    assert_eq!(
        counter.count_of(caller::SITE.name(), "client:203.0.113.1"),
        301
    );
}

#[test]
fn a_refused_page_is_an_html_429_with_the_security_headers() {
    for path in ["/", "/results", "/about"] {
        let reply = pages::too_many(&request(path), 60);
        assert_eq!(reply.status, 429, "{path}");
        let header = |name| {
            reply
                .headers
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| *v)
        };
        assert_eq!(header("retry-after"), Some("60"));
        assert_eq!(header("cache-control"), Some("no-store"));
        assert_eq!(header("content-security-policy"), Some(CSP));
        assert_eq!(header("x-frame-options"), Some("DENY"));
        assert!(header("content-type").unwrap().starts_with("text/html"));
        assert!(reply.body.contains("Too many requests"), "{path}");
    }
    let short = pages::too_many(&request("/about"), 10);
    assert!(short.headers.contains(&("retry-after", "10")));
}

#[test]
fn the_sixth_contact_message_of_a_client_in_a_minute_is_refused() {
    let counter = Limiter::default();
    for _ in 0..5 {
        assert_eq!(
            block_on(caller::contact(&counter, Some("203.0.113.7"))),
            Ok(())
        );
    }
    assert_eq!(
        block_on(caller::contact(&counter, Some("203.0.113.7"))),
        Err(60)
    );
    assert_eq!(
        block_on(caller::contact(&counter, Some("203.0.113.8"))),
        Ok(())
    );
}

#[test]
fn the_eleventh_sign_in_request_of_a_client_in_a_minute_is_refused() {
    let counter = Limiter::default();
    for _ in 0..10 {
        assert_eq!(
            block_on(caller::sign_in(&counter, Some("203.0.113.7"))),
            Ok(())
        );
    }
    assert_eq!(
        block_on(caller::sign_in(&counter, Some("203.0.113.7"))),
        Err(60)
    );
    assert_eq!(
        block_on(caller::sign_in(&counter, Some("203.0.113.8"))),
        Ok(())
    );
}
