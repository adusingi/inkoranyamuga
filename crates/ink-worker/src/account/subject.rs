//! Visitor text in a mail subject. `mail-delivery` refuses a subject with
//! a character that breaks a header line or hides what a reader sees (its
//! "one rule for display text"). A visitor's name with a pasted invisible
//! character must not lose the message, so such characters are removed
//! before the name goes into the subject.
//!
//! The rule is the kit's own (`mail_delivery::is_display_text`, public
//! since 0.3.0); this repository does not copy it.

/// The most characters of visitor text in a subject.
pub const MAX_SUBJECT_TEXT: usize = 80;

/// Whether `mail-delivery` accepts `c` in a subject.
fn allowed(c: char) -> bool {
    let mut one = [0_u8; 4];
    mail_delivery::is_display_text(c.encode_utf8(&mut one))
}

/// `text` without the characters that `mail-delivery` refuses in a
/// subject, runs of white space as one space, trimmed, and at most
/// [`MAX_SUBJECT_TEXT`] characters.
pub fn clean(text: &str) -> String {
    let mut out = String::new();
    let mut count = 0;
    let mut space = false;
    for c in text.chars() {
        if count == MAX_SUBJECT_TEXT {
            break;
        }
        // A line break or a tab between two words stays a space.
        if c.is_whitespace() {
            space = !out.is_empty();
            continue;
        }
        if !allowed(c) {
            continue;
        }
        if space {
            // A space only with a character after it: never at the end.
            if count + 2 > MAX_SUBJECT_TEXT {
                break;
            }
            out.push(' ');
            count += 1;
            space = false;
        }
        out.push(c);
        count += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invisible_and_control_characters_go() {
        assert_eq!(clean("Ann\u{200B}a"), "Anna");
        assert_eq!(clean("\u{FEFF}Bob\u{202E}"), "Bob");
        assert_eq!(
            clean("Bob\r\nBcc: x@evil.example"),
            "Bob Bcc: x@evil.example"
        );
        assert_eq!(clean("  a \t b  "), "a b");
        assert_eq!(clean("\u{200B}\u{2060}"), "");
        // Refused since kit 0.3.0: characters that show as nothing, and
        // the tag characters.
        assert_eq!(clean("A\u{3164}n\u{2800}a\u{E0067}"), "Ana");
    }

    #[test]
    fn real_names_stay() {
        for name in [
            "Uwase Mukamana",
            "Ngăn",
            "\u{0928}\u{094D}\u{200D}",
            "O'Brien <x>",
        ] {
            assert_eq!(clean(name), name);
        }
    }

    #[test]
    fn the_length_is_limited() {
        let long = "a".repeat(200);
        assert_eq!(clean(&long).chars().count(), MAX_SUBJECT_TEXT);
        let words = "ab ".repeat(100);
        let cleaned = clean(&words);
        assert!(cleaned.chars().count() <= MAX_SUBJECT_TEXT, "{cleaned}");
        assert!(!cleaned.ends_with(' '));
    }

    #[test]
    fn every_cleaned_text_is_a_subject_that_the_kit_accepts() {
        let nasty: String = (0_u32..0x3000).filter_map(char::from_u32).collect();
        for chunk in nasty.chars().collect::<Vec<_>>().chunks(64) {
            let text: String = chunk.iter().collect();
            let cleaned = clean(&text);
            if !cleaned.is_empty() {
                let subject = format!("[Inkoranyamuga] Feedback from {cleaned}");
                assert!(
                    mail_delivery::Message::new("t", "t@example.com", subject, "t", None).is_ok()
                );
            }
        }
    }
}
