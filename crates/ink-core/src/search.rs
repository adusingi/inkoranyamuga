//! `search()` of `src/lib/search.ts`: trigram search, letter browse, domain
//! filter, pages and totals.

use crate::index::Index;
use crate::text::{browse_letter, js_trim};
use crate::trigram::trigrams;
use crate::view::EntryView;

/// `MIN_SIMILARITY` of `search.ts`. PostgreSQL compares `similarity()`
/// (`real`) with this untyped parameter as `real`, so the comparison is in
/// 32-bit floats: a similarity of exactly 1/20 does not pass.
const MIN_SIMILARITY: f32 = 0.05;

/// The page size of `search.ts` when the caller gives none.
pub const DEFAULT_LIMIT: u32 = 20;

/// The largest page size of `search.ts`; a larger `limit` is reduced to it.
pub const MAX_LIMIT: u32 = 100;

/// The options of a search; `None` means the default of `search.ts`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SearchOptions<'a> {
    /// Exact domain name; blank means all domains.
    pub domain: Option<&'a str>,
    /// One letter from A to Z (any case); used only when the query is blank.
    pub letter: Option<&'a str>,
    /// Page number from 1; smaller values mean 1.
    pub page: Option<i64>,
    /// Results per page, 1 to 100; default 20.
    pub limit: Option<i64>,
}

/// One result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hit<'a> {
    /// The entry.
    pub entry: EntryView<'a>,
    /// `(similarity(headword) * 2 + similarity(english) + similarity(french)) / 4`
    /// in 64-bit floats, as PostgreSQL computes it; `None` when browsing.
    pub score: Option<f64>,
}

/// One page of results.
#[derive(Debug, Clone, PartialEq)]
pub struct SearchPage<'a> {
    /// The results of this page.
    pub hits: Vec<Hit<'a>>,
    /// The number of results on all pages.
    pub total: usize,
    /// The page number that was used.
    pub page: u64,
    /// The page size that was used.
    pub limit: u32,
}

/// Which domain a search keeps.
#[derive(Clone, Copy)]
enum DomainFilter {
    All,
    Only(u32),
    /// A name that no domain has: nothing matches.
    Nothing,
}

impl DomainFilter {
    fn keeps(self, domain_id: u32) -> bool {
        match self {
            Self::All => true,
            Self::Only(id) => domain_id == id,
            Self::Nothing => false,
        }
    }
}

impl Index {
    /// Searches like `search(query, options)` of `src/lib/search.ts`.
    ///
    /// - A blank query with a letter lists the headwords that start with it
    ///   (`ILIKE 'A%'`); a blank query without a letter lists all entries.
    ///   Both are in headword order.
    /// - Any other query keeps the entries where the headword, the English
    ///   terms or the French terms have a similarity above 0.05, ordered by
    ///   score (highest first), then headword.
    /// - Equal headwords (and scores) are ordered by [`EntryView::id`]. PostgreSQL
    ///   gives them in no fixed order; this is the one stable choice.
    pub fn search<'a>(&'a self, query: &str, options: &SearchOptions<'_>) -> SearchPage<'a> {
        let page = u64::try_from(options.page.unwrap_or(1).max(1)).unwrap_or(1);
        let limit = options
            .limit
            .unwrap_or(i64::from(DEFAULT_LIMIT))
            .clamp(1, i64::from(MAX_LIMIT));
        let limit = u32::try_from(limit).unwrap_or(DEFAULT_LIMIT);
        let offset =
            usize::try_from((page - 1).saturating_mul(u64::from(limit))).unwrap_or(usize::MAX);
        let take = limit as usize;

        let domain = match options.domain.map(js_trim).filter(|d| !d.is_empty()) {
            None => DomainFilter::All,
            Some(name) => self
                .parts
                .domains
                .iter()
                .find(|d| d.name == name)
                .map_or(DomainFilter::Nothing, |d| DomainFilter::Only(d.id)),
        };
        let query = js_trim(query);

        if !query.is_empty() {
            let (hits, total) = self.ranked(query, domain, offset, take);
            return SearchPage {
                hits,
                total,
                page,
                limit,
            };
        }

        let letter = options
            .letter
            .and_then(browse_letter)
            .map(|c| c.to_ascii_lowercase());
        let mut total = 0;
        let mut hits = Vec::with_capacity(take.min(self.len()));
        for &i in &self.parts.by_headword {
            if !domain.keeps(self.domain_of(i)) {
                continue;
            }
            if letter.is_some() && self.first_lower.get(i as usize).copied().flatten() != letter {
                continue;
            }
            if total >= offset
                && hits.len() < take
                && let Some(entry) = self.entry(i)
            {
                hits.push(Hit { entry, score: None });
            }
            total += 1;
        }
        SearchPage {
            hits,
            total,
            page,
            limit,
        }
    }

    /// The scored part of [`Index::search`] for a non-blank query.
    fn ranked(
        &self,
        query: &str,
        domain: DomainFilter,
        offset: usize,
        take: usize,
    ) -> (Vec<Hit<'_>>, usize) {
        let q = trigrams(query);
        if q.is_empty() {
            return (Vec::new(), 0);
        }
        let mut scored: Vec<(f64, u32)> = Vec::new();
        for (i, record) in self.parts.records.iter().enumerate() {
            let i = u32::try_from(i).unwrap_or(u32::MAX);
            if !domain.keeps(record.domain_id) {
                continue;
            }
            let fields = &record.fields;
            let h = crate::trigram::similarity_of(self.set(&fields.headword), &q);
            let e = crate::trigram::similarity_of(self.set(&fields.english), &q);
            let f = crate::trigram::similarity_of(self.set(&fields.french), &q);
            if h > MIN_SIMILARITY || e > MIN_SIMILARITY || f > MIN_SIMILARITY {
                // `real * 2` is `real * double precision` in PostgreSQL, so
                // the whole expression is in double precision.
                let score = (f64::from(h) * 2.0 + f64::from(e) + f64::from(f)) / 4.0;
                scored.push((score, i));
            }
        }
        scored.sort_unstable_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then(self.rank[a.1 as usize].cmp(&self.rank[b.1 as usize]))
        });
        let total = scored.len();
        let hits = scored
            .iter()
            .skip(offset)
            .take(take)
            .filter_map(|&(score, i)| {
                Some(Hit {
                    entry: self.entry(i)?,
                    score: Some(score),
                })
            })
            .collect();
        (hits, total)
    }
}
