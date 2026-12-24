//! The trigram area of stored form 3: the inverted index of every
//! searched field (`Postings` in `index.rs`).
//!
//! First the number of different trigrams (a varint, see `codec.rs`);
//! then for each trigram, in increasing order:
//!
//! - the trigram: the first as it is, each next one as its gap to the one
//!   before minus 1 (a varint);
//! - its number of fields `n`, at least 1, and its first field (varints);
//! - a width `w` from 1 to 6 (one digit), then the `n - 1` other fields,
//!   each as its gap to the field before minus 1, in exactly `w` digits of
//!   6 bits, high bits first. `w` is the smallest width of every gap.
//!
//! So the trigrams and the fields of a trigram can only grow. Fixed widths
//! need no test for each digit: a new isolate runs this decoder in the
//! baseline code of V8, where each round of a loop and each branch cost
//! more than the bytes. Varints for the fields were 30 % shorter but took
//! 0.85 ms to read instead of 0.50 ms (cold, Node.js).

use super::read::invalid;
use crate::codec::{Varints, digit, push_fixed, push_varint};
use crate::dictionary::LoadError;
use crate::index::{Postings, pos};
use crate::trigram::Trigram;

/// The largest trigram: three bytes.
const MAX_TRIGRAM: u64 = 0xFF_FFFF;

/// The widest gap: 6 digits hold every `u32`.
const MAX_WIDTH: usize = 6;

/// The inverted index of `sets` (field `f` is the set at position `f`).
pub(super) fn invert<'a>(sets: impl Iterator<Item = &'a [Trigram]>) -> Postings {
    let mut pairs: Vec<(Trigram, u32)> = Vec::new();
    let mut lengths = Vec::new();
    for (f, set) in sets.enumerate() {
        pairs.extend(set.iter().map(|&t| (t, pos(f))));
        lengths.push(pos(set.len()));
    }
    pairs.sort_unstable();
    pairs.dedup();
    let mut p = Postings {
        lengths,
        ..Postings::default()
    };
    for (t, f) in pairs {
        if p.keys.last() != Some(&t) {
            p.keys.push(t);
            p.starts.push(pos(p.fields.len()));
        }
        p.fields.push(f);
    }
    p.starts.push(pos(p.fields.len()));
    p
}

/// Writes `p` as the trigram area.
pub(super) fn push_postings(out: &mut String, p: &Postings) {
    push_varint(out, p.keys.len() as u64);
    let mut last_key = None;
    for (k, &t) in p.keys.iter().enumerate() {
        push_varint(
            out,
            last_key.map_or(u64::from(t), |last| u64::from(t - last - 1)),
        );
        last_key = Some(t);
        let start = p.starts.get(k).map_or(0, |&s| s as usize);
        let end = p.starts.get(k + 1).map_or(start, |&e| e as usize);
        let fields = p.fields.get(start..end).unwrap_or_default();
        let gaps: Vec<u64> = fields
            .windows(2)
            .map(|w| u64::from(w[1] - w[0] - 1))
            .collect();
        let bits = gaps.iter().map(|g| u64::BITS - g.leading_zeros()).max();
        let width = bits.unwrap_or(0).div_ceil(6).max(1);
        push_varint(out, fields.len() as u64);
        push_varint(out, fields.first().map_or(0, |&f| u64::from(f)));
        push_fixed(out, u64::from(width), 1);
        for g in gaps {
            push_fixed(out, g, width);
        }
    }
}

/// Reads the trigram area of an index with `fields` fields.
///
/// This runs in every new isolate, mostly as the baseline code of V8, so
/// the loop over the fields does little: no test for each digit (a wrong
/// digit is found after the trigram), and only the last field of a
/// trigram is compared with `fields` (they grow). The lengths are counted
/// after the loop.
pub(super) fn read_postings(area: &str, fields: u32) -> Result<Postings, LoadError> {
    let cut = || invalid("the postings are cut or not digits");
    let bytes = area.as_bytes();
    let mut numbers = Varints::new(area);
    let count = numbers.next().map_err(|_| cut())?;
    // Each trigram and each field has at least one digit, so a wrong count
    // cannot make a large table.
    let room = area.len().min(usize::try_from(count).unwrap_or(usize::MAX));
    let mut keys = Vec::with_capacity(room);
    let mut starts = Vec::with_capacity(room + 1);
    let mut all: Vec<u32> = Vec::with_capacity(area.len() / 2);
    starts.push(0);
    // The smallest trigram that may come next: the trigrams grow.
    let mut next_key = 0u64;
    let limit = u64::from(fields);
    for _ in 0..count {
        let key = next_key.saturating_add(numbers.next().map_err(|_| cut())?);
        if key > MAX_TRIGRAM {
            return Err(invalid("a trigram does not fit"));
        }
        keys.push(pos(key as usize));
        next_key = key + 1;
        let n = numbers.next().map_err(|_| cut())?;
        let first = numbers.next().map_err(|_| cut())?;
        let width = numbers.next_digit().ok_or_else(cut)? as usize;
        if n == 0 || !(1..=MAX_WIDTH).contains(&width) {
            return Err(invalid("a trigram has no field or a wrong width"));
        }
        let at = numbers.position();
        let len = usize::try_from(n - 1)
            .ok()
            .and_then(|n| n.checked_mul(width));
        let gaps = len
            .and_then(|len| bytes.get(at..at.checked_add(len)?))
            .ok_or_else(cut)?;
        numbers.skip(gaps.len());
        let (last, bad) = push_fields(&mut all, first, gaps, width);
        if bad >= 64 {
            return Err(cut());
        }
        if last >= limit {
            return Err(invalid("a posting names an unknown field"));
        }
        starts.push(pos(all.len()));
    }
    if !numbers.is_done() {
        return Err(invalid("the postings do not end after the last trigram"));
    }
    let mut lengths = vec![0u32; fields as usize];
    for &f in &all {
        if let Some(len) = lengths.get_mut(f as usize) {
            *len += 1;
        }
    }
    Ok(Postings {
        keys,
        starts,
        fields: all,
        lengths,
    })
}

/// Pushes `first` and the fields of `gaps` (digits, `width` each) to
/// `out`. Gives the last field (a field above `u32::MAX` is not pushed
/// right, so the caller refuses it) and the OR of all digit values (64
/// or more when a byte is not a digit).
fn push_fields(out: &mut Vec<u32>, first: u64, gaps: &[u8], width: usize) -> (u64, u8) {
    let (mut f, mut bad) = (first, 0u8);
    let mut add = |gap: u64| {
        f = f.saturating_add(gap + 1);
        f as u32
    };
    out.push(first as u32);
    match width {
        1 => out.extend(gaps.iter().map(|&a| {
            let a = digit(a);
            bad |= a;
            add(u64::from(a))
        })),
        2 => out.extend(gaps.as_chunks::<2>().0.iter().map(|&[a, b]| {
            let (a, b) = (digit(a), digit(b));
            bad |= a | b;
            add(u64::from(a) << 6 | u64::from(b))
        })),
        _ => out.extend(gaps.chunks_exact(width).map(|group| {
            let gap = group.iter().fold(0u64, |n, &d| {
                let d = digit(d);
                bad |= d;
                n << 6 | u64::from(d)
            });
            add(gap)
        })),
    }
    (f, bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(p: &Postings) -> String {
        let mut out = String::new();
        push_postings(&mut out, p);
        out
    }

    #[test]
    fn every_width_reads_back() {
        // Gaps 0, 63 (width 1), 64, 4,095 (width 2), 4,096 (width 3).
        let a: Vec<Trigram> = vec![5, 9];
        let b: Vec<Trigram> = vec![9];
        let mut sets: Vec<&[Trigram]> = vec![&[]; 8_400];
        for f in [0, 1, 65, 130, 4_226, 8_323] {
            sets[f] = &a;
        }
        sets[8_399] = &b;
        let p = invert(sets.into_iter());
        let text = area(&p);
        assert_eq!(read_postings(&text, 8_400).ok(), Some(p.clone()));
        assert_eq!(p.len(65), 2);
        assert_eq!(p.shared(&[9]).iter().sum::<u32>(), 7);
        let small = read_postings(&text, 8_399).err().map(|e| e.to_string());
        let want = "invalid stored dictionary: a posting names an unknown field";
        assert_eq!(small.as_deref(), Some(want));
    }

    #[test]
    fn a_wrong_gap_is_an_error() {
        // 1 trigram (5) in 3 fields: first 0, width 1, gaps "B" and "C".
        let good = "BFDABBC";
        assert!(read_postings(good, 10).is_ok());
        let cut = "invalid stored dictionary: the postings are cut or not digits";
        for wrong in ["BFDABB", "BFDAB=C", "BFDABéC", "BFDACBC"] {
            let error = read_postings(wrong, 10).err().map(|e| e.to_string());
            assert_eq!(error.as_deref(), Some(cut), "{wrong}");
        }
        // Fields 0, 2, 5: the last is not below 5.
        let error = read_postings(good, 5).err().map(|e| e.to_string());
        let want = "invalid stored dictionary: a posting names an unknown field";
        assert_eq!(error.as_deref(), Some(want));
    }
}
