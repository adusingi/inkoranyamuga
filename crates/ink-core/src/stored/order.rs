//! The two orders at the end of the numbers: entries by headword, and
//! terms for `translate`.

use super::read::{Reader, bounds_of, invalid};
use crate::dictionary::LoadError;
use crate::index::{HEADWORD, Record, TERMS};

/// The headword order: each entry once, sorted by headword, then id.
pub(super) fn headword_order(
    r: &mut Reader<'_>,
    records: &[Record],
) -> Result<Vec<u32>, LoadError> {
    let mut seen = vec![false; records.len()];
    let mut order = Vec::with_capacity(records.len());
    for _ in 0..records.len() {
        let i = r.small()?;
        match seen.get_mut(i as usize) {
            Some(slot) if !*slot => *slot = true,
            _ => return Err(invalid("the headword order is not each entry once")),
        }
        order.push(i);
    }
    let key = |i: u32| {
        let rec = records.get(i as usize);
        let first = rec.map_or(0, |rec| rec.first);
        let headword = r.text.get(bounds_of(&r.bounds, first + HEADWORD));
        (headword.unwrap_or_default(), rec.map_or(0, |rec| rec.id))
    };
    if !order.windows(2).all(|w| key(w[0]) < key(w[1])) {
        return Err(invalid(
            "the headword order is not the order of the headwords",
        ));
    }
    Ok(order)
}

/// The term order: the string number of each English and French term,
/// each once. Its order is checked at the first `translate`.
pub(super) fn term_order(r: &mut Reader<'_>, records: &[Record]) -> Result<Vec<u32>, LoadError> {
    // For each string: 0 not a term, 1 a term not yet in the order, 2 done.
    let mut state = vec![0u8; r.bounds.len().saturating_sub(1)];
    let mut count = 0;
    for rec in records {
        let first = (rec.first + TERMS) as usize;
        let terms = (rec.english + rec.french) as usize;
        if let Some(slots) = state.get_mut(first..first + terms) {
            slots.fill(1);
        }
        count += terms;
    }
    let mut order = Vec::with_capacity(count);
    for _ in 0..count {
        let k = r.small()?;
        match state.get_mut(k as usize) {
            Some(slot) if *slot == 1 => *slot = 2,
            _ => return Err(invalid("the term order is not each term once")),
        }
        order.push(k);
    }
    Ok(order)
}
