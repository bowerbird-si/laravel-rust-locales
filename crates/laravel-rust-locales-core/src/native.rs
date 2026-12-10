//! The names of every locale as each locale writes them.
//!
//! A port of `laravel-lang/native-locale-names` 2.10.0.

use crate::data;

/// How to sort a list of names. PHP: `LaravelLang\NativeLocaleNames\Enums\SortBy`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SortBy {
    /// The order of the file, which is alphabetical by code. PHP: `SortBy::None`.
    #[default]
    None,
    /// By code, with PHP's `ksort()`. PHP: `SortBy::Key`.
    Key,
    /// By name, with PHP's stable `asort()`. PHP: `SortBy::Value`.
    Value,
}

/// The name of one locale in one display locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Name {
    /// The canonical code of the locale that is named.
    pub code: &'static str,
    /// Its name in the display locale.
    pub name: &'static str,
}

impl Name {
    /// The canonical code of the locale that is named.
    #[must_use]
    pub fn code(self) -> &'static str {
        self.code
    }

    /// Its name in the display locale.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.name
    }
}

/// The display locale whose names are the native names. PHP: `LocaleNames::$default`.
pub const DEFAULT: &str = data::DEFAULT;

/// The name of every locale, as the display locale writes them.
///
/// PHP: `LocaleNames::get($locale, $sortBy)`. `None`, an empty or `"0"` locale, and a locale
/// without names all give [`DEFAULT`], as PHP falls back to its default file.
///
/// ```
/// use laravel_rust_locales_core::{SortBy, native};
///
/// let english = native::get(Some("en"), SortBy::None);
/// assert_eq!(english.iter().count(), 129);
/// assert_eq!(native::get(None, SortBy::None)[0].name, "Afrikaans");
/// assert_eq!(native::get(Some("qwerty"), SortBy::None), native::get(None, SortBy::None));
/// ```
#[must_use]
pub fn get(locale: Option<&str>, sort: SortBy) -> &'static [Name] {
    get_or(DEFAULT, locale, sort)
}

/// The name of every locale, with another default than [`DEFAULT`].
///
/// PHP: `LocaleNames::get()` after `LocaleNames::$default` was changed: the locale's names, or
/// those of `default` when the locale is empty, `"0"` or has no names. A default without names
/// gives an empty list; PHP throws a `TypeError` there, as it passes `false` where it expects a
/// path.
///
/// ```
/// use laravel_rust_locales_core::{SortBy, native};
///
/// let french = native::get_or("fr", None, SortBy::None);
/// assert_eq!(french[0].name, "Afrikaans");
/// assert_eq!(french[1].name, "Akan");
/// assert_eq!(native::get_or("fr", Some("fr"), SortBy::None), french);
/// assert!(native::get_or("en", Some("qwerty"), SortBy::None) != french);
/// assert!(native::get_or("nowhere", None, SortBy::None).is_empty());
/// ```
#[must_use]
pub fn get_or(default: &str, locale: Option<&str>, sort: SortBy) -> &'static [Name] {
    match locale
        .filter(|locale| !locale.is_empty() && *locale != "0")
        .and_then(data::file)
    {
        Some(file) => file.sorted(sort),
        None => match data::file(default) {
            Some(file) => file.sorted(sort),
            None => &[],
        },
    }
}
