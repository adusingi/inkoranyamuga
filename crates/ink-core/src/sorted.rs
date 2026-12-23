//! Search in a list sorted by key: the term order of `translate` and the
//! loose list of `find.rs`. The keys that start with a prefix are one range
//! of such a list.

/// True when `key` starts with `prefix`.
pub(crate) fn starts_with(mut key: impl Iterator<Item = char>, prefix: &[char]) -> bool {
    prefix.iter().all(|&c| key.next() == Some(c))
}

/// The part of `range` of `items` (sorted by `key`) whose keys start with
/// `prefix`.
pub(crate) fn narrow<'i, T, I: Iterator<Item = char>>(
    items: &'i [T],
    (lo, hi): (usize, usize),
    key: impl Fn(&'i T) -> I,
    prefix: &[char],
) -> (usize, usize) {
    let part = items.get(lo..hi).unwrap_or_default();
    let a = partition(part, |t| key(t).lt(prefix.iter().copied()));
    let rest = part.get(a..).unwrap_or_default();
    let b = a + partition(rest, |t| starts_with(key(t), prefix));
    (lo + a, lo + b)
}

/// `partition_point` for a predicate on items that live as long as the
/// slice (the loose keys are in the items).
fn partition<'i, T>(part: &'i [T], pred: impl Fn(&'i T) -> bool) -> usize {
    let (mut lo, mut hi) = (0, part.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match part.get(mid) {
            Some(t) if pred(t) => lo = mid + 1,
            _ => hi = mid,
        }
    }
    lo
}

/// The items at the start of `range` whose key is `key`.
pub(crate) fn equal<'i, T, I: Iterator<Item = char>>(
    items: &'i [T],
    (lo, hi): (usize, usize),
    key_of: impl Fn(&'i T) -> I + 'i,
    key: &'i [char],
) -> impl Iterator<Item = &'i T> + 'i {
    let part = items.get(lo..hi).unwrap_or_default();
    part.iter()
        .take_while(move |t| key_of(t).eq(key.iter().copied()))
}

/// The key of an item of the loose list.
pub(crate) fn loose_chars(item: &(Vec<char>, u32)) -> impl Iterator<Item = char> + '_ {
    item.0.iter().copied()
}
