//! PHP's comparison of two strings under `SORT_REGULAR`, which its sorts use by default.
//!
//! Two numeric strings compare as numbers, and any other two strings byte by byte. Locale codes
//! and names are never numeric, but an alias is whatever the application configured.

use std::cmp::Ordering;

/// Compare two strings as PHP's `sort()`, `asort()` and `ksort()` do by default.
pub(crate) fn compare(left: &str, right: &str) -> Ordering {
    match (number(left), number(right)) {
        (Some(a), Some(b)) => a.cmp(b),
        _ => left.as_bytes().cmp(right.as_bytes()),
    }
}

/// Sort with PHP's comparison, stable for equal values, as `asort()` is.
///
/// An insertion sort, not `sort_by`: PHP's comparison isn't a total order for every configuration
/// of aliases (a numeric string and a text string compare as text, so `"2" < "10" < "1a" < "2"`),
/// and Rust's sorts panic when they notice an inconsistent comparator. This one only asks it.
/// The lists are short: the locales, plus the names of the entries of the language directory.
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

/// Keep the first of equal values, as PHP's `array_unique()` and `Collection::unique()` do before
/// a list is sorted: `"01"` and `"1"` are one value there. A value is dropped when it equals any
/// value kept before it, not only its neighbour.
pub(crate) fn unique(values: &mut Vec<String>) {
    let mut kept: Vec<String> = Vec::with_capacity(values.len());
    for value in values.drain(..) {
        if !kept.iter().any(|other| compare(other, &value) == Ordering::Equal) {
            kept.push(value);
        }
    }
    *values = kept;
}

/// A number as PHP reads it in a string.
#[derive(Clone, Copy, PartialEq)]
enum Value {
    /// An integer that fits in PHP's integer: compared exactly.
    Int(i64),
    /// Any other number, with room for infinity.
    Float(f64),
}

impl Value {
    fn cmp(self, other: Self) -> Ordering {
        match (self, other) {
            (Self::Int(a), Self::Int(b)) => a.cmp(&b),
            (a, b) => a.as_float().total_cmp(&b.as_float()),
        }
    }

    fn as_float(self) -> f64 {
        match self {
            Self::Int(a) => a as f64,
            Self::Float(a) => a,
        }
    }
}

/// The number of a numeric string, as PHP reads one: an integer or a float, with surrounding
/// whitespace allowed. `-0` and `0.0` are one number.
fn number(value: &str) -> Option<Value> {
    let trimmed = value.trim_matches(|c: char| c.is_ascii_whitespace());
    if trimmed.is_empty()
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'))
    {
        return None;
    }
    if !trimmed.contains(['.', 'e', 'E'])
        && let Ok(int) = trimmed.parse::<i64>()
    {
        return Some(Value::Int(int));
    }
    let float: f64 = trimmed.parse().ok()?;
    Some(Value::Float(if float == 0.0 { 0.0 } else { float }))
}
