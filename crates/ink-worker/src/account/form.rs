//! The checks of a form `POST` and the reading of its body and cookies.
//! Nothing here logs: a body can hold a sign-in token or an address.

/// The largest body of the sign-in, code, sign-out and key forms. The
/// confirm form has the limit of `passwordless-auth`
/// (`MAX_CONFIRM_FORM_BYTES`, also 4 KiB).
pub const MAX_FORM_BYTES: usize = 4 * 1024;

/// The largest body of the contact form: the message of `mail-delivery`
/// is at most 16 KiB too (`MAX_MESSAGE_BYTES`).
pub const MAX_CONTACT_BYTES: usize = 16 * 1024;

/// The pages that sign-in may return to (`next`). Any other value gives
/// the first one.
pub const NEXT_PAGES: [&str; 1] = ["/get-api-key"];

/// The page after sign-in: `value` when it is in [`NEXT_PAGES`], else the
/// first of them. Never another site, never a path that the list does not
/// name.
pub fn next(value: &str) -> &'static str {
    NEXT_PAGES
        .iter()
        .find(|page| **page == value)
        .copied()
        .unwrap_or(NEXT_PAGES[0])
}

/// The headers that the checks of a `POST` read, as the client sent them.
#[derive(Debug, Clone, Copy, Default)]
pub struct PostHeaders<'a> {
    /// `Sec-Fetch-Site`.
    pub sec_fetch_site: Option<&'a str>,
    /// `Origin`.
    pub origin: Option<&'a str>,
    /// `Content-Length`.
    pub content_length: Option<&'a str>,
}

/// Why a `POST` is refused before its body is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// It does not come from this site (403).
    CrossSite,
    /// No `Content-Length`, or one above the limit (413).
    TooLarge,
}

/// The checks of every `POST`, in order: the same-origin check of
/// `passwordless-auth` against the configured origin, then the declared
/// body size. A request without `Content-Length` is refused: every
/// browser sends it with a form.
///
/// # Errors
///
/// The first check that fails.
pub fn check_post(
    headers: &PostHeaders<'_>,
    own_origin: &str,
    limit: usize,
) -> Result<(), Refusal> {
    let same = passwordless_auth::request_is_same_origin(
        headers.sec_fetch_site,
        headers.origin,
        own_origin,
    );
    if !same {
        return Err(Refusal::CrossSite);
    }
    let fits = headers
        .content_length
        .and_then(|value| value.trim().parse::<usize>().ok())
        .is_some_and(|length| length <= limit);
    if fits { Ok(()) } else { Err(Refusal::TooLarge) }
}

/// The urlencoded fields `names` of a body. A missing field is empty; a
/// field that comes twice refuses the whole form (`None`), so two values
/// can never disagree. Other fields are ignored.
pub fn fields<const N: usize>(body: &str, names: [&str; N]) -> Option<[String; N]> {
    let mut values: [Option<String>; N] = std::array::from_fn(|_| None);
    for (key, value) in form_urlencoded::parse(body.as_bytes()) {
        if let Some(index) = names.iter().position(|name| *name == key)
            && values[index].replace(value.into_owned()).is_some()
        {
            return None;
        }
    }
    Some(values.map(Option::unwrap_or_default))
}

/// The value of cookie `name` in a `Cookie` header, when it is there
/// exactly once.
pub fn cookie(header: Option<&str>, name: &str) -> Option<String> {
    let mut found = header?.split(';').filter_map(|pair| {
        let (key, value) = pair.trim().split_once('=')?;
        (key == name).then(|| value.to_owned())
    });
    let value = found.next()?;
    found.next().is_none().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = "https://ink.example";

    fn headers<'a>(
        site: Option<&'a str>,
        origin: Option<&'a str>,
        length: &'a str,
    ) -> PostHeaders<'a> {
        PostHeaders {
            sec_fetch_site: site,
            origin,
            content_length: Some(length),
        }
    }

    #[test]
    fn next_names_only_pages_of_the_list() {
        assert_eq!(next("/get-api-key"), "/get-api-key");
        for other in [
            "",
            "/",
            "//evil.example",
            "https://evil.example/",
            "/get-api-key/",
            "/about",
        ] {
            assert_eq!(next(other), "/get-api-key", "{other}");
        }
    }

    #[test]
    fn a_post_comes_from_this_site_and_is_small() {
        let ok = headers(Some("same-origin"), Some(OWN), "20");
        assert_eq!(check_post(&ok, OWN, 100), Ok(()));
        let cross = headers(Some("cross-site"), Some("https://evil.example"), "20");
        assert_eq!(check_post(&cross, OWN, 100), Err(Refusal::CrossSite));
        let other_origin = headers(None, Some("https://evil.example"), "20");
        assert_eq!(check_post(&other_origin, OWN, 100), Err(Refusal::CrossSite));
        let neither = headers(None, None, "20");
        assert_eq!(check_post(&neither, OWN, 100), Err(Refusal::CrossSite));
        let large = headers(Some("same-origin"), Some(OWN), "101");
        assert_eq!(check_post(&large, OWN, 100), Err(Refusal::TooLarge));
        let unknown = PostHeaders {
            content_length: None,
            ..ok
        };
        assert_eq!(check_post(&unknown, OWN, 100), Err(Refusal::TooLarge));
    }

    #[test]
    fn fields_are_decoded_and_never_repeated() {
        let found = fields("email=A%40b.c&x=1&code=+12", ["email", "code", "next"]);
        assert_eq!(
            found,
            Some(["A@b.c".to_owned(), " 12".to_owned(), String::new()])
        );
        assert_eq!(fields("code=1&code=2", ["code"]), None);
    }

    #[test]
    fn a_cookie_counts_only_once() {
        let header = Some("a=1; __Host-session=abc; b=2");
        assert_eq!(cookie(header, "__Host-session").as_deref(), Some("abc"));
        assert_eq!(cookie(Some("s=1; s=2"), "s"), None);
        assert_eq!(cookie(None, "s"), None);
        assert_eq!(cookie(Some("xs=1"), "s"), None);
    }
}
