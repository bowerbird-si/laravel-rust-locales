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

/// Sort strings as PHP's `asort()` does: the same order, and stable for equal values.
pub(crate) fn sort(values: &mut [String]) {
    values.sort_by(|a, b| compare(a, b));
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
