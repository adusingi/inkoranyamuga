//! `/get-api-key` (`api-tokens` README, steps 4, 7 and 8): the list, a
//! create that replaces the active key, and a revoke. The principal is
//! always the account of the session, never a form field.

use api_tokens::TokenFormat;
use api_tokens::sql::{self, CreateMode};
use serde::Deserialize;
use worker::console_error;

use super::d1::{batch, batch_rows, rows, run};
use super::session::{Session, signed_in};
use super::{Answer, Call, now};
use crate::account::form;
use crate::account::keys::{self, KeyRow};
use crate::caller::{APP, KEY_PREFIX};
use crate::pages::account::{Notice, notice, sign_in_form};
use crate::pages::keys_view::{KeyNotice, KeysState, key_notices, keys_page};

/// The keys of the session's account, newest first.
async fn list(call: &Call<'_>, session: &Session) -> worker::Result<Vec<KeyRow>> {
    let statement =
        sql::list(APP, &session.principal).map_err(|_| worker::Error::from("list refused"))?;
    rows(&call.db()?, &statement).await
}

/// The signed-in page with `status`, a notice and maybe the new key.
fn page(
    call: &Call<'_>,
    session: &Session,
    rows: &[KeyRow],
    status: u16,
    notice: Option<KeyNotice>,
    new_key: Option<&str>,
    name: &str,
) -> Answer {
    let csrf = session.csrf();
    let state = KeysState {
        principal: &session.principal,
        csrf: &csrf,
        rows,
        new_key,
        notice,
        name,
    };
    keys_page(&call.origin, status, &state).into()
}

/// `GET /get-api-key`: the list, or the email form when signed out.
pub(crate) async fn get(call: &Call<'_>) -> worker::Result<Answer> {
    let Some(session) = signed_in(call).await? else {
        return Ok(sign_in_form(&call.origin, 200, None, "", form::NEXT_PAGES[0]).into());
    };
    let rows = list(call, &session).await?;
    Ok(page(call, &session, &rows, 200, None, None, ""))
}

/// `id` of the last statement of the create batch.
#[derive(Deserialize)]
struct Created {
    id: i64,
}

/// `POST /get-api-key`: `action=create` or `action=revoke`, after the
/// CSRF check of the session.
pub(crate) async fn post(call: &Call<'_>) -> worker::Result<Answer> {
    let Some(session) = signed_in(call).await? else {
        return Ok(Answer::redirect("/get-api-key", Vec::new()));
    };
    let Some([action, csrf, seen, name, id]) =
        form::fields(&call.body, ["action", "csrf", "seen", "name", "id"])
    else {
        return Ok(notice(&call.origin, Notice::BadForm).into());
    };
    if !session.csrf_ok(&csrf) {
        return Ok(notice(&call.origin, Notice::BadCsrf).into());
    }
    match action.as_str() {
        "create" => create(call, &session, &seen, &name).await,
        "revoke" => revoke(call, &session, &id).await,
        _ => Ok(notice(&call.origin, Notice::BadForm).into()),
    }
}

/// A create with `CreateMode::Replace`, only while the list is the one
/// that the form was made from (ticket 05, decision 7). The new key is in
/// this answer once. After an unknown outcome nothing is made again
/// (`api-tokens` README, step 4).
async fn create(
    call: &Call<'_>,
    session: &Session,
    seen: &str,
    typed: &str,
) -> worker::Result<Answer> {
    let rows = list(call, session).await?;
    if !keys::create_allowed(seen, &rows) {
        return Ok(page(
            call,
            session,
            &rows,
            409,
            Some(key_notices::CHANGED),
            None,
            typed,
        ));
    }
    let format = TokenFormat::new(KEY_PREFIX).map_err(|_| worker::Error::from("format refused"))?;
    let token = format
        .generate()
        .map_err(|_| worker::Error::from("random source failed"))?;
    let Ok(statements) = sql::create(
        APP,
        &session.principal,
        &token,
        keys::name(typed),
        CreateMode::Replace,
        now(),
    ) else {
        return Ok(page(
            call,
            session,
            &rows,
            400,
            Some(key_notices::BAD_NAME),
            None,
            typed,
        ));
    };
    let stored = batch(&call.db()?, &statements)
        .await
        .and_then(|results| batch_rows::<Created>(&results, statements.len() - 1));
    match stored.as_deref() {
        Ok([created]) => {
            let Ok(rows) = list(call, session).await else {
                console_error!("key create: the list after it failed");
                return Ok(page(
                    call,
                    session,
                    &rows,
                    503,
                    Some(key_notices::MAYBE),
                    None,
                    typed,
                ));
            };
            if keys::show_new_key(created.id, &rows) {
                Ok(page(
                    call,
                    session,
                    &rows,
                    200,
                    None,
                    Some(token.reveal()),
                    "",
                ))
            } else {
                Ok(page(
                    call,
                    session,
                    &rows,
                    409,
                    Some(key_notices::REPLACED),
                    None,
                    typed,
                ))
            }
        }
        // Failed, lost, or no row: maybe stored, never shown, never retried.
        _ => {
            console_error!("key create: unknown outcome");
            let rows = list(call, session).await.unwrap_or(rows);
            Ok(page(
                call,
                session,
                &rows,
                503,
                Some(key_notices::MAYBE),
                None,
                typed,
            ))
        }
    }
}

/// A revoke of one key of the session's account; the id of another
/// account changes nothing.
async fn revoke(call: &Call<'_>, session: &Session, typed: &str) -> worker::Result<Answer> {
    let revoked = match keys::revoke_id(typed)
        .and_then(|id| sql::revoke(APP, &session.principal, id, now()).ok())
    {
        Some(statement) => run(&call.db()?, &statement).await? == 1,
        None => false,
    };
    let rows = list(call, session).await?;
    let (status, note) = if revoked {
        (200, key_notices::REVOKED)
    } else {
        (404, key_notices::NOT_FOUND)
    };
    Ok(page(call, session, &rows, status, Some(note), None, ""))
}
