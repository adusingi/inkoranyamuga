//! The settings of sign-in, keys and contact, from Worker variables and
//! secrets. Each check names the setting that failed, never its value.
//!
//! | Setting | Kind | Meaning |
//! | --- | --- | --- |
//! | `PUBLIC_ORIGIN` | variable | the only origin of the site; `https://` for sign-in |
//! | `AUTH_MASTER_KEY` | secret | 64 hexadecimal digits; the key of the sign-in digests and of the message form (`forms`) |
//! | `APP_DEPLOYMENT` | variable | only `development` allows Mailpit; missing is production |
//! | `EMAIL_FROM`, `EMAIL_FROM_NAME` | variables | the sender (`mail-delivery`) |
//! | `ZEPTOMAIL_SEND_MAIL_TOKEN` | secret | the mail provider in production |
//! | `MAILPIT_ENABLED`, `MAILPIT_URL` | variables | the mail sink in development |
//! | `CONTACT_EMAIL` | secret | the inbox of the contact form |

use mail_delivery::{Deployment, MailTransport};
use passwordless_auth::ChallengeKeys;

use crate::caller::APP;
use crate::surface;

/// The variable of the deployment.
pub const DEPLOYMENT_VAR: &str = "APP_DEPLOYMENT";
/// The secret of the sign-in keys.
pub const MASTER_KEY_VAR: &str = "AUTH_MASTER_KEY";
/// The secret that names the inbox of the contact form.
pub const CONTACT_VAR: &str = "CONTACT_EMAIL";
/// The name in the sign-in email.
pub const BRAND: &str = "Inkoranyamuga";
/// The accent of the sign-in email (`passwordless-email`): the button is
/// white text on it, the link is it on white, so it needs 4.5:1 on white
/// (WCAG AA). The main colour of the site (`tokens.css`, `--accent`).
pub const EMAIL_ACCENT: &str = "2e6b3a";

/// A setting that is missing or not valid: the name, for the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Problem(pub &'static str);

/// Only the exact value `development` is development; anything else, a
/// missing value too, is production (`mail-delivery` README, "Selection
/// rule"): Mailpit is then refused.
pub fn deployment(value: Option<&str>) -> Deployment {
    match value {
        Some("development") => Deployment::Development,
        _ => Deployment::Production,
    }
}

/// The checked origin (`PUBLIC_ORIGIN`, the same check as the agent
/// surface). Never the request URL or `Host`.
///
/// # Errors
///
/// It is missing or not an origin.
pub fn origin(var: &impl Fn(&str) -> Option<String>) -> Result<String, Problem> {
    let value = var(surface::ORIGIN_VAR);
    surface::origin(value.as_deref())
        .map(str::to_owned)
        .map_err(|_| Problem(surface::ORIGIN_VAR))
}

/// The origin of sign-in: `https://` only, because the `__Host-` cookies
/// need `Secure` and `passwordless-email` accepts only an `https` link.
///
/// # Errors
///
/// It is missing, not an origin, or not `https`.
pub fn sign_in_origin(var: &impl Fn(&str) -> Option<String>) -> Result<String, Problem> {
    let origin = origin(var)?;
    if origin.starts_with("https://") {
        Ok(origin)
    } else {
        Err(Problem(surface::ORIGIN_VAR))
    }
}

/// The keys of the sign-in digests, from `AUTH_MASTER_KEY`.
///
/// # Errors
///
/// It is missing or not 64 hexadecimal digits.
pub fn challenge_keys(var: &impl Fn(&str) -> Option<String>) -> Result<ChallengeKeys, Problem> {
    let problem = Problem(MASTER_KEY_VAR);
    let master = var(MASTER_KEY_VAR)
        .and_then(|value| super::unhex::<32>(value.trim()))
        .ok_or(problem)?;
    ChallengeKeys::new(&master).map_err(|_| problem)
}

/// The keys of the message form (stamp and digests), from the same
/// `AUTH_MASTER_KEY`: `forms` derives them with its own salt and labels,
/// so no key equals a sign-in key. No new secret.
///
/// # Errors
///
/// It is missing or not 64 hexadecimal digits.
pub fn form_keys(var: &impl Fn(&str) -> Option<String>) -> Result<forms::FormKeys, Problem> {
    let problem = Problem(MASTER_KEY_VAR);
    let master = var(MASTER_KEY_VAR)
        .and_then(|value| super::unhex::<32>(value.trim()))
        .ok_or(problem)?;
    forms::FormKeys::new(&master).map_err(|_| problem)
}

/// The mail provider (`mail-delivery` selection rule, with the deployment
/// of [`deployment`]). `MailTransport::NotConfigured` is not an error: the
/// forms answer 503 and store nothing.
///
/// # Errors
///
/// A mail setting is present but not valid (Mailpit in production too).
pub fn mail(var: &impl Fn(&str) -> Option<String>) -> Result<MailTransport, Problem> {
    let deployment = deployment(var(DEPLOYMENT_VAR).as_deref());
    MailTransport::from_vars(var, APP, deployment).map_err(|_| Problem("mail settings"))
}

/// The inbox of the contact form (`CONTACT_EMAIL`), as `mail-delivery`
/// accepts a recipient.
///
/// # Errors
///
/// It is missing or not a recipient that `mail-delivery` accepts.
pub fn contact_inbox(var: &impl Fn(&str) -> Option<String>) -> Result<String, Problem> {
    var(CONTACT_VAR)
        .map(|value| value.trim().to_owned())
        .filter(|value| super::principal::is_recipient(value))
        .ok_or(Problem(CONTACT_VAR))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_email_accent_reaches_4_5_to_1_for_the_button_and_the_link() {
        use crate::pages::contrast::{colour, ratio};
        let accent = colour(&format!("#{EMAIL_ACCENT}"), None).unwrap_or_else(|| panic!("hex"));
        let white = colour("#ffffff", None).unwrap_or_else(|| panic!("hex"));
        // The button: white text on the accent. The link: the accent on
        // the white card of passwordless-email.
        let shown = ratio(accent, white);
        assert!(shown >= 4.5, "{EMAIL_ACCENT}: {shown:.2}:1");
    }

    fn vars(pairs: &[(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        let pairs = pairs.to_vec();
        move |name| {
            pairs
                .iter()
                .find(|(n, _)| *n == name)
                .map(|(_, v)| (*v).to_owned())
        }
    }

    const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    #[test]
    fn only_development_is_development() {
        assert_eq!(deployment(Some("development")), Deployment::Development);
        for other in [None, Some(""), Some("Development"), Some("dev")] {
            assert_eq!(deployment(other), Deployment::Production, "{other:?}");
        }
    }

    #[test]
    fn sign_in_needs_an_https_origin() {
        let https = vars(&[("PUBLIC_ORIGIN", "https://ink.example")]);
        assert_eq!(sign_in_origin(&https), Ok("https://ink.example".to_owned()));
        let http = vars(&[("PUBLIC_ORIGIN", "http://127.0.0.1:8791")]);
        assert!(origin(&http).is_ok());
        assert_eq!(sign_in_origin(&http), Err(Problem("PUBLIC_ORIGIN")));
        assert_eq!(origin(&vars(&[])), Err(Problem("PUBLIC_ORIGIN")));
        let bad = vars(&[("PUBLIC_ORIGIN", "https://a/b")]);
        assert_eq!(origin(&bad), Err(Problem("PUBLIC_ORIGIN")));
    }

    #[test]
    fn the_master_key_is_64_hex_digits() {
        assert!(challenge_keys(&vars(&[("AUTH_MASTER_KEY", KEY)])).is_ok());
        for bad in ["", "abc", &KEY[1..]] {
            let found = challenge_keys(&vars(&[("AUTH_MASTER_KEY", bad)]));
            assert!(matches!(found, Err(Problem("AUTH_MASTER_KEY"))), "{bad}");
        }
        assert!(challenge_keys(&vars(&[])).is_err());
        assert!(form_keys(&vars(&[("AUTH_MASTER_KEY", KEY)])).is_ok());
        for bad in ["", "abc", &KEY[1..]] {
            let found = form_keys(&vars(&[("AUTH_MASTER_KEY", bad)]));
            assert!(matches!(found, Err(Problem("AUTH_MASTER_KEY"))), "{bad}");
        }
    }

    #[test]
    fn mailpit_is_refused_without_the_development_setting() {
        let mailpit = [
            ("EMAIL_FROM", "noreply@mobayilo.com"),
            ("MAILPIT_ENABLED", "true"),
            ("MAILPIT_URL", "http://127.0.0.1:18026"),
        ];
        assert_eq!(mail(&vars(&mailpit)).err(), Some(Problem("mail settings")));
        let mut dev = mailpit.to_vec();
        dev.push(("APP_DEPLOYMENT", "development"));
        assert!(mail(&vars(&dev)).is_ok_and(|m| m.is_configured()));
        let none = mail(&vars(&[("EMAIL_FROM", "noreply@mobayilo.com")]));
        assert!(none.is_ok_and(|m| !m.is_configured()));
    }

    #[test]
    fn a_zeptomail_token_with_base64_padding_is_accepted() {
        // A synthetic token, not a real one. With kit 0.3.0 a token that
        // ends with `=` or `==` gave "mail settings not valid", and the
        // first email test of the preview sent nothing.
        for token in [
            "PHtE6r1Synthetic+Test/Token.Only-Value_0123456789==",
            "PHtE6r1Synthetic+Test/Token.Only-Value_0123456789=",
            "Zoho-enczapikey PHtE6r1Synthetic+Test/Token.Only-Value_0123456789==",
        ] {
            let found = mail(&vars(&[
                ("EMAIL_FROM", "noreply@mobayilo.com"),
                ("EMAIL_FROM_NAME", "Inkoranyamuga"),
                ("ZEPTOMAIL_SEND_MAIL_TOKEN", token),
            ]));
            assert!(found.is_ok_and(|m| m.is_configured()), "{token}");
        }
        // Padding only at the end, and at most two.
        for bad in [
            "PHtE6r1Synthetic+Test/Token.Only-Value_0123456789===",
            "PHtE6r1Synthetic=Test/Token.Only-Value_0123456789",
        ] {
            let found = mail(&vars(&[
                ("EMAIL_FROM", "noreply@mobayilo.com"),
                ("ZEPTOMAIL_SEND_MAIL_TOKEN", bad),
            ]));
            assert_eq!(found.err(), Some(Problem("mail settings")), "{bad}");
        }
    }

    #[test]
    fn the_contact_inbox_is_a_recipient() {
        let found = contact_inbox(&vars(&[("CONTACT_EMAIL", " team@example.org ")]));
        assert_eq!(found, Ok("team@example.org".to_owned()));
        for bad in ["", "Team@Example.org", "team@x.test", "nobody"] {
            let found = contact_inbox(&vars(&[("CONTACT_EMAIL", bad)]));
            assert_eq!(found, Err(Problem("CONTACT_EMAIL")), "{bad}");
        }
    }
}
