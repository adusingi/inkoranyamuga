//! The two character rules that pg_trgm takes from the C library of the
//! database server: which characters belong to words, and their lower case.
//!
//! Rust's own Unicode tables differ from musl's in more than 24,000 code
//! points (digits like `²`, combining marks, newer Unicode versions), so the
//! rules come from tables that `scripts/golden/ctype.ts` read from the
//! production image.

use crate::pg_ctype_tables::{LOWER_RUNS, WORD_RANGES};

/// True when pg_trgm keeps `c` in a word (`t_isalnum` in PostgreSQL).
pub(crate) fn is_word_char(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    let cp = u32::from(c);
    let at = WORD_RANGES.partition_point(|&(first, _)| first <= cp);
    at > 0 && WORD_RANGES[at - 1].1 >= cp
}

/// The lower case of `c` as musl `towlower` gives it (pg_trgm and `ILIKE`).
pub(crate) fn to_lower(c: char) -> char {
    if c.is_ascii() {
        return c.to_ascii_lowercase();
    }
    let cp = u32::from(c);
    let at = LOWER_RUNS.partition_point(|&(first, ..)| first <= cp);
    if at == 0 {
        return c;
    }
    let (first, last, step, delta) = LOWER_RUNS[at - 1];
    if cp > last || (cp - first) % step != 0 {
        return c;
    }
    cp.checked_add_signed(delta)
        .and_then(char::from_u32)
        .unwrap_or(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_rules_match_the_tables() {
        for b in 0u8..128 {
            let c = char::from(b);
            let cp = u32::from(b);
            let in_table = WORD_RANGES.iter().any(|&(a, z)| a <= cp && cp <= z);
            assert_eq!(is_word_char(c), in_table, "{c:?}");
        }
        assert_eq!(to_lower('A'), 'a');
        assert_eq!(to_lower('z'), 'z');
    }

    #[test]
    fn letters_of_the_dictionary() {
        for c in "àâçèéêîôœÀÉ".chars() {
            assert!(is_word_char(c), "{c:?}");
        }
        for c in "’–—'`´-. ²".chars() {
            assert!(!is_word_char(c), "{c:?}");
        }
        assert_eq!(to_lower('É'), 'é');
        assert_eq!(to_lower('À'), 'à');
        assert_eq!(to_lower('Œ'), 'œ');
        assert_eq!(to_lower('é'), 'é');
    }

    #[test]
    fn differences_from_rust_unicode() {
        // musl maps U+0130 to a plain `i`; Rust gives two characters.
        assert_eq!(to_lower('\u{130}'), 'i');
        // musl lowers the Kelvin sign; it then joins an ASCII word.
        assert_eq!(to_lower('\u{212A}'), 'k');
        // musl keeps the case of circled letters; Rust lowers them.
        assert_eq!(to_lower('\u{24B6}'), '\u{24B6}');
        // Superscript two is numeric for Rust, but not a word character.
        assert!('²'.is_alphanumeric() && !is_word_char('²'));
    }

    #[test]
    fn tables_are_sorted_and_runs_are_valid() {
        assert!(WORD_RANGES.windows(2).all(|w| w[0].1 < w[1].0));
        assert!(WORD_RANGES.iter().all(|&(a, z)| a <= z));
        assert!(LOWER_RUNS.windows(2).all(|w| w[0].1 < w[1].0));
        assert!(LOWER_RUNS.iter().all(|&(a, z, s, _)| a <= z && s > 0));
    }
}
