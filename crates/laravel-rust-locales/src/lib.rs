//! Rust port of laravel-lang/locales: rust port of laravel-lang/locales, laravel-lang/locale-list and laravel-lang/native-locale-names: available, installed and protected locales, locale aliases, and native and localized locale names for Laravel for Rust.
//!
//! Upstream: <https://github.com/Laravel-Lang/locales>
//!
//! ```
//! assert_eq!(laravel_rust_locales::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_locales::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
