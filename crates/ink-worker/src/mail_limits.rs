//! The limits of the two routes that send mail, `POST /sign-in` and
//! `POST /contact` (kit crate `rate-limit`; `passwordless-auth` README,
//! risk 4, "per IP and per IPv6 /48"):
//!
//! | Level | Binding | Limit | Key |
//! | --- | --- | --- | --- |
//! | [`SIGN_IN`] | `RATE_LIMIT_SIGN_IN` | 10 a minute | client (`POST /sign-in`) |
//! | [`CONTACT`] | `RATE_LIMIT_CONTACT` | 5 a minute | client (`POST /contact`) |
//! | [`MAIL_NETWORK`] | `RATE_LIMIT_MAIL_NETWORK` | 30 a minute | network of the client, both routes |
//!
//! The client is `CF-Connecting-IP` (an IPv6 /64, as `ClientKey` keys
//! it); its network is the IPv6 /48 or the IPv4 address, by the rule of
//! `rate_limit::NetworkKey` (kit 0.3.0), the same network as the daily
//! limits of sign-in and contact. The network counts
//! only a request that its client limit let pass, so one client cannot
//! use up the budget of its network. Both run before any D1 write and
//! before the mail. Every level refuses when its counter fails: no mail
//! without a count.

use rate_limit::{ClientKey, Counter, Level, NetworkKey, OnFailure, Period, check_client};

/// Sign-in emails asked by one client.
pub const SIGN_IN: Level = Level::new("RATE_LIMIT_SIGN_IN", 10, Period::Sixty, OnFailure::Refuse);

/// Messages of the contact form from one client (ticket 05, decision 11).
pub const CONTACT: Level = Level::new("RATE_LIMIT_CONTACT", 5, Period::Sixty, OnFailure::Refuse);

/// Both routes together, for the network of the client (review M1: one
/// IPv6 /48 holds 65,536 clients).
pub const MAIL_NETWORK: Level = Level::new(
    "RATE_LIMIT_MAIL_NETWORK",
    30,
    Period::Sixty,
    OnFailure::Refuse,
);

/// The limits of `POST /sign-in`. It never depends on the typed address.
///
/// # Errors
///
/// The seconds of `Retry-After` when the client or its network is over
/// its limit, or a counter failed.
pub async fn sign_in(counter: &impl Counter, address: Option<&str>) -> Result<(), u32> {
    mail_route(counter, &SIGN_IN, address).await
}

/// The limits of `POST /contact`.
///
/// # Errors
///
/// The seconds of `Retry-After` when the client or its network is over
/// its limit, or a counter failed.
pub async fn contact(counter: &impl Counter, address: Option<&str>) -> Result<(), u32> {
    mail_route(counter, &CONTACT, address).await
}

/// The client at `level`, then (only when it passed) its network.
async fn mail_route(
    counter: &impl Counter,
    level: &Level,
    address: Option<&str>,
) -> Result<(), u32> {
    let client = ClientKey::from_address(address);
    check_client(counter, level, &client)
        .await
        .map_err(|refusal| refusal.retry_after_secs())?;
    let network = network_counter(&NetworkKey::from_address(address));
    check_client(counter, &MAIL_NETWORK, &network)
        .await
        .map_err(|refusal| refusal.retry_after_secs())
}

/// The counter key of [`MAIL_NETWORK`] for `network`. The `Counter` of
/// `rate-limit` takes a client or a token key, so the network is given as
/// the client key of its own address: `client:2001:db8:77::/64` for
/// `network:2001:db8:77::/48`, `client:203.0.113.7` for an IPv4 network,
/// `client:unknown` for `network:unknown`. These are the keys that the
/// binding counted before kit 0.3.0, and the binding of this level counts
/// no other kind of key, so a network never shares a counter with a client.
pub fn network_counter(network: &NetworkKey) -> ClientKey {
    let text = network.as_str();
    let address = text.strip_prefix("network:").unwrap_or(text);
    ClientKey::from_address(Some(address.strip_suffix("/48").unwrap_or(address)))
}
