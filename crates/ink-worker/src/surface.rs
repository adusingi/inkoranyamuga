//! The agent surface of `ink-tools` (`/api/v1/…`, `/mcp`, `/a2a`, `/utcp`,
//! `/.well-known/agent-card.json`, `/llms.txt`) behind [`crate::caller`]:
//! the steps 3 to 6 of the `agent-surface` README, without the Workers
//! runtime.
//!
//! The order of one request: the configured origin, then the caller
//! (outer limit, key lookup, level of the caller), then the dictionary,
//! only when the request calls a tool, then `Registry::handle`.

use std::rc::Rc;

use agent_surface::{Context, MAX_BODY_BYTES, Request, Response};
use ink_core::Index;
use ink_tools::{Glossary, REGISTRY};
use rate_limit::Counter;

use crate::caller::{self, Store};

/// The Worker variable that holds the public origin of the service, for
/// example `https://example.org`.
pub const ORIGIN_VAR: &str = "PUBLIC_ORIGIN";

/// True when `path` belongs to the agent surface. Every path of it gets
/// the same steps: the body limit, the caller and the origin rule.
///
/// The pattern names every field of `Paths`: a path that a new kit
/// version adds does not compile until it is routed here (ticket 16).
pub fn is_surface(path: &str) -> bool {
    let agent_surface::Paths {
        api,
        openapi,
        mcp,
        a2a,
        utcp,
        agent_card,
        llms,
    } = REGISTRY.service.paths;
    [mcp, a2a, utcp, agent_card, llms].contains(&path)
        || path == api
        // `openapi` is under `api`; this line keeps it so if it moves.
        || path == openapi
        || path
            .strip_prefix(api)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// True when a `Content-Length` is above the largest body that the
/// surface reads: the glue answers 413 before it reads the body.
pub fn too_large(content_length: Option<&str>) -> bool {
    content_length
        .and_then(|n| n.trim().parse::<u64>().ok())
        .is_some_and(|n| n > MAX_BODY_BYTES as u64)
}

/// Why the configured origin cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OriginProblem {
    /// [`ORIGIN_VAR`] is not set.
    Missing,
    /// It is not `http://` or `https://`, a host and maybe a port, with no
    /// path, query or trailing slash.
    Invalid,
}

/// The configured origin, checked. It is never built from the request:
/// the MCP origin rule against DNS rebinding needs a trusted value.
///
/// # Errors
///
/// The value is missing or is not an origin.
pub fn origin(configured: Option<&str>) -> Result<&str, OriginProblem> {
    let origin = configured.ok_or(OriginProblem::Missing)?;
    let host = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"))
        .ok_or(OriginProblem::Invalid)?;
    let valid = !host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-.:[]".contains(&b));
    valid.then_some(origin).ok_or(OriginProblem::Invalid)
}

/// The JSON error of the surface (`{"success": false, "error": …}`).
pub fn error(status: u16, code: &str, message: &str) -> Response {
    let body = serde_json::json!({
        "success": false,
        "error": { "code": code, "message": message },
    });
    Response::json(status, &body)
}

/// The answer of a request whose path [`is_surface`].
///
/// `request.origin` is replaced by the checked `configured` origin.
/// `load` gives the dictionary (`None`: it did not load); it runs only
/// for an admitted request that calls a tool.
pub async fn serve(
    mut request: Request,
    configured: Option<&str>,
    address: Option<&str>,
    counter: &impl Counter,
    store: &impl Store,
    load: impl AsyncFnOnce() -> Option<Rc<Index>>,
) -> Response {
    match origin(configured) {
        Ok(origin) => origin.clone_into(&mut request.origin),
        Err(_) => return error(500, "internal_error", "Internal error; retry later"),
    }
    let authorization = request.header("authorization");
    let x_api_key = request.header("x-api-key");
    let caller = caller::surface(counter, store, address, authorization, x_api_key).await;
    let Ok(caller) = caller else {
        return error(503, "unavailable", "The key check failed; retry later");
    };
    let runs = matches!(
        caller.admission,
        agent_surface::Admission::Anonymous | agent_surface::Admission::Allowed
    );
    let index = if runs && REGISTRY.target(&request).is_some() {
        load().await
    } else {
        None
    };
    let backend = Glossary::new(index, caller.limits);
    let cx = Context {
        backend: &backend,
        admission: &caller.admission,
        allowed_origins: &[],
    };
    let response = match REGISTRY.handle(&request, &cx).await {
        Some(answer) => answer.response,
        None => error(404, "not_found", "Not found"),
    };
    if let Some(token) = &caller.token {
        caller::used_after(store, token, response.status);
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_surface_paths() {
        for path in [
            "/api/v1",
            "/api/v1/terms",
            "/api/v1/openapi.json",
            "/mcp",
            "/a2a",
            "/utcp",
            "/.well-known/agent-card.json",
            "/llms.txt",
        ] {
            assert!(is_surface(path), "{path}");
        }
        for path in [
            "/api/v10",
            "/api/terms",
            "/mcp/",
            "/a2a/",
            "/a2a2",
            "/",
            "/api/internal/terms",
        ] {
            assert!(!is_surface(path), "{path}");
        }
    }

    #[test]
    fn the_origin_is_configured_and_checked() {
        assert_eq!(origin(None), Err(OriginProblem::Missing));
        assert_eq!(
            origin(Some("http://localhost:8791")),
            Ok("http://localhost:8791")
        );
        assert_eq!(
            origin(Some("https://example.org")),
            Ok("https://example.org")
        );
        for bad in [
            "",
            "example.org",
            "https://",
            "https://a/",
            "https://a/b",
            "https://a?b",
            "ftp://a",
        ] {
            assert_eq!(origin(Some(bad)), Err(OriginProblem::Invalid), "{bad}");
        }
    }

    #[test]
    fn a_body_above_64_kib_is_refused_before_it_is_read() {
        assert!(!too_large(None));
        assert!(!too_large(Some("65536")));
        assert!(too_large(Some("65537")));
        assert!(!too_large(Some("abc")));
    }
}
