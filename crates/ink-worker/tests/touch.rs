//! "Last used" is written at most once an hour for each key (ticket 05):
//! `caller::touch` gives the statement of `api-tokens` only when the
//! last write is at least the default interval old.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use api_tokens::TokenFormat;
use api_tokens::sql::{self, ActiveToken, FoundRow, Value};
use ink_worker::caller::{self, APP, KEY_PREFIX};

fn active(last_used_at: Option<i64>) -> ActiveToken {
    let token = TokenFormat::new(KEY_PREFIX).unwrap().generate().unwrap();
    let presented = TokenFormat::new(KEY_PREFIX)
        .unwrap()
        .parse(token.reveal())
        .unwrap();
    let find = sql::find_active(APP, &presented).unwrap();
    let digest = match find.statement().params()[1] {
        Value::Blob(bytes) => bytes.to_vec(),
        _ => panic!("?2 is the digest"),
    };
    find.accepted(FoundRow {
        id: 7,
        principal: "person@example.com".to_owned(),
        digest,
        last_used_at,
    })
    .unwrap()
}

#[test]
fn last_used_is_written_at_most_once_an_hour() {
    let now = 1_800_000_000;
    let never = caller::touch(&active(None), now).unwrap();
    assert_eq!(never.sql(), sql::TOUCH_TOKEN);
    assert!(caller::touch(&active(Some(now - 3_599)), now).is_none());
    assert!(caller::touch(&active(Some(now - 3_600)), now).is_some());
}
