//! `search()` of `src/lib/search.ts`: trigram search, letter browse, domain
//! filter, pages and totals.

use crate::exact::Candidates;
use crate::index::Index;
use crate::synonym::SynonymSets;
use crate::text::{browse_letter, js_trim};
use crate::translate::term_key;
use crate::trigram::{ratio, shared_of, trigrams};
use crate::view::EntryView;

/// `MIN_SIMILARITY` of `search.ts`. PostgreSQL compares `similarity()`
/// (`real`) with this untyped parameter as `real`, so the comparison is in
/// 32-bit floats: a similarity of exactly 1/20 does not pass.
const MIN_SIMILARITY: f32 = 0.05;

/// The page size of `search.ts` when the caller gives none.
pub const DEFAULT_LIMIT: u32 = 20;

/// The largest page size of `search.ts`; a larger `limit` is reduced to it.
pub const MAX_LIMIT: u32 = 100;

/// The order of the results of a query. The caller always names it:
/// [`SearchOptions`] has no default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    /// By score (highest first), then headword: the order of PostgreSQL,
    /// which the routes of the old app (`/api/terms`) keep.
    Similarity,
    /// First the entries that have exactly the query as their headword,
    /// synonym, English term or French term, then all other entries in the
    /// order of [`Order::Similarity`]; in both groups by score, then
    /// headword. "Exactly" has the meaning of [`Index::translate`]. An exact
    /// entry is a result also when its score is low or 0.
    ExactFirst,
}

/// The options of a search; `None` means the default of `search.ts`.
#[derive(Debug, Clone, Copy)]
pub struct SearchOptions<'a> {
    /// Exact domain name; blank means all domains.
    pub domain: Option<&'a str>,
    /// One letter from A to Z (any case); used only when the query is blank.
    pub letter: Option<&'a str>,
    /// Page number from 1; smaller values mean 1.
    pub page: Option<i64>,
    /// Results per page, 1 to 100; default 20.
    pub limit: Option<i64>,
    /// The order of the results of a query; a browse is always in headword
    /// order.
    pub order: Order,
}

impl SearchOptions<'_> {
    /// The defaults of `search.ts`, in this order.
    pub const fn new(order: Order) -> Self {
        Self {
            domain: None,
            letter: None,
            page: None,
            limit: None,
            order,
        }
    }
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
    ///   score (highest first), then headword. [`Order::ExactFirst`] also
    ///   keeps the exact entries, and puts them first.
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
            let (hits, total) = self.ranked(query, options.order, domain, offset, take);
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
        order: Order,
        domain: DomainFilter,
        offset: usize,
        take: usize,
    ) -> (Vec<Hit<'_>>, usize) {
        let q = trigrams(query);
        let key = match order {
            Order::ExactFirst => Some(term_key(query)),
            Order::Similarity if q.is_empty() => return (Vec::new(), 0),
            Order::Similarity => None,
        };
        let synonym_sets = self.synonym_sets();
        // (exact, score, entry): the exact entries sort first.
        let mut scored: Vec<(bool, f64, u32)> = Vec::new();
        for (i, record) in self.parts.records.iter().enumerate() {
            let i = u32::try_from(i).unwrap_or(u32::MAX);
            if !domain.keeps(record.domain_id) {
                continue;
            }
            let fields = &record.fields;
            let (hs, es, fs) = (
                self.set(&fields.headword),
                self.set(&fields.english),
                self.set(&fields.french),
            );
            let (hn, en, fn_) = (shared_of(hs, &q), shared_of(es, &q), shared_of(fs, &q));
            let (h, e, f) = (ratio(hs, &q, hn), ratio(es, &q, en), ratio(fs, &q, fn_));
            let (s, synonym_full) = best_synonym(synonym_sets, i, &q);
            // A synonym counts like the headword.
            let h = h.max(s);
            let exact = key.as_deref().is_some_and(|key| {
                // A field with the query as a term has all its trigrams.
                let candidates = Candidates {
                    headword: hn == q.len(),
                    english: en == q.len(),
                    french: fn_ == q.len(),
                    synonym: synonym_full,
                };
                self.is_exact(i, record, key, candidates)
            });
            if exact || h > MIN_SIMILARITY || e > MIN_SIMILARITY || f > MIN_SIMILARITY {
                // `real * 2` is `real * double precision` in PostgreSQL, so
                // the whole expression is in double precision.
                let score = (f64::from(h) * 2.0 + f64::from(e) + f64::from(f)) / 4.0;
                scored.push((exact, score, i));
            }
        }
        scored.sort_unstable_by(|a, b| {
            b.0.cmp(&a.0)
                .then(b.1.total_cmp(&a.1))
                .then(self.rank[a.2 as usize].cmp(&self.rank[b.2 as usize]))
        });
        let total = scored.len();
        let hits = scored
            .iter()
            .skip(offset)
            .take(take)
            .filter_map(|&(_, score, i)| {
                Some(Hit {
                    entry: self.entry(i)?,
                    score: Some(score),
                })
            })
            .collect();
        (hits, total)
    }
}

/// The best similarity of the synonyms of the entry at position `i` with the
/// query trigrams `q`, and whether one synonym has all of them (0 and false
/// for an entry without a synonym).
fn best_synonym(sets: &SynonymSets, i: u32, q: &[crate::trigram::Trigram]) -> (f32, bool) {
    sets.of(i).fold((0.0, false), |(best, full), set| {
        let shared = shared_of(set, q);
        (best.max(ratio(set, q, shared)), full || shared == q.len())
    })
}
