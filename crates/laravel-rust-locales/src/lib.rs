//! Locales for [Laravel for Rust](https://github.com/laravel/rust-framework): the canonical codes
//! of the Laravel-Lang project, the name of every locale as each locale writes it, and a service
//! that tells which locales are installed and protected, resolves aliases and sets the locale.
//!
//! A Rust port of PHP packages from [Laravel-Lang](https://laravel-lang.com):
//! [`laravel-lang/locales`](https://github.com/Laravel-Lang/locales) 20.3.1,
//! [`laravel-lang/locale-list`](https://github.com/Laravel-Lang/locale-list) 20.3.1,
//! [`laravel-lang/native-locale-names`](https://github.com/Laravel-Lang/native-locale-names) 2.10.0,
//! [`laravel-lang/http-statuses`](https://github.com/Laravel-Lang/http-statuses) 20.3.1 and
//! [`laravel-lang/attributes`](https://github.com/Laravel-Lang/attributes) 20.3.1.
//! The data is in [`laravel_rust_locales_core`], which also has the service for programs without
//! the framework. The default `http-statuses` and `attributes` features include HTTP status text
//! and validation attribute names for all 129 locales. Use the HTTP status helpers for the current
//! locale and apply translated attribute labels to validation rules.
//! Community package, not affiliated with Laravel.
//!
//! Register the provider in the application's builders, then inject the [`Locales`] service or
//! call the helpers of this crate from anywhere inside the application:
//!
//! ```
//! use laravel::Application;
//! use laravel_rust_locales::LocalesServiceProvider;
//!
//! let _builder = Application::configure().with_providers(|providers| {
//!     providers.add(LocalesServiceProvider::new());
//! });
//! ```
//!
//! ```
//! use laravel::container::Inject;
//! use laravel_rust_locales::{LocaleArg, Locales};
//!
//! async fn picker(locales: Inject<Locales>) -> Vec<String> {
//!     // PHP: Locales::data()->installed()
//!     locales.data().installed().iter().map(|locale| locale.native.clone()).collect()
//! }
//!
//! async fn switch(locales: Inject<Locales>) -> laravel::Result<bool> {
//!     // PHP: Locales::set('fr')
//!     Ok(locales.set("fr").await?.is_some())
//! }
//! # let _ = (picker, switch, LocaleArg::Null);
//! ```
//!
//! Laravel for Rust has no application locale of its own, so this package holds it: the locale and
//! the fallback locale come from `APP_LOCALE` and `APP_FALLBACK_LOCALE`, [`Locales::set`] changes
//! the locale of the current request, job or command, and the aliases are set in
//! [`LocalizationConfig`].
//!
//! ```
//! # #[cfg(any(feature = "http-statuses", feature = "attributes"))]
//! # #[tokio::main]
//! # async fn main() -> laravel::Result<()> {
//! use laravel::Application;
//! use laravel_rust_locales::LocalesServiceProvider;
//!
//! let app = Application::configure()
//!     .for_testing(env!("CARGO_MANIFEST_DIR"))
//!     .with_envs([("APP_LOCALE", "fr")])
//!     .with_providers(|providers| { providers.add(LocalesServiceProvider::new()); })
//!     .create();
//! app.scope(async || {
//!     #[cfg(feature = "http-statuses")]
//!     assert_eq!(laravel_rust_locales::http_status(404).await?, Some("Non trouvé"));
//!     #[cfg(feature = "attributes")]
//!     assert_eq!(laravel_rust_locales::attribute("first_name").await?, Some("prénom"));
//!     Ok(())
//! }).await
//! # }
//! # #[cfg(not(any(feature = "http-statuses", feature = "attributes")))]
//! # fn main() {}
//! ```
//!
// The README and the guides live in the repository, and their code blocks run as doctests of the
// crate, so they can't go stale. build.rs sets `user_docs` when the files are there: a packaged
// crate ships without them.
#![cfg_attr(
    all(doctest, user_docs, feature = "http-statuses", feature = "attributes"),
    doc = include_str!("../../../README.md"),
    doc = include_str!("../../../docs/index.md"),
    doc = include_str!("../../../docs/getting-started.md"),
    doc = include_str!("../../../docs/locales.md"),
    doc = include_str!("../../../docs/configuration.md"),
    doc = include_str!("../../../docs/cookbook.md"),
    doc = include_str!("../../../docs/migrating-from-php.md")
)]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod config;
mod event;
mod provider;
mod service;

pub use laravel_rust_locales_core as core;
pub use laravel_rust_locales_core::Locales as CoreLocales;
#[cfg(feature = "attributes")]
pub use laravel_rust_locales_core::attributes;
#[cfg(feature = "http-statuses")]
pub use laravel_rust_locales_core::http_statuses;
pub use laravel_rust_locales_core::{
    Aliases, Application, Data, Direction, LocalApplication, Locale, LocaleArg, LocaleChange, LocaleData,
    LocaleError, LocaleNames, SortBy, SortDirection, native,
};

pub use crate::config::LocalizationConfig;
pub use crate::event::LocaleUpdated;
pub use crate::provider::LocalesServiceProvider;
pub use crate::service::Locales;

/// The [`Locales`] service of the application, as `Inject<Locales>` gets it.
///
/// Call its methods through the value, and `data()` for the lists with names. The helpers below
/// are the shorter way to each of them.
pub async fn locales() -> laravel::Result<laravel::container::Inject<Locales>> {
    laravel::resolve::<Locales>().await
}

macro_rules! helper {
    ($(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty => |$service:ident| $body:expr) => {
        helper!(@body $(#[$doc])* $name () ($($arg: $ty),*) -> $ret => |$service| $body);
    };
    ($(#[$doc:meta])* $name:ident<$life:lifetime>($($arg:ident: $ty:ty),*) -> $ret:ty => |$service:ident| $body:expr) => {
        helper!(@body $(#[$doc])* $name (<$life>) ($($arg: $ty),*) -> $ret => |$service| $body);
    };
    (@body $(#[$doc:meta])* $name:ident ($($generic:tt)*) ($($arg:ident: $ty:ty),*) -> $ret:ty => |$service:ident| $body:expr) => {
        $(#[$doc])*
        pub async fn $name $($generic)* ($($arg: $ty),*) -> laravel::Result<$ret> {
            let $service = crate::locales().await?;
            Ok($body)
        }
    };
}

helper!(
    /// Every locale the project publishes, by code or by alias, sorted. PHP: `Locales::available()`.
    available(aliased: bool) -> Vec<String> => |service| service.available(aliased)
);

helper!(
    /// The locales whose translations are in the language directory, and the protected ones.
    /// PHP: `Locales::installed()`.
    installed(aliased: bool) -> Vec<String> => |service| service.installed(aliased)
);

helper!(
    /// Every locale that isn't installed, by code or by alias, sorted. PHP: `Locales::uninstalled()`.
    uninstalled(aliased: bool) -> Vec<String> => |service| service.uninstalled(aliased)
);

helper!(
    /// The current locale and the fallback locale, once each. PHP: `Locales::protects()`.
    protects(aliased: bool) -> Vec<String> => |service| service.protects(aliased)
);

helper!(
    /// The application's locale when the project publishes it, and the fallback locale otherwise.
    /// PHP: `Locales::current()`.
    current(aliased: bool) -> String => |service| service.current(aliased)
);

helper!(
    /// The application's fallback locale when the project publishes it, and `en` otherwise.
    /// PHP: `Locales::fallback()`.
    fallback(aliased: bool) -> String => |service| service.fallback(aliased)
);

helper!(
    /// Whether the project publishes the locale. PHP: `Locales::isAvailable()`.
    is_available<'a>(locale: impl Into<LocaleArg<'a>>) -> bool => |service| service.is_available(locale)
);

helper!(
    /// Whether the locale's translations are in the language directory, or it is protected.
    /// PHP: `Locales::isInstalled()`.
    is_installed<'a>(locale: impl Into<LocaleArg<'a>>) -> bool => |service| service.is_installed(locale)
);

helper!(
    /// Whether the locale is the current one or the fallback one. PHP: `Locales::isProtected()`.
    is_protected<'a>(locale: impl Into<LocaleArg<'a>>) -> bool => |service| service.is_protected(locale)
);

helper!(
    /// The locale with its names, named in the current locale. PHP: `Locales::info()`.
    info<'a>(locale: impl Into<LocaleArg<'a>>) -> LocaleData => |service| service.info(locale)?
);

helper!(
    /// Make a locale the application's, when it is installed, and tell the listeners. `None`
    /// when nothing happened. PHP: `Locales::set()`.
    set<'a>(locale: impl Into<LocaleArg<'a>>) -> Option<LocaleUpdated> => |service| service.set(locale).await?
);

helper!(
    /// The canonical code of a locale, or of the current one for [`LocaleArg::Null`]. PHP:
    /// `Locales::fromAlias()`.
    from_alias<'a>(locale: impl Into<LocaleArg<'a>>) -> Option<String> => |service| service.from_alias(locale)
);

helper!(
    /// The alias of a locale, or of the current one for [`LocaleArg::Null`]. PHP: `Locales::toAlias()`.
    to_alias<'a>(locale: impl Into<LocaleArg<'a>>) -> Option<String> => |service| service.to_alias(locale)
);

#[cfg(feature = "http-statuses")]
helper!(
    /// A numeric HTTP status in the current locale. PHP: `__('http-statuses.404')`.
    ///
    /// ```
    /// async fn not_found() -> laravel::Result<Option<&'static str>> {
    ///     laravel_rust_locales::http_status(404).await
    /// }
    /// ```
    http_status(code: u16) -> Option<&'static str> => |service| service.http_status(code)
);

#[cfg(feature = "http-statuses")]
helper!(
    /// An HTTP status by key in the current locale. PHP: `__('http-statuses.unknownError')`.
    ///
    /// ```
    /// async fn unknown_error() -> laravel::Result<Option<&'static str>> {
    ///     laravel_rust_locales::http_status_key("unknownError").await
    /// }
    /// ```
    http_status_key(key: &str) -> Option<&'static str> => |service| service.http_status_key(key)
);

#[cfg(feature = "http-statuses")]
helper!(
    /// A JSON status translation in the current locale. PHP: `__('Not Found')`.
    ///
    /// ```
    /// async fn not_found() -> laravel::Result<Option<&'static str>> {
    ///     laravel_rust_locales::http_status_message("Not Found").await
    /// }
    /// ```
    http_status_message(phrase: &str) -> Option<&'static str> => |service| service.http_status_message(phrase)
);

#[cfg(feature = "attributes")]
helper!(
    /// A validation attribute name in the current locale. PHP: `__('validation.attributes.first_name')`.
    ///
    /// ```
    /// async fn first_name_label() -> laravel::Result<Option<&'static str>> {
    ///     laravel_rust_locales::attribute("first_name").await
    /// }
    /// ```
    attribute(key: &str) -> Option<&'static str> => |service| service.attribute(key)
);
