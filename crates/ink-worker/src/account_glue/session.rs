//! The signed-in session (`passwordless-auth` README, steps 9 to 11):
//! redeem a proven proof, find the session of a request, check its CSRF
//! state, and sign out.

use std::time::Duration;

use passwordless_auth::sql::{self, SessionRotation};
use passwordless_auth::{
    ConsumeProposal, SessionLifetime, clear_cookie, csrf_matches, session_digest, set_cookie,
};
use serde::Deserialize;

use super::d1::{batch, batch_rows, one, run};
use super::{Answer, Call, now, random};
use crate::account::{form, hex, unhex};
use crate::caller::APP;
use crate::pages::account::{Notice, notice};

/// The session cookie. `__Host-`: `Secure`, `Path=/`, no `Domain`.
pub(crate) const SESSION_COOKIE: &str = "__Host-session";

/// How long a session lives.
const SESSION_DAYS: u64 = 30;

/// A signed-in session, from `SELECT_SIGNED_IN_SESSION`.
#[derive(Deserialize)]
pub(crate) struct Session {
    /// The account.
    pub principal: String,
    /// 32 bytes; compare a posted value with [`Session::csrf_ok`].
    pub csrf_state: Vec<u8>,
}

impl Session {
    /// The CSRF state for the forms, in hexadecimal.
    pub fn csrf(&self) -> String {
        hex(&self.csrf_state)
    }

    /// Whether a posted CSRF value is the state of this session
    /// (`csrf_matches`, constant time).
    pub fn csrf_ok(&self, posted: &str) -> bool {
        unhex::<32>(posted).is_some_and(|posted| csrf_matches(&self.csrf_state, &posted))
    }
}

/// `principal` of the claim of a redeem batch.
#[derive(Deserialize)]
struct Claimed {
    #[allow(dead_code, reason = "only the number of rows counts")]
    principal: String,
}

/// `expires_at` of a new session.
#[derive(Deserialize)]
struct NewSession {
    expires_at: i64,
}

/// Runs the redeem batch of a proven proof, at once, as ONE batch. The
/// `Set-Cookie` of the new session, or `None` for any failure (a lost
/// claim, a batch error): the caller shows the neutral refusal.
pub(crate) async fn redeem(call: &Call<'_>, proposal: ConsumeProposal) -> Option<String> {
    let token = hex(&random().ok()?);
    let csrf = random().ok()?;
    let digest = session_digest(&token);
    let rotation = SessionRotation {
        new_token_digest: &digest,
        new_csrf_state: &csrf,
        lifetime: SessionLifetime::new(Duration::from_secs(SESSION_DAYS * 86_400)).ok()?,
    };
    let redeem = sql::redeem(proposal, &rotation);
    let results = batch(&call.db().ok()?, &redeem.statements()).await.ok()?;
    let claimed = batch_rows::<Claimed>(&results, 0).ok()?;
    let session = batch_rows::<NewSession>(&results, 1).ok()?;
    let ([_], [session]) = (claimed.as_slice(), session.as_slice()) else {
        return None;
    };
    Some(set_cookie(
        SESSION_COOKIE,
        &token,
        session.expires_at - now(),
    ))
}

/// The signed-in session of the request, if any.
pub(crate) async fn signed_in(call: &Call<'_>) -> worker::Result<Option<Session>> {
    let Some(token) = form::cookie(call.cookie.as_deref(), SESSION_COOKIE) else {
        return Ok(None);
    };
    let digest = session_digest(&token);
    one(
        &call.db()?,
        &sql::select_signed_in_session(APP, &digest, now()),
    )
    .await
}

/// `POST /sign-out`: the CSRF check, then retire the session; with
/// `scope=everywhere`, every session of the account and its open sign-in
/// challenges, in one batch (`passwordless-auth` README, step 11). The
/// principal comes from the session, never from the form. Sessions are
/// never deleted (housekeeping does it). API keys are not touched.
pub(crate) async fn sign_out(call: &Call<'_>) -> worker::Result<Answer> {
    let (Some(token), Some(session)) = (
        form::cookie(call.cookie.as_deref(), SESSION_COOKIE),
        signed_in(call).await?,
    ) else {
        return Ok(Answer::redirect(
            "/get-api-key",
            vec![clear_cookie(SESSION_COOKIE)],
        ));
    };
    let Some([csrf, scope]) = form::fields(&call.body, ["csrf", "scope"]) else {
        return Ok(notice(&call.origin, Notice::BadForm).into());
    };
    if !session.csrf_ok(&csrf) {
        return Ok(notice(&call.origin, Notice::BadCsrf).into());
    }
    let done = match scope.as_str() {
        "" => {
            let digest = session_digest(&token);
            run(&call.db()?, &sql::retire_session(APP, &digest)).await?;
            Notice::SignedOut
        }
        "everywhere" => {
            batch(
                &call.db()?,
                &sql::retire_principal_sessions(APP, &session.principal),
            )
            .await?;
            Notice::SignedOutEverywhere
        }
        _ => return Ok(notice(&call.origin, Notice::BadForm).into()),
    };
    let mut answer = Answer::from(notice(&call.origin, done));
    answer.cookies.push(clear_cookie(SESSION_COOKIE));
    Ok(answer)
}
