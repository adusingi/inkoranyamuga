//! Tests of the check statements with made-up rows. The statements run on
//! a real local D1 in `crates/ink-worker/scripts/e2e_accounts/part2.sh`.

use super::*;

const HASH: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

fn written(row: usize, principal: &str) -> Written {
    Written {
        row,
        digest: HASH.to_owned(),
        principal: principal.to_owned(),
    }
}

#[test]
fn the_import_check_is_one_select_of_counts_and_row_numbers() {
    let sql = imported(&[written(1, "a@example.org"), written(3, "o'b@example.org")]).unwrap();
    assert_eq!(sql.matches(';').count(), 1, "one statement");
    assert!(sql.starts_with("WITH e(row, digest, principal) AS (VALUES (1, X'"));
    assert!(sql.contains("(3, X'"));
    assert!(sql.contains("'o''b@example.org'"), "quotes are doubled");
    // Only these three columns come back: counts and row numbers.
    let select = &sql[sql.find("SELECT").unwrap()..sql.find("FROM e").unwrap()];
    assert_eq!(
        select,
        "SELECT count(*) AS expected, coalesce(sum(t.id IS NOT NULL), 0) AS stored_active, \
coalesce(group_concat(CASE WHEN t.id IS NULL THEN e.row END, ' '), '') AS failed_rows "
    );
    assert!(sql.contains("t.principal = e.principal AND t.revoked_at IS NULL"));
    assert!(sql.contains("t.app = 'inkoranyamuga'"));
}

#[test]
fn the_revoke_check_counts_keys_that_are_still_active() {
    let sql = revoked(&[Revoked {
        row: 7,
        digest: HASH.to_owned(),
    }])
    .unwrap();
    assert_eq!(sql.matches(';').count(), 1);
    let select = &sql[sql.find("SELECT").unwrap()..sql.find("FROM e").unwrap()];
    assert_eq!(
        select,
        "SELECT count(*) AS revoked, coalesce(sum(t.id IS NOT NULL), 0) AS still_active, \
coalesce(group_concat(CASE WHEN t.id IS NOT NULL THEN e.row END, ' '), '') AS active_rows "
    );
    assert!(sql.contains("(7, X'"));
}

#[test]
fn an_empty_export_gives_zero_counts() {
    assert!(imported(&[]).unwrap().starts_with("SELECT 0 AS expected"));
    assert!(revoked(&[]).unwrap().starts_with("SELECT 0 AS revoked"));
}

#[test]
fn a_check_longer_than_one_d1_statement_is_refused() {
    let many: Vec<Written> = (1..=2_000).map(|n| written(n, "a@example.org")).collect();
    let refused = imported(&many);
    assert!(refused.is_err_and(|e| e.contains("split the export")));
    let fits: Vec<Written> = (1..=500).map(|n| written(n, "a@example.org")).collect();
    assert!(imported(&fits).is_ok_and(|sql| sql.len() <= MAX_STATEMENT_BYTES));
}
