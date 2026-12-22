//! The keys of an account on `/get-api-key`: the rows of
//! `api_tokens::sql::list`, their view, the name of a new key, and the
//! outcome of a create.
//!
//! **The guard (ticket 05, decision 7; kit 0.3.0).** A new key replaces
//! the active one (`CreateMode::Replace { newest_seen }`) and is shown
//! once, in the answer of the `POST`. When the browser loads that answer
//! again, it sends the form again; without a guard that would replace the
//! new key in silence. So the form holds the id of the newest active key
//! that the page showed ([`seen`]), and the batch of the kit stores a key
//! only while that id is still the newest active one ([`newest_seen`]).
//! The check is in the insert itself, so of two creates of the same page
//! at the same time exactly one stores; the other stores and revokes
//! nothing ([`after_create`]).

use serde::Deserialize;

use super::dates;

/// The name of a key when the form leaves it empty.
pub const DEFAULT_NAME: &str = "API key";

/// The form value of [`seen`] when the account has no active key.
pub const NONE_SEEN: &str = "none";

/// One row of `api_tokens::sql::LIST_TOKENS`, newest first. It has no
/// digest: the list never reads one.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct KeyRow {
    /// The row id.
    pub id: i64,
    /// The owner's name of the key.
    pub name: String,
    /// The prefix and the first characters of the key.
    pub hint: String,
    /// Unix seconds.
    pub created_at: i64,
    /// Unix seconds, written at most once an hour.
    pub last_used_at: Option<i64>,
    /// Unix seconds; `None` while the key is active.
    pub revoked_at: Option<i64>,
}

/// A row as the page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyView {
    /// The id, for the revoke form.
    pub id: i64,
    /// The name.
    pub name: String,
    /// The hint, with `…` after it.
    pub hint: String,
    /// The date of creation.
    pub created: String,
    /// The date of the last use, or "never".
    pub last_used: String,
    /// The date of the revoke, or `None` for an active key.
    pub revoked: Option<String>,
}

impl From<&KeyRow> for KeyView {
    fn from(row: &KeyRow) -> Self {
        Self {
            id: row.id,
            name: row.name.clone(),
            hint: format!("{}…", row.hint),
            created: dates::show(row.created_at),
            last_used: row
                .last_used_at
                .map_or_else(|| "never".to_owned(), dates::show),
            revoked: row.revoked_at.map(dates::show),
        }
    }
}

/// The newest active key of the list (the list is newest first).
pub fn newest_active(rows: &[KeyRow]) -> Option<i64> {
    rows.iter()
        .find(|row| row.revoked_at.is_none())
        .map(|row| row.id)
}

/// The form value of the state that the page shows: the id of the newest
/// active key, or [`NONE_SEEN`].
pub fn seen(rows: &[KeyRow]) -> String {
    newest_active(rows).map_or_else(|| NONE_SEEN.to_owned(), |id| id.to_string())
}

/// A `seen` value that is neither [`NONE_SEEN`] nor a row id: a broken or
/// foreign form. Nothing is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadSeen;

/// The posted `seen` as `newest_seen` of `CreateMode::Replace`: `None`
/// for [`NONE_SEEN`], else the id (1 to 2^53 − 1, the ids that
/// `api-tokens` accepts).
///
/// # Errors
///
/// [`BadSeen`] for any other text.
pub fn newest_seen(posted: &str) -> Result<Option<i64>, BadSeen> {
    if posted == NONE_SEEN {
        return Ok(None);
    }
    let digits = !posted.is_empty() && posted.bytes().all(|b| b.is_ascii_digit());
    match posted.parse::<i64>() {
        Ok(id) if digits && (1..1_i64 << 53).contains(&id) => Ok(Some(id)),
        _ => Err(BadSeen),
    }
}

/// What a create batch whose outcome is known tells the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Created {
    /// Stored: show the new key once.
    Stored,
    /// Nothing stored and nothing revoked: the keys changed since the page
    /// was made (a create loaded again, another tab, or the other of two
    /// creates at the same time).
    Changed,
    /// The batch failed, or its results are not what the kit expects: the
    /// key is maybe stored. Ask with `Create::find_new`; never run the
    /// batch again.
    Unknown,
}

/// The outcome of the create batch, from the `id` values of each of its
/// results (`None` when the batch failed or its results could not be
/// read).
pub fn after_create(create: &api_tokens::sql::Create<'_>, ids: Option<&[Vec<i64>]>) -> Created {
    let Some(ids) = ids else {
        return Created::Unknown;
    };
    let results: Vec<&[i64]> = ids.iter().map(Vec::as_slice).collect();
    match create.stored_id(&results) {
        Ok(Some(_)) => Created::Stored,
        Ok(None) => Created::Changed,
        Err(_) => Created::Unknown,
    }
}

/// What `Create::find_new` after an unknown outcome tells the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// Stored and active: show the new key once.
    Stored,
    /// Not stored, or already revoked: show no key.
    NotStored,
    /// The question failed too: the key is maybe stored, and cannot be
    /// shown.
    Unknown,
}

/// The outcome of `Create::find_new`, from the `id` values of its rows
/// (`None` when it failed).
pub fn after_find(create: &api_tokens::sql::Create<'_>, ids: Option<&[i64]>) -> Found {
    match ids.map(|ids| create.found_new_id(ids)) {
        Some(Ok(Some(_))) => Found::Stored,
        Some(Ok(None)) => Found::NotStored,
        Some(Err(_)) | None => Found::Unknown,
    }
}

/// The name of a new key: the typed name, trimmed, or [`DEFAULT_NAME`].
/// `api_tokens::sql::create` checks it (at most 100 bytes, no control
/// character).
pub fn name(typed: &str) -> &str {
    match typed.trim() {
        "" => DEFAULT_NAME,
        name => name,
    }
}

/// A revoke id from the form: a positive number. The revoke statement
/// also needs the principal of the session, so the id of another account
/// changes nothing.
pub fn revoke_id(typed: &str) -> Option<i64> {
    typed.parse::<i64>().ok().filter(|id| *id > 0)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "tests")]
mod tests {
    use super::*;

    fn row(id: i64, revoked: bool) -> KeyRow {
        KeyRow {
            id,
            name: "API key".to_owned(),
            hint: "ink_live_abcd".to_owned(),
            created_at: 0,
            last_used_at: None,
            revoked_at: revoked.then_some(86_400),
        }
    }

    #[test]
    fn the_page_shows_the_newest_active_key_as_seen() {
        let none: [KeyRow; 0] = [];
        assert_eq!(seen(&none), "none");
        let rows = [row(3, true), row(2, false), row(1, false)];
        assert_eq!(seen(&rows), "2");
        assert_eq!(seen(&[row(2, true)]), "none");
    }

    #[test]
    fn seen_is_none_or_an_id_that_the_kit_accepts() {
        assert_eq!(newest_seen("none"), Ok(None));
        assert_eq!(newest_seen("2"), Ok(Some(2)));
        assert_eq!(newest_seen("9007199254740991"), Ok(Some((1 << 53) - 1)));
        for bad in [
            "",
            "0",
            "-1",
            "+2",
            " 2",
            "2 ",
            "1e3",
            "x",
            "None",
            "9007199254740992",
            "99999999999999999999",
        ] {
            assert_eq!(newest_seen(bad), Err(BadSeen), "{bad:?}");
        }
    }

    fn token() -> api_tokens::NewToken {
        api_tokens::TokenFormat::new("ink_live_")
            .unwrap()
            .generate()
            .unwrap()
    }

    #[test]
    fn a_known_batch_stores_or_says_that_the_keys_changed() {
        let token = token();
        let mode = api_tokens::sql::CreateMode::Replace { newest_seen: None };
        let create = api_tokens::sql::create("app", "a@example.org", &token, "k", mode, 1).unwrap();
        // Result 0 is the guarded insert, result 1 the revoke (no rows).
        assert_eq!(
            after_create(&create, Some(&[vec![7], vec![]])),
            Created::Stored
        );
        assert_eq!(
            after_create(&create, Some(&[vec![], vec![]])),
            Created::Changed
        );
        // Only the last result, as a host of 0.2.0 read it: not "no row".
        assert_eq!(after_create(&create, Some(&[vec![]])), Created::Unknown);
        assert_eq!(
            after_create(&create, Some(&[vec![7, 8], vec![]])),
            Created::Unknown
        );
        assert_eq!(after_create(&create, None), Created::Unknown);
    }

    #[test]
    fn after_an_unknown_outcome_the_new_key_is_found_or_not() {
        let token = token();
        let mode = api_tokens::sql::CreateMode::Replace {
            newest_seen: Some(3),
        };
        let create = api_tokens::sql::create("app", "a@example.org", &token, "k", mode, 1).unwrap();
        assert_eq!(after_find(&create, Some(&[9])), Found::Stored);
        assert_eq!(after_find(&create, Some(&[])), Found::NotStored);
        assert_eq!(after_find(&create, Some(&[9, 10])), Found::Unknown);
        assert_eq!(after_find(&create, None), Found::Unknown);
    }

    #[test]
    fn a_row_as_the_page_shows_it() {
        let view = KeyView::from(&row(7, true));
        assert_eq!(view.hint, "ink_live_abcd…");
        assert_eq!(view.created, "1970-01-01 00:00 UTC");
        assert_eq!(view.last_used, "never");
        assert_eq!(view.revoked.as_deref(), Some("1970-01-02 00:00 UTC"));
    }

    #[test]
    fn names_and_ids_from_the_form() {
        assert_eq!(name("  "), "API key");
        assert_eq!(name(" CI server "), "CI server");
        assert_eq!(revoke_id("12"), Some(12));
        for bad in ["", "0", "-1", "1e3", "x", "9999999999999999999999"] {
            assert_eq!(revoke_id(bad), None, "{bad}");
        }
    }
}
