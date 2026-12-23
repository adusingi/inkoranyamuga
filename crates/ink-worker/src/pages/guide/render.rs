//! The answer of one page of the guide: its template, with the frame data
//! of [`GuideCtx`] and the data of its own module.

use askama::Template;

use super::api_key::{ApiKey, api_key};
use super::check::{Check, check};
use super::connect::{Connect, connect};
use super::explain::{Explain, explain};
use super::rest_api::{RestApi, rest_api};
use super::source::Source;
use super::start::{Start, start};
use super::suggest::{Suggest, suggest};
use super::{Entry, Guide, MenuItem, back, entry, menu, next};
use crate::pages::headers::Cache;
use crate::pages::layout::Layout;
use crate::pages::render::html;
use crate::pages::{PageReply, PageRequest};

/// What every page of the guide shows around its text.
pub struct GuideCtx {
    /// The menu.
    pub menu: Vec<MenuItem>,
    /// The number of the page.
    pub number: usize,
    /// The list entry of the page.
    pub page: &'static Entry,
    /// The page before.
    pub back: Option<&'static Entry>,
    /// The page after.
    pub next: Option<&'static Entry>,
}

macro_rules! guide_template {
    ($name:ident, $path:literal, $data:ty) => {
        #[doc = concat!("`templates/", $path, "`.")]
        #[derive(Template)]
        #[template(path = $path)]
        pub struct $name {
            pub layout: Layout,
            pub g: GuideCtx,
            pub p: $data,
        }
    };
}

guide_template!(StartPage, "guide/start.html", Start);
guide_template!(ApiKeyPage, "guide/api_key.html", ApiKey);
guide_template!(RestApiPage, "guide/rest_api.html", RestApi);
guide_template!(ConnectPage, "guide/connect.html", Connect);
guide_template!(CheckPage, "guide/check.html", Check);
guide_template!(ExplainPage, "guide/explain.html", Explain);
guide_template!(SuggestPage, "guide/suggest.html", Suggest);

/// The frame data of `page`.
fn frame(page: Guide) -> GuideCtx {
    let menu = menu(page);
    GuideCtx {
        number: menu.iter().find(|m| m.active).map_or(1, |m| m.number),
        menu,
        page: entry(page),
        back: back(page),
        next: next(page),
    }
}

/// The answer of one page of the guide, with the recorded answers of the
/// tools: it needs no dictionary.
pub fn guide_page(page: Guide, req: &PageRequest<'_>) -> PageReply {
    guide_page_with(page, req, &Source::recorded())
}

/// The answer of one page of the guide, with the answers of `src`.
pub(super) fn guide_page_with(page: Guide, req: &PageRequest<'_>, src: &Source<'_>) -> PageReply {
    let origin = req.origin;
    let e = entry(page);
    let layout = || {
        Layout::new(
            format!("{} — Inkoranyamuga guide", e.title),
            e.lead,
            origin,
            e.href,
        )
    };
    let g = || frame(page);
    match page {
        Guide::Start => page_html(
            &StartPage {
                layout: layout(),
                g: g(),
                p: start(origin, src),
            },
            origin,
        ),
        Guide::ApiKey => page_html(
            &ApiKeyPage {
                layout: layout(),
                g: g(),
                p: api_key(origin, src),
            },
            origin,
        ),
        Guide::RestApi => page_html(
            &RestApiPage {
                layout: layout(),
                g: g(),
                p: rest_api(origin, src),
            },
            origin,
        ),
        Guide::Connect => page_html(
            &ConnectPage {
                layout: layout(),
                g: g(),
                p: connect(origin, src),
            },
            origin,
        ),
        Guide::Check => page_html(
            &CheckPage {
                layout: layout(),
                g: g(),
                p: check(origin, src),
            },
            origin,
        ),
        Guide::Suggest => page_html(
            &SuggestPage {
                layout: layout(),
                g: g(),
                p: suggest(origin, src),
            },
            origin,
        ),
        Guide::Explain => page_html(
            &ExplainPage {
                layout: layout(),
                g: g(),
                p: explain(origin, src),
            },
            origin,
        ),
    }
}

/// A page of the guide: public, cached like the API pages, indexed.
fn page_html(template: &impl Template, origin: &str) -> PageReply {
    html(template, Cache::Public, true, origin)
}
