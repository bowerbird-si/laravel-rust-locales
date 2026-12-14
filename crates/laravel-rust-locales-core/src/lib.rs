//! The locale data of the Laravel-Lang project, without a framework.
//!
//! A port of the following packages of [Laravel-Lang](https://laravel-lang.com), all MIT:
//!
//! - [`laravel-lang/locale-list`](https://github.com/Laravel-Lang/locale-list) 20.3.1:
//!   [`Locale`], the canonical code of every locale the project publishes, and [`Direction`];
//! - [`laravel-lang/native-locale-names`](https://github.com/Laravel-Lang/native-locale-names) 2.10.0:
//!   [`native::get`], the name of every locale as it is written in each of them;
//! - [`laravel-lang/locales`](https://github.com/Laravel-Lang/locales) 20.3.1: [`Locales`], the
//!   application-aware service, with the `LocaleData` objects of its dependency
//!   `laravel-lang/locale-names` 20.3.1 ([`LocaleNames::one`] and [`LocaleNames::all`]);
//! - [`laravel-lang/http-statuses`](https://github.com/Laravel-Lang/http-statuses) 20.3.1: HTTP status
//!   codes and English phrases, enabled by the default `http-statuses` feature;
//! - [`laravel-lang/attributes`](https://github.com/Laravel-Lang/attributes) 20.3.1: translated
//!   validation attribute names, enabled by the default `attributes` feature.
//!
//! The translation data is compiled into the binary. Nothing is read from disk at runtime, except the
//! names of the entries in the application's language directory, which say which locales are
//! installed. The tests compare every list with fixtures that the PHP packages generated.
//!
//! ```
//! use laravel_rust_locales_core::{Locale, LocaleArg, LocaleNames, Locales, LocalApplication, SortBy, native};
//!
//! // The name of every locale, as French writes them.
//! let french = native::get(Some("fr"), SortBy::Key);
//! assert_eq!(french.iter().find(|name| name.code == "de").map(|name| name.name), Some("Allemand"));
//!
//! // One locale, named in a display locale.
//! let aliases = Default::default();
//! let names = LocaleNames::new(&aliases);
//! let french = names.one("de", Locale::French)?;
//! assert_eq!(french.localized, "Französisch");
//!
//! // The service, on an application of your own.
//! let app = std::sync::Arc::new(LocalApplication::new("fr", "en", "/path/to/lang"));
//! let locales = Locales::new(app, Default::default());
//! assert_eq!(locales.current(true), "fr");
//! assert_eq!(locales.available(false).len(), 129);
//! assert_eq!(locales.info("de")?.native, "Deutsch");
//! assert_eq!(locales.from_alias(LocaleArg::Null).as_deref(), Some("fr"));
//! # Ok::<(), laravel_rust_locales_core::LocaleError>(())
//! ```
//!
//! Community package, not affiliated with Laravel.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod aliases;
mod arg;
#[cfg(feature = "attributes")]
pub mod attributes;
mod data;
mod error;
#[cfg(feature = "http-statuses")]
pub mod http_statuses;
mod locale;
mod locales;
mod names;
pub mod native;
mod php;

mod list {
    include!("locale_list.rs");
}

pub use crate::aliases::Aliases;
pub use crate::arg::LocaleArg;
pub use crate::error::LocaleError;
pub use crate::list::Locale;
pub use crate::locale::Direction;
pub use crate::locales::{Application, Data, LocalApplication, LocaleChange, Locales};
pub use crate::names::{LocaleData, LocaleNames, SortDirection};
pub use crate::native::SortBy;

/// The sources of the embedded data: the packages, their versions and commits.
pub mod provenance {
    /// The JSON object in `data/PROVENANCE.json`, as the crate ships it.
    pub const JSON: &str = include_str!("../data/PROVENANCE.json");
}
