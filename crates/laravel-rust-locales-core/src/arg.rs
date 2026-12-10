//! A locale as the service takes it.
//!
//! PHP's methods take `Locale|LocaleData|string|null`. Rust has no union types, so
//! [`LocaleArg`] is that union, and a method takes `impl Into<LocaleArg<'_>>`: a `&str`, a
//! [`Locale`], a `&LocaleData`, or [`LocaleArg::Null`] for PHP's `null`.

use crate::{Locale, LocaleData};

/// A locale passed to a lookup: a code or alias, a [`Locale`], the data of one, or PHP's `null`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocaleArg<'a> {
    /// PHP's `null`: no locale, so the method decides what that means.
    Null,
    /// A canonical code or an alias.
    Code(&'a str),
    /// An enum case.
    Locale(Locale),
    /// The data of a locale: its `code` and its `alias` are taken as they are.
    Data(&'a LocaleData),
}

impl<'a> From<&'a str> for LocaleArg<'a> {
    fn from(code: &'a str) -> Self {
        Self::Code(code)
    }
}

impl<'a> From<&'a String> for LocaleArg<'a> {
    fn from(code: &'a String) -> Self {
        Self::Code(code)
    }
}

impl<'a> From<Locale> for LocaleArg<'a> {
    fn from(locale: Locale) -> Self {
        Self::Locale(locale)
    }
}

impl<'a> From<&'a LocaleData> for LocaleArg<'a> {
    fn from(data: &'a LocaleData) -> Self {
        Self::Data(data)
    }
}

impl<'a> From<Option<&'a str>> for LocaleArg<'a> {
    fn from(code: Option<&'a str>) -> Self {
        code.map_or(Self::Null, Self::Code)
    }
}

impl<'a> LocaleArg<'a> {
    /// The code the argument carries, and `None` for `null`. PHP: `Locales::normalize($value)`.
    ///
    /// ```
    /// use laravel_rust_locales_core::{Locale, LocaleArg};
    ///
    /// assert_eq!(LocaleArg::Null.code(), None);
    /// assert_eq!(LocaleArg::from(Locale::French).code(), Some("fr"));
    /// assert_eq!(LocaleArg::from("fr_FR").code(), Some("fr_FR"));
    /// ```
    #[must_use]
    pub fn code(self) -> Option<&'a str> {
        match self {
            Self::Null => None,
            Self::Code(code) => Some(code),
            Self::Locale(locale) => Some(locale.as_str()),
            Self::Data(data) => Some(&data.code),
        }
    }

    /// Whether PHP reads the argument as empty: `null`, `""` or `"0"`.
    pub(crate) fn is_falsy(self) -> bool {
        matches!(self.code(), None | Some("" | "0"))
    }
}
