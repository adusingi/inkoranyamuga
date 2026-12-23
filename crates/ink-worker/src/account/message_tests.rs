//! Tests of the message form: the fields, the shortest message, the
//! problem texts, the rotation rule and a `Debug` without values.

use super::*;
use forms::{FormKeys, Refusal, StampPolicy};

const NOW: i64 = 1_766_000_000;

fn keys() -> FormKeys {
    FormKeys::new(&[7; 32]).unwrap_or_else(|_| panic!("32 bytes"))
}

/// The answer of `forms` to `fields`, sent 5 seconds after the page.
fn receive(fields: &str) -> Result<Accepted, Refusal> {
    let keys = keys();
    let stamp = keys.stamp(&FORM, NOW).unwrap_or_else(|_| panic!("stamp"));
    let body = format!("{fields}&form_stamp={}&extra_details=", stamp.as_str());
    FORM.receive(&keys, body.as_bytes(), NOW + 5, StampPolicy::DEFAULT)
        .unwrap_or_else(|_| panic!("seconds"))
}

fn problem(fields: &str) -> Option<FieldProblem> {
    match receive(fields) {
        Err(Refusal::Invalid(entry)) => first_problem(&entry),
        other => panic!("{fields}: {:?}", other.err()),
    }
}

#[test]
fn only_the_message_is_required_and_two_characters_are_enough() {
    let accepted = receive("message=+typo+").unwrap_or_else(|e| panic!("{e:?}"));
    let typed = Typed::from_accepted(&accepted);
    assert_eq!((typed.message.as_str(), typed.email.as_str()), ("typo", ""));
    let accepted =
        receive("message=ok&email=Uwase%40Example.ORG").unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(Typed::from_accepted(&accepted).email, "uwase@example.org");
    assert_eq!(FORM.fields().len(), 2, "no name, no entry id, no term");
}

#[test]
fn each_problem_says_what_to_do_and_names_its_field() {
    let found = problem("message=+");
    assert_eq!(
        found.map(|p| (p.field_id(), p.text())),
        Some(("message-text", "Write your message first.".to_owned()))
    );
    let found = problem("message=a");
    assert_eq!(
        found.map(|p| p.text()),
        Some("Write at least 2 characters.".to_owned())
    );
    let long = "a".repeat(1_001);
    let found = problem(&format!("message={long}"));
    assert_eq!(
        found.map(|p| p.text()),
        Some("Use at most 1000 characters. Make the text shorter.".to_owned())
    );
    let found = problem("message=see+http://a.example+www.b.example+https://c.example");
    assert_eq!(
        found.map(|p| p.text()),
        Some("Use at most 2 links (http://, https:// or www.). Remove the others.".to_owned())
    );
    let found = problem("message=typo&email=a%40b");
    assert_eq!(
        found.map(|p| (p.field_id(), p.text())),
        Some((
            "message-email",
            "Enter an email address like name@example.com, or leave the field empty.".to_owned()
        ))
    );
    let injected = problem("message=typo&email=a%40b.org%0D%0ABcc%3Ax%40evil.example");
    assert_eq!(injected.map(|p| p.which), Some(Which::Email));
}

#[test]
fn a_refused_form_keeps_what_was_typed() {
    match receive("message=a&email=Typed%40Example.org") {
        Err(Refusal::Invalid(entry)) => {
            let typed = Typed::from_entry(&entry);
            assert_eq!(
                (typed.message.as_str(), typed.email.as_str()),
                ("a", "Typed@Example.org")
            );
        }
        other => panic!("{:?}", other.err()),
    }
}

#[test]
fn the_rotation_form_needs_the_address() {
    let without = Typed {
        message: "rotate".to_owned(),
        email: String::new(),
    };
    let found = rotation_problem(&without);
    assert_eq!(
        found.map(|p| (p.field_id(), p.text())),
        Some((
            "message-email",
            "Enter your email address: we send the answer to it.".to_owned()
        ))
    );
    let with = Typed {
        email: "a@b.org".to_owned(),
        ..without
    };
    assert_eq!(rotation_problem(&with), None);
}

#[test]
fn the_daily_limits_are_those_of_the_ticket() {
    assert_eq!(
        DAILY,
        DailyLimits::new(30, 60, 200).unwrap_or_else(|_| panic!("limits"))
    );
    assert_ne!(DAILY, DailyLimits::DEFAULT);
}

#[test]
fn debug_shows_no_text_and_no_address() {
    let typed = Typed {
        message: "A private text".to_owned(),
        email: "secret@example.org".to_owned(),
    };
    let shown = format!("{typed:?}");
    assert!(
        !shown.contains("private") && !shown.contains("secret"),
        "{shown}"
    );
    assert!(shown.contains("message_chars: 14"), "{shown}");
}
