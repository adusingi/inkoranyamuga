//! The routes of the Worker, without the Workers runtime: a request in, a
//! status and a JSON body out.
//!
//! | Route | Today (Next.js) | Here |
//! | --- | --- | --- |
//! | `GET /api/internal/terms` | `src/app/api/internal/terms/route.ts` | same body |
//! | `GET /api/internal/domains` | `src/app/api/internal/domains/route.ts` | same body |
//! | `GET /api/terms`, `/api/terms/{id}`, `/api/domains` | the same, behind `requireApiKey` | 401 until ticket 03 checks keys; the bodies are ready |

use ink_core::Index;

use crate::auth;
use crate::body;
use crate::params::TermsQuery;

/// A status and a JSON body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    /// The HTTP status.
    pub status: u16,
    /// The body; its type is always `application/json`.
    pub body: String,
}

impl Reply {
    fn ok(body: String) -> Self {
        Self { status: 200, body }
    }

    /// `{"error": message}` with a status.
    pub fn error(status: u16, message: &str) -> Self {
        Self {
            status,
            body: body::error(message),
        }
    }
}

/// The parts of a request that the routes read.
#[derive(Debug, Clone, Copy, Default)]
pub struct Request<'a> {
    /// The method as the client sent it.
    pub method: &'a str,
    /// The path, percent-encoded as in the URL.
    pub path: &'a str,
    /// The query string without `?`; empty when there is none.
    pub query: &'a str,
    /// The `Authorization` header.
    pub authorization: Option<&'a str>,
    /// The `X-API-Key` header.
    pub x_api_key: Option<&'a str>,
}

/// A route that needs the dictionary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// `/api/terms` and `/api/internal/terms`: search.
    Terms(String),
    /// `/api/terms/{id}`: one entry by its `entry_id` (decoded).
    Term(String),
    /// `/api/domains` and `/api/internal/domains`.
    Domains,
}

/// What a request needs: a reply now, or the dictionary first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// The reply, without the dictionary (not found, wrong method, no key).
    Reply(Reply),
    /// Load the dictionary, then [`answer`].
    Load(Route),
}

/// The route of a path, and whether it needs a key; `None` for a path
/// that no route has. The id of `/api/terms/{id}` is percent-decoded, as
/// Next.js gives it to the route.
pub fn route_of(path: &str, query: &str) -> Option<(Route, bool)> {
    Some(match path {
        "/api/internal/terms" => (Route::Terms(query.to_owned()), false),
        "/api/internal/domains" => (Route::Domains, false),
        "/api/terms" => (Route::Terms(query.to_owned()), true),
        "/api/domains" => (Route::Domains, true),
        path => {
            let id = path
                .strip_prefix("/api/terms/")
                .filter(|id| !id.is_empty() && !id.contains('/'))?;
            let id = percent_encoding::percent_decode_str(id).decode_utf8_lossy();
            (Route::Term(id.into_owned()), true)
        }
    })
}

/// Decides what a request needs. The key routes check the key before they
/// read any data, as `requireApiKey` does.
pub fn plan(req: &Request<'_>) -> Plan {
    let Some((route, needs_key)) = route_of(req.path, req.query) else {
        return Plan::Reply(Reply::error(404, "Not found"));
    };
    // HEAD is GET without the body; the glue drops the body.
    if req.method != "GET" && req.method != "HEAD" {
        return Plan::Reply(Reply::error(405, "Method not allowed"));
    }
    if needs_key && let Err(reply) = auth::require_api_key(req.authorization, req.x_api_key) {
        return Plan::Reply(reply);
    }
    Plan::Load(route)
}

/// Answers a route. `index` is `None` when the dictionary did not load:
/// the reply is then the generic error 500 of the route, as today.
pub fn answer(route: &Route, index: Option<&Index>) -> Reply {
    let Some(index) = index else {
        return Reply::error(
            500,
            match route {
                Route::Terms(_) => "Search failed",
                Route::Term(_) => "Failed to fetch entry",
                Route::Domains => "Failed to fetch domains",
            },
        );
    };
    let dict = index.dictionary();
    match route {
        Route::Terms(query) => {
            let query = TermsQuery::parse(query);
            let page = index.search(&query.q, &query.options());
            Reply::ok(body::search_page(dict, &page))
        }
        Route::Term(id) => dict.entries.iter().find(|e| e.entry_id == *id).map_or_else(
            || Reply::error(404, "Entry not found"),
            |e| Reply::ok(body::entry(dict, e)),
        ),
        Route::Domains => Reply::ok(body::domains(dict)),
    }
}

/// [`plan`], then [`answer`] with `index`: the whole Worker without D1.
pub fn respond(req: &Request<'_>, index: Option<&Index>) -> Reply {
    match plan(req) {
        Plan::Reply(reply) => reply,
        Plan::Load(route) => answer(&route, index),
    }
}
