//! `cargo xtask import-keys --revokes <export.csv> <out.sql>`: the keys
//! that a second export of the old `api_keys` table shows as revoked,
//! revoked in D1 too (docs/RUNBOOK-CLOUDFLARE.md, the second export after
//! the switch). The report holds counts only.
//!
//! A row with a `revoked_at` becomes one `UPDATE` of the active row of the
//! same digest (only the digest identifies a key; the address is not
//! needed). It keeps the old time of the revoke. A row without
//! `revoked_at` is active and is not touched here: the normal import of
//! the same export adds it when it is new. A second run changes nothing
//! (`revoked_at IS NULL`).

use std::collections::BTreeMap;

use api_tokens::TokenDigest;
use ink_worker::account::dates;
use ink_worker::caller::APP;

/// One revoke row, for the check (`check.rs`).
#[derive(Clone, PartialEq, Eq)]
pub struct Revoked {
    /// The number of the row in the export (1: the first after the header).
    pub row: usize,
    /// The SHA-256 of the key, 64 lower-case hexadecimal digits.
    pub digest: String,
}

/// The result. Its `Debug` shows the counts only.
#[derive(Default, PartialEq, Eq)]
pub struct Revokes {
    /// One statement per line.
    pub sql: String,
    /// The revoke rows, in the order of the export.
    pub revoked_rows: Vec<Revoked>,
    /// Rows read (without the header).
    pub rows: usize,
    /// Rows without `revoked_at` (not touched).
    pub active: usize,
    /// Refused rows by reason.
    pub refused: BTreeMap<&'static str, usize>,
}

impl std::fmt::Debug for Revokes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Revokes")
            .field("sql_bytes", &self.sql.len())
            .field("rows", &self.rows)
            .field("written", &self.revoked_rows.len())
            .field("active", &self.active)
            .field("refused", &self.refused)
            .finish()
    }
}

impl Revokes {
    /// The report: counts and reasons, never a value of a row.
    pub fn report(&self) -> String {
        let mut out = format!(
            "{} rows read, {} revoke statements written, {} active rows not touched",
            self.rows,
            self.revoked_rows.len(),
            self.active
        );
        for (reason, count) in &self.refused {
            out.push_str(&format!("\nrefused, {reason}: {count}"));
        }
        out
    }
}

/// The revokes of a whole export.
///
/// # Errors
///
/// The CSV cannot be read or lacks a column of the import.
pub fn revokes(csv: &str) -> Result<Revokes, String> {
    let mut out = Revokes::default();
    for (number, fields) in crate::import::rows(csv)? {
        out.rows += 1;
        let Some(fields) = fields else {
            *out.refused.entry("wrong number of fields").or_default() += 1;
            continue;
        };
        let field = |name: &str| fields.get(name).cloned().unwrap_or_default();
        let revoked_at = field("revoked_at");
        if revoked_at.is_empty() {
            out.active += 1;
            continue;
        }
        let digest = field("key_hash");
        if TokenDigest::from_hex(&digest).is_err() {
            *out.refused.entry("not a 64-digit hash").or_default() += 1;
            continue;
        }
        let Some(at) = dates::parse_utc(&revoked_at) else {
            *out.refused.entry("not a timestamp").or_default() += 1;
            continue;
        };
        out.sql.push_str(&format!(
            "UPDATE api_tokens SET revoked_at = {at} WHERE app = '{APP}' AND digest = X'{digest}' \
AND revoked_at IS NULL;\n"
        ));
        out.revoked_rows.push(Revoked {
            row: number,
            digest,
        });
    }
    Ok(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "tests")]
mod tests {
    use super::*;

    const HEADER: &str = "key_hash,key_prefix,name,email,created_at,revoked_at\n";
    const HASH: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

    fn run(rows: &str) -> Revokes {
        revokes(&format!("{HEADER}{rows}")).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn a_revoked_row_becomes_one_update_with_its_old_time() {
        let out = run(&format!(
            "{HASH},ink_live_aaaaaaa,a,a@example.org,2026-01-01 00:00:00,2026-02-01 00:00:00.5\n"
        ));
        assert_eq!(
            out.sql,
            format!(
                "UPDATE api_tokens SET revoked_at = 1769904000 WHERE app = 'inkoranyamuga' \
AND digest = X'{HASH}' AND revoked_at IS NULL;\n"
            )
        );
        assert_eq!(out.revoked_rows.len(), 1);
        assert_eq!(out.revoked_rows[0].row, 1);
    }

    #[test]
    fn active_and_refused_rows_are_counted_and_the_report_holds_no_value() {
        let rows = [
            format!("{HASH},ink_live_aaaaaaa,a,ann@example.org,2026-01-01 00:00:00,"),
            format!(
                "{},ink_live_aaaaaaa,a,a@example.org,2026-01-01 00:00:00,2026-02-01 00:00:00",
                HASH.to_uppercase()
            ),
            format!("{HASH},ink_live_aaaaaaa,a,a@example.org,2026-01-01 00:00:00,yesterday"),
            format!("{HASH},ink_live_aaaaaaa,a"),
            format!(
                "{HASH},ink_live_bbbbbbb,b,b@example.org,2026-01-01 00:00:00,2026-02-01 00:00:00"
            ),
        ];
        let out = run(&format!("{}\n", rows.join("\n")));
        let report = out.report();
        assert_eq!(
            report,
            "5 rows read, 1 revoke statements written, 1 active rows not touched\n\
refused, not a 64-digit hash: 1\nrefused, not a timestamp: 1\nrefused, wrong number of fields: 1"
        );
        assert_eq!(out.revoked_rows[0].row, 5);
        let shown = format!("{out:?}");
        for private in ["ann@", "example", HASH, "ink_live", "UPDATE"] {
            assert!(
                !report.contains(private) && !shown.contains(private),
                "{private}"
            );
        }
    }
}
