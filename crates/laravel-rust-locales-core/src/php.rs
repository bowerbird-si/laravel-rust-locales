//! PHP's comparison of two strings under `SORT_REGULAR`, which its sorts use by default.
//!
//! Two numeric strings compare as numbers, and any other two strings byte by byte. Locale codes
//! and names are never numeric, but an alias is whatever the application configured.

use std::cmp::Ordering;

/// Compare two strings as PHP's `sort()`, `asort()` and `ksort()` do by default.
pub(crate) fn compare(left: &str, right: &str) -> Ordering {
    match (number(left), number(right)) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        _ => left.as_bytes().cmp(right.as_bytes()),
    }
}

/// Sort with PHP's comparison, stable for equal values, as `asort()` is.
///
/// An insertion sort, not `sort_by`: PHP's comparison isn't a total order for every configuration
/// of aliases (a numeric string and a text string compare as text, so `"2" < "10" < "1a" < "2"`),
/// and Rust's sorts panic when they notice an inconsistent comparator. This one only asks it.
/// The lists are at most 129 long, so the quadratic worst case is a few thousand comparisons.
pub(crate) fn sort_with<T>(values: &mut [T], compare: impl Fn(&T, &T) -> Ordering) {
    for sorted in 1..values.len() {
        let mut at = sorted;
        while at > 0 && compare(&values[at - 1], &values[at]) == Ordering::Greater {
            values.swap(at - 1, at);
            at -= 1;
        }
    }
}

/// Sort strings as PHP's `asort()` does.
pub(crate) fn sort(values: &mut [String]) {
    sort_with(values, |a, b| compare(a, b));
}

/// Keep one of equal neighbours, as PHP's `array_unique()` does under `SORT_REGULAR`: `"01"` and
/// `"1"` are one value there.
pub(crate) fn dedup(values: &mut Vec<String>) {
    values.dedup_by(|a, b| compare(a, b) == Ordering::Equal);
}

/// The value of a numeric string, as PHP reads one: an integer or a float, with surrounding
/// whitespace allowed.
fn number(value: &str) -> Option<f64> {
    let trimmed = value.trim_matches(|c: char| c.is_ascii_whitespace());
    if trimmed.is_empty()
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'))
    {
        return None;
    }
    let number: f64 = trimmed.parse().ok()?;
    number.is_finite().then_some(number)
}
