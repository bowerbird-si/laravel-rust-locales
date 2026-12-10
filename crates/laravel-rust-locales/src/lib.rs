//! Locales for [Laravel for Rust](https://github.com/laravel/rust-framework): the canonical codes
//! of the Laravel-Lang project, the name of every locale as each locale writes it, and a service
//! that tells which locales are installed and protected, resolves aliases and sets the locale.
//!
//! A Rust port of three PHP packages of [Laravel-Lang](https://laravel-lang.com):
//! [`laravel-lang/locales`](https://github.com/Laravel-Lang/locales) 20.2.0,
//! [`laravel-lang/locale-list`](https://github.com/Laravel-Lang/locale-list) 20.2.0 and
//! [`laravel-lang/native-locale-names`](https://github.com/Laravel-Lang/native-locale-names) 2.10.0.
//! The data is in [`laravel_rust_locales_core`], which also has the service for programs without
//! the framework. Community package, not affiliated with Laravel.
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
// The README and the guides live in the repository, and their code blocks run as doctests of the
// crate, so they can't go stale. build.rs sets `user_docs` when the files are there: a packaged
// crate ships without them.
#![cfg_attr(
    all(doctest, user_docs),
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
