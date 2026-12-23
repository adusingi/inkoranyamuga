//! A text in the key form of `translate`, with the place of each key
//! character in the text, and the word rules of `find_terms`,
//! `check_translation` and `suggest`.
//!
//! The key form is that of [`term_key`](crate::translate::term_key) (lower
//! case, each run of white space as one space, each quote as `’`), and
//! three more rules for text that people write:
//!
//! - A letter and a combining accent after it become one character
//!   (`e` + U+0301 is `é`), as the dictionary writes them.
//! - The hyphens U+2010 and U+2011 are `-`.
//! - The space after a hyphen or an en dash that follows a letter or a
//!   digit is removed: the dictionary has "Pare- feu", and a text has
//!   "pare-feu".
//!
//! A word is a run of letters, digits and combining accents; a hyphen, an
//! en dash or a full stop between two such characters joins them
//! ("e-mail", "2.0"). An apostrophe ends a word: "d’adresses" has the word
//! "adresses".

use crate::translate::{fold, key_chars};

/// A text in key form. Key character `i` comes from the bytes `at[i]` of
/// the text; a lower case of two characters gives two key characters with
/// the same bytes.
#[derive(Debug, Clone)]
pub(crate) struct Words<'t> {
    text: &'t str,
    chars: Vec<char>,
    at: Vec<(usize, usize)>,
}

/// A combining accent (the blocks of combining diacritical marks).
fn is_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}' | '\u{FE20}'..='\u{FE2F}')
}

/// A letter, a digit or a combining accent.
pub(crate) fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || is_mark(c)
}

/// A hyphen or an en dash, after [`fold`] and the hyphen rule.
fn is_hyphen(c: char) -> bool {
    matches!(c, '-' | '–')
}

/// `base` with the combining accent `mark`, for the letters of French and
/// English; `None` for any other pair.
fn compose(base: char, mark: char) -> Option<char> {
    let composed = match (mark, base) {
        ('\u{300}', 'a') => 'à',
        ('\u{300}', 'e') => 'è',
        ('\u{300}', 'i') => 'ì',
        ('\u{300}', 'o') => 'ò',
        ('\u{300}', 'u') => 'ù',
        ('\u{301}', 'a') => 'á',
        ('\u{301}', 'e') => 'é',
        ('\u{301}', 'i') => 'í',
        ('\u{301}', 'o') => 'ó',
        ('\u{301}', 'u') => 'ú',
        ('\u{301}', 'y') => 'ý',
        ('\u{302}', 'a') => 'â',
        ('\u{302}', 'e') => 'ê',
        ('\u{302}', 'i') => 'î',
        ('\u{302}', 'o') => 'ô',
        ('\u{302}', 'u') => 'û',
        ('\u{303}', 'a') => 'ã',
        ('\u{303}', 'n') => 'ñ',
        ('\u{303}', 'o') => 'õ',
        ('\u{308}', 'a') => 'ä',
        ('\u{308}', 'e') => 'ë',
        ('\u{308}', 'i') => 'ï',
        ('\u{308}', 'o') => 'ö',
        ('\u{308}', 'u') => 'ü',
        ('\u{308}', 'y') => 'ÿ',
        ('\u{327}', 'c') => 'ç',
        _ => return None,
    };
    Some(composed)
}

impl<'t> Words<'t> {
    /// The key form of `text`.
    pub(crate) fn new(text: &'t str) -> Self {
        let mut words = Self {
            text,
            chars: Vec::with_capacity(text.len()),
            at: Vec::with_capacity(text.len()),
        };
        // The bytes of a run of white space that waits for the next word.
        let mut space: Option<(usize, usize)> = None;
        for (i, c) in text.char_indices() {
            let end = i + c.len_utf8();
            if c.is_whitespace() {
                if !words.chars.is_empty() {
                    space = Some(space.map_or((i, end), |(start, _)| (start, end)));
                }
                continue;
            }
            if is_mark(c)
                && space.is_none()
                && let (Some(last), Some(bytes)) = (words.chars.last_mut(), words.at.last_mut())
                && let Some(composed) = compose(*last, c)
            {
                *last = composed;
                bytes.1 = end;
                continue;
            }
            if let Some(bytes) = space.take()
                && !words.after_joined_hyphen()
            {
                words.push(' ', bytes);
            }
            for k in fold(c) {
                words.push(if matches!(k, '‐' | '‑') { '-' } else { k }, (i, end));
            }
        }
        words
    }

    fn push(&mut self, c: char, bytes: (usize, usize)) {
        self.chars.push(c);
        self.at.push(bytes);
    }

    /// True when the last key characters are a letter or digit and a hyphen.
    fn after_joined_hyphen(&self) -> bool {
        match self.chars.as_slice() {
            [.., before, hyphen] => is_hyphen(*hyphen) && is_word_char(*before),
            _ => false,
        }
    }

    /// The key characters.
    pub(crate) fn chars(&self) -> &[char] {
        &self.chars
    }

    /// The number of key characters.
    pub(crate) fn len(&self) -> usize {
        self.chars.len()
    }

    /// The key characters without the punctuation that ends some terms of
    /// the dictionary: `,`, `;`, `:`, `.`, and a `)` without a `(`.
    pub(crate) fn trimmed(&self) -> &[char] {
        trim_end(&self.chars)
    }

    /// True when key character `i` is part of a word.
    pub(crate) fn inner(&self, i: usize) -> bool {
        let at = |j: usize| self.chars.get(j).copied();
        match at(i) {
            Some(c) if is_word_char(c) => true,
            Some(c) if is_hyphen(c) || c == '.' => {
                i > 0 && at(i - 1).is_some_and(is_word_char) && at(i + 1).is_some_and(is_word_char)
            }
            _ => false,
        }
    }

    /// True when a word starts at key character `i`.
    pub(crate) fn is_start(&self, i: usize) -> bool {
        self.inner(i) && (i == 0 || !self.inner(i - 1))
    }

    /// True when a match may end before key character `e`: no word goes on
    /// across `e`.
    pub(crate) fn is_end(&self, e: usize) -> bool {
        e > 0 && e <= self.len() && !(self.inner(e - 1) && self.inner(e))
    }

    /// The start of the word that ends before key character `e`.
    pub(crate) fn word_start(&self, e: usize) -> usize {
        let mut s = e;
        while s > 0 && self.inner(s - 1) {
            s -= 1;
        }
        s
    }

    /// The text of key characters `a..b`, as it stands in the text.
    pub(crate) fn span(&self, a: usize, b: usize) -> &'t str {
        let start = self.at.get(a).map_or(0, |x| x.0);
        let end = b
            .checked_sub(1)
            .and_then(|last| self.at.get(last))
            .map_or(start, |x| x.1);
        self.text.get(start..end).unwrap_or_default()
    }

    /// The first place (key characters `a..b`) where `phrase` (a key) stands
    /// as whole words.
    pub(crate) fn find(&self, phrase: &[char]) -> Option<(usize, usize)> {
        let n = phrase.len();
        if n == 0 {
            return None;
        }
        // The cheap test first: the first character, then the word rules.
        (0..self.len().saturating_sub(n - 1))
            .filter(|&s| self.chars.get(s) == phrase.first())
            .find(|&s| {
                self.chars.get(s..s + n) == Some(phrase) && self.is_start(s) && self.is_end(s + n)
            })
            .map(|s| (s, s + n))
    }
}

/// `key` without the punctuation that ends some terms of the dictionary:
/// `,`, `;`, `:`, `.`, and a `)` without a `(`.
pub(crate) fn trim_end(mut key: &[char]) -> &[char] {
    while let [rest @ .., last] = key {
        let unpaired = *last == ')' && !rest.contains(&'(');
        if !(matches!(last, ',' | ';' | ':' | '.' | ' ') || unpaired) {
            break;
        }
        key = rest;
    }
    key
}

/// True when the key of [`Words`] can differ from [`key_chars`] for
/// `term`: it has a combining accent, a hyphen U+2010 or U+2011, a hyphen
/// or an en dash before white space, or one of the end marks of
/// [`Words::trimmed`]. A cheap test without allocation.
fn may_differ(term: &str) -> bool {
    let end = term.trim_end().ends_with([',', ';', ':', '.', ')']);
    // Every rule but the end marks needs `-` or a character above U+02FF.
    if !end && !term.bytes().any(|b| b == b'-' || b >= 0xCC) {
        return false;
    }
    let mut chars = term.chars().peekable();
    while let Some(c) = chars.next() {
        let spaced = is_hyphen(c) && chars.peek().is_some_and(|n| n.is_whitespace());
        if spaced || is_mark(c) || matches!(c, '‐' | '‑') {
            return true;
        }
    }
    end
}

/// The key of a term of the dictionary under the rules of [`Words`],
/// trimmed: `None` when it is the key of `translate`.
pub(crate) fn loose_key(term: &str) -> Option<Vec<char>> {
    if !may_differ(term) {
        return None;
    }
    let words = Words::new(term);
    let key = words.trimmed();
    (!key.iter().copied().eq(key_chars(term))).then(|| key.to_vec())
}

/// The Kinyarwanda synonyms of a `synonym_kin` text: its parts between
/// `;` and `,`, each without the pronunciation in brackets and the full
/// stop at the end. "Pake (paâke)" gives "Pake".
pub(crate) fn synonyms(raw: &str) -> impl Iterator<Item = &str> {
    raw.split([';', ','])
        .map(|part| {
            let word = part.split('(').next().unwrap_or_default();
            word.trim().trim_end_matches('.').trim_end()
        })
        .filter(|word| !word.is_empty())
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
