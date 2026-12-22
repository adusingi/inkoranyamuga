//! The account: an email address, trimmed and in lowercase (map decision
//! N5). Sign-in, the key list, the revoke and `cargo xtask import-keys`
//! use this one rule, so an imported key belongs to the person who signs
//! in with the same address.
//!
//! The address must also pass the rules of the kit, asked through the kit
//! itself: `mail-delivery` must accept it as a recipient (the sign-in email
//! goes there), and `api-tokens` as a principal (its keys are stored under
//! it). No rule of the kit is copied here.

use mail_delivery::Message;

use crate::caller::APP;

/// Whether `mail-delivery` accepts `address` as a recipient: a canonical,
/// lowercase mailbox on a real domain.
pub fn is_recipient(address: &str) -> bool {
    Message::new("check", address, "check", "check", None).is_ok()
}

/// The account of a typed address: trimmed, in lowercase, and accepted by
/// `mail-delivery` (recipient) and `api-tokens` (principal). `None`: the
/// address cannot be an account.
pub fn normalize(typed: &str) -> Option<String> {
    let address = typed.trim().to_lowercase();
    let accepted = is_recipient(&address) && api_tokens::sql::list(APP, &address).is_ok();
    accepted.then_some(address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_account_is_trimmed_and_in_lowercase() {
        assert_eq!(
            normalize("  Reader.Code@Example.COM \n").as_deref(),
            Some("reader.code@example.com")
        );
    }

    #[test]
    fn the_kit_refuses_what_cannot_be_an_account() {
        for bad in [
            "",
            "no-at-sign",
            "a@b",
            "a@localhost",
            "a@x.test",
            "a b@example.com",
            "a@@example.com",
            "\u{e9}t\u{e9}@example.com",
        ] {
            assert_eq!(normalize(bad), None, "{bad}");
        }
    }
}
