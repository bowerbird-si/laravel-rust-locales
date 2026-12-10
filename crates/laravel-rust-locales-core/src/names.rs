//! The name of a locale with its code and alias, in a display locale.
//!
//! A port of `laravel-lang/locale-names` 20.2.0, the dependency whose objects
//! `laravel-lang/locales` returns. Every row is two rows of `laravel-lang/native-locale-names`:
//! `native` is the `_native` file, `localized` is the display locale's file.

use crate::aliases::Aliases;
use crate::arg::LocaleArg;
use crate::data;
use crate::error::LocaleError;
use crate::native::DEFAULT;

/// The direction PHP's `SortDirection` names: the order of a sorted list.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SortDirection {
    /// From A to Z. PHP: `SortDirection::Ascending`.
    #[default]
    Ascending,
    /// From Z to A. PHP: `SortDirection::Descending`.
    Descending,
}

/// A locale with its names. PHP: `LaravelLang\LocaleNames\LocaleData`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleData {
    /// The canonical code.
    pub code: String,
    /// The application's alias for the code, or the code when it has none.
    pub alias: String,
    /// The name of the locale as it writes it itself.
    pub native: String,
    /// The name of the locale in the display locale.
    pub localized: String,
}

impl LocaleData {
    /// The canonical code.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The application's alias for the code, or the code when it has none.
    #[must_use]
    pub fn alias(&self) -> &str {
        &self.alias
    }

    /// The name of the locale as it writes it itself.
    #[must_use]
    pub fn native(&self) -> &str {
        &self.native
    }

    /// The name of the locale in the display locale.
    #[must_use]
    pub fn localized(&self) -> &str {
        &self.localized
    }
}

/// The lookups of a display locale, with an application's aliases.
///
/// PHP: `LaravelLang\LocaleNames\LocaleNames`, a service of the container. It borrows the
/// aliases, so it costs nothing to build one for a call.
#[derive(Debug, Clone, Copy)]
pub struct LocaleNames<'a> {
    aliases: &'a Aliases,
}

impl<'a> LocaleNames<'a> {
    /// The lookups on an application's aliases.
    #[must_use]
    pub fn new(aliases: &'a Aliases) -> Self {
        Self { aliases }
    }

    /// One locale, named in a display locale.
    ///
    /// PHP: `LocaleNames::one($forLocale, $locale)`. The display locale is `None` for the native
    /// names, a canonical code, an alias or a [`crate::Locale`]; an unknown one is
    /// [`LocaleError::UnknownLocale`]. The locale itself may also be [`DEFAULT`] (`_native`).
    /// Where PHP reads a row that isn't there and warns, the port gives the same error.
    ///
    /// ```
    /// # fn main() -> Result<(), laravel_rust_locales_core::LocaleError> {
    /// use laravel_rust_locales_core::{Aliases, LocaleNames};
    ///
    /// let aliases = Aliases::new();
    /// let names = LocaleNames::new(&aliases);
    /// let french = names.one("de", "fr")?;
    /// assert_eq!(french.localized, "Französisch");
    /// # Ok(())
    /// # }
    /// ```
    pub fn one<'b>(
        &self,
        for_locale: impl Into<LocaleArg<'b>>,
        locale: impl Into<LocaleArg<'b>>,
    ) -> Result<LocaleData, LocaleError> {
        let file = self.display(for_locale.into())?;
        let code = self.resolved(locale.into());
        match file.name(&code) {
            Some(localized) => Ok(self.build(&code, localized)),
            None => Err(LocaleError::UnknownLocale { locale: code }),
        }
    }

    /// Every locale, named in a display locale, in the order of the file.
    ///
    /// PHP: `LocaleNames::all($forLocale, $direction)`. The list is keyed by canonical code in
    /// PHP; here the code is a field. A direction sorts by the localized name; equal names keep
    /// the order of the file, as PHP's stable sort does.
    ///
    /// ```
    /// # fn main() -> Result<(), laravel_rust_locales_core::LocaleError> {
    /// use laravel_rust_locales_core::{LocaleNames, SortDirection};
    ///
    /// let aliases = Default::default();
    /// let names = LocaleNames::new(&aliases);
    /// let all = names.all("fr", Some(SortDirection::Ascending))?;
    /// assert_eq!(all.len(), 129);
    /// assert_eq!(all[0].localized, "Afrikaans");
    /// # Ok(())
    /// # }
    /// ```
    pub fn all<'b>(
        &self,
        for_locale: impl Into<LocaleArg<'b>>,
        direction: Option<SortDirection>,
    ) -> Result<Vec<LocaleData>, LocaleError> {
        let file = self.display(for_locale.into())?;
        let mut all: Vec<LocaleData> = file
            .names
            .iter()
            .map(|name| self.build(name.code, name.name))
            .collect();
        if let Some(direction) = direction {
            crate::php::sort_with(&mut all, |a, b| match direction {
                SortDirection::Ascending => crate::php::compare(&a.localized, &b.localized),
                SortDirection::Descending => crate::php::compare(&b.localized, &a.localized),
            });
        }
        Ok(all)
    }

    /// One locale of a display locale that the service already checked: nothing can fail but a
    /// corrupt bundle.
    pub(crate) fn known(&self, display: &str, code: &str) -> LocaleData {
        // PHP's `one()` normalizes both again, so a name that is also an alias resolves here as
        // it does there.
        let code = self.resolved(LocaleArg::Code(code));
        let display = self.resolved(LocaleArg::Code(display));
        let file =
            data::file(&display).unwrap_or_else(|| data::corrupt(format_args!("{display} has no names")));
        let localized = file
            .name(&code)
            .unwrap_or_else(|| data::corrupt(format_args!("{code} is missing from {display}")));
        self.build(&code, localized)
    }

    /// The file of a display locale. PHP: `LocaleNames::read()`: `null` is the native names, and
    /// an unknown display locale is an error before any data is read.
    fn display(&self, for_locale: LocaleArg<'_>) -> Result<&'static data::File, LocaleError> {
        let unknown = || LocaleError::UnknownLocale {
            locale: for_locale.code().unwrap_or("null").to_owned(),
        };
        let code = match for_locale {
            LocaleArg::Null => DEFAULT.to_owned(),
            for_locale => self.resolved(for_locale),
        };
        data::file(&code).ok_or_else(unknown)
    }

    /// PHP's `normalize()`: `_native` stays, an alias becomes its code, and any other string
    /// stays as it is.
    fn resolved(&self, locale: LocaleArg<'_>) -> String {
        if locale.code() == Some(DEFAULT) {
            return DEFAULT.to_owned();
        }
        self.aliases
            .canonical_of(locale)
            .unwrap_or_else(|| locale.code().unwrap_or(DEFAULT).to_owned())
    }

    /// PHP: `LocaleNames::map()`: the alias is the configured one, or the code.
    fn build(&self, code: &str, localized: &str) -> LocaleData {
        let native = data::file(DEFAULT)
            .and_then(|file| file.name(code))
            .unwrap_or(localized);
        LocaleData {
            code: code.to_owned(),
            alias: self.aliases.alias(code).unwrap_or(code).to_owned(),
            native: native.to_owned(),
            localized: localized.to_owned(),
        }
    }
}
