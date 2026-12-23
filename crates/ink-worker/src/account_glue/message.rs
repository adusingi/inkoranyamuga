//! `GET` and `POST` of the message pages, `/contact` and
//! `/entry/{id}/suggest`, in the order of the `forms` README: the same
//! origin and the declared size, the minute limits (before the body is
//! read), the layers of `Form::receive`, the message (built and checked,
//! so that nothing is counted for a message that cannot go out), the
//! record batch (one send per stamp and the daily limits), then one send.
//! Every page that shows the form has a new stamp. The message itself is
//! never stored or logged.

use std::rc::Rc;

use forms::sql::{self, SendDecision};
use forms::{FormKeys, Refusal, RequestHeaders, StampPolicy};
use ink_core::Index;
use rate_limit::{ClientKey, NetworkKey};
use worker::{Env, Request, console_error};

use super::{Answer, d1, mail, now, random, setting};
use crate::account::delivery::{Sent, sent};
use crate::account::message::{self, FORM, Typed};
use crate::account::message_mail::{About, prepare};
use crate::account::{Route, hex, settings, suggest_id};
use crate::pages::account::{Notice, not_found, notice, server_error};
use crate::pages::message_view::{
    Outcome, contact_page, entry_facts, hidden_fields, suggest_page, typed_from_query,
};
use crate::pages::terms_count;

/// One request of a message page.
struct Page<'a> {
    env: &'a Env,
    origin: String,
    path: String,
    /// The entry id of a correction page; `None` for `/contact`.
    entry: Option<String>,
    rotation: bool,
    index: Option<Rc<Index>>,
    keys: Option<FormKeys>,
}

impl Page<'_> {
    /// The page with `typed` and `outcome`, and a new stamp (none after a
    /// send).
    fn show(&self, typed: Typed, outcome: Outcome) -> Answer {
        let stamp = match (&self.keys, outcome) {
            (_, Outcome::Sent) | (None, _) => None,
            (Some(keys), _) => keys.stamp(&FORM, now()).ok(),
        };
        let shown = match (stamp.is_some(), outcome) {
            // No stamp: a send cannot pass, so the page says so at once.
            (false, Outcome::Form) => Outcome::Unready,
            _ => outcome,
        };
        let hidden = stamp.as_ref().map(hidden_fields);
        let reply = match (&self.entry, &self.index) {
            (Some(id), Some(index)) => suggest_page(&self.origin, index, id, typed, shown, hidden)
                .unwrap_or_else(|| not_found(&self.origin, &self.path)),
            (Some(_), None) => server_error(&self.origin, &self.path),
            (None, index) => {
                let count = index.as_deref().map(terms_count);
                contact_page(&self.origin, count, self.rotation, typed, shown, hidden)
            }
        };
        reply.into()
    }
}

/// The answer of a message route, after the site limit and the origin.
pub(crate) async fn answer(
    route: Route,
    req: &mut Request,
    env: &Env,
    origin: String,
) -> worker::Result<Answer> {
    let url = req.url()?;
    let path = url.path().to_owned();
    let (rotation, first) = match route {
        Route::ContactForm | Route::Contact => typed_from_query(url.query().unwrap_or("")),
        _ => (false, Typed::default()),
    };
    let index = crate::glue::load(env).await.map_err(|problem| {
        console_error!("dictionary load failed: {problem}");
    });
    let var = |name: &str| setting(env, name);
    let keys = settings::form_keys(&var)
        .map_err(|problem| console_error!("message form: {} missing or not valid", problem.0))
        .ok();
    let page = Page {
        env,
        entry: suggest_id(&path),
        origin,
        path,
        rotation,
        index: index.ok(),
        keys,
    };
    // A correction page needs its entry: the 500 page without the
    // dictionary, the 404 page of today for an unknown id.
    if let Some(id) = &page.entry {
        let Some(index) = &page.index else {
            return Ok(server_error(&page.origin, &page.path).into());
        };
        if entry_facts(index, id, "").is_none() {
            return Ok(not_found(&page.origin, &page.path).into());
        }
    }
    match route {
        Route::Contact | Route::Suggest => post(&page, req, first).await,
        _ => Ok(page.show(first, Outcome::Form)),
    }
}

/// The checks of one `POST`, in order, then the record and the send.
async fn post(page: &Page<'_>, req: &mut Request, first: Typed) -> worker::Result<Answer> {
    let headers = req.headers();
    let (site, from, length) = (
        headers.get("sec-fetch-site")?,
        headers.get("origin")?,
        headers.get("content-length")?,
    );
    let posted = RequestHeaders {
        sec_fetch_site: site.as_deref(),
        origin: from.as_deref(),
        content_length: length.as_deref(),
    };
    if let Err(refusal) = forms::check_request(&FORM, &posted, &page.origin) {
        return Ok(page.show(first, Outcome::Refused(refusal.status())));
    }
    // The minute limits come before the body is read and before any D1 row.
    let address = headers.get("cf-connecting-ip")?;
    let counter = crate::kit_glue::counter(page.env);
    if crate::mail_limits::contact(&counter, address.as_deref())
        .await
        .is_err()
    {
        return Ok(notice(&page.origin, Notice::MessagesTooMany).into());
    }
    let Some(keys) = &page.keys else {
        return Ok(page.show(first, Outcome::Unavailable));
    };
    let body = req.bytes().await?;
    let accepted = match FORM.receive(keys, &body, now(), StampPolicy::DEFAULT) {
        Ok(Ok(accepted)) => accepted,
        Ok(Err(refusal)) => return Ok(refused(page, first, refusal)),
        Err(_) => return Err("clock is not unix seconds".into()),
    };
    let typed = Typed::from_accepted(&accepted);
    if page.rotation
        && let Some(problem) = message::rotation_problem(&typed)
    {
        return Ok(page.show(typed, Outcome::Invalid(problem)));
    }
    let outcome = send(page, keys, &accepted, &typed, address.as_deref()).await?;
    let shown = if outcome == Outcome::Sent {
        Typed::default()
    } else {
        typed
    };
    Ok(page.show(shown, outcome))
}

/// The page of a refusal of `forms`; none of them sent anything.
fn refused(page: &Page<'_>, first: Typed, refusal: Refusal) -> Answer {
    let typed = refusal.entry().map(Typed::from_entry);
    let outcome = match &refusal {
        Refusal::CrossSite | Refusal::TooLarge | Refusal::Malformed => {
            Outcome::Refused(refusal.status())
        }
        // A password manager can fill the trap, and a page can outlive the
        // key: the typed values come back with a new stamp.
        Refusal::Trap(_) | Refusal::BadStamp(_) => Outcome::NotSentYet,
        Refusal::TooFast(_) => Outcome::TooFast,
        Refusal::TooOld(_) => Outcome::TooOld,
        Refusal::Invalid(entry) => match message::first_problem(entry) {
            Some(problem) => Outcome::Invalid(problem),
            None => Outcome::NotSentYet,
        },
    };
    page.show(typed.unwrap_or(first), outcome)
}

/// Builds and checks the message, records it, and sends it once.
async fn send(
    page: &Page<'_>,
    keys: &FormKeys,
    accepted: &forms::Accepted,
    typed: &Typed,
    address: Option<&str>,
) -> worker::Result<Outcome> {
    let var = |name: &str| setting(page.env, name);
    let transport = match settings::mail(&var) {
        Ok(transport) if transport.is_configured() => Some(transport),
        Ok(_) => {
            console_error!("message form: no mail provider");
            None
        }
        Err(problem) => {
            console_error!("message form: {} not valid", problem.0);
            None
        }
    };
    let inbox = settings::contact_inbox(&var)
        .map_err(|problem| console_error!("message form: {} missing or not valid", problem.0));
    let (Some(transport), Ok(inbox)) = (transport, inbox) else {
        return Ok(Outcome::Unavailable);
    };
    let about = match (&page.entry, &page.index) {
        (Some(id), Some(index)) => match entry_facts(index, id, &page.origin) {
            Some(facts) => About::Correction(facts),
            None => return Ok(Outcome::Unavailable),
        },
        _ if page.rotation => About::Rotation,
        _ => About::Feedback,
    };
    let id = format!("contact:{}", hex(&random()?[..16]));
    let message = match about.message(&id, &inbox, typed) {
        Ok(message) => message,
        Err(problem) => return Ok(Outcome::Invalid(problem)),
    };
    let request = match prepare(&transport, &message) {
        Ok(request) => request,
        Err(Some(problem)) => return Ok(Outcome::Invalid(problem)),
        Err(None) => return Ok(Outcome::Unavailable),
    };
    let client = ClientKey::from_address(address);
    let network = NetworkKey::from_address(address);
    let record = sql::record(
        keys,
        accepted,
        client.as_str(),
        network.as_str(),
        message::DAILY,
        now(),
    )
    .map_err(|_| worker::Error::from("clock is not unix seconds"))?;
    match decide(page.env, &record).await {
        SendDecision::Send => {}
        SendDecision::AlreadySent => return Ok(Outcome::AlreadySent),
        SendDecision::LimitReached => return Ok(Outcome::DailyLimit),
        SendDecision::Unavailable => {
            console_error!("message form: storage failed");
            return Ok(Outcome::Unavailable);
        }
    }
    Ok(match sent(Some(&mail::send(&request).await)) {
        Sent::Yes => Outcome::Sent,
        // Maybe sent: never send again by itself; the visitor decides.
        Sent::Maybe => {
            console_error!("message form: the send outcome is unknown");
            Outcome::MaybeSent
        }
        Sent::No => {
            console_error!("message form: the message was not accepted");
            Outcome::Unavailable
        }
    })
}

/// Runs the two statements of `record` as ONE D1 batch and reads the
/// number of rows of each. Any storage error, a missing table too
/// (migration `0006` did not run), is `Unavailable`: no mail without a
/// count.
async fn decide(env: &Env, record: &sql::Record) -> SendDecision {
    let rows = async {
        let db = env.d1("DB")?;
        let results = d1::batch(&db, record.statements()).await?;
        (0..results.len())
            .map(|index| d1::batch_rows::<serde::de::IgnoredAny>(&results, index).map(|r| r.len()))
            .collect::<worker::Result<Vec<usize>>>()
    };
    record.decide(rows.await.as_deref().map_err(|_| ()))
}
