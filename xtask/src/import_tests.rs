//! Tests of `import-keys` with made-up rows only.

use super::*;

const HEADER: &str = "key_hash,key_prefix,name,email,created_at,revoked_at\n";
/// SHA-256 of a made-up key; any 64 lower-case hex digits do here.
const HASH: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";
const HASH2: &str = "60303ae22b998861bce3b28f33eec1be758a213c86c93c076dbe9f558c11c752";

fn run(rows: &str) -> Import {
    import(&format!("{HEADER}{rows}")).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn an_active_row_becomes_one_import_statement() {
    let out = run(&format!(
        "{HASH},ink_live_AbC-_9x,\"Ann, CI\",\" Ann@Example.ORG \",2026-03-01 12:34:56.789,\n"
    ));
    assert_eq!((out.rows, out.written, out.renamed), (1, 1, 0));
    assert!(out.refused.is_empty());
    assert_eq!(
        out.sql,
        format!(
            "INSERT INTO api_tokens (app, principal, digest, hint, name, created_at) VALUES \
('inkoranyamuga', 'ann@example.org', X'{HASH}', 'ink_live_AbC-', 'Ann, CI', 1772368496) \
ON CONFLICT(digest) DO NOTHING RETURNING id;\n"
        )
    );
}

#[test]
fn two_active_keys_of_one_address_are_kept() {
    let rows = format!(
        "{HASH},ink_live_aaaaaaa,a,a@example.org,2026-01-01 00:00:00,\n{HASH2},ink_live_bbbbbbb,b,A@example.org,2026-01-02 00:00:00,\n"
    );
    assert_eq!(run(&rows).written, 2);
}

#[test]
fn each_refused_row_is_counted_under_its_reason() {
    let rows = [
        format!("{HASH},ink_live_aaaaaaa,a,a@example.org,2026-01-01 00:00:00,2026-02-01 00:00:00"),
        format!("{HASH},sk_live_aaaaaaaa,a,a@example.org,2026-01-01 00:00:00,"),
        format!("{HASH},ink_live_aaaa,a,a@example.org,2026-01-01 00:00:00,"),
        format!("{HASH},ink_live_aa+aaaa,a,a@example.org,2026-01-01 00:00:00,"),
        format!(
            "{},ink_live_aaaaaaa,a,a@example.org,2026-01-01 00:00:00,",
            HASH.to_uppercase()
        ),
        format!(
            "{},ink_live_aaaaaaa,a,a@example.org,2026-01-01 00:00:00,",
            &HASH[1..]
        ),
        format!("{HASH},ink_live_aaaaaaa,a,a@x.test,2026-01-01 00:00:00,"),
        format!("{HASH},ink_live_aaaaaaa,a,a@example.org,2026-01-01T00:00:00Z,"),
        format!("{HASH},ink_live_aaaaaaa,a,a@example.org"),
    ];
    let out = run(&format!("{}\n", rows.join("\n")));
    assert_eq!((out.rows, out.written), (9, 0));
    let want: BTreeMap<&str, usize> = [
        ("revoked", 1),
        ("no ink_live_ prefix", 1),
        ("not the key shape of the kit", 2),
        ("not a 64-digit hash", 2),
        ("not an account address", 1),
        ("not a timestamp", 1),
        ("wrong number of fields", 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(out.refused, want);
    assert!(out.sql.is_empty());
}

#[test]
fn a_name_that_the_kit_refuses_gets_the_default_name() {
    let long = "n".repeat(101);
    let out = run(&format!(
        "{HASH},ink_live_aaaaaaa,{long},a@example.org,2026-01-01 00:00:00,\n"
    ));
    assert_eq!((out.written, out.renamed), (1, 1));
    assert!(out.sql.contains("'API key'"));
}

#[test]
fn the_report_holds_counts_and_reasons_only() {
    let out = run(&format!(
        "{HASH},ink_live_aaaaaaa,Secret Name,secret@example.org,2026-01-01 00:00:00,\n{HASH2},x,a,b@example.org,2026-01-01 00:00:00,\n"
    ));
    let report = out.report();
    assert_eq!(
        report,
        "2 rows read, 1 statements written (0 with the default name)\nrefused, no ink_live_ prefix: 1"
    );
    for secret in ["secret@", "Secret Name", HASH, "ink_live_a", "b@example"] {
        assert!(!report.contains(secret), "{secret}");
    }
}

#[test]
fn a_quote_in_a_name_is_doubled() {
    let out = run(&format!(
        "{HASH},ink_live_aaaaaaa,O'Brien,a@example.org,2026-01-01 00:00:00,\n"
    ));
    assert!(out.sql.contains("'O''Brien'"));
}

#[test]
fn a_missing_column_is_an_error() {
    assert!(import("key_hash,name\n").is_err());
}

#[test]
fn debug_shows_counts_and_never_a_value_of_a_row() {
    let out = run(&format!(
        "{HASH},ink_live_AbC-_9x,laptop,ann@example.org,2026-03-01 12:34:56,\n"
    ));
    let shown = format!("{out:?}");
    for private in ["ann@", "example.org", HASH, "AbC", "laptop", "INSERT"] {
        assert!(!shown.contains(private), "{shown}");
    }
    assert!(shown.contains("written: 1"), "{shown}");
}
