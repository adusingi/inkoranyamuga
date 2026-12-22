//! The JSON bodies of the routes, with the fields in the order of the
//! Next.js app (the column order of its SQL) and its number format.

use ink_core::{Dictionary, Entry, Hit, SearchPage};
use serde::{Serialize, Serializer};

/// A score as `JSON.stringify` writes a JavaScript number: a whole number
/// without `.0`. Scores lie in (0.0125, 1], where the shortest decimal
/// form of serde_json (ryu) and of JavaScript are the same digits.
struct JsNumber(f64);

impl Serialize for JsNumber {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let n = self.0;
        // A whole number below 2^53 is an exact i64.
        if n.fract() == 0.0 && n.abs() < 9_007_199_254_740_992.0 {
            #[allow(clippy::cast_possible_truncation, reason = "whole and below 2^53")]
            return serializer.serialize_i64(n as i64);
        }
        serializer.serialize_f64(n)
    }
}

/// One row: `SELECT e.entry_id, …, d.name AS domain_name [, score]`.
#[derive(Serialize)]
struct Row<'a> {
    entry_id: &'a str,
    headword_kin: &'a str,
    pronunciation: Option<&'a str>,
    synonym_kin: Option<&'a str>,
    english_terms: &'a [String],
    french_terms: &'a [String],
    definition_kin: &'a str,
    source_page: Option<i32>,
    source_year: Option<i32>,
    domain_name: Option<&'a str>,
    /// Only a search with a query selects a score.
    #[serde(skip_serializing_if = "Option::is_none")]
    score: Option<JsNumber>,
}

impl<'a> Row<'a> {
    fn new(dict: &'a Dictionary, entry: &'a Entry, score: Option<f64>) -> Self {
        Self {
            entry_id: &entry.entry_id,
            headword_kin: &entry.headword_kin,
            pronunciation: entry.pronunciation.as_deref(),
            synonym_kin: entry.synonym_kin.as_deref(),
            english_terms: &entry.english_terms,
            french_terms: &entry.french_terms,
            definition_kin: &entry.definition_kin,
            source_page: entry.source_page,
            source_year: entry.source_year,
            domain_name: dict.domain(entry.domain_id).map(|d| d.name.as_str()),
            score: score.map(JsNumber),
        }
    }
}

/// `{ data, total, page, limit }` of `search()`.
#[derive(Serialize)]
struct Page<'a> {
    data: Vec<Row<'a>>,
    total: usize,
    page: u64,
    limit: u32,
}

/// `{ id, name }` of `SELECT id, name FROM domains`.
#[derive(Serialize)]
struct DomainRow<'a> {
    id: u32,
    name: &'a str,
}

/// `{ data }` of the domain routes.
#[derive(Serialize)]
struct Domains<'a> {
    data: Vec<DomainRow<'a>>,
}

/// Structs of strings and numbers only: serialization cannot fail.
fn to_json(value: &impl Serialize) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// The body of the search routes.
pub fn search_page(dict: &Dictionary, page: &SearchPage<'_>) -> String {
    to_json(&Page {
        data: page
            .hits
            .iter()
            .map(|h: &Hit<'_>| Row::new(dict, h.entry, h.score))
            .collect(),
        total: page.total,
        page: page.page,
        limit: page.limit,
    })
}

/// The body of `/api/terms/{id}`.
pub fn entry(dict: &Dictionary, entry: &Entry) -> String {
    to_json(&Row::new(dict, entry, None))
}

/// The body of the domain routes: `ORDER BY name`. The production database
/// (`en_US.utf8` on musl) compares names by bytes, as `str` does.
pub fn domains(dict: &Dictionary) -> String {
    let mut data: Vec<DomainRow<'_>> = dict
        .domains
        .iter()
        .map(|d| DomainRow {
            id: d.id,
            name: &d.name,
        })
        .collect();
    data.sort_by(|a, b| a.name.cmp(b.name));
    to_json(&Domains { data })
}

/// `{"error": message}`.
pub fn error(message: &str) -> String {
    to_json(&serde_json::json!({ "error": message }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_as_javascript_writes_them() {
        let write = |n| to_json(&JsNumber(n));
        assert_eq!(write(1.0), "1");
        assert_eq!(write(0.5), "0.5");
        assert_eq!(write(0.25), "0.25");
        assert_eq!(write(0.026_988_636_702_299_118), "0.026988636702299118");
        assert_eq!(write(0.337_500_000_372_529_03), "0.33750000037252903");
    }

    #[test]
    fn an_error_is_one_field() {
        assert_eq!(error("Search failed"), r#"{"error":"Search failed"}"#);
    }
}
