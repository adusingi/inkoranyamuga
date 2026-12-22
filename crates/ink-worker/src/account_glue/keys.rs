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
use crate::account::keys::{self, Created, Found, KeyRow};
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

/// `id` of a row of the create statements.
#[derive(Deserialize)]
struct IdRow {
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

/// A create with `CreateMode::Replace { newest_seen }`: the batch stores a
/// key only while the newest active key is the one that the form was made
/// from (ticket 05, decision 7; `api-tokens` 0.3.0). The new key is in
/// this answer once. After an unknown outcome the batch never runs again:
/// `find_new` tells whether the key was stored (`api-tokens` CHANGELOG,
/// "Upgrade from 0.2.0").
async fn create(
    call: &Call<'_>,
    session: &Session,
    seen: &str,
    typed: &str,
) -> worker::Result<Answer> {
    let Ok(newest_seen) = keys::newest_seen(seen) else {
        let rows = list(call, session).await?;
        return Ok(page(
            call,
            session,
            &rows,
            409,
            Some(key_notices::CHANGED),
            None,
            typed,
        ));
    };
    let format = TokenFormat::new(KEY_PREFIX).map_err(|_| worker::Error::from("format refused"))?;
    let token = format
        .generate()
        .map_err(|_| worker::Error::from("random source failed"))?;
    let mode = CreateMode::Replace { newest_seen };
    // `seen` is valid here, so a refusal is the name.
    let Ok(create) = sql::create(
        APP,
        &session.principal,
        &token,
        keys::name(typed),
        mode,
        now(),
    ) else {
        let rows = list(call, session).await?;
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
    let db = call.db()?;
    let ids = batch(&db, create.statements()).await.and_then(|results| {
        (0..results.len())
            .map(|i| batch_rows::<IdRow>(&results, i).map(|r| r.iter().map(|c| c.id).collect()))
            .collect::<worker::Result<Vec<Vec<i64>>>>()
    });
    let stored = match keys::after_create(&create, ids.as_deref().ok()) {
        Created::Stored => true,
        Created::Changed => false,
        Created::Unknown => {
            console_error!("key create: unknown outcome");
            let found = rows::<IdRow>(&db, &create.find_new())
                .await
                .map(|r| r.iter().map(|c| c.id).collect::<Vec<_>>());
            match keys::after_find(&create, found.as_deref().ok()) {
                Found::Stored => true,
                Found::NotStored => {
                    let rows = list(call, session).await.unwrap_or_default();
                    let note = Some(key_notices::NOT_STORED);
                    return Ok(page(call, session, &rows, 503, note, None, typed));
                }
                Found::Unknown => {
                    console_error!("key create: the check after it failed");
                    let rows = list(call, session).await.unwrap_or_default();
                    let note = Some(key_notices::MAYBE);
                    return Ok(page(call, session, &rows, 503, note, None, typed));
                }
            }
        }
    };
    let rows = list(call, session).await;
    if !stored {
        let rows = rows?;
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
    // Stored: this answer is the only one with the key, so it shows the
    // key even when the list cannot be read.
    match rows {
        Ok(rows) => Ok(page(
            call,
            session,
            &rows,
            200,
            None,
            Some(token.reveal()),
            "",
        )),
        Err(_) => {
            console_error!("key create: the list after it failed");
            let note = Some(key_notices::LIST_FAILED);
            Ok(page(
                call,
                session,
                &[],
                200,
                note,
                Some(token.reveal()),
                "",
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
