//! Sends a request that `mail-delivery` prepared, with the Worker's
//! `fetch` (`mail-delivery` README, "Cloudflare Worker"): one `POST`, no
//! redirect (a redirect must never carry the token elsewhere), and a
//! bounded answer. Never log the request, its headers or its body.

use mail_delivery::{DeliveryOutcome, MAX_RESPONSE_BYTES, PreparedRequest, UnknownReason};
use passwordless_email::{Branding, LinkOnly, SignIn};
use worker::{Fetch, Headers, Method, Request, RequestInit, RequestRedirect};

use crate::account::settings::BRAND;

/// The accent colour of the email button: the accent of the site.
const ACCENT: &str = "22c55e";

/// Sends one prepared request. A failure of the runtime is
/// `Unknown(Network)`: never resend after it.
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
    let outgoing = Request::new_with_init(request.endpoint(), &init)?;
    let Ok(mut response) = Fetch::Request(outgoing).send().await else {
        return Ok(DeliveryOutcome::Unknown {
            reason: UnknownReason::Network,
        });
    };
    let length = response
        .headers()
        .get("content-length")?
        .and_then(|value| value.parse::<u64>().ok());
    if length.is_some_and(|n| n > MAX_RESPONSE_BYTES as u64) {
        return Ok(request.classify(response.status_code(), length, &[]));
    }
    let body = response.bytes().await.unwrap_or_default();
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
        accent: ACCENT,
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
