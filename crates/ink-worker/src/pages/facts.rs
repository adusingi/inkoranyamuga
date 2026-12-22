//! The access numbers and the tool names that the pages state. They come
//! from the code that enforces them: the rate-limit levels of
//! [`crate::caller`], the result limits of `ink_tools::Limits`, the page
//! sizes of `ink_core` and the tools of `ink_tools::REGISTRY`. Nothing is
//! repeated here.

use ink_tools::{Limits, REGISTRY};

use crate::caller;

/// One kind of caller and what it may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tier {
    /// Requests per minute for one client.
    pub per_minute: u32,
    /// The most results of one request.
    pub max_results: u32,
}

/// Without a key (map decision D6).
pub const ANONYMOUS: Tier = Tier {
    per_minute: caller::ANONYMOUS.limit(),
    max_results: Limits::ANONYMOUS.max,
};

/// With a free key (D6).
pub const WITH_KEY: Tier = Tier {
    per_minute: caller::KEY.limit(),
    max_results: Limits::KEY.max,
};

/// Requests per minute for one key on the legacy routes (D8).
pub const LEGACY_PER_MINUTE: u32 = caller::LEGACY.limit();

/// The largest `limit` of the legacy routes, as `search.ts`.
pub const LEGACY_MAX_RESULTS: u32 = ink_core::MAX_LIMIT;

/// Requests per minute for one client over the pages and the API
/// together (N2).
pub const SITE_PER_MINUTE: u32 = caller::SITE.limit();

/// The `Retry-After` of a refusal: the period of the level, the longest
/// wait until a new minute starts (crate `rate-limit`).
pub const RETRY_AFTER_SECS: u32 = caller::ANONYMOUS.period().seconds();

/// The page size of the legacy routes, of `/api/v1` and of the site.
pub const DEFAULT_LIMIT: u32 = ink_core::DEFAULT_LIMIT;

/// The tools of the agent surface (D7), in the order of the registry.
pub fn tools() -> Vec<&'static str> {
    REGISTRY.tools.iter().map(|t| t.name).collect()
}

// The pages say "per minute": every level counts a minute.
const _: () = assert!(caller::SITE.period().seconds() == 60);
const _: () = assert!(caller::ANONYMOUS.period().seconds() == 60);
const _: () = assert!(caller::KEY.period().seconds() == 60);
const _: () = assert!(caller::LEGACY.period().seconds() == 60);
// The site search shows one page of the anonymous size.
const _: () = assert!(DEFAULT_LIMIT == ANONYMOUS.max_results);
