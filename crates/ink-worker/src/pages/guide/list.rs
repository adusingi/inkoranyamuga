//! [`PAGES`], the one list of the guide: first the jobs, then the pages
//! of "Do it yourself". The job pages, the menu, its numbers, "Back",
//! "Next", the sitemap and the job list of `setup.md` all come from it.

/// One page of the guide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guide {
    /// Job: `/guide`.
    Translate,
    /// Job: `/guide/jobs/check-a-translation-file`.
    CheckFile,
    /// Job: `/guide/jobs/find-a-term`.
    Find,
    /// Job: `/guide/jobs/make-a-word-list`.
    WordList,
    /// Job: `/guide/jobs/check-terms-in-ci`.
    Ci,
    /// Job: `/guide/jobs/suggest-terms-in-a-text-field`.
    Field,
    /// Job: `/guide/jobs/explain-a-concept-to-a-class`.
    Class,
    /// `/guide/start`.
    Start,
    /// `/guide/api-key`.
    ApiKey,
    /// `/guide/rest-api`.
    RestApi,
    /// `/guide/connect-an-agent`.
    Connect,
    /// `/guide/check-a-translation`.
    Check,
    /// `/guide/explain-a-concept`.
    Explain,
    /// `/guide/suggest-while-typing`.
    Suggest,
}

/// The part of the guide that a page is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A job: one line for a coding agent, and a real answer.
    Job,
    /// "Do it yourself": numbered pages with a menu.
    Own,
}

/// What the list says about one page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// The page.
    pub page: Guide,
    /// Its part.
    pub part: Part,
    /// The address, which is also its canonical address.
    pub href: &'static str,
    /// The title: the job button and the panel title, or the menu, the
    /// `<h1>` and "Next".
    pub title: &'static str,
    /// The `<title>` of a job page: what a person types in a search
    /// engine. `None`: the title.
    pub head: Option<&'static str>,
    /// The description: for a job page what a search engine shows, for a
    /// page of "Do it yourself" also the lead under the title.
    pub lead: &'static str,
}

const fn job(
    page: Guide,
    href: &'static str,
    title: &'static str,
    head: &'static str,
    lead: &'static str,
) -> Entry {
    Entry {
        page,
        part: Part::Job,
        href,
        title,
        head: Some(head),
        lead,
    }
}

const fn own(page: Guide, href: &'static str, title: &'static str, lead: &'static str) -> Entry {
    Entry {
        page,
        part: Part::Own,
        href,
        title,
        head: None,
        lead,
    }
}

/// The pages of the guide, in order.
pub const PAGES: [Entry; 14] = [
    job(
        Guide::Translate,
        "/guide",
        "Translate the texts of an app",
        "Translate an app into Kinyarwanda",
        "Localisation of an app into Kinyarwanda (also spelled localization) with the official IT terms. Paste one line into your coding agent, and see a real answer of the dictionary.",
    ),
    job(
        Guide::CheckFile,
        "/guide/jobs/check-a-translation-file",
        "Check a translation file",
        "Check a Kinyarwanda translation file",
        "Check the IT terms of a Kinyarwanda translation file against the official terms, with your coding agent. It changes no file.",
    ),
    job(
        Guide::Find,
        "/guide/jobs/find-a-term",
        "Find a term",
        "Find a Kinyarwanda IT term",
        "Find the official Kinyarwanda term for an IT word in English or French, with a search or with your coding agent.",
    ),
    job(
        Guide::WordList,
        "/guide/jobs/make-a-word-list",
        "Make a word list for a team",
        "Make a Kinyarwanda IT word list for a team",
        "Make a list of IT words for a team: the English word, the official Kinyarwanda term, its synonyms and its entry ID.",
    ),
    job(
        Guide::Ci,
        "/guide/jobs/check-terms-in-ci",
        "Add a term check to CI",
        "Check Kinyarwanda IT terms in CI",
        "Add a job to your CI that checks the IT terms of a Kinyarwanda translation with the REST API of the dictionary.",
    ),
    job(
        Guide::Field,
        "/guide/jobs/suggest-terms-in-a-text-field",
        "Suggest terms in a text field",
        "Suggest Kinyarwanda IT terms in a text field",
        "Show official Kinyarwanda IT terms in a list under a text field of your app while a person types.",
    ),
    job(
        Guide::Class,
        "/guide/jobs/explain-a-concept-to-a-class",
        "Explain a concept to a class",
        "Explain an IT concept in Kinyarwanda",
        "Teach an IT concept to a class with its official Kinyarwanda term, its definition and the page of the book.",
    ),
    own(
        Guide::Start,
        "/guide/start",
        "Start",
        "Find a word, read its entry, and get the same entry from a program. It takes five minutes, and you need no account.",
    ),
    own(
        Guide::ApiKey,
        "/guide/api-key",
        "Get an API key",
        "Sign in with your email address, make a free key, and keep it safe. It takes two minutes.",
    ),
    own(
        Guide::RestApi,
        "/guide/rest-api",
        "Use the REST API",
        "Search, translate and read an entry from a program in JavaScript or Python. It takes ten minutes.",
    ),
    own(
        Guide::Connect,
        "/guide/connect-an-agent",
        "Connect your agent",
        "Add the dictionary to your AI agent and ask it a first question. It takes five minutes, and you need no key to try it.",
    ),
    own(
        Guide::Check,
        "/guide/check-a-translation",
        "Check a translation",
        "Find the official terms in a text, and check them in its Kinyarwanda translation, with an agent or a program. It takes ten minutes.",
    ),
    own(
        Guide::Explain,
        "/guide/explain-a-concept",
        "Explain a concept",
        "Let an agent teach an IT concept with the official Kinyarwanda term, its definition and the page of the book. It takes five minutes.",
    ),
    own(
        Guide::Suggest,
        "/guide/suggest-while-typing",
        "Suggest terms while a person types",
        "Show official terms in a list under a text field while a person types. It takes ten minutes.",
    ),
];
