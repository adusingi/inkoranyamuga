//! The check after an import: ONE `SELECT` that returns counts and row
//! numbers of the export only, never an address, a hint or a hash. Run it
//! with `wrangler d1 execute … --command` (a remote `--file` returns no
//! rows, only counts of queries).
//!
//! - After `import-keys`: how many written rows are stored for their
//!   owner and are active, and the numbers of the rows that are not.
//! - After `import-keys --revokes`: how many revoked rows of the export
//!   are still active in D1 (must be 0), and their numbers.

use ink_worker::caller::APP;

use crate::import::Written;
use crate::revoke::Revoked;

/// The longest SQL statement that D1 accepts, in bytes (D1 limits).
pub const MAX_STATEMENT_BYTES: usize = 100_000;

/// A text literal of SQL.
fn text(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

/// The statement, or an error when D1 would refuse its length.
fn fits(sql: String) -> Result<String, String> {
    if sql.len() > MAX_STATEMENT_BYTES {
        return Err(format!(
            "the check is {} bytes, more than the {MAX_STATEMENT_BYTES} of one D1 statement; \
             split the export into smaller files",
            sql.len()
        ));
    }
    Ok(sql)
}

/// The check of an import: columns `expected`, `stored_active`, and
/// `failed_rows` (row numbers separated by spaces, empty when all pass).
///
/// # Errors
///
/// The statement is longer than [`MAX_STATEMENT_BYTES`].
pub fn imported(rows: &[Written]) -> Result<String, String> {
    if rows.is_empty() {
        return Ok("SELECT 0 AS expected, 0 AS stored_active, '' AS failed_rows;\n".to_owned());
    }
    let values: Vec<String> = rows
        .iter()
        .map(|r| format!("({}, X'{}', {})", r.row, r.digest, text(&r.principal)))
        .collect();
    fits(format!(
        "WITH e(row, digest, principal) AS (VALUES {}) \
SELECT count(*) AS expected, coalesce(sum(t.id IS NOT NULL), 0) AS stored_active, \
coalesce(group_concat(CASE WHEN t.id IS NULL THEN e.row END, ' '), '') AS failed_rows \
FROM e LEFT JOIN api_tokens t ON t.digest = e.digest AND t.app = {} \
AND t.principal = e.principal AND t.revoked_at IS NULL;\n",
        values.join(", "),
        text(APP)
    ))
}

/// The check of the revokes: columns `revoked`, `still_active`, and
/// `active_rows` (row numbers of revoked keys that are still active).
///
/// # Errors
///
/// The statement is longer than [`MAX_STATEMENT_BYTES`].
pub fn revoked(rows: &[Revoked]) -> Result<String, String> {
    if rows.is_empty() {
        return Ok("SELECT 0 AS revoked, 0 AS still_active, '' AS active_rows;\n".to_owned());
    }
    let values: Vec<String> = rows
        .iter()
        .map(|r| format!("({}, X'{}')", r.row, r.digest))
        .collect();
    fits(format!(
        "WITH e(row, digest) AS (VALUES {}) \
SELECT count(*) AS revoked, coalesce(sum(t.id IS NOT NULL), 0) AS still_active, \
coalesce(group_concat(CASE WHEN t.id IS NOT NULL THEN e.row END, ' '), '') AS active_rows \
FROM e LEFT JOIN api_tokens t ON t.digest = e.digest AND t.app = {} \
AND t.revoked_at IS NULL;\n",
        values.join(", "),
        text(APP)
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "tests")]
#[path = "check_tests.rs"]
mod tests;
