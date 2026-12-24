//! The data of a job page (`templates/guide/job.html`): the jobs as
//! links, the chosen job with its line to paste and its real answer, the
//! list that the agent shows (from `setup.md`), and the pages of "Do it
//! yourself".

use ink_tools::REGISTRY;

use super::job_answers::{Shown, shown};
use super::jobs::{FIRST, Job, job};
use super::list::{Entry, Guide, Part};
use super::source::Source;
use super::{MenuItem, entry, menu, part, setup};

/// The data of one job page.
pub struct JobView {
    /// The jobs, the chosen one marked.
    pub jobs: Vec<MenuItem>,
    /// The list entry of the chosen job.
    pub page: &'static Entry,
    /// The chosen job.
    pub job: &'static Job,
    /// What the agent does: the first steps of every job, then its own.
    pub does: Vec<&'static str>,
    /// The line to paste.
    pub line: String,
    /// The address of `setup.md`.
    pub setup_href: &'static str,
    /// The REST route of a job that calls the REST API.
    pub route: Option<String>,
    /// The real answer.
    pub shown: Shown,
    /// Whether the page has the search form of the home page.
    pub search: bool,
    /// The list that the agent shows before the yes, from `setup.md`.
    pub list: String,
    /// The pages of "Do it yourself".
    pub own: Vec<&'static Entry>,
}

/// The list of step 2 of `setup.md` for `origin`.
fn list(origin: &str) -> String {
    let text = setup::text(origin);
    text.split("```text\n")
        .nth(1)
        .and_then(|rest| rest.split("\n```").next())
        .unwrap_or_default()
        .to_owned()
}

/// The data of the job page of `page`, or `None` when it is not a job.
pub fn job_view(page: Guide, origin: &str, src: &Source<'_>) -> Option<JobView> {
    let job = job(page)?;
    let route = job
        .rest
        .then(|| REGISTRY.tool(job.tools.first()?))
        .flatten()
        .map(|t| format!("{} {}", t.rest.method.as_str(), t.rest.path));
    Some(JobView {
        jobs: menu(page),
        page: entry(page),
        job,
        does: FIRST.iter().chain(job.does).copied().collect(),
        line: setup::line(origin, job.task),
        setup_href: setup::PATH,
        route,
        shown: shown(job, src),
        search: page == Guide::Find,
        list: list(origin),
        own: part(Part::Own).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_comes_from_setup_md_with_the_origin() {
        let list = list("https://ink.test");
        assert!(list.starts_with("ALREADY HERE\n"), "{list}");
        assert!(list.contains("https://ink.test/mcp"));
        assert!(list.contains("I SEND TO THE SITE FOR THE JOB"));
        assert!(list.ends_with("Say yes to start, or say what to leave out."));
    }
}
