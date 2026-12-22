//! The signed-in page of `/get-api-key`: the new key once, the messages,
//! the create form with its guard, the list and the revoke forms.

use askama::Template;

use super::PageReply;
use super::account::answer;
use super::facts::{Tier, WITH_KEY};
use super::layout::Layout;
use crate::account::keys::{self, KeyRow, KeyView};

/// A message above the key list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyNotice {
    /// The text.
    pub text: &'static str,
    /// An error (`role="alert"`), not a success.
    pub bad: bool,
}

/// The messages of the key page, with their status.
pub mod key_notices {
    use super::KeyNotice;

    /// The batch failed or its reply was lost (`api-tokens` README, step 4).
    pub const MAYBE: KeyNotice = KeyNotice {
        text: "A key was maybe made, but it cannot be shown. If the list has a key that you do not know, revoke it, then make a new one.",
        bad: true,
    };
    /// The form was made from an older list (a create loaded again, or the
    /// other of two creates at the same time): nothing was made.
    pub const CHANGED: KeyNotice = KeyNotice {
        text: "Your keys changed since this page was made, so no key was made. Check the list below.",
        bad: true,
    };
    /// After an unknown outcome, the check found that no key of this
    /// request is stored (or it was already revoked).
    pub const NOT_STORED: KeyNotice = KeyNotice {
        text: "No key was made: the request failed. Check the list below, then try again.",
        bad: true,
    };
    /// The key is stored and shown, but the list after it failed.
    pub const LIST_FAILED: KeyNotice = KeyNotice {
        text: "Your new key is made and works. The list of your keys cannot be loaded now, so it is empty below; load this page again to see it.",
        bad: true,
    };
    /// One key revoked.
    pub const REVOKED: KeyNotice = KeyNotice {
        text: "The key is revoked. It no longer works.",
        bad: false,
    };
    /// No active key of this account with that id.
    pub const NOT_FOUND: KeyNotice = KeyNotice {
        text: "No active key of yours has this id. Nothing was revoked.",
        bad: true,
    };
    /// `api-tokens` refused the name.
    pub const BAD_NAME: KeyNotice = KeyNotice {
        text: "The name is too long or holds a control character. Use at most 100 bytes.",
        bad: true,
    };
}

/// `/get-api-key` signed in.
#[derive(Template)]
#[template(path = "account/keys.html")]
struct KeysPage<'a> {
    layout: Layout,
    with_key: Tier,
    principal: &'a str,
    csrf: &'a str,
    seen: String,
    has_active: bool,
    keys: Vec<KeyView>,
    new_key: Option<&'a str>,
    notice: Option<KeyNotice>,
    name: &'a str,
}

/// What the signed-in key page shows.
pub struct KeysState<'a> {
    /// The account.
    pub principal: &'a str,
    /// The CSRF state of the session, in hexadecimal.
    pub csrf: &'a str,
    /// The keys, newest first, as the list statement gave them.
    pub rows: &'a [KeyRow],
    /// A key that was just made: shown once.
    pub new_key: Option<&'a str>,
    /// A message above the list.
    pub notice: Option<KeyNotice>,
    /// The typed name, kept after an error.
    pub name: &'a str,
}

/// The signed-in key page with `status`.
pub fn keys_page(origin: &str, status: u16, state: &KeysState<'_>) -> PageReply {
    let page = KeysPage {
        layout: Layout::new(
            "Your API keys — Inkoranyamuga",
            "Make, list and revoke your keys for the Inkoranyamuga API.",
            origin,
            "/get-api-key",
        ),
        with_key: WITH_KEY,
        principal: state.principal,
        csrf: state.csrf,
        seen: keys::seen(state.rows),
        has_active: keys::newest_active(state.rows).is_some(),
        keys: state.rows.iter().map(KeyView::from).collect(),
        new_key: state.new_key,
        notice: state.notice,
        name: state.name,
    };
    answer(&page, status, false, origin)
}
