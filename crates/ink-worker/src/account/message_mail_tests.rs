//! Tests of the email: the subjects, the order of its lines, the marks of
//! the visitor's text, the escaping, the reply-to, and the size of the
//! largest mail for every entry of the dictionary.

use super::*;

fn entry() -> EntryFacts<'static> {
    EntryFacts {
        id: "rcha-it-000001",
        headword: "mudasobwa",
        english: vec!["computer", "PC"],
        french: vec!["ordinateur"],
        definition: "Imashini <ibika> amakuru & \"ibindi\".",
        link: "https://ink.example/entry/rcha-it-000001".to_owned(),
    }
}

fn typed(message: &str, email: &str) -> Typed {
    Typed {
        message: message.to_owned(),
        email: email.to_owned(),
    }
}

fn mailpit() -> MailTransport {
    let vars = |name: &str| match name {
        "EMAIL_FROM" => Some("noreply@mobayilo.com".to_owned()),
        "EMAIL_FROM_NAME" => Some("Inkoranyamuga".to_owned()),
        "MAILPIT_ENABLED" => Some("true".to_owned()),
        "MAILPIT_URL" => Some("http://127.0.0.1:18026".to_owned()),
        _ => None,
    };
    MailTransport::from_vars(
        vars,
        "inkoranyamuga",
        mail_delivery::Deployment::Development,
    )
    .unwrap_or_else(|_| panic!("mailpit settings"))
}

#[test]
fn the_subjects_name_the_entry_or_the_kind() {
    let any = typed("typo", "");
    assert_eq!(
        About::Correction(entry()).subject(&any),
        "[Inkoranyamuga] Correction: mudasobwa (rcha-it-000001)"
    );
    assert_eq!(About::Feedback.subject(&any), "[Inkoranyamuga] Feedback");
    let rotation = typed("rotate", "a@b.org\r\nBcc: x@evil.example");
    assert_eq!(
        About::Rotation.subject(&rotation),
        "[Inkoranyamuga] API key rotation request from a@b.org Bcc: x@evil.example"
    );
}

#[test]
fn the_link_comes_before_the_suggestion_and_the_facts_after_it() {
    let text = About::Correction(entry()).text(&typed("line one\n\nline three", "a@b.org"));
    assert_eq!(
        text,
        "Inkoranyamuga — Correction of rcha-it-000001\n\
         Entry: https://ink.example/entry/rcha-it-000001\n\
         Reply to: a@b.org\n\
         \n\
         The visitor's suggestion (each of its lines starts with \"> \"):\n\
         > line one\n\
         > \n\
         > line three\n\
         \n\
         ----- The entry today -----\n\
         Entry ID: rcha-it-000001\n\
         Headword: mudasobwa\n\
         English: computer · PC\n\
         Français: ordinateur\n\
         Definition: Imashini <ibika> amakuru & \"ibindi\".\n"
    );
}

#[test]
fn visitor_text_cannot_imitate_a_line_of_the_mail() {
    let fake = "ok\n----- The entry today -----\rHeadword: fake\u{2028}English: fake\u{85}x\u{0B}y\u{0C}z\u{2029}w";
    let text = About::Correction(entry()).text(&typed(fake, ""));
    let (head, visitor) = text
        .split_once("starts with \"> \"):\n")
        .unwrap_or_default();
    assert!(head.ends_with(
        "The visitor left no email address.\n\nThe visitor's suggestion (each of its lines "
    ));
    let (visitor, facts) = visitor
        .split_once("\n\n----- The entry today -----\n")
        .unwrap_or_default();
    assert_eq!(visitor.lines().count(), 8, "seven breaks, eight lines");
    for line in visitor.split(super::line_break) {
        assert!(line.starts_with("> "), "{line:?}");
    }
    assert!(facts.starts_with("Entry ID: rcha-it-000001\nHeadword: mudasobwa\n"));
}

#[test]
fn every_value_in_the_html_is_escaped_and_the_visitor_text_is_framed() {
    let visitor = "</div><script>alert(1)</script><a href=\"x\">";
    let html = About::Correction(entry())
        .html(&typed(visitor, "o'neil&co@example.org"))
        .unwrap_or_default();
    assert!(
        !html.contains("<script") && !html.contains("<a href=\"x\"") && !html.contains("<ibika>")
    );
    assert!(html.contains("&#60;/div&#62;&#60;script&#62;"), "{html}");
    assert_eq!(
        html.matches("<div").count(),
        2,
        "the outer block and the frame"
    );
    let frame = html.find("border-left:4px").unwrap_or(0);
    let facts = html.find("The entry today").unwrap_or(0);
    let link = html
        .find("href=\"https://ink.example/entry/rcha-it-000001\"")
        .unwrap_or(usize::MAX);
    assert!(
        link < frame && frame < facts,
        "link, then the frame, then the facts"
    );
    assert!(html.contains("o&#39;neil&#38;co@example.org"));
    let none = About::Feedback.html(&typed("hi", "")).unwrap_or_default();
    assert!(
        none.contains("The visitor left no email address.") && !none.contains("The entry today")
    );
}

#[test]
fn the_reply_to_is_set_only_with_an_address() {
    // The body of the Mailpit request shows the reply-to as `ReplyTo`.
    let body = |email: &str| {
        let message = About::Feedback.message("contact:1", "team@example.org", &typed("hi", email));
        let request = message.map(|m| prepare(&mailpit(), &m).map(|r| r.body().to_vec()));
        String::from_utf8(request.ok().and_then(Result::ok).unwrap_or_default()).unwrap_or_default()
    };
    let with = body("a@b.org");
    assert!(
        with.contains("\"ReplyTo\":[{\"Email\":\"a@b.org\""),
        "{with}"
    );
    let without = body("");
    assert!(
        without.contains("The visitor left no email address.") && !without.contains("ReplyTo"),
        "{without}"
    );
    let refused = About::Feedback.message("contact:1", "team@example.org", &typed("hi", "a@b"));
    assert_eq!(refused.err().map(|p| p.which), Some(Which::Email));
}

/// The longest address that `mail-delivery` accepts as a reply-to.
fn longest_address() -> String {
    let local = "o'neil&co".repeat(8)[..64].to_owned();
    let domain = format!(
        "{}.{}.{}.org",
        "b".repeat(63),
        "c".repeat(63),
        "d".repeat(57)
    );
    let address = format!("{local}@{domain}");
    assert_eq!(address.len(), 254);
    let accepted = Message::new("x", "team@example.org", "s", "t", None)
        .and_then(|m| m.with_reply_to(address.as_str()));
    assert!(accepted.is_ok(), "the address is accepted");
    address
}

#[test]
fn the_largest_mail_of_every_entry_fits_one_message() {
    let transport = mailpit();
    let address = longest_address();
    let index = crate::pages::test_index();
    let worst = [
        "𝄞".repeat(1_000),
        "\"".repeat(1_000),
        "\n".repeat(999) + "x",
    ];
    let mut largest = 0;
    for e in index.entries() {
        let facts = EntryFacts {
            id: e.entry_id,
            headword: e.headword_kin,
            english: e.english_terms.iter().collect(),
            french: e.french_terms.iter().collect(),
            definition: e.definition_kin,
            link: format!("https://inkoranyamuga.mobayilo.com/entry/{}", e.entry_id),
        };
        for message in &worst {
            let typed = typed(message, &address);
            let about = About::Correction(facts.clone());
            let size = about.text(&typed).len() + about.html(&typed).unwrap_or_default().len();
            let built = about.message(
                "contact:00000000000000000000000000000000",
                "team@example.org",
                &typed,
            );
            let Ok(built) = built else {
                panic!("{}", e.entry_id)
            };
            largest = largest.max(size);
            assert!(
                prepare(&transport, &built).is_ok(),
                "{}: {size} bytes",
                e.entry_id
            );
        }
    }
    assert!(
        largest > 10_000,
        "the test reaches the worst case: {largest}"
    );
}

#[test]
fn a_fact_longer_than_the_bound_is_cut() {
    let long = "a".repeat(MAX_FACT_CHARS + 5);
    assert_eq!(cut(&long).chars().count(), MAX_FACT_CHARS + 1);
    assert!(cut(&long).ends_with('…'));
    assert_eq!(cut("short"), "short");
}
