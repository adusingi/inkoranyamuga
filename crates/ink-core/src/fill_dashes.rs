//! The fill dashes of the book (ticket 21): five headwords of the book
//! fill the line with dashes, "Ururimi----nyubakankoranabuhanga----". The
//! pipeline writes them with one space for the dashes between two words and
//! nothing at the end (`pipeline/entry_fields.py`, `without_fill_dashes`).
//!
//! The search needs no rule: its trigrams read a dash as a space. The prefix
//! of `suggest` gets the rule of the pipeline, so that the text of the book,
//! copied with its dashes, still suggests its entry. No term of the data has
//! fill dashes, so a prefix without them gives the same suggestions as
//! before.

use std::borrow::Cow;

use crate::words::is_word_char;

/// `text` with one space for each run of fill dashes between two words (two
/// or more `-`, or one `—`), and without two or more `-` after the last word.
pub(crate) fn without_fill_dashes(text: &str) -> Cow<'_, str> {
    if !text.contains("--") && !text.contains('—') {
        return Cow::Borrowed(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while let Some(&c) = chars.get(i) {
        let run = if c == '-' {
            chars.iter().skip(i).take_while(|&&d| d == '-').count()
        } else {
            1
        };
        let fill = c == '—' || (c == '-' && run >= 2);
        let after_word = i > 0 && chars.get(i - 1).is_some_and(|&b| is_word_char(b));
        let rest = chars.get(i + run..).unwrap_or_default();
        if fill && after_word {
            if rest.first().is_some_and(|&n| is_word_char(n)) {
                out.push(' ');
                i += run;
                continue;
            }
            if c == '-' && rest.iter().all(|n| n.is_whitespace()) {
                out.extend(rest);
                break;
            }
        }
        out.extend(chars.get(i..i + run).unwrap_or_default());
        i += run;
    }
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::without_fill_dashes;

    #[test]
    fn the_five_headwords_of_the_book() {
        for (book, headword) in [
            ("Ibiro—koranabuhanga--", "Ibiro koranabuhanga"),
            ("Musomambikamakuru---ruziga", "Musomambikamakuru ruziga"),
            (
                "Ihuzamiraba---mbonezamunyaruko------",
                "Ihuzamiraba mbonezamunyaruko",
            ),
            ("Ihuzamiyoboro---y’itumanaho", "Ihuzamiyoboro y’itumanaho"),
            (
                "Ururimi----nyubakankoranabuhanga----",
                "Ururimi nyubakankoranabuhanga",
            ),
        ] {
            assert_eq!(without_fill_dashes(book), headword);
        }
    }

    #[test]
    fn other_dashes_stay() {
        for text in [
            "E-imeli",
            "Wi-Fi",
            "Igiti — urubaho",
            "Igiti -- urubaho",
            "--Igiti",
            "Igiti—",
            "Igiti-",
            "",
        ] {
            assert_eq!(without_fill_dashes(text), text);
        }
    }

    #[test]
    fn white_space_after_the_end_dashes_stays() {
        assert_eq!(without_fill_dashes("Ururimi---- "), "Ururimi ");
    }
}
