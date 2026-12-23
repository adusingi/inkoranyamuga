//! The pages of the API reference (`/api-docs/...`).

use std::rc::Rc;

use agent_surface::RestInput;
use ink_core::Index;

use super::docs::{self, Doc};
use super::facts::{
    ANONYMOUS, DEFAULT_LIMIT, LEGACY_MAX_RESULTS, LEGACY_PER_MINUTE, SITE_PER_MINUTE, WITH_KEY,
    tools,
};
use super::headers::Cache;
use super::home::thousands;
use super::layout::Layout;
use super::prose::Scope;
use super::render::{error_page, html};
use super::templates::*;
use super::{PageReply, PageRequest, agent_prose, endpoints, legacy_prose, prose, view};

fn docs_ctx(doc: Doc, origin: &str, index: &Index) -> DocsCtx {
    DocsCtx {
        nav: docs::nav(doc),
        title: docs::title(doc),
        origin: origin.to_owned(),
        count: thousands(view::counts(index).entries),
        anonymous: ANONYMOUS,
        with_key: WITH_KEY,
        tools: tools(),
        statuses: prose::statuses(scope(doc)),
    }
}

/// The statuses of `doc`: for an endpoint, those that its tool can give.
fn scope(doc: Doc) -> Scope {
    match doc {
        Doc::Endpoint(which) => endpoints::tool(which).map_or(Scope::All, |tool| Scope::Rest {
            query: matches!(tool.rest.input, RestInput::Query(q) if !q.is_empty()),
            body: matches!(tool.rest.input, RestInput::JsonBody),
            path: !tool.rest.path_params.is_empty(),
        }),
        _ => Scope::All,
    }
}

/// The answer of one page of the API reference.
pub(super) fn doc_page(doc: Doc, req: &PageRequest<'_>, shared: &Rc<Index>) -> PageReply {
    let origin = req.origin;
    let index: &Index = shared;
    let docs = docs_ctx(doc, origin, index);
    let layout = match doc {
        Doc::Intro => Layout::new(
            "API Reference — Inkoranyamuga",
            format!(
                "REST API, MCP, A2A and UTCP for the Inkoranyamuga Kinyarwanda IT dictionary. Browse {} trilingual terms programmatically.",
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
                site_per_minute: SITE_PER_MINUTE,
                too_many: prose::too_many(shared),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::Errors => html(
            &DocErrors {
                layout,
                docs,
                v1_errors: prose::v1_errors(shared),
                legacy_errors: legacy_prose::legacy_errors(),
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
                interfaces: agent_prose::interfaces(),
                a2a_url: format!("{origin}{}", ink_tools::REGISTRY.service.paths.a2a),
                a2a: agent_prose::a2a_example(origin, shared),
                body_kib: agent_surface::MAX_BODY_BYTES / 1024,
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
                routes: legacy_prose::legacy_routes(),
                answers: legacy_prose::legacy_answers(index),
            },
            Cache::Public,
            true,
            origin,
        ),
        Doc::Endpoint(which) => match endpoints::endpoint(which, origin, shared) {
            Some(page) => html(
                &DocEndpoint { layout, docs, page },
                Cache::Public,
                true,
                origin,
            ),
            None => error_page(500, origin, req.path),
        },
    }
}
