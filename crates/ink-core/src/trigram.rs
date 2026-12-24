//! Trigrams and `similarity()` exactly as pg_trgm computes them on
//! PostgreSQL 16 (`contrib/pg_trgm/trgm_op.c`, `generate_trgm` and
//! `cnt_sml`).
//!
//! The rules:
//! - A word is a run of word characters (`t_isalnum`, see [`crate::pg_ctype`]);
//!   every other character separates words.
//! - Each word is lower-cased and padded to `"  word "` (two spaces before,
//!   one after), and every three consecutive characters form a trigram.
//! - A trigram of three one-byte characters is stored as its three bytes.
//!   Any other trigram is stored as three bytes of its legacy CRC-32: the low
//!   three bytes in memory order on a little-endian server (`CPTRGM(&crc)`).
//! - The set is sorted and unique; `similarity = shared / (len1 + len2 - shared)`
//!   in 32-bit float arithmetic, and 0 when one side has no trigrams.

use crate::pg_ctype::{is_word_char, to_lower};

/// A trigram packed as `byte0 << 16 | byte1 << 8 | byte2`, the value that
/// `show_trgm` prints for a hashed trigram.
pub(crate) type Trigram = u32;

/// `pg_crc32_table` of PostgreSQL (`src/backend/utils/hash/pg_crc.c`).
const CRC_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[i] = c;
        i += 1;
    }
    table
};

/// The legacy CRC-32 of PostgreSQL (`INIT/COMP/FIN_LEGACY_CRC32`): the
/// table above with the shift direction of the "reflected" macro.
fn legacy_crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        let index = ((crc >> 24) ^ u32::from(b)) & 0xFF;
        crc = CRC_TABLE[index as usize] ^ (crc << 8);
    }
    crc ^ 0xFFFF_FFFF
}

fn pack(b0: u8, b1: u8, b2: u8) -> Trigram {
    u32::from(b0) << 16 | u32::from(b1) << 8 | u32::from(b2)
}

/// `compact_trigram`: three bytes as they are, or three bytes of the CRC.
fn compact(chars: [char; 3]) -> Trigram {
    if chars.iter().all(char::is_ascii) {
        // Each char is ASCII, so the casts keep the value.
        return pack(chars[0] as u8, chars[1] as u8, chars[2] as u8);
    }
    let mut buf = [0u8; 12];
    let mut len = 0;
    for c in chars {
        len += c.encode_utf8(&mut buf[len..]).len();
    }
    let [b0, b1, b2, _] = legacy_crc32(&buf[..len]).to_le_bytes();
    pack(b0, b1, b2)
}

/// Writes the sorted, unique trigrams of `text` into `out` (cleared first).
pub(crate) fn extract(text: &str, out: &mut Vec<Trigram>) {
    out.clear();
    let mut window = [' '; 3];
    let mut in_word = false;
    for c in text.chars() {
        if is_word_char(c) {
            if !in_word {
                window = [' ', ' ', ' '];
                in_word = true;
            }
            window = [window[1], window[2], to_lower(c)];
            out.push(compact(window));
        } else if in_word {
            out.push(compact([window[1], window[2], ' ']));
            in_word = false;
        }
    }
    if in_word {
        out.push(compact([window[1], window[2], ' ']));
    }
    out.sort_unstable();
    out.dedup();
}

/// The sorted, unique trigrams of `text`.
pub(crate) fn trigrams(text: &str) -> Vec<Trigram> {
    let mut out = Vec::new();
    extract(text, &mut out);
    out
}

/// `cnt_sml` of two sorted, unique trigram sets.
pub(crate) fn similarity_of(a: &[Trigram], b: &[Trigram]) -> f32 {
    ratio(a.len(), b.len(), shared_of(a, b))
}

/// `cnt_sml` of two sets of `a` and `b` trigrams that have `shared`
/// trigrams in common.
pub(crate) fn ratio(a: usize, b: usize, shared: usize) -> f32 {
    if a == 0 || b == 0 {
        return 0.0;
    }
    // The counts are at most a few thousand, so f32 holds them exactly.
    shared as f32 / (a + b - shared) as f32
}

/// The number of trigrams that two sorted, unique sets have in common.
pub(crate) fn shared_of(a: &[Trigram], b: &[Trigram]) -> usize {
    let (mut i, mut j, mut shared) = (0, 0, 0usize);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                i += 1;
                j += 1;
                shared += 1;
            }
        }
    }
    shared
}

/// `similarity(a, b)` of pg_trgm: a value from 0 to 1.
///
/// ```
/// assert_eq!(ink_core::similarity("word", "two words"), 0.36363637);
/// assert_eq!(ink_core::similarity("", "abc"), 0.0);
/// ```
pub fn similarity(a: &str, b: &str) -> f32 {
    similarity_of(&trigrams(a), &trigrams(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(t: &str) -> Trigram {
        let b = t.as_bytes();
        pack(b[0], b[1], b[2])
    }

    #[test]
    fn crc_table_is_the_postgres_table() {
        assert_eq!(&CRC_TABLE[..4], &[0, 0x7707_3096, 0xEE0E_612C, 0x9909_51BA]);
        assert_eq!(CRC_TABLE[255], 0x2D02_EF8D);
    }

    #[test]
    fn ascii_words_are_padded_and_lowered() {
        let expected: Vec<Trigram> = {
            let mut v: Vec<_> = ["  c", " ca", "cat", "at ", "  d", " do", "dog", "og "]
                .iter()
                .map(|t| text(t))
                .collect();
            v.sort_unstable();
            v
        };
        assert_eq!(trigrams("Cat, DOG!"), expected);
        assert_eq!(trigrams("cat dog cat"), expected);
    }

    #[test]
    fn multibyte_trigrams_match_show_trgm() {
        // SELECT show_trgm('Été œuvre l’ordinateur') on postgres:16-alpine.
        let hashed = [
            0x05b94e, 0x2f50af, 0x4c28c7, 0x84da4c, 0x882d2b, 0x89686e, 0xe69b54,
        ];
        let plain = [
            "  l", "  o", " l ", " or", "ate", "din", "eur", "ina", "nat", "ord", "rdi", "re ",
            "teu", "ur ", "uvr", "vre",
        ];
        let mut expected: Vec<Trigram> = plain.iter().map(|t| text(t)).collect();
        expected.extend(hashed);
        expected.sort_unstable();
        assert_eq!(trigrams("Été œuvre l’ordinateur"), expected);
    }

    #[test]
    fn no_word_gives_no_trigram() {
        assert!(trigrams("").is_empty());
        assert!(trigrams("’ -- !? ²").is_empty());
        assert_eq!(similarity("’", "’"), 0.0);
    }

    #[test]
    fn similarity_is_float4() {
        // SELECT similarity('ab', 'abc') gives 0.4.
        assert_eq!(similarity("ab", "abc"), 0.4);
        assert_eq!(similarity("Computer", "computer"), 1.0);
        // One shared trigram out of 20: exactly the float4 nearest to 0.05.
        assert_eq!(1f32 / 20f32, 0.05f32);
    }
}
