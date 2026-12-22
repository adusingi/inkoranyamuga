//! The daily limit of the contact form (ticket 07, step 3): in the last
//! 24 hours at most [`CLIENT_PER_DAY`] messages for one client,
//! [`NETWORK_PER_DAY`] for one network and [`SITE_PER_DAY`] for the whole
//! site. The minute limits (`crate::mail_limits`) do not limit a day.
//!
//! As `RECORD_SEND` of `passwordless-auth` does it, the three counts and
//! the insert are one statement ([`RECORD`]), so parallel requests cannot
//! pass a limit together. It runs after the checks of the form and before
//! the send, so a message that the provider refuses, or whose outcome is
//! unknown, still counts. The table (migration `0005_contact_sends.sql`)
//! holds keyed digests of the client and its network and the time, never
//! an address, a name or a message. The nightly cron runs [`PRUNE`].
//! `scripts/contact_limit_test.py` runs both statements on real SQLite and
//! checks that each count uses an index without statistics.

/// Messages of one client (an IPv6 /64 or an IPv4 address) a day.
pub const CLIENT_PER_DAY: u32 = 10;

/// Messages of one network (an IPv6 /48 or an IPv4 address) a day.
pub const NETWORK_PER_DAY: u32 = 30;

/// Messages of the whole site a day.
pub const SITE_PER_DAY: u32 = 200;

/// The length of the window, in seconds.
pub const DAY: i64 = 86_400;

/// The `kind` of the keyed digest of the client
/// (`ChallengeKeys::limit_subject`): not the kind of the sign-in limits,
/// so the rows of the two tables cannot be joined.
pub const CLIENT_KIND: &str = "contact-client";

/// The `kind` of the keyed digest of the network.
pub const NETWORK_KIND: &str = "contact-network";

/// Records one message, only while no daily limit is reached. `?1` client
/// digest, `?2` network digest, `?3` now (Unix seconds), `?4` to `?6` the
/// limits of the client, the network and the site. One row: send. No
/// row: a limit is reached, and nothing is stored.
pub const RECORD: &str = include_str!("sql/contact_record.sql");

/// Deletes the rows before `?1` (now minus [`DAY`]); they no longer count.
pub const PRUNE: &str = include_str!("sql/contact_prune.sql");

/// A parameter of [`RECORD`] or [`PRUNE`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Param<'a> {
    /// A keyed digest (a BLOB).
    Blob(&'a [u8; 32]),
    /// A time or a limit.
    Integer(i64),
}

/// A statement and its parameters, in the order of `?1`, `?2`, …
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement<'a> {
    sql: &'static str,
    params: Vec<Param<'a>>,
}

impl<'a> Statement<'a> {
    /// The SQL text.
    pub fn sql(&self) -> &'static str {
        self.sql
    }

    /// The parameters.
    pub fn params(&self) -> &[Param<'a>] {
        &self.params
    }
}

/// Whether `now` is Unix seconds (2001 to 2286); a value in milliseconds
/// would count nothing and prune every row.
fn seconds(now: i64) -> bool {
    (1_000_000_000..10_000_000_000).contains(&now)
}

/// [`RECORD`] for one message of `client` in `network` at `now`; `None`
/// when `now` is not Unix seconds.
pub fn record<'a>(client: &'a [u8; 32], network: &'a [u8; 32], now: i64) -> Option<Statement<'a>> {
    seconds(now).then(|| Statement {
        sql: RECORD,
        params: vec![
            Param::Blob(client),
            Param::Blob(network),
            Param::Integer(now),
            Param::Integer(i64::from(CLIENT_PER_DAY)),
            Param::Integer(i64::from(NETWORK_PER_DAY)),
            Param::Integer(i64::from(SITE_PER_DAY)),
        ],
    })
}

/// [`PRUNE`] at `now`; `None` when `now` is not Unix seconds.
pub fn prune(now: i64) -> Option<Statement<'static>> {
    seconds(now).then(|| Statement {
        sql: PRUNE,
        params: vec![Param::Integer(now - DAY)],
    })
}

/// What the limit decides for one message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Daily {
    /// Counted: send it.
    Send,
    /// A daily limit is reached: send nothing (429).
    LimitReached,
    /// The limiter failed (no key, a storage error, a migration that did
    /// not run, or an unexpected result): send nothing (503). It fails
    /// closed: no mail without a count.
    Unavailable,
}

/// The decision from the number of rows that [`RECORD`] returned (`None`
/// when the statement failed).
pub fn decide(rows: Option<usize>) -> Daily {
    match rows {
        Some(1) => Daily::Send,
        Some(0) => Daily::LimitReached,
        Some(_) | None => Daily::Unavailable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_binds_the_digests_the_time_and_the_limits_in_order() {
        let (client, network) = ([1_u8; 32], [2_u8; 32]);
        let Some(statement) = record(&client, &network, 1_766_000_000) else {
            panic!("seconds are accepted");
        };
        assert_eq!(statement.sql(), RECORD);
        assert_eq!(
            statement.params(),
            [
                Param::Blob(&client),
                Param::Blob(&network),
                Param::Integer(1_766_000_000),
                Param::Integer(10),
                Param::Integer(30),
                Param::Integer(200),
            ]
        );
        // Milliseconds or zero are refused.
        assert_eq!(record(&client, &network, 1_766_000_000_000), None);
        assert_eq!(record(&client, &network, 0), None);
    }

    #[test]
    fn the_prune_deletes_what_is_older_than_a_day() {
        let Some(statement) = prune(1_766_000_000) else {
            panic!("seconds are accepted");
        };
        assert_eq!(statement.sql(), PRUNE);
        assert_eq!(statement.params(), [Param::Integer(1_766_000_000 - 86_400)]);
        assert_eq!(prune(1_766_000_000_000), None);
    }

    #[test]
    fn the_statement_is_one_guarded_insert_that_stores_no_text() {
        assert!(
            RECORD
                .starts_with("INSERT INTO contact_sends (client_digest, network_digest, sent_at)")
        );
        assert_eq!(
            RECORD.matches("SELECT count(*) FROM contact_sends").count(),
            3
        );
        assert_eq!(RECORD.matches("sent_at > ?3 - 86400").count(), 3);
        assert!(RECORD.trim_end().ends_with("RETURNING sent_at"));
        assert!(PRUNE.starts_with("DELETE FROM contact_sends WHERE sent_at < ?1"));
        let migration = include_str!("../../migrations/0005_contact_sends.sql");
        let table = &migration[migration.find("CREATE TABLE").unwrap_or(0)..];
        assert!(
            !table.contains("TEXT"),
            "no column for an address, a name or a message"
        );
    }

    #[test]
    fn one_row_sends_no_row_is_the_limit_and_anything_else_fails_closed() {
        assert_eq!(decide(Some(1)), Daily::Send);
        assert_eq!(decide(Some(0)), Daily::LimitReached);
        assert_eq!(decide(Some(2)), Daily::Unavailable);
        assert_eq!(decide(None), Daily::Unavailable);
    }

    #[test]
    fn the_digest_kinds_differ_from_the_sign_in_kinds() {
        for kind in [CLIENT_KIND, NETWORK_KIND] {
            assert!(!["address", "client", "network"].contains(&kind));
        }
        assert_ne!(CLIENT_KIND, NETWORK_KIND);
    }
}
