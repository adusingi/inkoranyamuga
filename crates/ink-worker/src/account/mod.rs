//! Accounts: sign-in by email (kit crates `passwordless-auth`,
//! `passwordless-email`, `mail-delivery`), the API keys of an account
//! (`api-tokens`) and the contact form. Everything here runs natively; the
//! Workers glue (`account_glue`, wasm32 only) runs the statements and
//! sends the mail.
//!
//! | Method | Path | What |
//! | --- | --- | --- |
//! | GET, POST | `/sign-in` | the email form; its `POST` sends the email |
//! | GET, POST | `/sign-in/code` | the code form and its check |
//! | GET, POST | `/sign-in/link` | the link confirm page and its `POST` |
//! | POST | `/sign-out` | end the session |
//! | GET, POST | `/get-api-key` | list, make and revoke keys |
//! | GET, POST | `/contact` | the contact form |
//! | GET, POST | `/entry/{id}/suggest` | the correction page of one entry |
//!
//! Rules of every `POST` (ticket 05, decision 5): the site limit first,
//! then the same-origin check, then the body limit, then the CSRF state
//! where there is a session. Every answer here is `no-store`.
//!
//! The account is the email address, trimmed and in lowercase
//! ([`principal::normalize`]); imported keys use the same rule.

pub mod contact_sends;
pub mod dates;
pub mod delivery;
pub mod form;
pub mod keys;
pub mod message;
pub mod message_mail;
pub mod principal;
pub mod settings;
pub mod subject;

/// A path of this module, by method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `GET /sign-in`: the email form.
    SignInForm,
    /// `POST /sign-in`: issue a challenge and send the email.
    SignIn,
    /// `GET /sign-in/code`: the code form.
    CodeForm,
    /// `POST /sign-in/code`: check the code.
    Code,
    /// `GET /sign-in/link`: the confirm page.
    LinkPage,
    /// `POST /sign-in/link`: the confirm `POST`.
    Link,
    /// `POST /sign-out`.
    SignOut,
    /// `GET /get-api-key`.
    Keys,
    /// `POST /get-api-key`: make or revoke a key.
    KeysPost,
    /// `GET /contact`.
    ContactForm,
    /// `POST /contact`.
    Contact,
    /// `GET /entry/{id}/suggest`: the correction form of one entry.
    SuggestForm,
    /// `POST /entry/{id}/suggest`.
    Suggest,
    /// Another method on one of these paths: 405.
    MethodNotAllowed(&'static str),
}

/// The route of a request, or `None` when the path is not one of this
/// module. `HEAD` is a `GET`.
pub fn route(method: &str, path: &str) -> Option<Route> {
    let get = matches!(method, "GET" | "HEAD");
    let post = method == "POST";
    let (on_get, on_post, allow) = match path {
        "/sign-in" => (Route::SignInForm, Route::SignIn, "GET, HEAD, POST"),
        "/sign-in/code" => (Route::CodeForm, Route::Code, "GET, HEAD, POST"),
        "/sign-in/link" => (Route::LinkPage, Route::Link, "GET, HEAD, POST"),
        "/sign-out" => (Route::MethodNotAllowed("POST"), Route::SignOut, "POST"),
        "/get-api-key" => (Route::Keys, Route::KeysPost, "GET, HEAD, POST"),
        "/contact" => (Route::ContactForm, Route::Contact, "GET, HEAD, POST"),
        path if suggest_id(path).is_some() => {
            (Route::SuggestForm, Route::Suggest, "GET, HEAD, POST")
        }
        _ => return None,
    };
    Some(match () {
        () if get => on_get,
        () if post => on_post,
        () => Route::MethodNotAllowed(allow),
    })
}

/// Whether a route changes state: the glue checks the site limit, the
/// origin and the body before it does any work.
pub fn is_post(route: Route) -> bool {
    matches!(
        route,
        Route::SignIn
            | Route::Code
            | Route::Link
            | Route::SignOut
            | Route::KeysPost
            | Route::Contact
            | Route::Suggest
    )
}

/// Whether a route is a page of the message form (`/contact` or a
/// correction page): `forms` checks its `POST`.
pub fn is_message(route: Route) -> bool {
    matches!(
        route,
        Route::ContactForm | Route::Contact | Route::SuggestForm | Route::Suggest
    )
}

/// The entry id of a correction page `/entry/{id}/suggest`, decoded as
/// the entry page decodes it; `None` for any other path.
pub fn suggest_id(path: &str) -> Option<String> {
    let id = path
        .strip_prefix("/entry/")?
        .strip_suffix("/suggest")
        .filter(|id| !id.is_empty() && !id.contains('/'))?;
    Some(
        percent_encoding::percent_decode_str(id)
            .decode_utf8_lossy()
            .into_owned(),
    )
}

/// Lowercase hexadecimal.
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// Exactly `N` bytes from hexadecimal (either case); anything else is
/// `None`.
pub fn unhex<const N: usize>(text: &str) -> Option<[u8; N]> {
    let text = text.as_bytes();
    if text.len() != N * 2 {
        return None;
    }
    let nibble = |b: u8| char::from(b).to_digit(16);
    let mut out = [0_u8; N];
    for (byte, [high, low]) in out.iter_mut().zip(text.as_chunks::<2>().0) {
        let (high, low) = (nibble(*high)?, nibble(*low)?);
        *byte = u8::try_from(high << 4 | low).ok()?;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_paths_by_method() {
        assert_eq!(route("POST", "/sign-in"), Some(Route::SignIn));
        assert_eq!(route("HEAD", "/sign-in/link"), Some(Route::LinkPage));
        assert_eq!(route("GET", "/get-api-key"), Some(Route::Keys));
        assert_eq!(route("POST", "/contact"), Some(Route::Contact));
        assert_eq!(
            route("GET", "/sign-out"),
            Some(Route::MethodNotAllowed("POST"))
        );
        assert_eq!(
            route("PUT", "/contact"),
            Some(Route::MethodNotAllowed("GET, HEAD, POST"))
        );
        for other in ["/", "/sign-in/", "/sign-out/everywhere", "/about"] {
            assert_eq!(route("POST", other), None, "{other}");
        }
        assert!(is_post(Route::Contact) && !is_post(Route::Keys));
    }

    #[test]
    fn the_correction_page_of_an_entry() {
        let path = "/entry/rcha-it-000001/suggest";
        assert_eq!(route("GET", path), Some(Route::SuggestForm));
        assert_eq!(route("HEAD", path), Some(Route::SuggestForm));
        assert_eq!(route("POST", path), Some(Route::Suggest));
        assert_eq!(
            route("DELETE", path),
            Some(Route::MethodNotAllowed("GET, HEAD, POST"))
        );
        assert!(is_post(Route::Suggest) && is_message(Route::SuggestForm));
        assert!(!is_message(Route::Keys));
        assert_eq!(suggest_id(path).as_deref(), Some("rcha-it-000001"));
        assert_eq!(
            suggest_id("/entry/rcha%2Dit-1/suggest").as_deref(),
            Some("rcha-it-1")
        );
        for other in [
            "/entry//suggest",
            "/entry/a/b/suggest",
            "/entry/a/suggest/",
            "/entry/a",
            "/x/a/suggest",
        ] {
            assert_eq!(route("GET", other), None, "{other}");
        }
    }

    #[test]
    fn hex_both_ways() {
        assert_eq!(hex(&[0, 15, 255]), "000fff");
        assert_eq!(unhex::<3>("000fff"), Some([0, 15, 255]));
        assert_eq!(unhex::<3>("000FFF"), Some([0, 15, 255]));
        for bad in ["000ff", "000fffa", "000ffg", "+00fff"] {
            assert_eq!(unhex::<3>(bad), None, "{bad}");
        }
    }
}
