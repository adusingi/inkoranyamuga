//! Sends a request that `mail-delivery` prepared, with the Worker's
//! `fetch` (`mail-delivery` README, "Cloudflare Worker"): one `POST`, no
//! redirect (a redirect must never carry the token elsewhere), a bounded
//! answer, and one time limit of [`TIME_LIMIT_MS`] for the request and the
//! answer body together (`mail-delivery` 0.5.0). Never log the request,
//! its headers or its body.

use mail_delivery::{DeliveryOutcome, MAX_RESPONSE_BYTES, PreparedRequest, UnknownReason};
use passwordless_email::{Branding, LinkOnly, SignIn};
use worker::{AbortSignal, Fetch, Headers, Method, Request, RequestInit, RequestRedirect};

use crate::account::settings::{BRAND, EMAIL_ACCENT};

/// The time limit of one send. The `fetch` of a Worker has none of its
/// own: a provider that does not answer would hold the visitor.
const TIME_LIMIT_MS: u32 = 10_000;

/// Sends one prepared request. A failure of the runtime is
/// `Unknown(Network)`, a send that the time limit stops is
/// `Unknown(Timeout)`: never resend after either.
pub(crate) async fn send(request: &PreparedRequest) -> DeliveryOutcome {
    let unknown = DeliveryOutcome::Unknown {
        reason: UnknownReason::Network,
    };
    post(request).await.unwrap_or(unknown)
}

async fn post(request: &PreparedRequest) -> worker::Result<DeliveryOutcome> {
    let headers = Headers::new();
    for (name, value) in request.headers() {
        headers.set(name, value)?;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_redirect(RequestRedirect::Manual)
        .with_body(Some(js_sys::Uint8Array::from(request.body()).into()));
    let signal = AbortSignal::from(worker::web_sys::AbortSignal::timeout_with_u32(
        TIME_LIMIT_MS,
    ));
    let unknown = |signal: &AbortSignal| DeliveryOutcome::Unknown {
        reason: if signal.aborted() {
            UnknownReason::Timeout
        } else {
            UnknownReason::Network
        },
    };
    let outgoing = Request::new_with_init(request.endpoint(), &init)?;
    let Ok(mut response) = Fetch::Request(outgoing).send_with_signal(&signal).await else {
        return Ok(unknown(&signal));
    };
    let length = response
        .headers()
        .get("content-length")?
        .and_then(|value| value.parse::<u64>().ok());
    if length.is_some_and(|n| n > MAX_RESPONSE_BYTES as u64) {
        return Ok(request.classify(response.status_code(), length, &[]));
    }
    // A body that cannot be read may hide an acceptance: `Unknown`.
    let Ok(body) = response.bytes().await else {
        return Ok(unknown(&signal));
    };
    Ok(request.classify(response.status_code(), length, &body))
}

/// The sign-in email (`passwordless-email`): with the code, or with only
/// the link when the challenge has none. `None`: the kit refused an input.
pub(crate) fn sign_in_email(
    origin: &str,
    link: &str,
    code: Option<&str>,
    expires_seconds: u32,
) -> Option<passwordless_email::Email> {
    let brand = Branding {
        name: BRAND,
        accent: EMAIL_ACCENT,
    };
    match code {
        Some(code) => passwordless_email::render(SignIn {
            brand,
            origin,
            url: link,
            code,
            expires_seconds,
        }),
        None => passwordless_email::render_link_only(LinkOnly {
            brand,
            origin,
            url: link,
            expires_seconds,
        }),
    }
    .ok()
}
