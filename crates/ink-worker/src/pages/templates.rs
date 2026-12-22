//! The askama templates (`templates/`) and their data. askama escapes every
//! value for HTML; no template uses `|safe`.

use askama::Template;

use super::docs::NavGroup;
use super::endpoints::EndpointPage;
use super::facts::Tier;
use super::home::{Home, Results};
use super::layout::Layout;
use super::snippets::Tab;
use super::view::EntryView;

/// `/`.
#[derive(Template)]
#[template(path = "home.html")]
pub struct HomePage<'a> {
    pub layout: Layout,
    pub home: Home<'a>,
    /// `1,356`.
    pub count: String,
    /// The address without the domain filter.
    pub clear_domain: String,
}

/// `/results`: the part of `/` that the search script replaces.
#[derive(Template)]
#[template(path = "results.html")]
pub struct ResultsFragment<'a> {
    pub results: Results<'a>,
}

/// `/entry/{id}`.
#[derive(Template)]
#[template(path = "entry.html")]
pub struct EntryPage<'a> {
    pub layout: Layout,
    pub entry: EntryView<'a>,
    pub source_pdf: &'static str,
}

/// `/about`.
#[derive(Template)]
#[template(path = "about.html")]
pub struct AboutPage<'a> {
    pub layout: Layout,
    pub count: String,
    pub source_pdf: &'static str,
    pub limit: u32,
    pub example_id: &'a str,
    pub anonymous: Tier,
    pub with_key: Tier,
}

/// `/contact`.
#[derive(Template)]
#[template(path = "contact.html")]
pub struct ContactPage {
    pub layout: Layout,
    pub count: Option<String>,
    /// `?mode=api-key-rotation`, or `purpose=api_key_rotation`.
    pub rotation: bool,
    /// What the visitor typed (or `?email=` and the rotation text).
    pub form: crate::account::contact::ContactForm,
    /// The message was sent.
    pub sent: bool,
    /// The error text above the form.
    pub problem: Option<&'static str>,
    /// The `id` of the control that gets the focus after an error.
    pub invalid: &'static str,
}

/// `/get-api-key` signed out: the email form of sign-in.
#[derive(Template)]
#[template(path = "get_api_key.html")]
pub struct KeyPage {
    pub layout: Layout,
    pub anonymous: Tier,
    pub with_key: Tier,
    /// The error of a refused address.
    pub error: Option<&'static str>,
    /// The typed address, kept after an error.
    pub email: String,
    /// The page after sign-in (`account::form::next`).
    pub next: &'static str,
}

/// The 404 and 500 pages.
#[derive(Template)]
#[template(path = "error.html")]
pub struct ErrorPage {
    pub layout: Layout,
    pub eyebrow: &'static str,
    pub code: u16,
    pub message: &'static str,
    /// The address to try again (500 only).
    pub retry: Option<String>,
}

/// What every API page shows.
pub struct DocsCtx {
    pub nav: Vec<NavGroup>,
    /// The page title, for the mobile menu.
    pub title: &'static str,
    pub origin: String,
    pub count: String,
    pub anonymous: Tier,
    pub with_key: Tier,
    pub tools: Vec<&'static str>,
    /// `(status, error code, meaning)` of the status tables.
    pub statuses: Vec<(&'static str, &'static str, String)>,
}

/// `/api-docs`.
#[derive(Template)]
#[template(path = "docs/intro.html")]
pub struct DocIntro {
    pub layout: Layout,
    pub docs: DocsCtx,
    pub quick: Vec<Tab>,
    /// `(method, path, description, href)`.
    pub summary: Vec<(&'static str, &'static str, &'static str, &'static str)>,
}

/// `/api-docs/reference/authentication`.
#[derive(Template)]
#[template(path = "docs/authentication.html")]
pub struct DocAuth {
    pub layout: Layout,
    pub docs: DocsCtx,
    pub bearer: Vec<Tab>,
    pub x_api_key: Vec<Tab>,
    pub verify: Vec<Tab>,
}

/// `/api-docs/reference/rate-limits`.
#[derive(Template)]
#[template(path = "docs/rate_limits.html")]
pub struct DocRates {
    pub layout: Layout,
    pub docs: DocsCtx,
    pub legacy_per_minute: u32,
    pub legacy_max_results: u32,
    /// Requests per minute for one address, pages and API together.
    pub site_per_minute: u32,
    pub too_many: Vec<Tab>,
}

/// `/api-docs/reference/errors`.
#[derive(Template)]
#[template(path = "docs/errors.html")]
pub struct DocErrors {
    pub layout: Layout,
    pub docs: DocsCtx,
    /// The error answers of `/api/v1`.
    pub v1_errors: Vec<Tab>,
    pub legacy_errors: Vec<Tab>,
}

/// `/api-docs/reference/changelog`.
#[derive(Template)]
#[template(path = "docs/changelog.html")]
pub struct DocChangelog {
    pub layout: Layout,
    pub docs: DocsCtx,
    /// `(date, version, notes)`.
    pub entries: Vec<(&'static str, &'static str, Vec<String>)>,
}

/// `/api-docs/reference/agents`.
#[derive(Template)]
#[template(path = "docs/agents.html")]
pub struct DocAgents {
    pub layout: Layout,
    pub docs: DocsCtx,
    /// `(name, path)`.
    pub interfaces: Vec<(&'static str, &'static str)>,
    pub clients: Vec<Tab>,
}

/// `/api-docs/reference/legacy`.
#[derive(Template)]
#[template(path = "docs/legacy.html")]
pub struct DocLegacy {
    pub layout: Layout,
    pub docs: DocsCtx,
    pub legacy_per_minute: u32,
    pub legacy_max_results: u32,
    pub default_limit: u32,
    /// `(method, path, description)`.
    pub routes: Vec<(&'static str, &'static str, &'static str)>,
    pub answers: Vec<Tab>,
}

/// The endpoint pages.
#[derive(Template)]
#[template(path = "docs/endpoint.html")]
pub struct DocEndpoint {
    pub layout: Layout,
    pub docs: DocsCtx,
    pub page: EndpointPage,
}
