//! Tests of the contact form: the checks, subjects and texts of today,
//! the escaping, the reply-to and a cleaned name.

use super::*;

fn form(body: &str) -> ContactForm {
    ContactForm::parse(body).unwrap_or_else(|| panic!("{body}"))
}

const GOOD: &str = "purpose=dictionary_feedback&name=Uwase&email=Uwase%40Example.org&message=Mudasobwa+is+wrong+here";

#[test]
fn the_checks_of_today_in_their_order() {
    assert_eq!(form(GOOD).check(), Ok(()));
    let cases = [
        ("name=U&email=x&message=short", Invalid::Name),
        ("name=+U+&email=a%40b.c&message=0123456789", Invalid::Name),
        ("name=Uwase&email=a%40b&message=short", Invalid::Email),
        ("name=Uwase&email=a+b%40c.d&message=short", Invalid::Email),
        ("name=Uwase&email=a%40%40b.c&message=short", Invalid::Email),
        ("name=Uwase&email=a%40.bc&message=short", Invalid::Email),
        ("name=Uwase&email=a%40bc.&message=short", Invalid::Email),
        (
            "name=Uwase&email=a%40b.c&message=+012345678+",
            Invalid::Message,
        ),
    ];
    for (body, want) in cases {
        assert_eq!(form(body).check(), Err(want), "{body}");
    }
    assert_eq!(
        Invalid::Message.text(),
        "Message must be at least 10 characters."
    );
}

#[test]
fn a_field_twice_refuses_the_form() {
    assert_eq!(ContactForm::parse("name=a&name=b"), None);
}

#[test]
fn the_subjects_of_today() {
    assert_eq!(form(GOOD).subject(), "[Inkoranyamuga] Feedback from Uwase");
    let correction = form(&format!("{GOOD}&entryId=+rcha-it-000001+"));
    assert_eq!(
        correction.subject(),
        "[Inkoranyamuga] Correction: rcha-it-000001"
    );
    let rotation = form(&format!("{GOOD}&entryId=x").replace("dictionary_feedback", ROTATION));
    assert!(rotation.rotation);
    assert_eq!(
        rotation.subject(),
        "[Inkoranyamuga] API key rotation request from Uwase"
    );
}

#[test]
fn an_invisible_character_in_the_name_does_not_lose_the_message() {
    let pasted = form(&GOOD.replace(
        "name=Uwase",
        "name=Uwa%E2%80%8Bse%0D%0ABcc%3A+x%40evil.example",
    ));
    assert_eq!(pasted.check(), Ok(()));
    assert_eq!(
        pasted.subject(),
        "[Inkoranyamuga] Feedback from Uwase Bcc: x@evil.example"
    );
    assert!(pasted.message("contact:1", "team@example.org").is_ok());
    let only_invisible = form(&GOOD.replace("name=Uwase", "name=%E2%80%8B%E2%80%8B%E2%80%8B"));
    assert_eq!(
        only_invisible.subject(),
        "[Inkoranyamuga] Feedback from a visitor"
    );
}

#[test]
fn the_reply_to_is_the_address_in_lowercase() {
    assert!(form(GOOD).message("contact:1", "team@example.org").is_ok());
    // Passes the check of today, but mail-delivery refuses it as reply-to.
    let synthetic = form(&GOOD.replace("Example.org", "example.test"));
    assert_eq!(synthetic.check(), Ok(()));
    assert_eq!(
        synthetic.message("contact:1", "team@example.org").err(),
        Some(Invalid::Email)
    );
    let injected = form(&GOOD.replace(
        "Uwase%40Example.org",
        "a%40b.org%0D%0ABcc%3Ax%40evil.example",
    ));
    assert_eq!(injected.check(), Err(Invalid::Email));
}

#[test]
fn every_value_in_the_html_is_escaped() {
    let body = "purpose=dictionary_feedback&entryId=%3Cb%3E&suggestedTerm=%22%27%26&name=%3Cscript%3Ex&email=a%40b.org&message=%3Cimg+src%3Dx+onerror%3Dalert(1)%3E+long+enough";
    let html = form(body).html().unwrap_or_default();
    assert!(!html.contains("<script") && !html.contains("<img") && !html.contains("<b>"));
    assert!(
        html.contains("&#60;script&#62;x") || html.contains("&lt;script&gt;x"),
        "{html}"
    );
    assert!(!html.contains("\"'&<"));
    let text = form(body).text();
    assert!(text.contains("Entry ID: <b>\n") && text.contains("Suggested term: \"'&\n"));
    assert!(text.contains("From: <script>x <a@b.org>\n"));
}

#[test]
fn rotation_mail_names_no_entry() {
    let rotation = form(
        &format!("{GOOD}&entryId=rcha&suggestedTerm=x").replace("dictionary_feedback", ROTATION),
    );
    let text = rotation.text();
    assert!(text.starts_with("Inkoranyamuga — API Key Rotation Request\n"));
    assert!(text.contains("Request type: API key rotation\n"));
    assert!(!text.contains("Entry ID") && !text.contains("Suggested term"));
}

fn mailpit() -> MailTransport {
    let vars = |name: &str| match name {
        "EMAIL_FROM" => Some("noreply@mobayilo.com".to_owned()),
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
fn a_message_above_the_kit_bound_is_refused_with_its_own_text() {
    let transport = mailpit();
    let short = form(GOOD).message("contact:1", "team@example.org");
    assert!(short.is_ok_and(|m| prepare(&transport, &m).is_ok()));
    let long = format!("{GOOD}{}", "a".repeat(9 * 1024));
    let message = form(&long).message("contact:1", "team@example.org");
    let found = message.map(|m| prepare(&transport, &m).err());
    assert_eq!(found, Ok(Some(Some(Invalid::TooLong))));
}

#[test]
fn debug_shows_no_name_address_or_text() {
    let typed = ContactForm {
        entry_id: "rcha-it-000001".to_owned(),
        suggested_term: "mudasobwa".to_owned(),
        name: "Uwase Secret".to_owned(),
        email: "uwase.secret@example.org".to_owned(),
        message: "A private message text.".to_owned(),
        ..ContactForm::default()
    };
    let shown = format!("{typed:?}");
    for private in [
        "Uwase",
        "uwase.secret",
        "example.org",
        "private message",
        "mudasobwa",
    ] {
        assert!(!shown.contains(private), "{shown}");
    }
    assert!(shown.contains("rotation: false"), "{shown}");
}
