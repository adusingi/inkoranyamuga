//! The mark of the typed text in a result: a text cut into parts, each
//! marked or not. The template writes a marked part in `<mark>`; askama
//! escapes every part, so the mark never adds markup of the data.
//!
//! The comparison folds the case and the quotes as the search key does
//! (`’`, `'`, `‘`, … are one quote) and takes every run of white space in
//! the typed text as one space. A character whose lower case has another
//! length (`İ` gives `i` and a combining dot) is never cut: a mark starts
//! and ends at the edge of a character of the text.

/// The quote forms that the search key writes as one (`ink-core`,
/// `translate::QUOTES`).
const QUOTES: [char; 7] = ['\'', '‘', '’', '‚', '‛', '`', '´'];

/// One part of a text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part<'a> {
    /// The text of the part, as in the data.
    pub text: &'a str,
    /// Whether the part is the typed text.
    pub mark: bool,
}

/// The folded form of one character: lower case, one quote, one space.
fn fold(c: char) -> impl Iterator<Item = char> {
    let one = if QUOTES.contains(&c) {
        Some('’')
    } else if c.is_whitespace() {
        Some(' ')
    } else {
        None
    };
    one.into_iter()
        .chain(c.to_lowercase().filter(move |_| one.is_none()))
}

/// The folded typed text: no white space around it, each run as one space.
fn needle(typed: &str) -> Vec<char> {
    let words = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    words.chars().flat_map(fold).collect()
}

/// `text` in parts, with every place of `typed` marked (the first match
/// first, matches never overlap). An empty `typed` gives one part.
pub fn mark<'a>(text: &'a str, typed: &str) -> Vec<Part<'a>> {
    let find = needle(typed);
    if find.is_empty() {
        return vec![Part { text, mark: false }];
    }
    // Each folded character, with the byte range of its character.
    let flat: Vec<(char, usize, usize)> = text
        .char_indices()
        .flat_map(|(at, c)| fold(c).map(move |f| (f, at, at + c.len_utf8())))
        .collect();
    let starts = |i: usize| i == 0 || flat[i - 1].1 != flat[i].1;
    let mut found = Vec::new();
    let mut i = 0;
    while i + find.len() <= flat.len() {
        let end = i + find.len();
        let whole = starts(i) && (end == flat.len() || starts(end));
        if whole && flat[i..end].iter().map(|f| f.0).eq(find.iter().copied()) {
            found.push((flat[i].1, flat[end - 1].2));
            i = end;
        } else {
            i += 1;
        }
    }
    let mut parts = Vec::with_capacity(found.len() * 2 + 1);
    let mut at = 0;
    for (from, to) in found {
        if from > at {
            parts.push(Part {
                text: &text[at..from],
                mark: false,
            });
        }
        parts.push(Part {
            text: &text[from..to],
            mark: true,
        });
        at = to;
    }
    if at < text.len() || parts.is_empty() {
        parts.push(Part {
            text: &text[at..],
            mark: false,
        });
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts as text, with `[…]` around a marked part.
    fn shown(text: &str, typed: &str) -> String {
        let parts = mark(text, typed);
        assert_eq!(parts.iter().map(|p| p.text).collect::<String>(), text);
        parts
            .iter()
            .map(|p| match p.mark {
                true => format!("[{}]", p.text),
                false => p.text.to_owned(),
            })
            .collect()
    }

    #[test]
    fn every_place_is_marked_and_case_does_not_count() {
        assert_eq!(
            shown("Password protection, password", "PASSword"),
            "[Password] protection, [password]"
        );
        assert_eq!(shown("Mot de passe", "  mot   de "), "[Mot de] passe");
        assert_eq!(shown("aaaa", "aa"), "[aa][aa]");
    }

    #[test]
    fn no_typed_text_or_no_match_gives_one_part() {
        assert_eq!(
            mark("Mudasobwa", ""),
            [Part {
                text: "Mudasobwa",
                mark: false
            }]
        );
        assert_eq!(shown("Mudasobwa", "   "), "Mudasobwa");
        assert_eq!(shown("Mudasobwa", "router"), "Mudasobwa");
        assert_eq!(shown("", "a"), "");
    }

    #[test]
    fn quotes_are_one_quote() {
        assert_eq!(shown("Fond d’écran", "d'écran"), "Fond [d’écran]");
        assert_eq!(shown("ry'amajwi", "RY’AMAJWI"), "[ry'amajwi]");
    }

    #[test]
    fn a_character_with_a_longer_lower_case_is_never_cut() {
        // `İ` (U+0130) is `i` and U+0307 in lower case.
        assert_eq!(shown("İnternet", "i"), "İnternet");
        assert_eq!(shown("İnternet", "İn"), "[İn]ternet");
        assert_eq!(shown("ẞig", "ß"), "[ẞ]ig");
        assert_eq!(shown("Kİ ki", "ki"), "Kİ [ki]");
    }

    #[test]
    fn markup_stays_text() {
        let parts = mark("<b>x</b>", "<b>");
        assert_eq!(
            parts[0],
            Part {
                text: "<b>",
                mark: true
            }
        );
    }
}
