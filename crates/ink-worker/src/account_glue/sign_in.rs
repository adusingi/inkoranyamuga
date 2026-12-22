//! Sign-in by email (`passwordless-auth` README, steps 4 to 9): the email
//! form, the issue and its email, the code, and the link confirm page and
//! its `POST`. Every refusal of the code and link steps is one neutral
//! page; the send step always shows the same "on its way" page.

use mail_delivery::{DeliveryOutcome, Message};
use passwordless_auth::sql::{self, LinkConfirmation, SendSubject};
use passwordless_auth::{
    ChallengePolicy, PENDING_COOKIE, SendDecision, SendLimits, Verdict, clear_cookie, evaluate,
    issue as issue_challenge, session_digest,
};
use rate_limit::ClientKey;
use serde::Deserialize;
use worker::console_error;

use super::d1::{batch, batch_rows, one};
use super::session::redeem;
use super::{Answer, Call, mail, now};
use crate::account::{form, principal, settings};
use crate::caller::APP;
use crate::pages::account::{
    Confirm, Notice, code_page, confirm_page, notice, server_error, sign_in_form,
};

/// The purpose of every challenge.
const PURPOSE: &str = "sign-in";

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
    code_page(&call.origin, false, next_of(&call.query)).into()
}

/// Column `with_code` of the first statement of the issue batch.
#[derive(Deserialize)]
struct WithCode {
    with_code: i64,
}

/// `POST /sign-in`: issue one challenge and send the email. Without a
/// mail provider nothing is stored (503).
pub(crate) async fn issue(call: &Call<'_>) -> worker::Result<Answer> {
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
    let previous =
        form::cookie(call.cookie.as_deref(), PENDING_COOKIE).map(|token| session_digest(&token));
    let subject = SendSubject {
        limits: SendLimits::default(),
        address_digest: &address_digest,
        client_digest: &client_digest,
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
    let code_page = format!("/sign-in/code?next={next}");
    let delivery = match new.decide(stored.as_deref().map_err(|_| ())) {
        SendDecision::Send(delivery) => delivery,
        // A limit is reached: send nothing, show the same neutral page.
        SendDecision::Refuse(_) => return Ok(Answer::redirect(&code_page, Vec::new())),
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
    match outcome {
        Some(DeliveryOutcome::Accepted { .. }) => Ok(Answer::redirect(
            &code_page,
            vec![delivery.pending_cookie()],
        )),
        // Rejected or unknown: never resend in a loop; the user asks again.
        _ => {
            console_error!("sign-in: the email was not accepted");
            Ok(notice(&call.origin, Notice::MailUnavailable).into())
        }
    }
}

/// The row of a reservation statement. D1 gives a BLOB as an array of
/// numbers, which `Vec<u8>` reads.
#[derive(Deserialize)]
struct Reserved {
    identifier: String,
    principal: String,
    digest: Vec<u8>,
    expires_at: i64,
    attempts: i64,
    attempt_limit: i64,
    reservation: i64,
}

impl From<Reserved> for passwordless_auth::ReservedRow {
    fn from(row: Reserved) -> Self {
        Self {
            identifier: row.identifier,
            principal: row.principal,
            digest: row.digest,
            expires_at: row.expires_at,
            attempts: row.attempts,
            attempt_limit: row.attempt_limit,
            reservation: row.reservation,
        }
    }
}

/// `POST /sign-in/code`: only from the browser that asked. Reserves one
/// attempt, compares, and redeems on a match.
pub(crate) async fn code(call: &Call<'_>) -> worker::Result<Answer> {
    let pending = form::cookie(call.cookie.as_deref(), PENDING_COOKIE);
    let Some([code, next]) = form::fields(&call.body, ["code", "next"]) else {
        return Ok(code_page(&call.origin, true, form::NEXT_PAGES[0]).into());
    };
    let next = form::next(&next);
    let session = match pending {
        Some(pending) => check_code(call, &pending, &code).await,
        None => None,
    };
    Ok(match session {
        Some(cookie) => Answer::redirect(next, vec![cookie, clear_cookie(PENDING_COOKIE)]),
        None => code_page(&call.origin, true, next).into(),
    })
}

/// Every refusal is `None`: no slot, wrong browser, wrong code, expiry,
/// lost claim and storage errors look the same.
async fn check_code(call: &Call<'_>, pending: &str, code: &str) -> Option<String> {
    let keys = settings::challenge_keys(&|name: &str| call.setting(name)).ok()?;
    let digest = session_digest(pending);
    let reserve = sql::reserve_code(APP, PURPOSE, &digest, code, now()).ok()?;
    // ONE statement: the guarded UPDATE counts the attempt first.
    let row: Reserved = one(&call.db().ok()?, reserve.statement()).await.ok()??;
    let reservation = reserve.reserved(row.into()).ok()?;
    match evaluate(&keys, reservation, now()) {
        Verdict::Proven(proposal) => redeem(call, proposal).await,
        Verdict::Refused => None,
    }
}

/// `principal` and `expires_at` of the confirm row.
#[derive(Deserialize)]
struct ConfirmRow {
    principal: String,
    expires_at: i64,
}

/// `GET /sign-in/link?id=…&token=…`: stores a fresh one-time nonce and
/// shows the address. Never signs in. Every failure is the same page.
pub(crate) async fn link_page(call: &Call<'_>) -> worker::Result<Answer> {
    let gone = || Ok(notice(&call.origin, Notice::LinkGone).into());
    let Ok(confirm) = sql::open_confirm(APP, PURPOSE, &call.method, &call.query, now()) else {
        return gone();
    };
    let Ok(Some(row)) = one::<ConfirmRow>(&call.db()?, &confirm.statement()).await else {
        return gone();
    };
    let page = confirm_page(
        &call.origin,
        &Confirm {
            principal: &row.principal,
            id: confirm.identifier(),
            token: confirm.link_token(),
            nonce: confirm.nonce(),
        },
    );
    let mut answer = Answer::from(page);
    answer.cookies.push(confirm.set_cookie(row.expires_at));
    Ok(answer)
}

/// `POST /sign-in/link`: the kit reads the raw body and `Cookie` header;
/// the link reserves only with the nonce of this browser's newest page.
pub(crate) async fn link(call: &Call<'_>) -> worker::Result<Answer> {
    let refused = || Answer::from(notice(&call.origin, Notice::Refused));
    let Ok(confirmation) =
        LinkConfirmation::from_post(&call.method, call.cookie.as_deref(), &call.body)
    else {
        return Ok(refused());
    };
    let clear = confirmation.clear_cookie();
    let mut answer = match check_link(call, &confirmation).await {
        Some(session) => Answer::redirect(
            form::NEXT_PAGES[0],
            vec![session, clear_cookie(PENDING_COOKIE)],
        ),
        None => refused(),
    };
    answer.cookies.push(clear);
    Ok(answer)
}

/// Every refusal is `None`, as for the code.
async fn check_link(call: &Call<'_>, confirmation: &LinkConfirmation) -> Option<String> {
    let keys = settings::challenge_keys(&|name: &str| call.setting(name)).ok()?;
    let reserve = sql::reserve_link(APP, PURPOSE, confirmation, now()).ok()?;
    let row: Reserved = one(&call.db().ok()?, reserve.statement()).await.ok()??;
    let reservation = reserve.reserved(row.into()).ok()?;
    match evaluate(&keys, reservation, now()) {
        Verdict::Proven(proposal) => redeem(call, proposal).await,
        Verdict::Refused => None,
    }
}
