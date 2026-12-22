//! The key gate of the legacy routes: the header rules and the bodies of
//! `requireApiKey`, 30 requests a minute for each key, and the outer
//! limit before the key lookup.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;

use fakes::{Keys, Limiter, block_on};
use ink_worker::caller::{self, Refused};

const REQUIRED: &str = r#"{"error":"Unauthorized","message":"API key required. Get one at /get-api-key","docs":"/api-docs"}"#;
const INVALID: &str = r#"{"error":"Unauthorized","message":"Invalid or revoked API key."}"#;
const LIMITED: &str = r#"{"error":"Too Many Requests","message":"Rate limit exceeded: 30 requests/minute.","retry_after":60}"#;

fn gate(
    counter: &Limiter,
    keys: &Keys,
    address: &str,
    authorization: Option<&str>,
    x_api_key: Option<&str>,
) -> Result<(), (u16, String, Option<u32>)> {
    block_on(caller::legacy(
        counter,
        keys,
        Some(address),
        authorization,
        x_api_key,
    ))
    .map(|_| ())
    .map_err(|Refused { reply, retry_after }| (reply.status, reply.body, retry_after))
}

#[test]
fn an_active_key_passes_from_bearer_or_x_api_key() {
    let (counter, keys) = (Limiter::default(), Keys::default());
    let key = keys.active();
    let bearer = format!("Bearer {key}");
    assert_eq!(
        gate(&counter, &keys, "203.0.113.1", Some(&bearer), None),
        Ok(())
    );
    assert_eq!(
        gate(&counter, &keys, "203.0.113.1", None, Some(&key)),
        Ok(())
    );
    // Another scheme: X-API-Key is read, as today.
    assert_eq!(
        gate(&counter, &keys, "203.0.113.1", Some("Basic x"), Some(&key)),
        Ok(())
    );
}

#[test]
fn the_header_rules_of_today_hold() {
    let (counter, keys) = (Limiter::default(), Keys::default());
    let key = keys.active();
    let refused = |auth: Option<&str>, x: Option<&str>| {
        gate(&counter, &keys, "203.0.113.2", auth, x).unwrap_err().1
    };
    // Lower-case `bearer` is not a key from Authorization (api-tokens would accept it).
    assert_eq!(refused(Some(&format!("bearer {key}")), None), REQUIRED);
    // Two spaces keep the space in the key.
    assert_eq!(refused(Some(&format!("Bearer  {key}")), None), INVALID);
    // `Bearer ` is the empty key: X-API-Key is not read.
    assert_eq!(refused(Some("Bearer "), Some(&key)), REQUIRED);
    assert_eq!(refused(None, Some("")), REQUIRED);
    assert_eq!(refused(None, None), REQUIRED);
    // `Bearer a` wins over X-API-Key, as today.
    assert_eq!(refused(Some("Bearer ink_live_short"), Some(&key)), INVALID);
}

#[test]
fn revoked_unknown_and_foreign_keys_are_invalid() {
    let (counter, keys) = (Limiter::default(), Keys::default());
    let revoked = keys.add(caller::APP, true);
    let foreign = keys.add("another-app", false);
    let unknown = Keys::default().active();
    for key in [&revoked, &foreign, &unknown] {
        let refused = gate(&counter, &keys, "203.0.113.3", None, Some(key));
        assert_eq!(refused, Err((401, INVALID.to_owned(), None)));
    }
    let lookups = keys.lookups();
    let refused = gate(&counter, &keys, "203.0.113.3", None, Some("ink_live_short"));
    assert_eq!(refused.unwrap_err().1, INVALID);
    assert_eq!(
        keys.lookups(),
        lookups,
        "a malformed key is never looked up"
    );
}

#[test]
fn each_key_has_30_requests_a_minute_with_the_body_of_today() {
    let (counter, keys) = (Limiter::default(), Keys::default());
    let (one, two) = (keys.active(), keys.active());
    for _ in 0..30 {
        assert_eq!(
            gate(&counter, &keys, "203.0.113.4", None, Some(&one)),
            Ok(())
        );
    }
    let refused = gate(&counter, &keys, "203.0.113.4", None, Some(&one));
    assert_eq!(refused, Err((429, LIMITED.to_owned(), Some(60))));
    // The limit is per key, not per client.
    assert_eq!(
        gate(&counter, &keys, "203.0.113.4", None, Some(&two)),
        Ok(())
    );
}

#[test]
fn the_outer_limit_comes_before_the_key_lookup() {
    let (counter, keys) = (Limiter::default(), Keys::default());
    let all: Vec<String> = (0..10).map(|_| keys.active()).collect();
    for key in &all {
        for _ in 0..30 {
            assert_eq!(
                gate(&counter, &keys, "203.0.113.5", None, Some(key)),
                Ok(())
            );
        }
    }
    assert_eq!(keys.lookups(), 300);
    let fresh = keys.active();
    let refused = gate(&counter, &keys, "203.0.113.5", None, Some(&fresh));
    assert_eq!(refused, Err((429, LIMITED.to_owned(), Some(60))));
    assert_eq!(keys.lookups(), 300, "a refused request costs no lookup");
    // Without a key too: the outer limit, then the 401 of today.
    let refused = gate(&counter, &keys, "203.0.113.5", None, None);
    assert_eq!(refused.unwrap_err().0, 429);
    let other = gate(&counter, &keys, "203.0.113.6", None, None);
    assert_eq!(other.unwrap_err().1, REQUIRED);
}

#[test]
fn a_failed_lookup_is_a_500() {
    let (counter, mut keys) = (Limiter::default(), Keys::default());
    let key = keys.active();
    keys.failing = true;
    let refused = gate(&counter, &keys, "203.0.113.7", None, Some(&key));
    assert_eq!(
        refused,
        Err((500, r#"{"error":"Internal error"}"#.to_owned(), None))
    );
}

#[test]
fn a_malformed_key_is_counted_at_the_outer_level() {
    let (counter, keys) = (Limiter::default(), Keys::default());
    let refused = gate(
        &counter,
        &keys,
        "203.0.113.8",
        Some("Bearer ink_live_short"),
        None,
    );
    assert_eq!(refused.unwrap_err().1, INVALID);
    assert_eq!(counter.count_of("RATE_LIMIT_SITE", "client:203.0.113.8"), 1);
}

#[test]
fn a_legacy_key_is_marked_used_only_after_a_success_answer() {
    let (counter, keys) = (Limiter::default(), Keys::default());
    let key = keys.active();
    let bearer = format!("Bearer {key}");
    let token = block_on(caller::legacy(
        &counter,
        &keys,
        Some("203.0.113.8"),
        Some(&bearer),
        None,
    ))
    .unwrap();
    assert!(keys.used().is_empty(), "the gate alone marks nothing");
    for status in [404, 500, 301] {
        caller::used_after(&keys, &token, status);
    }
    assert!(keys.used().is_empty(), "a 404, 500 or 301 marks nothing");
    caller::used_after(&keys, &token, 200);
    assert_eq!(keys.used(), [1]);
}

/// The gate, then the answer of the route with `status`.
fn answered(counter: &Limiter, keys: &Keys, bearer: &str, status: u16) -> bool {
    match block_on(caller::legacy(
        counter,
        keys,
        Some("203.0.113.9"),
        Some(bearer),
        None,
    )) {
        Ok(token) => {
            caller::used_after(keys, &token, status);
            true
        }
        Err(_) => false,
    }
}

#[test]
fn only_an_admitted_key_is_marked_used() {
    let (counter, keys) = (Limiter::default(), Keys::default());
    let key = keys.active();
    let revoked = keys.add(caller::APP, true);
    let bearer = format!("Bearer {key}");
    assert!(answered(&counter, &keys, &bearer, 200));
    assert_eq!(keys.used(), [1]);
    let refused = format!("Bearer {revoked}");
    assert!(!answered(&counter, &keys, &refused, 200));
    // Over the legacy limit of the key: refused, not marked.
    for _ in 1..caller::LEGACY.limit() {
        assert!(answered(&counter, &keys, &bearer, 200));
    }
    let used = keys.used().len();
    assert!(!answered(&counter, &keys, &bearer, 200));
    assert_eq!(keys.used().len(), used);
}
