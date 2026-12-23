//! The table `contact_sends` of migration `0005`: the daily limit of the
//! contact form before ticket 10. The Worker no longer writes to it (the
//! kit crate `forms` and its table `form_sends` replace it), but during a
//! deploy the Worker of before still does, so the table stays and the
//! nightly cron still deletes its rows that no longer count. A later
//! migration removes the table, and then this module.

/// Deletes the rows before `?1` (now minus [`DAY`]).
pub const PRUNE: &str = include_str!("sql/contact_prune.sql");

/// The window of the old limit, in seconds.
pub const DAY: i64 = 86_400;

/// [`PRUNE`] and its one parameter at `now`; `None` when `now` is not Unix
/// seconds (2001 to 2286): a value in milliseconds would delete every row.
pub fn prune(now: i64) -> Option<(&'static str, i64)> {
    (1_000_000_000..10_000_000_000)
        .contains(&now)
        .then_some((PRUNE, now - DAY))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_prune_deletes_what_is_older_than_a_day() {
        assert_eq!(prune(1_766_000_000), Some((PRUNE, 1_766_000_000 - 86_400)));
        assert!(PRUNE.starts_with("DELETE FROM contact_sends WHERE sent_at < ?1"));
        assert_eq!(prune(1_766_000_000_000), None);
        assert_eq!(prune(0), None);
    }
}
