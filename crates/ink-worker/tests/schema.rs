//! The D1 migrations are the tables of the kit crates, and every
//! rate-limit level has a binding with the same name, limit and period.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use ink_worker::caller::{ANONYMOUS, KEY, LEGACY, SITE};
use ink_worker::mail_limits::{CONTACT, MAIL_NETWORK, SIGN_IN};

#[test]
fn the_key_migration_is_the_schema_of_api_tokens() {
    let migration = include_str!("../migrations/0002_api_tokens.sql");
    assert!(migration.contains(api_tokens::sql::SCHEMA.trim()));
}

/// `wrangler.jsonc` as JSON: `//` comments removed outside strings.
fn config() -> serde_json::Value {
    let text = include_str!("../wrangler.jsonc");
    let (mut out, mut chars) = (String::new(), text.chars().peekable());
    let (mut in_string, mut escaped) = (false, false);
    while let Some(c) = chars.next() {
        if in_string {
            in_string = escaped || c != '"';
            escaped = !escaped && c == '\\';
        } else if c == '"' {
            in_string = true;
        } else if c == '/' && chars.peek() == Some(&'/') {
            while chars.peek().is_some_and(|&n| n != '\n') {
                chars.next();
            }
            continue;
        }
        out.push(c);
    }
    serde_json::from_str(&out).unwrap()
}

/// The top level (local), then each deploy environment.
fn workers(config: &serde_json::Value) -> Vec<(&str, &serde_json::Value)> {
    let mut out = vec![("local", config)];
    for env in ["preview", "production"] {
        out.push((env, &config["env"][env]));
    }
    out
}

#[test]
fn every_level_has_its_binding_in_every_environment() {
    let config = config();
    for (env, worker) in workers(&config) {
        let bindings = worker["ratelimits"].as_array().unwrap();
        assert_eq!(bindings.len(), 7, "{env}");
        let mut ids = Vec::new();
        for level in [SITE, ANONYMOUS, KEY, LEGACY, CONTACT, SIGN_IN, MAIL_NETWORK] {
            let binding = bindings
                .iter()
                .find(|b| b["name"] == level.name())
                .unwrap_or_else(|| panic!("{env}: {}", level.name()));
            assert_eq!(binding["simple"]["limit"], level.limit(), "{env}");
            assert_eq!(
                binding["simple"]["period"],
                level.period().seconds(),
                "{env}"
            );
            let id: u32 = binding["namespace_id"].as_str().unwrap().parse().unwrap();
            // 1001 to 1005 belong to other Workers of the account.
            assert!(!(1001..=1005).contains(&id), "{env}: {id}");
            ids.push(id);
        }
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), 7, "{env}: each level has its own namespace");
        // Preview never counts in production: 2131 to 2137, production
        // and local 2031 to 2037.
        let first = if env == "preview" { 2131 } else { 2031 };
        assert_eq!(unique, (first..first + 7).collect::<Vec<_>>(), "{env}");
    }
}

/// What `MIGRATION_0_3` adds to the schema of 0.2.0.
const NETWORK_COLUMN: &str =
    ",\n    network_digest BLOB CHECK(network_digest IS NULL OR length(network_digest) = 32)";
const NETWORK_INDEX: &str = "CREATE INDEX IF NOT EXISTS passwordless_sends_network\n    ON passwordless_sends(app, network_digest, sent_at);\n";

#[test]
fn the_kit_migration_0_3_is_the_crate_text_unchanged() {
    let migration = include_str!("../migrations/0004_passwordless_auth_0_3.sql");
    assert!(migration.ends_with(passwordless_auth::sql::MIGRATION_0_3));
    // Before the crate text: only comment lines.
    let head = &migration[..migration.len() - passwordless_auth::sql::MIGRATION_0_3.len()];
    assert!(head.lines().all(|line| line.starts_with("-- ")), "{head}");
}

#[test]
fn the_sign_in_migrations_give_the_schema_of_passwordless_auth() {
    // 0003 is the schema of 0.2.0 and never changes (D1 does not run it
    // again); 0004 adds the network column and its index.
    let schema = passwordless_auth::sql::SCHEMA;
    let migration_0_3 = passwordless_auth::sql::MIGRATION_0_3;
    assert!(schema.contains(NETWORK_COLUMN) && schema.contains(NETWORK_INDEX));
    assert!(migration_0_3.contains("ADD COLUMN network_digest BLOB\n    CHECK(network_digest IS NULL OR length(network_digest) = 32);"));
    assert!(migration_0_3.contains(NETWORK_INDEX));
    let schema_0_2 = schema
        .replace(NETWORK_COLUMN, "")
        .replace(NETWORK_INDEX, "");
    let migration = include_str!("../migrations/0003_passwordless_auth.sql");
    assert!(migration.contains(schema_0_2.trim()));
}

#[test]
fn migration_0006_is_the_schema_of_forms_unchanged() {
    // The kit text after a head of comment lines only; a new schema of
    // `forms` needs a new migration file (D1 does not run 0006 again).
    let migration = include_str!("../migrations/0006_form_sends.sql");
    assert!(migration.ends_with(forms::sql::SCHEMA));
    let head = &migration[..migration.len() - forms::sql::SCHEMA.len()];
    assert!(
        !head.trim().is_empty(),
        "a comment says where the text comes from"
    );
    assert!(head.lines().all(|line| line.starts_with("-- ")), "{head}");
}

#[test]
fn logs_stay_off_and_no_secret_is_in_the_configuration() {
    let parsed = config();
    for (env, worker) in workers(&parsed) {
        assert_eq!(worker["observability"]["enabled"], false, "{env}");
    }
    let config = include_str!("../wrangler.jsonc");
    for secret in [
        "AUTH_MASTER_KEY\":",
        "ZEPTOMAIL_SEND_MAIL_TOKEN\":",
        "CONTACT_EMAIL\":",
        "APP_DEPLOYMENT\":",
        "MAILPIT_ENABLED\":",
        "MAILPIT_URL\":",
    ] {
        assert!(!config.contains(secret), "{secret}");
    }
}

#[test]
fn only_the_preview_sends_noindex_nofollow() {
    let config = config();
    let header = |env: &str| {
        let worker = if env == "local" {
            &config
        } else {
            &config["env"][env]
        };
        ink_worker::robots::header(worker["vars"][ink_worker::robots::VAR].as_str())
    };
    assert_eq!(header("preview"), Some(ink_worker::robots::HEADER));
    assert_eq!(header("production"), None);
    assert_eq!(header("local"), None);
}
