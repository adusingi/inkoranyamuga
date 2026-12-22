//! The D1 migration of the keys is the table of `api-tokens`, and every
//! rate-limit level has a binding with the same name, limit and period.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

use ink_worker::caller::{ANONYMOUS, KEY, LEGACY, SITE};

#[test]
fn the_key_migration_is_the_schema_of_api_tokens() {
    let migration = include_str!("../migrations/0002_api_tokens.sql");
    assert!(migration.contains(api_tokens::sql::SCHEMA.trim()));
}

#[test]
fn every_level_has_its_binding_in_wrangler_jsonc() {
    let config = include_str!("../wrangler.jsonc");
    let mut ids = Vec::new();
    for level in [SITE, ANONYMOUS, KEY, LEGACY] {
        let start = config
            .find(&format!("\"name\": \"{}\"", level.name()))
            .unwrap();
        let line = &config[start..start + config[start..].find('}').unwrap() + 1];
        let want = format!(
            "\"simple\": {{ \"limit\": {}, \"period\": {} }}",
            level.limit(),
            level.period().seconds()
        );
        assert!(line.contains(&want), "{line}");
        let id = line.split("\"namespace_id\": \"").nth(1).unwrap();
        let id: u32 = id[..id.find('"').unwrap()].parse().unwrap();
        // 1001 to 1005 belong to other Workers of the account.
        assert!(!(1001..=1005).contains(&id), "{id}");
        ids.push(id);
    }
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 4, "each level has its own namespace");
}
