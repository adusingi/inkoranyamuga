//! The pages of the API reference (`/api-docs/...`).

use ink_core::Index;

use super::docs::{self, Doc};
use super::facts::{
    ANONYMOUS, DEFAULT_LIMIT, LEGACY_MAX_RESULTS, LEGACY_PER_MINUTE, TOOLS, WITH_KEY,
};
use super::headers::Cache;
use super::home::thousands;
use super::layout::Layout;
use super::render::html;
use super::templates::*;
use super::{PageReply, PageRequest, endpoints, prose, view};

fn docs_ctx(doc: Doc, origin: &str, index: &Index) -> DocsCtx {
    DocsCtx {
        nav: docs::nav(doc),
        title: docs::title(doc),
        origin: origin.to_owned(),
        count: thousands(view::counts(index).entries),
        anonymous: ANONYMOUS,
        with_key: WITH_KEY,
        tools: TOOLS,
        statuses: prose::statuses(),
    }
}

/// The answer of one page of the API reference.
pub(super) fn doc_page(doc: Doc, req: &PageRequest<'_>, index: &Index) -> PageReply {
    let origin = req.origin;
    let docs = docs_ctx(doc, origin, index);
    let layout = match doc {
        Doc::Intro => Layout::new(
            "API Reference — Inkoranyamuga",
            format!(
                "REST API, MCP and UTCP for the Inkoranyamuga Kinyarwanda IT dictionary. Browse {} trilingual terms programmatically.",
                docs.count
            ),
            origin,
            req.path,
        ),
        _ => Layout::new(
            format!("{} — Inkoranyamuga API", docs.title),
            format!(
                "{} — API reference of the Inkoranyamuga Kinyarwanda IT dictionary.",
                docs.title
            ),
            origin,
            req.path,
        ),
    };
    match doc {
        Doc::Intro => html(
            &DocIntro {
                layout,
                docs,
                quick: prose::quick(origin),
                summary: prose::summary(),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::Authentication => html(
            &DocAuth {
                layout,
                docs,
                bearer: prose::bearer(origin),
                x_api_key: prose::x_api_key(origin),
                verify: prose::verify(origin, index),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::RateLimits => html(
            &DocRates {
                layout,
                docs,
                legacy_per_minute: LEGACY_PER_MINUTE,
                legacy_max_results: LEGACY_MAX_RESULTS,
                too_many: prose::too_many(),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::Errors => html(
            &DocErrors {
                layout,
                docs,
                legacy_errors: prose::legacy_errors(),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::Changelog => html(
            &DocChangelog {
                layout,
                docs,
                entries: prose::changelog(),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::Agents => html(
            &DocAgents {
                layout,
                docs,
                interfaces: prose::interfaces(),
                clients: prose::clients(origin),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::Legacy => html(
            &DocLegacy {
                layout,
                docs,
                legacy_per_minute: LEGACY_PER_MINUTE,
                legacy_max_results: LEGACY_MAX_RESULTS,
                default_limit: DEFAULT_LIMIT,
                routes: prose::legacy_routes(),
                answers: prose::legacy_answers(index),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::Endpoint(which) => html(
            &DocEndpoint {
                layout,
                docs,
                page: endpoints::endpoint(which, origin, index),
            },
            Cache::Public,
            true,
            origin,
        ),
    }
}
