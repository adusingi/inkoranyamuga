//! A [`Page`] to its answer: template, status and headers.

use std::rc::Rc;

use askama::Template;
use ink_core::Index;

use super::contact_view::{ContactOutcome, ROTATION_MESSAGE, contact_page};
use super::doc_render::doc_page;
use super::facts::{ANONYMOUS, DEFAULT_LIMIT, WITH_KEY};
use super::headers::{Cache, Kind, headers};
use super::home::{self, thousands};
use super::layout::Layout;
use super::query::SearchQuery;
use super::templates::*;
use super::{Page, PageReply, PageRequest, seo, view};
use crate::account::contact::ContactForm;

/// The publication of RCHA.
const SOURCE_PDF: &str = "https://www.rwandaheritage.gov.rw/fileadmin/user_upload/RCHA/Publications/Published_Books/Inkoranyamuga_y_ikoranabuhanga.pdf";

/// The description of the search page.
const HOME_DESCRIPTION: &str = "Unofficial, searchable edition of the Kinyarwanda IT terminology dictionary published by the Rwanda Cultural Heritage Academy (RCHA).";

fn reply(status: u16, kind: Kind, cache: Cache, indexable: bool, body: String) -> PageReply {
    PageReply {
        status,
        headers: headers(kind, cache, indexable),
        body,
    }
}

/// `template` as a 200 HTML answer, or the 500 page if it fails.
pub(super) fn html(
    template: &impl Template,
    cache: Cache,
    indexable: bool,
    origin: &str,
) -> PageReply {
    match template.render() {
        Ok(body) => reply(200, Kind::Html, cache, indexable, body),
        Err(_) => error_page(500, origin, "/"),
    }
}

/// The 429 page of a client over the site limit, `/results` included:
/// its status stays 429, because the search script shows a message for
/// it. `no-store`, the security headers and `Retry-After`.
pub fn too_many(req: &PageRequest<'_>, retry_after_secs: u32) -> PageReply {
    let mut out = error_page(429, req.origin, req.path);
    // The binding has only two periods (`rate_limit::Period`).
    out.headers.push((
        "retry-after",
        if retry_after_secs <= 10 { "10" } else { "60" },
    ));
    out
}

/// The 404, 405, 429 and 500 pages.
pub(super) fn error_page(status: u16, origin: &str, path: &str) -> PageReply {
    let (eyebrow, message, retry) = match status {
        404 => (
            "Error",
            "The page you're looking for doesn't exist or has been moved.",
            None,
        ),
        405 => (
            "Error",
            "This address does not answer this request method.",
            None,
        ),
        429 => (
            "Too many requests",
            "Too many requests. Wait a moment, then try again.",
            None,
        ),
        _ => (
            "Server Error",
            "Something went wrong on our end.",
            Some(path.to_owned()),
        ),
    };
    let page = ErrorPage {
        layout: Layout::new(
            format!("{status} — Inkoranyamuga"),
            HOME_DESCRIPTION,
            origin,
            path,
        ),
        eyebrow,
        code: status,
        message,
        retry,
    };
    // The error template has no data that can fail; a failure gives text.
    let body = page.render().unwrap_or_else(|_| format!("{status}"));
    let mut out = reply(status, Kind::Html, Cache::NoStore, false, body);
    if status == 405 {
        out.headers.push(("allow", "GET, HEAD"));
    }
    out
}

/// The answer of `page`. `index` is `None` when the dictionary did not
/// load; a page that needs it is then the 500 page. A HEAD request gets
/// the same answer; the glue drops the body.
pub fn render(page: &Page, req: &PageRequest<'_>, index: Option<&Rc<Index>>) -> PageReply {
    let origin = req.origin;
    let index = match (page.needs_index(), index) {
        (true, None) => return error_page(500, origin, req.path),
        (_, index) => index,
    };
    let Some(shared) = index else {
        return match page {
            Page::GetApiKey => super::account::sign_in_form(origin, 200, None, "", "/get-api-key"),
            Page::Robots => reply(200, Kind::Text, Cache::Public, true, seo::robots(origin)),
            Page::MethodNotAllowed => error_page(405, origin, req.path),
            _ => error_page(404, origin, req.path),
        };
    };
    let index: &Index = shared;
    let count = thousands(view::counts(index).entries);
    match page {
        Page::Home(query) => {
            let state = SearchQuery::parse(query);
            let clear_domain = SearchQuery {
                domain: String::new(),
                page: 1,
                ..state.clone()
            }
            .href("/");
            let mut layout = Layout::new(
                "Inkoranyamuga y'ikoranabuhanga",
                HOME_DESCRIPTION,
                origin,
                "/",
            );
            layout.with_search = true;
            html(
                &HomePage {
                    layout,
                    home: home::home(index, state),
                    count,
                    clear_domain,
                },
                Cache::Public,
                true,
                origin,
            )
        }
        Page::Results(query) => {
            let results = home::results(index, &SearchQuery::parse(query));
            html(&ResultsFragment { results }, Cache::Public, false, origin)
        }
        Page::Entry(id) => match view::find(index, id) {
            Some(entry) => {
                let description: String = entry.definition.chars().take(160).collect();
                let layout = Layout::new(
                    format!("{} — Inkoranyamuga", entry.headword),
                    description,
                    origin,
                    req.path,
                );
                html(
                    &EntryPage {
                        layout,
                        entry,
                        source_pdf: SOURCE_PDF,
                    },
                    Cache::Public,
                    true,
                    origin,
                )
            }
            None => error_page(404, origin, req.path),
        },
        Page::About => {
            let layout = Layout::new(
                "About — Inkoranyamuga",
                "About the Inkoranyamuga online dictionary — data source, methodology, and attribution.",
                origin,
                "/about",
            );
            let example_id = view::first(index).map_or("rcha-it-000001", |e| e.entry_id);
            html(
                &AboutPage {
                    layout,
                    count,
                    source_pdf: SOURCE_PDF,
                    limit: DEFAULT_LIMIT,
                    example_id,
                    anonymous: ANONYMOUS,
                    with_key: WITH_KEY,
                },
                Cache::Public,
                true,
                origin,
            )
        }
        Page::Contact(query) => {
            let mut form = ContactForm::default();
            for (name, value) in form_urlencoded::parse(query.as_bytes()) {
                match &*name {
                    "mode" => form.rotation = value == "api-key-rotation",
                    "email" if form.email.is_empty() => form.email = value.into_owned(),
                    _ => {}
                }
            }
            if form.rotation {
                ROTATION_MESSAGE.clone_into(&mut form.message);
            }
            contact_page(origin, Some(count), form, ContactOutcome::Form)
        }
        Page::Doc(doc) => doc_page(*doc, req, shared),
        Page::Sitemap => reply(
            200,
            Kind::Xml,
            Cache::Public,
            true,
            seo::sitemap(origin, &view::entry_ids(index)),
        ),
        Page::GetApiKey | Page::Robots | Page::NotFound | Page::MethodNotAllowed => {
            render(page, req, None)
        }
    }
}

/// The number of terms as the pages show it (`1,356`), for the contact
/// page after a `POST`.
pub fn terms_count(index: &Index) -> String {
    thousands(view::counts(index).entries)
}
