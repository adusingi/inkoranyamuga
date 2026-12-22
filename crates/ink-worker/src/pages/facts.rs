//! The access numbers that the pages state: the decisions D6, D8 and N2 of
//! `docs/rust-migration/map.md`. The pages read them from here only, so the
//! text never disagrees with itself.
//!
//! Ticket 03 enforces these limits. When its constants exist, this module
//! takes them from there instead of repeating them.

/// One kind of caller and what it may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tier {
    /// Requests per minute for one client.
    pub per_minute: u32,
    /// The most results of one request.
    pub max_results: u32,
}

/// Without a key (D6).
pub const ANONYMOUS: Tier = Tier {
    per_minute: 30,
    max_results: 20,
};

/// With a free key (D6).
pub const WITH_KEY: Tier = Tier {
    per_minute: 120,
    max_results: 100,
};

/// The legacy routes `/api/terms*` and `/api/domains`: requests per minute
/// for one key (D8).
pub const LEGACY_PER_MINUTE: u32 = 30;

/// The largest `limit` of the legacy routes, as today (`src/lib/search.ts`).
pub const LEGACY_MAX_RESULTS: u32 = 100;

/// The page size of the legacy routes and of the site search.
pub const DEFAULT_LIMIT: u32 = 20;

/// The tools of the agent surface (D7), in the order of the docs.
pub const TOOLS: [&str; 4] = ["search_terms", "get_term", "list_domains", "translate_term"];

// A key gives more than no key; the site search shows one page of the
// anonymous size.
const _: () = assert!(WITH_KEY.per_minute > ANONYMOUS.per_minute);
const _: () = assert!(WITH_KEY.max_results > ANONYMOUS.max_results);
const _: () = assert!(DEFAULT_LIMIT == ANONYMOUS.max_results);
