//! `cargo xtask import-keys <export.csv> <out.sql>`: the active keys of
//! the old `api_keys` table as D1 statements of `api_tokens::sql::import`
//! (ticket 05). The export holds addresses and hashes, so neither file
//! may be inside the repository, and the report holds counts only.
//!
//! Rules of a row, in order; a refused row is counted under its reason:
//!
//! 1. `revoked_at` is empty: the kit import has no revoked state, so a
//!    revoked row would become active again.
//! 2. `key_prefix` starts with `ink_live_`.
//! 3. The key has the exact shape of the kit parser: the old prefix
//!    column is `ink_live_` and 7 characters; with 25 more characters it
//!    must pass `TokenFormat::parse` (only the stored part can be checked;
//!    the old code always made 32 base64url characters).
//! 4. `key_hash` is 64 lower-case hexadecimal digits (`TokenDigest::from_hex`).
//! 5. `email` is an account (`ink_worker::account::principal::normalize`,
//!    the rule of sign-in).
//! 6. `created_at` is a PostgreSQL timestamp without a zone, read as UTC.
//!
//! Two active keys of one address are both kept. A name that the kit
//! refuses becomes the default name. A second run changes nothing
//! (`ON CONFLICT(digest) DO NOTHING`).

use std::collections::BTreeMap;

use api_tokens::sql::{self, Statement, Value};
use api_tokens::{TokenDigest, TokenFormat};
use ink_worker::account::{dates, keys, principal};
use ink_worker::caller::{APP, KEY_PREFIX};

/// The columns that the export must have (`docs/RUNBOOK.md`).
pub const COLUMNS: [&str; 6] = [
    "key_hash",
    "key_prefix",
    "name",
    "email",
    "created_at",
    "revoked_at",
];

/// One written row, for the check after the import (`check.rs`).
#[derive(Clone, PartialEq, Eq)]
pub struct Written {
    /// The number of the row in the export: 1 is the first row after the
    /// header.
    pub row: usize,
    /// The SHA-256 of the key, 64 lower-case hexadecimal digits.
    pub digest: String,
    /// The account that must own the key.
    pub principal: String,
}

/// The result: the SQL and the counts. Its `Debug` shows the counts only:
/// the SQL holds addresses and hashes.
#[derive(Default, PartialEq, Eq)]
pub struct Import {
    /// One statement per line.
    pub sql: String,
    /// The written rows, in the order of the export.
    pub written_rows: Vec<Written>,
    /// Rows read (without the header).
    pub rows: usize,
    /// Statements written.
    pub written: usize,
    /// Rows written with the default name.
    pub renamed: usize,
    /// Refused rows by reason.
    pub refused: BTreeMap<&'static str, usize>,
}

impl std::fmt::Debug for Import {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Import")
            .field("sql_bytes", &self.sql.len())
            .field("rows", &self.rows)
            .field("written", &self.written)
            .field("renamed", &self.renamed)
            .field("refused", &self.refused)
            .finish()
    }
}

impl Import {
    /// The report: counts and reasons, never a value of a row.
    pub fn report(&self) -> String {
        let mut out = format!(
            "{} rows read, {} statements written ({} with the default name)",
            self.rows, self.written, self.renamed
        );
        for (reason, count) in &self.refused {
            out.push_str(&format!("\nrefused, {reason}: {count}"));
        }
        out
    }
}

/// A statement as SQL text: each `?N` replaced by its value as a
/// literal (text in single quotes, a BLOB as `X'…'`).
pub fn literal(statement: &Statement<'_>) -> String {
    let params = statement.params();
    let mut out = String::new();
    let mut chars = statement.sql().chars().peekable();
    while let Some(c) = chars.next() {
        if c != '?' {
            out.push(c);
            continue;
        }
        let mut digits = String::new();
        while let Some(d) = chars.peek().filter(|d| d.is_ascii_digit()) {
            digits.push(*d);
            chars.next();
        }
        let value = digits
            .parse::<usize>()
            .ok()
            .and_then(|n| params.get(n.wrapping_sub(1)));
        match value {
            Some(Value::Integer(n)) => out.push_str(&n.to_string()),
            Some(Value::Text(text)) => out.push_str(&format!("'{}'", text.replace('\'', "''"))),
            Some(Value::Blob(bytes)) => {
                out.push_str("X'");
                out.push_str(&ink_worker::account::hex(bytes));
                out.push('\'');
            }
            None => out.push_str("NULL"),
        }
    }
    out.push(';');
    out
}

/// One row: its statement, whether it got the default name, and its
/// digest (hex) and owner.
type Row = (String, bool, String, String);

/// One row of the export, by the rules of the module documentation.
fn row(format: &TokenFormat, field: &dyn Fn(&str) -> String) -> Result<Row, &'static str> {
    if !field("revoked_at").is_empty() {
        return Err("revoked");
    }
    let prefix = field("key_prefix");
    if !prefix.starts_with(KEY_PREFIX) {
        return Err("no ink_live_ prefix");
    }
    // The stored part, then filler of the alphabet: only the stored part
    // can fail the parser. Checked before the slice below.
    let shape = Err("not the key shape of the kit");
    if prefix.len() != KEY_PREFIX.len() + 7 {
        return shape;
    }
    if format
        .parse(&format!(
            "{prefix}{}",
            "A".repeat(api_tokens::SECRET_CHARS - 7)
        ))
        .is_err()
    {
        return shape;
    }
    let hex = field("key_hash");
    let digest = TokenDigest::from_hex(&hex).map_err(|_| "not a 64-digit hash")?;
    let owner = principal::normalize(&field("email")).ok_or("not an account address")?;
    let created = dates::parse_utc(&field("created_at")).ok_or("not a timestamp")?;
    let hint = format
        .hint(&prefix[..KEY_PREFIX.len() + api_tokens::HINT_CHARS])
        .map_err(|_| "not the key shape of the kit")?;
    let old_name = field("name");
    let name = keys::name(&old_name);
    if let Ok(statement) = sql::import(APP, &owner, &digest, &hint, name, created) {
        return Ok((literal(&statement), false, hex, owner));
    }
    let statement = sql::import(APP, &owner, &digest, &hint, keys::DEFAULT_NAME, created)
        .map_err(|_| "refused by api-tokens")?;
    Ok((literal(&statement), true, hex, owner))
}

/// The data rows of an export, each with its number (1 is the first row
/// after the header) and its fields by column name; `None` for a row with
/// the wrong number of fields.
pub type Rows = Vec<(usize, Option<BTreeMap<&'static str, String>>)>;

/// The rows of an export.
///
/// # Errors
///
/// The CSV cannot be read or lacks a column of [`COLUMNS`].
pub fn rows(csv: &str) -> Result<Rows, String> {
    let records = crate::csv::records(csv).ok_or("the CSV has a quote that is not closed")?;
    let mut records = records.into_iter();
    let header = records.next().ok_or("the CSV is empty")?;
    let mut index = BTreeMap::new();
    for name in COLUMNS {
        let at = header
            .iter()
            .position(|h| h == name)
            .ok_or_else(|| format!("the CSV has no column {name}"))?;
        index.insert(name, at);
    }
    let rows = records.enumerate().map(|(n, record)| {
        let fields = (record.len() == header.len()).then(|| {
            index
                .iter()
                .map(|(name, at)| (*name, record[*at].clone()))
                .collect()
        });
        (n + 1, fields)
    });
    Ok(rows.collect())
}

/// The import of a whole export.
///
/// # Errors
///
/// The CSV cannot be read or lacks a column of [`COLUMNS`].
pub fn import(csv: &str) -> Result<Import, String> {
    let format = TokenFormat::new(KEY_PREFIX).map_err(|_| "the key prefix")?;
    let mut out = Import::default();
    for (number, fields) in rows(csv)? {
        out.rows += 1;
        let Some(fields) = fields else {
            *out.refused.entry("wrong number of fields").or_default() += 1;
            continue;
        };
        let field = |name: &str| fields.get(name).cloned().unwrap_or_default();
        match row(&format, &field) {
            Ok((statement, renamed, digest, principal)) => {
                out.sql.push_str(&statement);
                out.sql.push('\n');
                out.written += 1;
                out.renamed += usize::from(renamed);
                out.written_rows.push(Written {
                    row: number,
                    digest,
                    principal,
                });
            }
            Err(reason) => *out.refused.entry(reason).or_default() += 1,
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "import_tests.rs"]
mod tests;
