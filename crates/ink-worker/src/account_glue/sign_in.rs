//! Sign-in by email (`passwordless-auth` README, steps 4 to 6): the email
//! form, the client limit, the issue and its email. The send step shows
//! the same "on its way" page for every address; the code and link steps
//! are in `redeem_steps.rs`.

use mail_delivery::Message;
use passwordless_auth::sql::{self, SendSubject};
use passwordless_auth::{
    ChallengePolicy, PENDING_COOKIE, SendDecision, SendLimits, SendRefusal,
    issue as issue_challenge, session_digest,
};
use rate_limit::{ClientKey, NetworkKey};
use serde::Deserialize;
use worker::console_error;

use super::d1::{batch, batch_rows};
use super::{Answer, Call, mail, now};
use crate::account::delivery::{Sent, sent};
use crate::account::{form, principal, settings};
use crate::caller::APP;
use crate::pages::account::{CodeState, Notice, code_page, notice, server_error, sign_in_form};

/// The purpose of every challenge.
pub(super) const PURPOSE: &str = "sign-in";

/// `next` of a query string, from the fixed list.
fn next_of(query: &str) -> &'static str {
    form::fields(query, ["next"]).map_or(form::NEXT_PAGES[0], |[next]| form::next(&next))
}

/// `GET /sign-in`: the email form.
pub(crate) fn form(call: &Call<'_>) -> Answer {
    sign_in_form(&call.origin, 200, None, "", next_of(&call.query)).into()
}

/// `GET /sign-in/code`: the code form.
pub(crate) fn code_form(call: &Call<'_>) -> Answer {
    code_page(&call.origin, CodeState::Sent, next_of(&call.query)).into()
}

/// Column `with_code` of the first statement of the issue batch.
#[derive(Deserialize)]
struct WithCode {
    with_code: i64,
}

/// `POST /sign-in`: issue one challenge and send the email. Without a
/// mail provider nothing is stored (503).
pub(crate) async fn issue(call: &Call<'_>) -> worker::Result<Answer> {
    // The client limit first: before any read of the form or write to D1,
    // so the answer never depends on the typed address.
    let counter = crate::kit_glue::counter(call.env);
    if crate::mail_limits::sign_in(&counter, call.address.as_deref())
        .await
        .is_err()
    {
        return Ok(notice(&call.origin, Notice::TooMany).into());
    }
    let var = |name: &str| call.setting(name);
    let transport = match settings::mail(&var) {
        Ok(transport) if transport.is_configured() => transport,
        Ok(_) => {
            console_error!("sign-in: no mail provider");
            return Ok(notice(&call.origin, Notice::MailUnavailable).into());
        }
        Err(problem) => {
            console_error!("sign-in: {} not valid", problem.0);
            return Ok(notice(&call.origin, Notice::MailUnavailable).into());
        }
    };
    let keys = match settings::challenge_keys(&var) {
        Ok(keys) => keys,
        Err(problem) => {
            console_error!("{}: missing or not valid", problem.0);
            return Ok(server_error(&call.origin, "/sign-in").into());
        }
    };
    let Some([email, next]) = form::fields(&call.body, ["email", "next"]) else {
        return Ok(notice(&call.origin, Notice::BadForm).into());
    };
    let next = form::next(&next);
    let Some(address) = principal::normalize(&email) else {
        let text = "Enter a valid email address.";
        return Ok(sign_in_form(&call.origin, 400, Some(text), &email, next).into());
    };
    let now = now();
    let new = issue_challenge(
        &keys,
        ChallengePolicy::default(),
        APP,
        &address,
        PURPOSE,
        now,
    )
    .map_err(|_| worker::Error::from("issue refused"))?;
    let address_digest = keys.limit_subject(APP, "address", &address);
    let client = ClientKey::from_address(call.address.as_deref());
    let client_digest = keys.limit_subject(APP, "client", client.as_str());
    // The IPv6 /48 or the IPv4 address: 200 emails a day for one network
    // (kit 0.3.0, `SendLimits::network_per_day`).
    let network = NetworkKey::from_address(call.address.as_deref());
    let network_digest = keys.limit_subject(APP, "network", network.as_str());
    let previous =
        form::cookie(call.cookie.as_deref(), PENDING_COOKIE).map(|token| session_digest(&token));
    let subject = SendSubject {
        limits: SendLimits::default(),
        address_digest: &address_digest,
        client_digest: &client_digest,
        network_digest: &network_digest,
    };
    let stored = batch(
        &call.db()?,
        &sql::issue(new.record(), &subject, previous.as_ref()),
    )
    .await
    .and_then(|results| batch_rows::<WithCode>(&results, 0))
    .map(|rows| {
        rows.into_iter()
            .map(|row| row.with_code)
            .collect::<Vec<_>>()
    });
    let code_path = format!("/sign-in/code?next={next}");
    let delivery = match new.decide(stored.as_deref().map_err(|_| ())) {
        SendDecision::Send(delivery) => delivery,
        // A limit is reached: send nothing, show the same neutral page.
        SendDecision::Refuse(SendRefusal::LimitReached) => {
            return Ok(Answer::redirect(&code_path, Vec::new()));
        }
        // The limiter failed (D1, or a migration that did not run): send
        // nothing and say so. It does not depend on the address.
        SendDecision::Refuse(SendRefusal::LimiterUnavailable) => {
            console_error!("send limit: storage failed");
            return Ok(notice(&call.origin, Notice::MailUnavailable).into());
        }
    };
    let record = delivery.record();
    let link = format!(
        "{}/sign-in/link?id={}&token={}",
        call.origin,
        record.identifier(),
        delivery.secrets().link_token()
    );
    let expires = u32::try_from(record.expires_at() - record.issued_at()).unwrap_or(0);
    let outcome = match mail::sign_in_email(&call.origin, &link, delivery.secrets().code(), expires)
    {
        Some(email) => {
            let id = format!("sign-in:{}", record.identifier());
            match Message::new(
                id,
                address.as_str(),
                email.subject,
                email.text,
                Some(email.html),
            )
            .ok()
            .and_then(|message| transport.prepare(&message).ok())
            {
                Some(request) => Some(mail::send(&request).await),
                None => None,
            }
        }
        None => None,
    };
    // Never send again by itself: the user asks for a new email.
    match sent(outcome.as_ref()) {
        Sent::Yes => Ok(Answer::redirect(
            &code_path,
            vec![delivery.pending_cookie()],
        )),
        // Maybe sent: the pending cookie too, so that the code of an email
        // that arrives works; the page says that it may not arrive.
        Sent::Maybe => {
            console_error!("sign-in: the send outcome is unknown");
            let mut answer = Answer::from(code_page(&call.origin, CodeState::Unsure, next));
            answer.cookies.push(delivery.pending_cookie());
            Ok(answer)
        }
        Sent::No => {
            console_error!("sign-in: the email was not accepted");
            Ok(notice(&call.origin, Notice::MailUnavailable).into())
        }
    }
}
