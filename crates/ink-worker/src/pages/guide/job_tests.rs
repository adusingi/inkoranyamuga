//! The job pages as the Worker draws them: the title that a person
//! searches for, the canonical address, the line to paste with the
//! configured origin, the jobs as links, the real answer, and the way to
//! "Do it yourself".

use super::jobs::JOBS;
use super::{Part, entry, guide_page, part, setup};
use crate::pages::PageRequest;

const ORIGIN: &str = "https://ink.test";

fn draw(path: &'static str) -> String {
    let page = super::guide_of(path).unwrap_or_else(|| panic!("{path}"));
    let req = PageRequest {
        method: "GET",
        path,
        query: "",
        origin: ORIGIN,
    };
    let reply = guide_page(page, &req);
    assert_eq!(reply.status, 200, "{path}");
    reply.body
}

#[test]
fn every_job_page_has_its_own_title_address_line_and_answer() {
    for job in &JOBS {
        let e = entry(job.page);
        let html = draw(e.href);
        let head = e.head.unwrap_or_default();
        assert!(
            html.contains(&format!("<title>{head} — Inkoranyamuga</title>")),
            "{}",
            e.href
        );
        assert!(
            html.contains(&format!(
                "<link rel=\"canonical\" href=\"{ORIGIN}{}\">",
                e.href
            )),
            "{}",
            e.href
        );
        assert!(html.contains(&format!(
            "<h2 class=\"job-h2\" id=\"job-title\">{}</h2>",
            e.title
        )));
        let line = setup::line(ORIGIN, job.task);
        assert!(line.starts_with("Read https://ink.test/setup.md and follow it. Then "));
        assert!(html.contains(&line), "{}", e.href);
        assert_eq!(
            html.matches("aria-current=\"page\"").count(),
            2,
            "the jobs and their fold"
        );
        assert!(html.contains("class=\"job-row\""), "{}", e.href);
        assert!(html.contains("data-tool=\""), "{}", e.href);
        assert!(
            !html.contains("guide-menu-link"),
            "{}: no left menu on a job page",
            e.href
        );
        assert!(
            !html.contains("?variant=") && !html.contains("?job="),
            "{}",
            e.href
        );
        assert!(html.contains("href=\"/setup.md\""));
        assert!(html.contains("<summary>The list that your agent shows before your yes</summary>"));
        for own in part(Part::Own) {
            assert!(html.contains(&format!(
                "<a href=\"{}\" class=\"text-link\">{}</a>",
                own.href, own.title
            )));
        }
        for other in part(Part::Job) {
            assert!(
                html.contains(&format!("href=\"{}\"", other.href)),
                "{}",
                other.href
            );
        }
        let draft = html.contains("A person who speaks Kinyarwanda checks the sentences.");
        assert_eq!(draft, job.draft, "{}", e.href);
        assert!(html.contains("Independent project, not affiliated with RCHA."));
    }
}

#[test]
fn the_first_job_explains_localisation_and_find_a_term_has_a_search_form() {
    let first = draw("/guide");
    assert!(first.contains("Localisation makes software ready for a language"));
    assert!(first.contains("dates, numbers and plurals"));
    let find = draw("/guide/jobs/find-a-term");
    assert!(
        find.contains("<form action=\"/\" method=\"get\" role=\"search\" class=\"job-search\">")
    );
    assert!(find.contains("name=\"q\""));
    assert!(!first.contains("class=\"job-search\""));
    // A person who needs one word sees the search before the agent.
    let place = |text: &str| find.find(text).unwrap_or_else(|| panic!("{text}"));
    assert!(place("class=\"job-search\"") < place("class=\"job-line\""));
    // The agent also changes its own settings, so "nothing" is about the project.
    assert!(find.contains("It changes in your project:</strong> nothing."));
}

#[test]
fn the_pages_of_do_it_yourself_link_back_to_the_jobs() {
    for e in part(Part::Own) {
        let html = draw(e.href);
        assert_eq!(
            html.matches("class=\"guide-jobs-link\"").count(),
            2,
            "side menu and fold"
        );
        assert!(html.contains("<a href=\"/guide\" class=\"guide-jobs-link\">"));
    }
}
