//! The two number codes of the stored text, both in the 64 characters of
//! base64, so the text is plain ASCII outside its string area:
//!
//! - a **varint**: 5 bits in each character, high bits first; the value
//!   32 in a character means "more characters follow". 0 to 31 take one
//!   character, below 1,024 two, below 32,768 three.
//! - a **trigram**: 24 bits in exactly 4 characters, high bits first
//!   (stored form 2 only; form 3 writes trigrams as varints).

use crate::trigram::Trigram;

/// The 64 characters, in the order of their values.
const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// The value of each byte; `NOT_A_DIGIT` for a byte that is not in
/// [`DIGITS`].
const VALUES: [u8; 256] = {
    let mut values = [NOT_A_DIGIT; 256];
    let mut i = 0;
    while i < 64 {
        values[DIGITS[i] as usize] = i as u8;
        i += 1;
    }
    values
};

/// Above every value of a digit (0 to 63).
const NOT_A_DIGIT: u8 = 0xFF;

/// The bit of a varint digit that says "more digits follow".
const MORE: u8 = 32;

/// Writes `n` as a varint.
pub(crate) fn push_varint(out: &mut String, n: u64) {
    let groups = (u64::BITS - n.leading_zeros()).div_ceil(5).max(1);
    for g in (0..groups).rev() {
        // A 5-bit group plus the flag: always below 64.
        let group = (n >> (5 * g) & 31) as u8;
        let more = if g > 0 { MORE } else { 0 };
        out.push(char::from(DIGITS[usize::from(group | more)]));
    }
}

/// Writes the low `6 * width` bits of `n` as `width` digits, high bits
/// first.
pub(crate) fn push_fixed(out: &mut String, n: u64, width: u32) {
    for k in (0..width).rev() {
        out.push(char::from(DIGITS[(n >> (6 * k) & 63) as usize]));
    }
}

/// The value of one digit; above 63 for a byte that is not a digit.
#[inline]
pub(crate) fn digit(byte: u8) -> u8 {
    VALUES[usize::from(byte)]
}

/// Writes `t` (24 bits) as 4 digits.
pub(crate) fn push_trigram(out: &mut String, t: Trigram) {
    for shift in [18, 12, 6, 0] {
        out.push(char::from(DIGITS[(t >> shift & 63) as usize]));
    }
}

/// Reads the varints of one text, in order.
pub(crate) struct Varints<'a> {
    bytes: &'a [u8],
    at: usize,
}

/// Why a varint did not read; the reader turns it into its rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VarintError {
    /// The text ends inside a number, or has no number left.
    End,
    /// A byte that is not a digit.
    Digit,
    /// A number with a leading zero group, or above `u64::MAX`.
    Form,
}

impl<'a> Varints<'a> {
    /// A reader at the start of `text`.
    pub(crate) fn new(text: &'a str) -> Self {
        Self {
            bytes: text.as_bytes(),
            at: 0,
        }
    }

    /// The next number.
    #[inline]
    pub(crate) fn next(&mut self) -> Result<u64, VarintError> {
        // Most numbers have one digit: a digit without the flag.
        if let Some(&byte) = self.bytes.get(self.at) {
            let digit = VALUES[usize::from(byte)];
            if digit < MORE {
                self.at += 1;
                return Ok(u64::from(digit));
            }
        }
        self.next_long()
    }

    /// The next number, digit by digit.
    fn next_long(&mut self) -> Result<u64, VarintError> {
        let mut n = 0u64;
        let mut first = true;
        loop {
            let &byte = self.bytes.get(self.at).ok_or(VarintError::End)?;
            let digit = VALUES[usize::from(byte)];
            if digit == NOT_A_DIGIT {
                return Err(VarintError::Digit);
            }
            // The one writer never starts with a zero group, so a reader
            // that accepts only that form gives each number one text.
            if (first && digit == MORE) || n > u64::MAX >> 5 {
                return Err(VarintError::Form);
            }
            self.at += 1;
            first = false;
            n = n << 5 | u64::from(digit & 31);
            if digit & MORE == 0 {
                return Ok(n);
            }
        }
    }

    /// The next single digit (0 to 63), not a varint.
    pub(crate) fn next_digit(&mut self) -> Option<u8> {
        let value = VALUES[usize::from(*self.bytes.get(self.at)?)];
        (value != NOT_A_DIGIT).then(|| {
            self.at += 1;
            value
        })
    }

    /// The position of the next byte.
    pub(crate) fn position(&self) -> usize {
        self.at
    }

    /// Skips `n` bytes that the caller read.
    pub(crate) fn skip(&mut self, n: usize) {
        self.at = self.at.saturating_add(n).min(self.bytes.len());
    }

    /// True when every number was read.
    pub(crate) fn is_done(&self) -> bool {
        self.at == self.bytes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(n: u64) -> String {
        let mut out = String::new();
        push_varint(&mut out, n);
        out
    }

    #[test]
    fn varints_round_trip_with_the_shortest_form() {
        let values = [
            0,
            1,
            31,
            32,
            1023,
            1024,
            32_767,
            32_768,
            u64::from(u32::MAX),
            u64::MAX,
        ];
        let lengths = [1, 1, 1, 2, 2, 3, 3, 4, 7, 13];
        let mut text = String::new();
        for (n, len) in values.iter().zip(lengths) {
            assert_eq!(varint(*n).len(), len, "{n}");
            text.push_str(&varint(*n));
        }
        let mut read = Varints::new(&text);
        for n in values {
            assert_eq!(read.next(), Ok(n));
        }
        assert!(read.is_done());
        assert_eq!(read.next(), Err(VarintError::End));
    }

    #[test]
    fn a_wrong_varint_is_an_error() {
        // "g" is 32: a zero group that is not the last.
        for (text, error) in [
            ("", VarintError::End),
            ("h", VarintError::End),
            ("=", VarintError::Digit),
            ("h=", VarintError::Digit),
            ("gB", VarintError::Form),
            // 14 groups of 5 bits do not fit in 64 bits.
            ("hhhhhhhhhhhhhB", VarintError::Form),
        ] {
            assert_eq!(Varints::new(text).next(), Err(error), "{text}");
        }
        assert_eq!(Varints::new("hB").next(), Ok(33));
    }

    #[test]
    fn a_trigram_is_four_digits() {
        let mut text = String::new();
        for t in [0, 0x20_2061, 0xFF_FFFF] {
            push_trigram(&mut text, t);
        }
        assert_eq!(text, "AAAAICBh////");
    }

    #[test]
    fn every_byte_has_its_value() {
        for (i, &d) in DIGITS.iter().enumerate() {
            assert_eq!(usize::from(VALUES[usize::from(d)]), i);
        }
        let digits = VALUES.iter().filter(|&&v| v != NOT_A_DIGIT).count();
        assert_eq!(digits, 64);
    }
}
