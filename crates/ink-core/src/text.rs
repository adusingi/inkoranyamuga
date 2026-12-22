//! Small text rules of the JavaScript code that the Rust port replaces.

/// True for the characters that JavaScript's `String.prototype.trim`
/// removes: WhiteSpace and LineTerminator of ECMAScript (ECMA-262, 12.2 and
/// 12.3), that is TAB, VT, FF, ZWNBSP, every `Zs` space, LF, CR, LS and PS.
///
/// It differs from [`char::is_whitespace`]: U+FEFF is trimmed and U+0085 is
/// not.
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\u{9}'..='\u{D}'
            | ' '
            | '\u{A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

/// `s.trim()` of JavaScript: removes TAB, VT, FF, U+FEFF, every `Zs`
/// space, LF, CR, U+2028 and U+2029 at both ends (ECMA-262 WhiteSpace and
/// LineTerminator), but not U+0085. `parseInt` skips the same characters.
pub fn js_trim(s: &str) -> &str {
    s.trim_matches(is_js_space)
}

/// The browse letter of `search.ts`: `letter.trim().toUpperCase()` when that
/// is one letter from A to Z, else `None`.
pub(crate) fn browse_letter(letter: &str) -> Option<char> {
    let mut upper = js_trim(letter).chars().flat_map(char::to_uppercase);
    match (upper.next(), upper.next()) {
        (Some(c @ 'A'..='Z'), None) => Some(c),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trim_is_the_javascript_trim() {
        assert_eq!(js_trim(" \t\n\u{A0}\u{FEFF}\u{3000}word\u{2028}\r"), "word");
        assert_eq!(js_trim("\u{85}word"), "\u{85}word");
        assert_eq!(js_trim("\u{200B}word"), "\u{200B}word");
    }

    #[test]
    fn letters() {
        assert_eq!(browse_letter("a"), Some('A'));
        assert_eq!(browse_letter(" Z "), Some('Z'));
        // toUpperCase('ı') is 'I' in JavaScript too.
        assert_eq!(browse_letter("ı"), Some('I'));
        assert_eq!(browse_letter("ab"), None);
        assert_eq!(browse_letter("é"), None);
        assert_eq!(browse_letter("ß"), None);
        assert_eq!(browse_letter("1"), None);
        assert_eq!(browse_letter(""), None);
    }
}
