//! The key routes, the errors and the other replies. The key routes need a
//! key that the tests do not have, so their bodies come from the code of
//! today (`src/app/api/terms/**`, `src/app/api/domains/route.ts`): the same
//! `search()` and the same domain query as the internal routes, which the
//! recorded answers cover, and for `/api/terms/{id}` the row of the search
//! without `score`.

#![allow(
    clippy::unwrap_used,
    reason = "a test fails loudly on an unexpected error; that is the intent"
)]

use ink_core::{Dictionary, Index};
use ink_worker::routes::{Plan, Reply, Request, Route, answer, plan, respond, route_of};

const DICTIONARY: &str = include_str!("../../../data/dictionary.json");

fn index() -> Index {
    Index::new(Dictionary::from_json(DICTIONARY).unwrap())
}

fn request<'a>(method: &'a str, path: &'a str, query: &'a str) -> Request<'a> {
    Request {
        method,
        path,
        query,
        ..Request::default()
    }
}

const KEY_REQUIRED: &str = r#"{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}"#;
const KEY_INVALID: &str = r#"{"error":"Unauthorized","message":"Invalid or revoked API key."}"#;

#[test]
fn key_routes_answer_401_before_any_data_is_read() {
    for path in ["/api/terms", "/api/domains", "/api/terms/rcha-it-000988"] {
        let no_key = request("GET", path, "q=computer");
        let want = Plan::Reply(Reply {
            status: 401,
            body: KEY_REQUIRED.to_owned(),
        });
        assert_eq!(plan(&no_key), want, "{path}");
        let bearer = Request {
            authorization: Some("Bearer ink_live_abc"),
            ..no_key
        };
        let header = Request {
            x_api_key: Some("ink_live_abc"),
            ..no_key
        };
        for req in [bearer, header] {
            let Plan::Reply(reply) = plan(&req) else {
                panic!("{path} passed the key gate");
            };
            assert_eq!((reply.status, reply.body.as_str()), (401, KEY_INVALID));
        }
    }
}

#[test]
fn key_route_bodies_equal_the_internal_bodies() {
    let index = index();
    for query in [
        "q=computer",
        "letter=b&page=2&limit=7",
        "limit=500",
        "page=abc",
    ] {
        let internal = respond(&request("GET", "/api/internal/terms", query), Some(&index));
        let legacy = answer(&Route::Terms(query.to_owned()), Some(&index));
        assert_eq!(legacy, internal, "{query}");
    }
    let internal = respond(&request("GET", "/api/internal/domains", ""), Some(&index));
    assert_eq!(answer(&Route::Domains, Some(&index)), internal);
    // `/api/terms` passes `limit` to search() without `Math.min(…, 100)`;
    // search() caps it at 100 the same way.
    let legacy = answer(&Route::Terms("limit=500".to_owned()), Some(&index));
    assert!(
        legacy
            .body
            .ends_with(r#","total":1356,"page":1,"limit":100}"#)
    );
}

#[test]
fn one_entry_is_the_search_row_without_score() {
    let index = index();
    let found = answer(&Route::Term("rcha-it-000988".to_owned()), Some(&index));
    assert_eq!(found.status, 200);
    let search = respond(
        &request("GET", "/api/internal/terms", "q=Mudasobwa&limit=1"),
        Some(&index),
    );
    let row_start = search.body.find("{\"entry_id\"").unwrap();
    let score = search.body.find(",\"score\":").unwrap();
    assert_eq!(found.body, format!("{}}}", &search.body[row_start..score]));
    assert!(
        found
            .body
            .starts_with(r#"{"entry_id":"rcha-it-000988","headword_kin":"Mudasobwa","#)
    );
    assert!(
        found
            .body
            .ends_with(r#""domain_name":"Ikoranabuhanga rya mudasobwa"}"#)
    );

    let missing = answer(&Route::Term("rcha-it-999999".to_owned()), Some(&index));
    assert_eq!(
        (missing.status, missing.body.as_str()),
        (404, r#"{"error":"Entry not found"}"#)
    );
}

#[test]
fn the_entry_id_is_decoded_from_the_path() {
    let term = |id: &str| Some((Route::Term(id.to_owned()), true));
    assert_eq!(
        route_of("/api/terms/rcha%2Dit-000988", ""),
        term("rcha-it-000988")
    );
    assert_eq!(route_of("/api/terms/%E2%80%99", ""), term("’"));
    assert_eq!(route_of("/api/terms/%FF", ""), term("\u{FFFD}"));
    assert_eq!(route_of("/api/terms/a/b", ""), None);
    assert_eq!(route_of("/api/terms/", ""), None);
    assert_eq!(
        route_of("/api/internal/terms", "q=a"),
        Some((Route::Terms("q=a".to_owned()), false))
    );
}

#[test]
fn a_failed_load_gives_the_generic_500_of_the_route() {
    let cases = [
        ("/api/internal/terms", r#"{"error":"Search failed"}"#),
        (
            "/api/internal/domains",
            r#"{"error":"Failed to fetch domains"}"#,
        ),
    ];
    for (path, body) in cases {
        let reply = respond(&request("GET", path, "q=x"), None);
        assert_eq!((reply.status, reply.body.as_str()), (500, body));
    }
    let reply = answer(&Route::Term("x".to_owned()), None);
    assert_eq!(reply.body, r#"{"error":"Failed to fetch entry"}"#);
}

#[test]
fn other_paths_and_methods() {
    let index = index();
    let get = |method, path| respond(&request(method, path, ""), Some(&index));
    assert_eq!(get("GET", "/").status, 404);
    assert_eq!(get("GET", "/api/internal/terms/").status, 404);
    assert_eq!(get("GET", "/api/internal/terms").status, 200);
    assert_eq!(get("HEAD", "/api/internal/domains").status, 200);
    let post = get("POST", "/api/internal/terms");
    assert_eq!(
        (post.status, post.body.as_str()),
        (405, r#"{"error":"Method not allowed"}"#)
    );
    assert_eq!(get("POST", "/nowhere").status, 404);
}
