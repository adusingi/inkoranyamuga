//! `POST /contact`: the checks of today, the mail settings, the send
//! limit of the client (`RATE_LIMIT_CONTACT`), then one message with the
//! visitor's address as reply-to. After any failure the page keeps what
//! the visitor typed. Nothing is stored.

use worker::console_error;

use super::{Answer, Call, mail, random};
use crate::account::contact::{self, ContactForm};
use crate::account::delivery::{Sent, sent};
use crate::account::{hex, settings};
use crate::pages::account::{Notice, notice};
use crate::pages::contact_view::{ContactOutcome, contact_page, form_from_query};
use crate::pages::terms_count;

/// `GET /contact`: the form, from the query.
pub(crate) async fn form(call: &Call<'_>) -> worker::Result<Answer> {
    page(call, form_from_query(&call.query), ContactOutcome::Form).await
}

/// The page with `form` and `outcome`; the term count comes from the
/// dictionary of this isolate.
async fn page(
    call: &Call<'_>,
    form: ContactForm,
    outcome: ContactOutcome,
) -> worker::Result<Answer> {
    let index = crate::glue::load(call.env).await;
    let count = match &index {
        Ok(index) => Some(terms_count(index)),
        Err(problem) => {
            console_error!("dictionary load failed: {problem}");
            None
        }
    };
    Ok(contact_page(&call.origin, count, form, outcome).into())
}

/// The answer of a contact `POST`.
pub(crate) async fn post(call: &Call<'_>) -> worker::Result<Answer> {
    let Some(form) = ContactForm::parse(&call.body) else {
        return Ok(notice(&call.origin, Notice::BadForm).into());
    };
    if let Err(invalid) = form.check() {
        return page(call, form, ContactOutcome::Invalid(invalid)).await;
    }
    let var = |name: &str| call.setting(name);
    let transport = match settings::mail(&var) {
        Ok(transport) if transport.is_configured() => Some(transport),
        Ok(_) => {
            console_error!("contact: no mail provider");
            None
        }
        Err(problem) => {
            console_error!("contact: {} not valid", problem.0);
            None
        }
    };
    let inbox = settings::contact_inbox(&var);
    if let Err(problem) = &inbox {
        console_error!("contact: {} missing or not valid", problem.0);
    }
    let (Some(transport), Ok(inbox)) = (transport, inbox) else {
        return page(call, form, ContactOutcome::NotConfigured).await;
    };
    let counter = crate::kit_glue::counter(call.env);
    if crate::mail_limits::contact(&counter, call.address.as_deref())
        .await
        .is_err()
    {
        return page(call, form, ContactOutcome::TooMany).await;
    }
    let id = format!("contact:{}", hex(&random()?[..16]));
    let message = match form.message(&id, &inbox) {
        Ok(message) => message,
        Err(invalid) => return page(call, form, ContactOutcome::Invalid(invalid)).await,
    };
    let request = match contact::prepare(&transport, &message) {
        Ok(request) => request,
        Err(Some(invalid)) => return page(call, form, ContactOutcome::Invalid(invalid)).await,
        Err(None) => return page(call, form, ContactOutcome::Failed).await,
    };
    match sent(Some(&mail::send(&request).await)) {
        Sent::Yes => {
            let sent = ContactForm {
                rotation: form.rotation,
                ..ContactForm::default()
            };
            page(call, sent, ContactOutcome::Sent).await
        }
        // Maybe sent: never send again by itself; the visitor decides.
        Sent::Maybe => {
            console_error!("contact: the send outcome is unknown");
            page(call, form, ContactOutcome::MaybeSent).await
        }
        Sent::No => {
            console_error!("contact: the message was not accepted");
            page(call, form, ContactOutcome::Failed).await
        }
    }
}
