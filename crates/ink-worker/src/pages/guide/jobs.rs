//! The jobs of the guide: what a reader pastes into a coding agent, what
//! the agent does, what it sends to the site, and what it changes. The
//! title, the address and the description of each job are in
//! [`super::PAGES`]; its real answer is in [`super::job_answers`].

use super::list::Guide;

/// One job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Job {
    /// The page of the job.
    pub page: Guide,
    /// The end of the line to paste, after "Read …/setup.md and follow it."
    pub task: &'static str,
    /// Who it is for.
    pub who: &'static str,
    /// The request to paste later, in a new session.
    pub ask: &'static str,
    /// What the agent does after the connection, each with a verb in the
    /// base form ("Your agent will …").
    pub does: &'static [&'static str],
    /// The texts that go to the site.
    pub sends: &'static str,
    /// The tools that the agent calls.
    pub tools: &'static [&'static str],
    /// Whether the job calls the tools through the REST API (a program
    /// that the agent writes), not through MCP.
    pub rest: bool,
    /// What changes on the computer.
    pub changes: &'static str,
    /// Whether the agent writes Kinyarwanda sentences, which a person who
    /// speaks Kinyarwanda checks.
    pub draft: bool,
}

/// What the agent does first, for every job.
pub const FIRST: [&str; 2] = [
    "Look at your computer, show you a list of what it adds and what it sends, and stop.",
    "After your yes, add the address of the dictionary to its settings, and prove that it answers.",
];

/// The jobs, in the order of [`super::PAGES`] (a test checks it).
pub const JOBS: [Job; 7] = [
    Job {
        page: Guide::Translate,
        task: "Then help me translate the texts of my app into Kinyarwanda.",
        who: "For a developer who adds Kinyarwanda to an app or a website.",
        ask: "Use Inkoranyamuga to find the IT terms in locales/en.json. Use the official Kinyarwanda term of each in locales/rw.json, list the terms with their entry IDs, and mark the new sentences as a draft for a person who speaks Kinyarwanda.",
        does: &[
            "Send the English texts to the dictionary, at most 2,000 characters at a time.",
            "Get the official Kinyarwanda term of each IT word.",
            "Use these terms in locales/rw.json, and list the words that have no entry.",
            "Mark its own Kinyarwanda sentences as a draft.",
        ],
        sends: "the English texts of the app.",
        tools: &["find_terms", "translate_term"],
        rest: false,
        changes: "locales/rw.json, after your yes.",
        draft: true,
    },
    Job {
        page: Guide::CheckFile,
        task: "Then check the Kinyarwanda translation of my app.",
        who: "For a developer or a translator who has a Kinyarwanda file already.",
        ask: "Use Inkoranyamuga to check the IT terms of locales/rw.json against locales/en.json. For each term that is not found, give the official term and its entry ID. Change no file.",
        does: &[
            "Send each English text with its Kinyarwanda text, at most 2,000 characters each.",
            "List the terms that the translation uses, and the terms that it does not find.",
            "Read the definition before it calls a word wrong.",
        ],
        sends: "each English text with its Kinyarwanda text.",
        tools: &["check_translation"],
        rest: false,
        changes: "nothing. It only reports.",
        draft: true,
    },
    Job {
        page: Guide::Find,
        task: "Then find the Kinyarwanda term for an IT word that I give you.",
        who: "For anyone who needs one Kinyarwanda IT term.",
        ask: "Use Inkoranyamuga to find the official Kinyarwanda term for password. Give its entry ID, and say so if there is no entry.",
        does: &[
            "Ask the dictionary for the word.",
            "Give the official term, its synonyms and its entry ID.",
            "Say so when the word has no entry, and invent no term.",
        ],
        sends: "the word.",
        tools: &["translate_term", "search_terms"],
        rest: false,
        changes: "nothing.",
        draft: false,
    },
    Job {
        page: Guide::WordList,
        task: "Then make a word list of IT terms for my team.",
        who: "For a team lead, or a team that writes in Kinyarwanda.",
        ask: "Use Inkoranyamuga to make docs/glossary.md for my team: network, server and database, with the English word, the official Kinyarwanda term, its synonyms and its entry ID.",
        does: &[
            "Ask the dictionary for each word.",
            "Write one row for each entry, with its synonyms and a link to its page.",
            "List the words that have no entry.",
        ],
        sends: "the words of the list.",
        tools: &["translate_term"],
        rest: false,
        changes: "a new file, docs/glossary.md, after your yes.",
        draft: false,
    },
    Job {
        page: Guide::Ci,
        task: "Then add a check of the Kinyarwanda terms to our CI.",
        who: "For a team that keeps a Kinyarwanda translation up to date.",
        ask: "Add a CI job that sends each English text and its Kinyarwanda translation to the REST API of Inkoranyamuga (POST /api/v1/check-translation), at most 2,000 characters each. Print the terms with the status not_found, and do not fail the build for them yet. Read the key from INK_API_KEY when it is set.",
        does: &[
            "Read the REST API in llms.txt.",
            "Write a small script, and a CI job that runs it.",
            "Run the script once on your computer, and show you the result.",
        ],
        sends: "each English text with its Kinyarwanda text, at each run of the CI job.",
        tools: &["check_translation"],
        rest: true,
        changes: "a new script and a new CI job, after your yes.",
        draft: false,
    },
    Job {
        page: Guide::Field,
        task: "Then add suggestions of official terms to a text field of my app.",
        who: "For a front-end developer of a form, an editor or a search field.",
        ask: "Add term suggestions to a text field of my app. Call GET /api/v1/suggest of Inkoranyamuga with the first letters, 250 ms after the last key, and show the official terms under the field.",
        does: &[
            "Find the text field in your code.",
            "Add a call of /api/v1/suggest, and a list under the field.",
            "Try it with \"pass\".",
        ],
        sends: "the first letters that a person types in the field.",
        tools: &["suggest_terms"],
        rest: true,
        changes: "the code of the field, after your yes.",
        draft: false,
    },
    Job {
        page: Guide::Class,
        task: "Then help me explain an IT concept to my class.",
        who: "For a teacher or a trainer who teaches IT in Kinyarwanda.",
        ask: "Use Inkoranyamuga to explain firewall to my class. Quote the Kinyarwanda definition as it is, and give the page of the book. If a word has no entry, say so.",
        does: &[
            "Ask the dictionary for the entry of the word.",
            "Quote the definition as it is, and name the page of the book.",
            "Say so when a word has no entry, and invent no term.",
        ],
        sends: "the word.",
        tools: &["translate_term"],
        rest: false,
        changes: "nothing.",
        draft: true,
    },
];

/// The job of `page`, if it is a job.
pub fn job(page: Guide) -> Option<&'static Job> {
    JOBS.iter().find(|j| j.page == page)
}

#[cfg(test)]
mod tests {
    use ink_tools::{MAX_LONG_TEXT, REGISTRY};

    use super::super::list::Part;
    use super::super::part;
    use super::*;

    #[test]
    fn the_jobs_follow_the_list_and_name_real_tools() {
        let pages: Vec<Guide> = part(Part::Job).map(|e| e.page).collect();
        let jobs: Vec<Guide> = JOBS.iter().map(|j| j.page).collect();
        assert_eq!(jobs, pages);
        for j in JOBS {
            for t in j.tools {
                assert!(REGISTRY.tool(t).is_some(), "{t}");
            }
            assert!(j.task.starts_with("Then ") && j.task.ends_with('.'));
        }
    }

    #[test]
    fn the_steps_start_with_a_verb_in_the_base_form_and_name_the_true_limit() {
        let limit = format!("{},{:03}", MAX_LONG_TEXT / 1000, MAX_LONG_TEXT % 1000);
        let steps = JOBS.iter().flat_map(|j| j.does.iter()).chain(FIRST.iter());
        for step in steps {
            let first = step.split(' ').next().unwrap_or_default();
            assert!(!first.ends_with('s'), "{step}");
            if step.contains(" characters") {
                assert!(step.contains(&format!("{limit} characters")), "{step}");
            }
        }
        for j in JOBS {
            if j.ask.contains(" characters") {
                assert!(j.ask.contains(&format!("{limit} characters")), "{}", j.ask);
            }
        }
    }
}
