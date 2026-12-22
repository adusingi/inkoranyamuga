//! The rules and replies of `requireApiKey` (`src/lib/api-auth.ts`) for
//! the legacy routes. [`crate::caller::legacy`] uses them with the key
//! store and the rate limits.
//!
//! The legacy routes read the key as today, not with the wider rules of
//! `api-tokens` (`TokenFormat::from_headers`), because a caller could
//! notice the difference:
//!
//! | Header | Today and here | `from_headers` |
//! | --- | --- | --- |
//! | `bearer k`, `BEARER k` | no key from `Authorization`; `X-API-Key` is read | key `k` |
//! | `Bearer  k` (two spaces) | key ` k`: invalid | key `k` |
//! | `Bearer ` and `X-API-Key: k` | no key (401 "required") | malformed |
//! | `Bearer a` and `X-API-Key: b` | key `a`; `X-API-Key` is not read | two keys: refused |
//! | `X-API-Key:` (empty) | no key (401 "required") | malformed |

use crate::routes::Reply;

/// The key that a request sends: `Authorization: Bearer <key>` (exact
/// case, one space), else `X-API-Key`. An empty key is no key, as in
/// JavaScript; `X-API-Key` is not read when `Authorization` starts with
/// `Bearer `.
pub fn sent_key<'a>(authorization: Option<&'a str>, x_api_key: Option<&'a str>) -> Option<&'a str> {
    let key = match authorization.and_then(|h| h.strip_prefix("Bearer ")) {
        Some(key) => key,
        None => x_api_key?,
    };
    (!key.is_empty()).then_some(key)
}

fn reply(status: u16, body: &str) -> Reply {
    Reply {
        status,
        body: body.to_owned(),
    }
}

/// 401 without a key.
pub fn key_required() -> Reply {
    reply(
        401,
        r#"{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}"#,
    )
}

/// 401 for a key that is malformed, unknown, revoked or of another app.
pub fn key_invalid() -> Reply {
    reply(
        401,
        r#"{"error":"Unauthorized","message":"Invalid or revoked API key."}"#,
    )
}

/// 429 over a limit.
pub fn rate_limited() -> Reply {
    reply(
        429,
        r#"{"error":"Too Many Requests","message":"Rate limit exceeded: 30 requests/minute.","retry_after":60}"#,
    )
}

/// 500 when the key store fails. Next.js answers its own error page
/// there; this is the generic JSON error of the Worker.
pub fn internal() -> Reply {
    Reply::error(500, "Internal error")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_comes_from_bearer_then_x_api_key() {
        assert_eq!(sent_key(Some("Bearer k1"), Some("k2")), Some("k1"));
        assert_eq!(sent_key(Some("Basic k1"), Some("k2")), Some("k2"));
        assert_eq!(sent_key(Some("bearer k1"), None), None);
        assert_eq!(sent_key(Some("bearer k1"), Some("k2")), Some("k2"));
        assert_eq!(sent_key(Some("Bearer  k1"), None), Some(" k1"));
        // `"Bearer "` gives the empty key: no key, X-API-Key is not read.
        assert_eq!(sent_key(Some("Bearer "), Some("k2")), None);
        assert_eq!(sent_key(None, Some("")), None);
        assert_eq!(sent_key(None, None), None);
    }

    #[test]
    fn the_bodies_are_the_bodies_of_today() {
        assert_eq!(key_invalid().status, 401);
        assert!(key_required().body.contains("Get one at /get-api-key"));
        let limited = rate_limited();
        assert_eq!(limited.status, 429);
        assert!(limited.body.ends_with(r#""retry_after":60}"#));
    }
}
