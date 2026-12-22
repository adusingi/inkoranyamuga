//! The keys of an account on `/get-api-key`: the rows of
//! `api_tokens::sql::list`, their view, the name of a new key, and the
//! guard against a create that the user did not see.
//!
//! **The guard (ticket 05, decision 7).** A new key replaces the active
//! one (`CreateMode::Replace`) and is shown once, in the answer of the
//! `POST`. When the browser loads that answer again, it sends the form
//! again; without a guard that would replace the new key in silence. So
//! the form holds the id of the newest active key that the page showed
//! ([`seen`]), and a create runs only while the list still has it
//! ([`create_allowed`]).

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

/// Whether a create may run: the form was made from the list as it is
/// now. A form loaded again after a create, or from an older page, makes
/// nothing.
pub fn create_allowed(posted_seen: &str, rows: &[KeyRow]) -> bool {
    posted_seen == seen(rows)
}

/// Whether the answer of a create may show its new key (row `created`):
/// only while the list read after the create has it active. Two creates
/// at the same time both pass [`create_allowed`]; the later batch revokes
/// the key of the earlier one, which must then not be shown as working.
/// A revoke after this read is still possible (ACCOUNTS.md, "Known
/// limits").
pub fn show_new_key(created: i64, rows: &[KeyRow]) -> bool {
    rows.iter()
        .any(|row| row.id == created && row.revoked_at.is_none())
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
    fn the_guard_sees_the_newest_active_key() {
        let none: [KeyRow; 0] = [];
        assert_eq!(seen(&none), "none");
        assert!(create_allowed("none", &none));
        let rows = [row(3, true), row(2, false), row(1, false)];
        assert_eq!(seen(&rows), "2");
        assert!(create_allowed("2", &rows));
        // The answer of a create, loaded again: the list has a newer key.
        let after = [row(4, false), row(3, true), row(2, true), row(1, true)];
        assert!(!create_allowed("2", &after));
        assert!(!create_allowed("none", &rows));
        assert!(!create_allowed("", &rows));
        // Every key revoked after the page was made.
        let revoked = [row(2, true)];
        assert!(!create_allowed("2", &revoked));
    }

    #[test]
    fn a_new_key_shows_only_while_it_is_active() {
        // Two creates at the same time: the second revoked the first.
        let after = [row(5, false), row(4, true), row(2, true)];
        assert!(show_new_key(5, &after));
        assert!(!show_new_key(4, &after));
        // Missing from the list (another request, or a lost read).
        assert!(!show_new_key(9, &after));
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
