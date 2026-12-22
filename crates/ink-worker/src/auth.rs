//! The key gate of the legacy routes, as `requireApiKey` of
//! `src/lib/api-auth.ts`. Ticket 03 checks the keys; until then no key is
//! valid, so every key route answers 401.

use crate::routes::Reply;

/// The key that a request sends: `Authorization: Bearer <key>`, else
/// `X-API-Key`. An empty key is no key, as in JavaScript.
fn sent_key<'a>(authorization: Option<&'a str>, x_api_key: Option<&'a str>) -> Option<&'a str> {
    let key = match authorization.and_then(|h| h.strip_prefix("Bearer ")) {
        Some(key) => key,
        None => x_api_key?,
    };
    (!key.is_empty()).then_some(key)
}

/// `Ok` when the request may read data; else the 401 reply of today.
///
/// # Errors
///
/// The reply: "API key required" without a key; "Invalid or revoked API
/// key." with a key, because no key store exists yet.
pub fn require_api_key(authorization: Option<&str>, x_api_key: Option<&str>) -> Result<(), Reply> {
    let body = match sent_key(authorization, x_api_key) {
        None => {
            r#"{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}"#
        }
        Some(_) => r#"{"error":"Unauthorized","message":"Invalid or revoked API key."}"#,
    };
    Err(Reply {
        status: 401,
        body: body.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_comes_from_bearer_then_x_api_key() {
        assert_eq!(sent_key(Some("Bearer k1"), Some("k2")), Some("k1"));
        assert_eq!(sent_key(Some("Basic k1"), Some("k2")), Some("k2"));
        assert_eq!(sent_key(Some("bearer k1"), None), None);
        // `"Bearer "` gives the empty key: no key, X-API-Key is not read.
        assert_eq!(sent_key(Some("Bearer "), Some("k2")), None);
        assert_eq!(sent_key(None, Some("")), None);
        assert_eq!(sent_key(None, None), None);
    }

    #[test]
    fn every_request_gets_401_until_keys_are_checked() {
        let (Err(required), Err(invalid)) = (
            require_api_key(None, None),
            require_api_key(Some("Bearer ink_live_x"), None),
        ) else {
            panic!("a key route passed the gate");
        };
        assert_eq!(required.status, 401);
        assert!(
            required
                .body
                .contains("API key required. Get one at /get-api-key")
        );
        assert_eq!(
            invalid.body,
            r#"{"error":"Unauthorized","message":"Invalid or revoked API key."}"#
        );
    }
}
