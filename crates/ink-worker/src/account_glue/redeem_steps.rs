//! The code and link steps of sign-in (`passwordless-auth` README, steps
//! 7 to 9): the code `POST`, the link confirm page and its `POST`. Every
//! refusal is one neutral page.

use passwordless_auth::sql::{self, LinkConfirmation};
use passwordless_auth::{PENDING_COOKIE, Verdict, clear_cookie, evaluate, session_digest};
use serde::Deserialize;

use super::d1::one;
use super::session::redeem;
use super::sign_in::PURPOSE;
use super::{Answer, Call, now};
use crate::account::{form, settings};
use crate::caller::APP;
use crate::pages::account::{CodeState, Confirm, Notice, code_page, confirm_page, notice};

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
        return Ok(code_page(&call.origin, CodeState::Refused, form::NEXT_PAGES[0]).into());
    };
    let next = form::next(&next);
    let session = match pending {
        Some(pending) => check_code(call, &pending, &code).await,
        None => None,
    };
    Ok(match session {
        Some(cookie) => Answer::redirect(next, vec![cookie, clear_cookie(PENDING_COOKIE)]),
        None => code_page(&call.origin, CodeState::Refused, next).into(),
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
