//! `cargo xtask seed`: the SQL that fills a D1 database from
//! `data/dictionary.json`, for `wrangler d1 execute --file`.
//!
//! The file is the same for the same data, and running it a second time
//! changes no row. It is safe when it stops halfway (the documentation of
//! D1 does not say that a file runs as one transaction): the pieces of the
//! new version are written before `dictionary_current` names it, and the
//! pieces of other versions are deleted only after that.

use ink_core::{Dictionary, Index};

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
    /// The hash of the stored form that names this data version.
    pub version: String,
    /// The pieces of the stored form, in order.
    pub chunks: Vec<String>,
    /// All SQL statements, one per line.
    pub statements: Vec<String>,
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
    let stored = Index::new(dict.clone()).to_stored();
    let version = fnv1a(&stored);
    // The fixed part of a piece statement, without the body literal.
    let fixed = format!(
        "INSERT INTO dictionary_chunks (version, seq, body) VALUES ('{version}', 999999, ) \
         ON CONFLICT (version, seq) DO NOTHING;"
    )
    .len();
    let chunks = cut(&stored, MAX_CHUNK_STATEMENT_BYTES - fixed);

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
    for (seq, body) in chunks.iter().enumerate() {
        let mut sql = format!(
            "INSERT INTO dictionary_chunks (version, seq, body) VALUES ('{version}', {seq}, "
        );
        push(&mut sql, &Value::Text(body));
        sql.push_str(") ON CONFLICT (version, seq) DO NOTHING;");
        statements.push(sql);
    }
    let count = u32::try_from(chunks.len()).unwrap_or(u32::MAX);
    let bytes = u32::try_from(stored.len()).unwrap_or(u32::MAX);
    statements.push(upsert(
        "dictionary_current",
        &["id", "version", "chunks", "bytes"],
        &[
            1u32.into(),
            version.as_str().into(),
            count.into(),
            bytes.into(),
        ],
    ));
    statements.push(format!(
        "DELETE FROM dictionary_chunks WHERE version <> '{version}';"
    ));
    Seed {
        version,
        chunks,
        statements,
    }
}

impl Seed {
    /// The SQL file: a header comment, then one statement per line.
    pub fn sql(&self) -> String {
        let mut out = format!(
            "-- Written by `cargo xtask seed` from data/dictionary.json. Do not edit.\n\
             -- Data version {}, {} pieces.\n",
            self.version,
            self.chunks.len()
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
mod tests {
    use super::*;

    const DICTIONARY: &str = include_str!("../../data/dictionary.json");

    fn literal_len(text: &str) -> usize {
        let mut out = String::new();
        push(&mut out, &Value::Text(text));
        out.len()
    }

    fn dictionary() -> Dictionary {
        match Dictionary::from_json(DICTIONARY) {
            Ok(dict) => dict,
            Err(e) => panic!("{e}"),
        }
    }

    #[test]
    fn the_pieces_join_to_the_stored_form_and_fit_d1() {
        let dict = dictionary();
        let seed = seed(&dict);
        assert_eq!(seed.chunks.concat(), Index::new(dict).to_stored());
        assert!(seed.chunks.len() > 1, "{}", seed.chunks.len());
        assert!(seed.longest_statement() <= MAX_CHUNK_STATEMENT_BYTES);
        assert!(check(&seed).is_ok());
        for chunk in &seed.chunks {
            assert!(!chunk.is_empty());
            assert!(literal_len(chunk) < MAX_CHUNK_STATEMENT_BYTES);
        }
        // One statement per line: no statement has a line break.
        assert_eq!(seed.sql().lines().count(), seed.statements.len() + 2);
    }

    #[test]
    fn the_same_data_gives_the_same_file() {
        let (a, b) = (seed(&dictionary()), seed(&dictionary()));
        assert_eq!(a.sql(), b.sql());
        assert_eq!(a.version.len(), 16);
        // The domains, the entries, 2 deletes, the pieces, the pointer, 1 delete.
        let dict = dictionary();
        let rows = dict.domains.len() + dict.entries.len();
        assert_eq!(a.statements.len(), rows + 2 + a.chunks.len() + 2);
    }

    #[test]
    fn cut_keeps_characters_whole_and_counts_quotes() {
        let pieces = cut("ab’c'd", 2 + 4);
        assert_eq!(pieces.concat(), "ab’c'd");
        assert!(pieces.iter().all(|p| literal_len(p) <= 6), "{pieces:?}");
        assert_eq!(fnv1a(""), "cbf29ce484222325");
        assert_eq!(fnv1a("a"), "af63dc4c8601ec8c");
    }
}
