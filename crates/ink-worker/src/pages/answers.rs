//! The example answers of the `/api/v1` pages. The registry of
//! `ink-tools` makes them, as for a real request, so a page shows the
//! bytes that the API sends: the envelope, the fields, the error bodies
//! and the headers.

use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context as TaskContext, Poll, Waker};

use agent_surface::{Admission, Context, Request, Response};
use ink_core::Index;
use ink_tools::{Glossary, Limits, REGISTRY};

/// The caller of an example.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum As {
    /// No key: the anonymous limits.
    Anonymous,
    /// A caller over the limit; the kit sends `Retry-After`.
    RateLimited(u32),
    /// A key that is not valid.
    BadKey,
    /// An active key: the limits of a key.
    Key,
}

/// The answer of `GET target` for the caller `who`. `None` when the
/// registry has no answer for `target` or did not finish at once.
pub fn get(index: &Rc<Index>, target: &str, who: As) -> Option<Response> {
    handle(index, &Request::new("GET", "", target), who)
}

/// The answer of `method target` with the JSON `body` for the caller
/// `who`, as [`get`].
pub fn send(
    index: &Rc<Index>,
    method: &str,
    target: &str,
    body: &str,
    who: As,
) -> Option<Response> {
    let mut request = Request::new(method, "", target);
    if !body.is_empty() {
        request = request
            .with_header("content-type", "application/json")
            .with_body(body.as_bytes().to_vec());
    }
    handle(index, &request, who)
}

/// The answer of the MCP request `body` (JSON-RPC) for the caller `who`,
/// as a client that sends JSON and accepts JSON gets it.
pub fn mcp(index: &Rc<Index>, body: &str, who: As) -> Option<Response> {
    let request = Request::new("POST", "", REGISTRY.service.paths.mcp)
        .with_header("content-type", "application/json")
        .with_header("accept", "application/json, text/event-stream")
        .with_body(body.as_bytes().to_vec());
    handle(index, &request, who)
}

/// The answer of the A2A 1.0 request `body` (JSON-RPC) for the caller
/// `who`, with the header `A2A-Version: 1.0`.
pub fn a2a(index: &Rc<Index>, body: &str, who: As) -> Option<Response> {
    let request = Request::new("POST", "", REGISTRY.service.paths.a2a)
        .with_header("content-type", "application/json")
        .with_header("a2a-version", "1.0")
        .with_body(body.as_bytes().to_vec());
    handle(index, &request, who)
}

fn handle(index: &Rc<Index>, request: &Request, who: As) -> Option<Response> {
    let (admission, limits) = match who {
        As::Anonymous => (Admission::Anonymous, Limits::ANONYMOUS),
        As::RateLimited(retry_after_secs) => (
            Admission::RateLimited { retry_after_secs },
            Limits::ANONYMOUS,
        ),
        As::BadKey => (
            Admission::Unauthorized {
                challenge: crate::caller::INVALID_TOKEN.to_owned(),
            },
            Limits::ANONYMOUS,
        ),
        As::Key => (Admission::Allowed, Limits::KEY),
    };
    let backend = Glossary::new(Some(Rc::clone(index)), limits);
    let cx = Context {
        backend: &backend,
        admission: &admission,
        allowed_origins: &[],
    };
    now(REGISTRY.handle(request, &cx))?.map(|answer| answer.response)
}

/// The answer as an HTTP text: the status line, the headers that a
/// client reads (content type, `Retry-After`, `WWW-Authenticate`), a
/// blank line and the body.
pub fn http_text(res: &Response, reason: &str) -> String {
    let mut out = format!("HTTP/1.1 {} {reason}\n", res.status);
    for (name, value) in &res.headers {
        if ["content-type", "retry-after", "www-authenticate", "allow"].contains(&name.as_str()) {
            out.push_str(&format!("{name}: {value}\n"));
        }
    }
    out.push('\n');
    out.push_str(&super::pretty::pretty(&String::from_utf8_lossy(&res.body)));
    out
}

/// The output of `future` when it is ready at the first poll. The tools
/// read only the dictionary in memory, so they never wait.
fn now<F: Future>(future: F) -> Option<F::Output> {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut TaskContext::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => Some(output),
        Poll::Pending => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> Rc<Index> {
        crate::pages::test_shared()
    }

    #[test]
    fn an_example_is_the_real_envelope() {
        let Some(res) = get(&index(), "/api/v1/domains", As::Anonymous) else {
            panic!("no answer");
        };
        let body = String::from_utf8_lossy(&res.body);
        assert_eq!(res.status, 200);
        assert!(
            body.starts_with(r#"{"success":true,"data":{"domains":["#),
            "{body}"
        );
    }

    #[test]
    fn an_error_example_has_its_status_and_headers() {
        let Some(res) = get(&index(), "/api/v1/domains", As::RateLimited(60)) else {
            panic!("no answer");
        };
        let text = http_text(&res, "Too Many Requests");
        assert!(
            text.starts_with("HTTP/1.1 429 Too Many Requests\n"),
            "{text}"
        );
        assert!(text.contains("retry-after: 60\n"), "{text}");
        assert!(text.contains(r#""code": "rate_limited""#), "{text}");
    }

    #[test]
    fn a_path_outside_the_registry_has_no_answer() {
        assert!(get(&index(), "/api/v2/terms", As::Anonymous).is_none());
    }
}
