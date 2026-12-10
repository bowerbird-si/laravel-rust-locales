//! The error of a lookup.

/// A lookup that PHP answers with an exception.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum LocaleError {
    /// The locale isn't one of the 129 canonical codes. PHP: `LaravelLang\Exceptions\UnknownLocaleException`,
    /// whose message names the locale as it was passed, or `null`.
    #[error("Unknown locale: {locale}")]
    UnknownLocale {
        /// The locale as PHP's message names it.
        locale: String,
    },
}
