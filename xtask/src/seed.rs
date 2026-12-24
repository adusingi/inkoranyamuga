//! `cargo xtask seed`: the SQL that fills a D1 database from
//! `data/dictionary.json`, for `wrangler d1 execute --file`.
//!
//! The file is the same for the same data, and running it a second time
//! changes no row. It is safe when it stops halfway (the documentation of
//! D1 does not say that a file runs as one transaction): the pieces of the
//! new version are written before a pointer names it, and the pieces of
//! other versions are deleted only after that.
//!
//! It writes the index in two stored forms (ticket 22): form 3, which the
//! Worker reads through the row of `dictionary_forms`, and form 2, which
//! the Workers before ticket 22 read through `dictionary_current`. So such
//! a Worker keeps working between the seed and the deploy, and after a
//! rollback.

use ink_core::{Dictionary, Index};

/// The stored form that the Worker reads (`ink-index/3|`): its row of
/// `dictionary_forms`.
const FORM: u32 = 3;

use crate::sql::{MAX_STATEMENT_BYTES, Value, push, upsert};

/// The largest piece statement this seed writes: below the D1 limit, with
/// room to spare.
const MAX_CHUNK_STATEMENT_BYTES: usize = 90_000;

/// The columns of `entries`, key first (`migrations/0001_dictionary.sql`).
const ENTRY_COLUMNS: [&str; 11] = [
    "id",
    "entry_id",
    "headword_kin",
    "pronunciation",
    "synonym_kin",
    "english_terms",
    "french_terms",
    "domain_id",
    "definition_kin",
    "source_page",
    "source_year",
];

/// The seed of one dictionary.
pub struct Seed {
    /// The hash of the stored form (form 3) that names this data version.
    pub version: String,
    /// The pieces of the stored form, in order.
    pub chunks: Vec<String>,
    /// The hash of the stored form 2 of the same data.
    pub version_2: String,
    /// The pieces of the stored form 2, in order.
    pub chunks_2: Vec<String>,
    /// All SQL statements, one per line.
    pub statements: Vec<String>,
}

/// One stored text: its version, its pieces and the statements that write
/// the pieces.
struct Stored {
    version: String,
    chunks: Vec<String>,
    bytes: u32,
}

impl Stored {
    fn new(text: &str) -> Self {
        let version = fnv1a(text);
        // The fixed part of a piece statement, without the body literal.
        let fixed = format!(
            "INSERT INTO dictionary_chunks (version, seq, body) VALUES ('{version}', 999999, ) \
             ON CONFLICT (version, seq) DO NOTHING;"
        )
        .len();
        Self {
            chunks: cut(text, MAX_CHUNK_STATEMENT_BYTES - fixed),
            bytes: u32::try_from(text.len()).unwrap_or(u32::MAX),
            version,
        }
    }

    fn count(&self) -> u32 {
        u32::try_from(self.chunks.len()).unwrap_or(u32::MAX)
    }

    fn push_pieces(&self, statements: &mut Vec<String>) {
        let version = &self.version;
        for (seq, body) in self.chunks.iter().enumerate() {
            let mut sql = format!(
                "INSERT INTO dictionary_chunks (version, seq, body) VALUES ('{version}', {seq}, "
            );
            push(&mut sql, &Value::Text(body));
            sql.push_str(") ON CONFLICT (version, seq) DO NOTHING;");
            statements.push(sql);
        }
    }
}

/// FNV-1a, 64 bits, as 16 hex digits: a name for one version of the
/// data, not a protection against a forged text.
fn fnv1a(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// Cuts `text` into pieces whose literal has at most `max` bytes, at
/// character boundaries.
fn cut(text: &str, max: usize) -> Vec<String> {
    let mut chunks = vec![String::new()];
    let mut len = 2;
    for c in text.chars() {
        let add = c.len_utf8() + usize::from(c == '\'');
        if len + add > max {
            chunks.push(String::new());
            len = 2;
        }
        len += add;
        if let Some(last) = chunks.last_mut() {
            last.push(c);
        }
    }
    chunks
}

fn ids(values: impl Iterator<Item = u32>) -> String {
    values
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The seed of `dict`: its rows, and the stored form of its index.
pub fn seed(dict: &Dictionary) -> Seed {
    let stored = Stored::new(&Index::new(dict.clone()).to_stored());
    let stored_2 = Stored::new(&dict.to_stored_form_2());

    let mut statements = Vec::new();
    for d in &dict.domains {
        statements.push(upsert(
            "domains",
            &["id", "name"],
            &[d.id.into(), d.name.as_str().into()],
        ));
    }
    for e in &dict.entries {
        // A JSON array of strings: serialization cannot fail.
        let english = serde_json::to_string(&e.english_terms).unwrap_or_default();
        let french = serde_json::to_string(&e.french_terms).unwrap_or_default();
        let values: [Value<'_>; 11] = [
            e.id.into(),
            e.entry_id.as_str().into(),
            e.headword_kin.as_str().into(),
            e.pronunciation.as_deref().into(),
            e.synonym_kin.as_deref().into(),
            english.as_str().into(),
            french.as_str().into(),
            e.domain_id.into(),
            e.definition_kin.as_str().into(),
            e.source_page.into(),
            e.source_year.into(),
        ];
        statements.push(upsert("entries", &ENTRY_COLUMNS, &values));
    }
    statements.push(format!(
        "DELETE FROM entries WHERE id NOT IN ({});",
        ids(dict.entries.iter().map(|e| e.id))
    ));
    statements.push(format!(
        "DELETE FROM domains WHERE id NOT IN ({});",
        ids(dict.domains.iter().map(|d| d.id))
    ));
    stored_2.push_pieces(&mut statements);
    stored.push_pieces(&mut statements);
    statements.push(upsert(
        "dictionary_current",
        &["id", "version", "chunks", "bytes"],
        &[
            1u32.into(),
            stored_2.version.as_str().into(),
            stored_2.count().into(),
            stored_2.bytes.into(),
        ],
    ));
    statements.push(upsert(
        "dictionary_forms",
        &["form", "version", "chunks", "bytes"],
        &[
            FORM.into(),
            stored.version.as_str().into(),
            stored.count().into(),
            stored.bytes.into(),
        ],
    ));
    statements.push(format!(
        "DELETE FROM dictionary_chunks WHERE version NOT IN ('{}', '{}');",
        stored.version, stored_2.version
    ));
    Seed {
        version: stored.version,
        chunks: stored.chunks,
        version_2: stored_2.version,
        chunks_2: stored_2.chunks,
        statements,
    }
}

impl Seed {
    /// The SQL file: a header comment, then one statement per line.
    pub fn sql(&self) -> String {
        let mut out = format!(
            "-- Written by `cargo xtask seed` from data/dictionary.json. Do not edit.\n\
             -- Data version {}, {} pieces; form 2 version {}, {} pieces.\n",
            self.version,
            self.chunks.len(),
            self.version_2,
            self.chunks_2.len()
        );
        for statement in &self.statements {
            out.push_str(statement);
            out.push('\n');
        }
        out
    }

    /// The length of the longest statement, in bytes.
    pub fn longest_statement(&self) -> usize {
        self.statements.iter().map(String::len).max().unwrap_or(0)
    }
}

/// Checks the limits of D1 for every statement.
pub fn check(seed: &Seed) -> Result<(), String> {
    match seed.longest_statement() {
        n if n > MAX_STATEMENT_BYTES => Err(format!(
            "a statement has {n} bytes; D1 accepts at most {MAX_STATEMENT_BYTES}"
        )),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests;
