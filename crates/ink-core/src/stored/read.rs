//! The reader of the stored text (layout in `mod.rs`). It checks every
//! rule once, so that the index never reads a position that is wrong.
//!
//! Cost: one pass over the numbers (about 60 KB) and the trigrams; each
//! string bound costs one range and one character-boundary check, and the
//! headword order one comparison of two headwords for each entry. The
//! string area is not read, except the headwords for that comparison.

use std::ops::Range;

use super::order::{headword_order, term_order};
use super::{END, HEAD};
use crate::codec::{Varints, decode_trigrams};
use crate::dictionary::{Domain, LoadError, LoadProblem};
use crate::index::{Fields, Parts, Record, pos};
use crate::trigram::Trigram;

pub(super) fn invalid(rule: &'static str) -> LoadError {
    LoadError(LoadProblem::Stored(rule))
}

/// The inverse of `write::optional_number`.
pub(super) fn optional_number(code: u64) -> Result<Option<i32>, LoadError> {
    let Some(zigzag) = code.checked_sub(1) else {
        return Ok(None);
    };
    let zigzag = u32::try_from(zigzag).map_err(|_| invalid("a source number does not fit"))?;
    Ok(Some(
        (zigzag >> 1).cast_signed() ^ -((zigzag & 1).cast_signed()),
    ))
}

/// The numbers and the string bounds while they are read.
pub(super) struct Reader<'a> {
    pub(super) numbers: Varints<'a>,
    pub(super) text: &'a str,
    pub(super) bounds: Vec<u32>,
}

impl Reader<'_> {
    fn number(&mut self) -> Result<u64, LoadError> {
        self.numbers
            .next()
            .map_err(|_| invalid("the numbers are cut or not varints"))
    }

    pub(super) fn small(&mut self) -> Result<u32, LoadError> {
        u32::try_from(self.number()?).map_err(|_| invalid("a number does not fit"))
    }

    /// The next string of `len` bytes: it must end inside the text, on a
    /// character boundary.
    fn string(&mut self, len: u64) -> Result<(), LoadError> {
        let start = self.bounds.last().copied().map_or(0, u64::from);
        let end = start
            .checked_add(len)
            .and_then(|end| usize::try_from(end).ok())
            .filter(|&end| end <= self.text.len() && self.text.is_char_boundary(end))
            .ok_or_else(|| invalid("a string does not end inside the text"))?;
        self.bounds.push(pos(end));
        Ok(())
    }

    fn sized(&mut self) -> Result<(), LoadError> {
        let len = self.number()?;
        self.string(len)
    }

    /// An optional string: 0 for none, else length + 1.
    fn optional(&mut self) -> Result<bool, LoadError> {
        let code = self.number()?;
        self.string(code.saturating_sub(1))?;
        Ok(code > 0)
    }

    /// A count, then that many strings.
    fn terms(&mut self) -> Result<u32, LoadError> {
        let count = self.small()?;
        for _ in 0..count {
            self.sized()?;
        }
        Ok(count)
    }
}

/// The trigram ranges, one after the other, each a sorted and unique set.
struct Sets<'a> {
    trigrams: &'a [Trigram],
    next: u32,
}

impl Sets<'_> {
    fn field(&mut self, count: u32) -> Result<Range<u32>, LoadError> {
        let start = self.next;
        let end = start
            .checked_add(count)
            .filter(|&end| end as usize <= self.trigrams.len())
            .ok_or_else(|| invalid("the trigram counts do not fit"))?;
        let set = self
            .trigrams
            .get(start as usize..end as usize)
            .unwrap_or_default();
        if !set.windows(2).all(|w| w[0] < w[1]) {
            return Err(invalid("a trigram set is not sorted and unique"));
        }
        self.next = end;
        Ok(start..end)
    }
}

/// Reads and checks a stored text.
pub(crate) fn read(text: String) -> Result<Parts, LoadError> {
    // Positions are `u32`.
    if u32::try_from(text.len()).is_err() {
        return Err(invalid("the text is longer than 4 GiB"));
    }
    let rest = text
        .strip_prefix(HEAD)
        .ok_or_else(|| invalid("unknown format"))?;
    let (numbers, rest) = rest
        .split_once(END)
        .ok_or_else(|| invalid("the text is cut"))?;
    let (trigram_text, strings) = rest
        .split_once(END)
        .ok_or_else(|| invalid("the text is cut"))?;
    let trigrams = decode_trigrams(trigram_text)
        .ok_or_else(|| invalid("the trigram text is not groups of 4 digits"))?;
    let start = pos(text.len() - strings.len());

    let mut r = Reader {
        numbers: Varints::new(numbers),
        text: &text,
        // A wrong count cannot make a large table: at most one bound for
        // each byte of the numbers.
        bounds: Vec::with_capacity(numbers.len().min(1 << 20)),
    };
    r.bounds.push(start);
    let domain_count = r.small()?;
    let entry_count = r.small()?;
    let mut domains = Vec::with_capacity(numbers.len().min(domain_count as usize));
    for id in 1..=domain_count {
        if r.small()? != id {
            return Err(invalid("domain ids are not 1, 2, 3 …"));
        }
        r.sized()?;
        let name = text.get(bounds_of(&r.bounds, pos(domains.len())));
        domains.push(Domain {
            id,
            name: name.unwrap_or_default().to_owned(),
        });
    }

    let mut sets = Sets {
        trigrams: &trigrams,
        next: 0,
    };
    let mut records = Vec::with_capacity(numbers.len().min(entry_count as usize));
    let mut last_id = 0;
    for _ in 0..entry_count {
        let first = pos(r.bounds.len() - 1);
        let id = r.small()?;
        if id <= last_id {
            return Err(invalid("entry ids do not grow"));
        }
        last_id = id;
        let domain_id = r.small()?;
        if !(1..=domain_count).contains(&domain_id) {
            return Err(invalid("an entry names an unknown domain"));
        }
        let source_page = optional_number(r.number()?)?;
        let source_year = optional_number(r.number()?)?;
        r.sized()?;
        r.sized()?;
        let has_pronunciation = r.optional()?;
        let has_synonym = r.optional()?;
        let english = r.terms()?;
        let french = r.terms()?;
        r.sized()?;
        let (h, e, f) = (r.small()?, r.small()?, r.small()?);
        let fields = Fields {
            headword: sets.field(h)?,
            english: sets.field(e)?,
            french: sets.field(f)?,
        };
        records.push(Record {
            id,
            domain_id,
            source_page,
            source_year,
            first,
            english,
            french,
            has_pronunciation,
            has_synonym,
            fields,
        });
    }
    if sets.next as usize != trigrams.len() {
        return Err(invalid("the trigram counts do not fit"));
    }
    if r.bounds.last().map(|&end| end as usize) != Some(text.len()) {
        return Err(invalid("the strings do not end at the end of the text"));
    }
    let by_headword = headword_order(&mut r, &records)?;
    let term_order = term_order(&mut r, &records)?;
    if !r.numbers.is_done() {
        return Err(invalid("the numbers do not end after the term order"));
    }
    let bounds = r.bounds;
    Ok(Parts {
        text,
        domains,
        bounds,
        records,
        trigrams,
        by_headword,
        term_order,
    })
}

/// The byte range of string `k`.
pub(super) fn bounds_of(bounds: &[u32], k: u32) -> Range<usize> {
    let at = |k: u32| bounds.get(k as usize).map_or(0, |&b| b as usize);
    at(k)..at(k + 1)
}
