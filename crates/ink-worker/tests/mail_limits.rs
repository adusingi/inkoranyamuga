//! The limits of the two routes that send mail (`POST /sign-in`,
//! `POST /contact`): one client, then its network (an IPv6 /48), counted
//! only after the client limit passed.
#![allow(clippy::unwrap_used, missing_docs, reason = "tests")]

mod fakes;

use fakes::{Limiter, block_on};
use ink_worker::mail_limits::{self, MAIL_NETWORK, network_counter};
use rate_limit::NetworkKey;

#[test]
fn the_sixth_contact_message_of_a_client_in_a_minute_is_refused() {
    let counter = Limiter::default();
    for _ in 0..5 {
        assert_eq!(
            block_on(mail_limits::contact(&counter, Some("203.0.113.7"))),
            Ok(())
        );
    }
    assert_eq!(
        block_on(mail_limits::contact(&counter, Some("203.0.113.7"))),
        Err(60)
    );
    assert_eq!(
        block_on(mail_limits::contact(&counter, Some("203.0.113.8"))),
        Ok(())
    );
}

#[test]
fn the_eleventh_sign_in_request_of_a_client_in_a_minute_is_refused() {
    let counter = Limiter::default();
    for _ in 0..10 {
        assert_eq!(
            block_on(mail_limits::sign_in(&counter, Some("203.0.113.7"))),
            Ok(())
        );
    }
    assert_eq!(
        block_on(mail_limits::sign_in(&counter, Some("203.0.113.7"))),
        Err(60)
    );
    assert_eq!(
        block_on(mail_limits::sign_in(&counter, Some("203.0.113.8"))),
        Ok(())
    );
}

#[test]
fn thirty_one_64s_of_one_48_are_refused_and_another_48_passes() {
    let counter = Limiter::default();
    for n in 1..=30 {
        let address = format!("2001:db8:77:{n:x}::1");
        assert_eq!(
            block_on(mail_limits::sign_in(&counter, Some(&address))),
            Ok(()),
            "{n}"
        );
    }
    assert_eq!(
        block_on(mail_limits::sign_in(&counter, Some("2001:db8:77:ff::1"))),
        Err(60)
    );
    assert_eq!(
        block_on(mail_limits::sign_in(&counter, Some("2001:db8:78:1::1"))),
        Ok(())
    );
}

#[test]
fn sign_in_and_contact_share_the_network_limit() {
    let counter = Limiter::default();
    for n in 1..=15 {
        let a = format!("2001:db8:77:{n:x}::1");
        let b = format!("2001:db8:77:{:x}::1", n + 0x100);
        assert_eq!(block_on(mail_limits::sign_in(&counter, Some(&a))), Ok(()));
        assert_eq!(block_on(mail_limits::contact(&counter, Some(&b))), Ok(()));
    }
    assert_eq!(
        block_on(mail_limits::contact(&counter, Some("2001:db8:77:fff::1"))),
        Err(60)
    );
}

#[test]
fn a_request_that_the_client_limit_refuses_does_not_count_for_the_network() {
    let counter = Limiter::default();
    for _ in 0..40 {
        let _ = block_on(mail_limits::sign_in(&counter, Some("2001:db8:77:1::1")));
    }
    // 10 passed the client limit and counted; 30 were refused before.
    assert_eq!(
        counter.count_of(MAIL_NETWORK.name(), &network_key("2001:db8:77:1::1")),
        10
    );
    for n in 2..=21 {
        let address = format!("2001:db8:77:{n:x}::1");
        assert_eq!(
            block_on(mail_limits::sign_in(&counter, Some(&address))),
            Ok(()),
            "{n}"
        );
    }
    assert_eq!(
        block_on(mail_limits::sign_in(&counter, Some("2001:db8:77:99::1"))),
        Err(60)
    );
}

fn network_key(address: &str) -> String {
    network_counter(&NetworkKey::from_address(Some(address)))
        .as_str()
        .to_owned()
}

#[test]
fn the_minute_counter_of_a_network_keeps_the_keys_of_before_0_3() {
    // The keys that the binding counted before kit 0.3.0, when the Worker
    // cut the /48 itself: the same text, so the counts carry over.
    let key = |address: Option<&str>| {
        network_counter(&NetworkKey::from_address(address))
            .as_str()
            .to_owned()
    };
    assert_eq!(key(Some("2001:db8:77:1::1")), "client:2001:db8:77::/64");
    assert_eq!(
        key(Some("2001:DB8:77:ffff:1:2:3:4")),
        "client:2001:db8:77::/64"
    );
    assert_eq!(key(Some("203.0.113.7")), "client:203.0.113.7");
    assert_eq!(key(Some("::ffff:203.0.113.7")), "client:203.0.113.7");
    assert_eq!(key(Some("not an address")), "client:unknown");
    assert_eq!(key(None), "client:unknown");
    assert_eq!(
        network_key("2001:db8:77:1::1"),
        network_key("2001:db8:77:2::9")
    );
    assert_ne!(
        network_key("2001:db8:77:1::1"),
        network_key("2001:db8:78:1::1")
    );
}
