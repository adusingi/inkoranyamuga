//! The preview must not be indexed: when the Worker variable
//! [`VAR`] is `true` (only the `preview` environment of `wrangler.jsonc`
//! sets it), every answer of the Worker gets [`HEADER`]. Production never
//! sets the variable (`tests/schema.rs`, `tests/config/`), so it never
//! sends the header; its non-indexable pages keep their own
//! `x-robots-tag: noindex` (`pages::headers`).
//!
//! Static files of `public/` are served before the Worker runs, so they do
//! not get the header (see `docs/RUNBOOK-CLOUDFLARE.md`).

/// The Worker variable.
pub const VAR: &str = "ROBOTS_NOINDEX";

/// The header that every answer of the preview carries.
pub const HEADER: (&str, &str) = ("x-robots-tag", "noindex, nofollow");

/// The header for the value of [`VAR`]: only the exact text `true` turns
/// it on.
pub fn header(setting: Option<&str>) -> Option<(&'static str, &'static str)> {
    (setting == Some("true")).then_some(HEADER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_true_turns_the_header_on() {
        assert_eq!(header(Some("true")), Some(HEADER));
        for other in [None, Some(""), Some("false"), Some("TRUE"), Some("1")] {
            assert_eq!(header(other), None, "{other:?}");
        }
    }
}
