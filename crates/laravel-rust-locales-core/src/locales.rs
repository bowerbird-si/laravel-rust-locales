//! The service of `laravel-lang/locales` 20.2.0: which locales exist, which are installed, which
//! are protected, and how to name them.
//!
//! PHP reads the application through its container. Here [`Locales`] takes an [`Application`]:
//! the current locale, the fallback locale, the language directory and a setter. [`LocalApplication`]
//! is one with the state in itself, for programs without a framework; the Laravel for Rust
//! adapter has the other.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::aliases::Aliases;
use crate::arg::LocaleArg;
use crate::error::LocaleError;
use crate::list::Locale;
use crate::names::{LocaleData, LocaleNames};
use crate::php;

/// What the service needs to know about the application it runs in.
///
/// PHP: `app()->getLocale()`, `app()->getFallbackLocale()`, `lang_path()` and `app()->setLocale()`.
pub trait Application: Send + Sync + 'static {
    /// The application's locale, as it is configured: not necessarily a canonical code.
    fn locale(&self) -> Option<String>;

    /// The application's fallback locale.
    fn fallback_locale(&self) -> Option<String>;

    /// The directory of the application's translations. PHP: `lang_path()`.
    fn lang_path(&self) -> &Path;

    /// The directory an entry of the language directory may lead to. PHP refuses one that leaves
    /// the project root. The language directory itself, unless the application says otherwise.
    fn project_root(&self) -> &Path {
        self.lang_path()
    }

    /// Make a locale the application's, and say whether it took effect. The service calls it with
    /// a canonical code; dispatching what has to follow is up to the application.
    fn set_locale(&self, locale: &str) -> bool;
}

/// An application whose locale lives in the value itself.
///
/// For programs without a framework, and for tests. Every [`Locales`] shares it: wrap it in an
/// `Arc`.
#[derive(Debug)]
pub struct LocalApplication {
    locale: Mutex<Option<String>>,
    fallback_locale: Option<String>,
    lang_path: PathBuf,
}

impl LocalApplication {
    /// An application with a locale, a fallback locale and a language directory.
    ///
    /// PHP: `app.locale`, `app.fallback_locale` and `lang_path()`.
    pub fn new(
        locale: impl Into<String>,
        fallback_locale: impl Into<String>,
        lang_path: impl Into<PathBuf>,
    ) -> Self {
        Self {
            locale: Mutex::new(Some(locale.into())),
            fallback_locale: Some(fallback_locale.into()),
            lang_path: lang_path.into(),
        }
    }

    /// An application with a locale and a language directory, and no fallback locale. PHP:
    /// `app.fallback_locale` is `null`.
    pub fn without_fallback(locale: impl Into<String>, lang_path: impl Into<PathBuf>) -> Self {
        Self {
            locale: Mutex::new(Some(locale.into())),
            fallback_locale: None,
            lang_path: lang_path.into(),
        }
    }
}

impl Application for LocalApplication {
    fn locale(&self) -> Option<String> {
        self.locale.lock().ok().and_then(|locale| locale.clone())
    }

    fn fallback_locale(&self) -> Option<String> {
        self.fallback_locale.clone()
    }

    fn lang_path(&self) -> &Path {
        &self.lang_path
    }

    fn set_locale(&self, locale: &str) -> bool {
        match self.locale.lock() {
            Ok(mut current) => {
                *current = Some(locale.to_owned());
                true
            }
            Err(_) => false,
        }
    }
}

/// What [`Locales::set`] changed: the new locale and the one before it.
///
/// PHP: the `LocaleUpdated` event that `app()->setLocale()` dispatches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleChange {
    /// The locale that was set: a canonical code.
    pub locale: String,
    /// The application's locale before, as it was configured.
    pub previous: Option<String>,
}

/// The locale service. PHP: `LaravelLang\Locales\Services\MainService`, behind the `Locales` facade.
///
/// Every method is synchronous and reads the application when it is called. The names of the
/// installed locales come from the entries of the language directory, so the service caches
/// nothing.
#[derive(Clone)]
pub struct Locales {
    app: Arc<dyn Application>,
    aliases: Aliases,
}

impl Locales {
    /// The service of an application, with its aliases. PHP: the container builds `MainService`
    /// from `localization_main.aliases`.
    pub fn new(app: Arc<dyn Application>, aliases: Aliases) -> Self {
        Self { app, aliases }
    }

    /// The application the service reads.
    #[must_use]
    pub fn application(&self) -> &Arc<dyn Application> {
        &self.app
    }

    /// The aliases of the application. PHP: `config('localization_main.aliases')`.
    #[must_use]
    pub fn aliases(&self) -> &Aliases {
        &self.aliases
    }

    /// Every locale the project publishes, by code or by alias, sorted.
    ///
    /// PHP: `Locales::available($aliased = true)`.
    #[must_use]
    pub fn available(&self, aliased: bool) -> Vec<String> {
        let mut codes: Vec<String> = Locale::VALUES.iter().map(|code| (*code).to_owned()).collect();
        if aliased {
            codes = codes.iter().map(|code| self.format(code, true)).collect();
        }
        php::sort(&mut codes);
        codes
    }

    /// The locales whose translations are in the language directory, and the protected ones.
    ///
    /// PHP: `Locales::installed($aliased = true)`. An entry directly in the directory counts by
    /// its name without its last extension, and a `*.json` file one level below `vendor/` by
    /// its name. A name that isn't a canonical code or an alias is left out, and so is a name
    /// that starts with a dot.
    #[must_use]
    pub fn installed(&self, aliased: bool) -> Vec<String> {
        let mut installed: Vec<String> = self
            .discovered()
            .iter()
            .map(|name| self.format(name, aliased))
            .filter(|locale| self.is_available(LocaleArg::Code(locale)))
            .collect();
        installed.extend(self.protects(aliased));
        // PHP keeps one of equal values before it sorts, comparing each with every value kept.
        php::unique(&mut installed);
        php::sort(&mut installed);
        installed
    }

    /// Every locale that isn't installed, by code or by alias, sorted.
    ///
    /// PHP: `Locales::uninstalled($aliased = true)`.
    #[must_use]
    pub fn uninstalled(&self, aliased: bool) -> Vec<String> {
        let installed = self.installed(false);
        let mut codes: Vec<String> = Locale::VALUES
            .iter()
            .filter(|code| !installed.iter().any(|installed| installed == *code))
            .map(|code| (*code).to_owned())
            .collect();
        if aliased {
            codes = codes.iter().map(|code| self.format(code, true)).collect();
        }
        php::sort(&mut codes);
        codes
    }

    /// The current locale and the fallback locale, once each, in that order.
    ///
    /// PHP: `Locales::protects($aliased = true)`.
    #[must_use]
    pub fn protects(&self, aliased: bool) -> Vec<String> {
        let mut protects = vec![self.current(aliased), self.fallback(aliased)];
        php::unique(&mut protects);
        protects
    }

    /// The application's locale when the project publishes it, and the fallback locale otherwise.
    ///
    /// PHP: `Locales::current($aliased = true)`.
    #[must_use]
    pub fn current(&self, aliased: bool) -> String {
        match self.app.locale() {
            Some(locale) if self.is_available(LocaleArg::Code(&locale)) => self.format(&locale, aliased),
            _ => self.fallback(aliased),
        }
    }

    /// A numeric status translation in the current locale. PHP: `__('http-statuses.404')`.
    ///
    /// ```
    /// # use std::sync::Arc;
    /// # use laravel_rust_locales_core::{LocalApplication, Locales};
    /// # let app = Arc::new(LocalApplication::new("fr", "en", "/path/to/lang"));
    /// # let locales = Locales::new(app, Default::default());
    /// assert_eq!(locales.http_status(404), Some("Non trouvé"));
    /// ```
    #[cfg(feature = "http-statuses")]
    #[must_use]
    pub fn http_status(&self, status: u16) -> Option<&'static str> {
        crate::http_statuses::code(&self.current(false), status)
    }

    /// A status translation by key in the current locale. PHP: `__('http-statuses.unknownError')`.
    ///
    /// ```
    /// # use std::sync::Arc;
    /// # use laravel_rust_locales_core::{LocalApplication, Locales};
    /// # let app = Arc::new(LocalApplication::new("fr", "en", "/path/to/lang"));
    /// # let locales = Locales::new(app, Default::default());
    /// assert_eq!(locales.http_status_key("unknownError"), Some("Erreur inconnue"));
    /// ```
    #[cfg(feature = "http-statuses")]
    #[must_use]
    pub fn http_status_key(&self, key: &str) -> Option<&'static str> {
        crate::http_statuses::get(&self.current(false), key)
    }

    /// A JSON status translation in the current locale. PHP: `__('Not Found')`.
    ///
    /// ```
    /// # use std::sync::Arc;
    /// # use laravel_rust_locales_core::{LocalApplication, Locales};
    /// # let app = Arc::new(LocalApplication::new("fr", "en", "/path/to/lang"));
    /// # let locales = Locales::new(app, Default::default());
    /// assert_eq!(locales.http_status_message("Not Found"), Some("Non trouvé"));
    /// ```
    #[cfg(feature = "http-statuses")]
    #[must_use]
    pub fn http_status_message(&self, phrase: &str) -> Option<&'static str> {
        crate::http_statuses::message(&self.current(false), phrase)
    }

    /// PHP's published `http-statuses.php` entries for the current locale.
    ///
    /// ```
    /// # use std::sync::Arc;
    /// # use laravel_rust_locales_core::{LocalApplication, Locales};
    /// # let app = Arc::new(LocalApplication::new("fr", "en", "/path/to/lang"));
    /// # let locales = Locales::new(app, Default::default());
    /// assert_eq!(locales.http_statuses()[0].text(), "Erreur inconnue");
    /// ```
    #[cfg(feature = "http-statuses")]
    #[must_use]
    pub fn http_statuses(&self) -> &'static [crate::http_statuses::Entry] {
        crate::http_statuses::all(&self.current(false))
    }

    /// A validation attribute name in the current locale. PHP: `__('validation.attributes.email')`.
    ///
    /// ```
    /// # use std::sync::Arc;
    /// # use laravel_rust_locales_core::{LocalApplication, Locales};
    /// # let app = Arc::new(LocalApplication::new("fr", "en", "/path/to/lang"));
    /// # let locales = Locales::new(app, Default::default());
    /// assert_eq!(locales.attribute("email"), Some("e-mail"));
    /// ```
    #[cfg(feature = "attributes")]
    #[must_use]
    pub fn attribute(&self, key: &str) -> Option<&'static str> {
        crate::attributes::get(&self.current(false), key)
    }

    /// PHP's published `validation.attributes` entries for the current locale.
    ///
    /// ```
    /// # use std::sync::Arc;
    /// # use laravel_rust_locales_core::{LocalApplication, Locales};
    /// # let app = Arc::new(LocalApplication::new("fr", "en", "/path/to/lang"));
    /// # let locales = Locales::new(app, Default::default());
    /// assert_eq!(locales.attributes()[0].name(), "adresse");
    /// ```
    #[cfg(feature = "attributes")]
    #[must_use]
    pub fn attributes(&self) -> &'static [crate::attributes::Entry] {
        crate::attributes::all(&self.current(false))
    }

    /// The application's fallback locale when the project publishes it, and `en` otherwise.
    ///
    /// PHP: `Locales::fallback($aliased = true)`.
    #[must_use]
    pub fn fallback(&self, aliased: bool) -> String {
        match self.app.fallback_locale() {
            Some(locale) if self.is_available(LocaleArg::Code(&locale)) => self.format(&locale, aliased),
            _ if aliased => self.format(Locale::English.as_str(), true),
            _ => Locale::English.as_str().to_owned(),
        }
    }

    /// Whether the project publishes the locale: `null`, `""` and `"0"` are not locales.
    ///
    /// PHP: `Locales::isAvailable($locale)`.
    #[must_use]
    pub fn is_available<'a>(&self, locale: impl Into<LocaleArg<'a>>) -> bool {
        let locale = locale.into();
        !locale.is_falsy()
            && self
                .aliases
                .canonical_of(locale)
                .is_some_and(|code| Locale::VALUES.contains(&code.as_str()))
    }

    /// Whether the locale's translations are in the language directory, or it is protected.
    ///
    /// PHP: `Locales::isInstalled($locale)`.
    #[must_use]
    pub fn is_installed<'a>(&self, locale: impl Into<LocaleArg<'a>>) -> bool {
        let locale = locale.into();
        !locale.is_falsy()
            && self
                .aliases
                .canonical_of(locale)
                .is_some_and(|code| self.installed(false).contains(&code))
    }

    /// Whether the locale is the current one or the fallback one.
    ///
    /// PHP: `Locales::isProtected($locale)`.
    #[must_use]
    pub fn is_protected<'a>(&self, locale: impl Into<LocaleArg<'a>>) -> bool {
        let locale = locale.into();
        !locale.is_falsy()
            && self
                .aliases
                .canonical_of(locale)
                .is_some_and(|code| self.protects(false).contains(&code))
    }

    /// The locale with its names, named in the current locale.
    ///
    /// PHP: `Locales::info($locale = null)`. [`LocaleArg::Null`] is the current locale. An empty
    /// locale, `"0"` and a locale the project doesn't publish are
    /// [`LocaleError::UnknownLocale`].
    pub fn info<'a>(&self, locale: impl Into<LocaleArg<'a>>) -> Result<LocaleData, LocaleError> {
        let current = self.current(false);
        let locale = match locale.into() {
            LocaleArg::Null => LocaleArg::Code(&current),
            locale => locale,
        };
        match self.aliases.canonical_of(locale) {
            Some(code) if Locale::VALUES.contains(&code.as_str()) => {
                // PHP names the locale in the aliased current locale, which `one()` resolves.
                self.names()
                    .one(LocaleArg::Code(&self.current(true)), LocaleArg::Code(&code))
            }
            normalized => Err(LocaleError::UnknownLocale {
                locale: normalized
                    .or_else(|| locale.code().map(str::to_owned))
                    .unwrap_or_else(|| "null".to_owned()),
            }),
        }
    }

    /// Make a locale the application's, when it is installed.
    ///
    /// PHP: `Locales::set($locale)`: nothing happens for a locale that isn't installed, and the
    /// locale is set by its canonical code, also when it already was the application's. What
    /// changed comes back, so the application can dispatch what follows; `None` means nothing
    /// happened.
    pub fn set<'a>(&self, locale: impl Into<LocaleArg<'a>>) -> Option<LocaleChange> {
        let locale = locale.into();
        let code = self.aliases.canonical_of(locale)?;
        // PHP checks the locale as it was passed: `isInstalled()` resolves it once, as this does.
        if !self.is_installed(locale) {
            return None;
        }
        let previous = self.app.locale();
        if !self.app.set_locale(&code) {
            return None;
        }
        Some(LocaleChange {
            locale: code,
            previous,
        })
    }

    /// The canonical code of a locale, or of the current one for [`LocaleArg::Null`]; `None` for
    /// an empty locale.
    ///
    /// PHP: `Locales::fromAlias($locale = null)`. A string that is no alias comes back as it is.
    #[must_use]
    pub fn from_alias<'a>(&self, locale: impl Into<LocaleArg<'a>>) -> Option<String> {
        let locale = locale.into();
        if let LocaleArg::Null = locale {
            let current = self.current(true);
            return self.aliases.canonical_of(LocaleArg::Code(&current));
        }
        self.aliases.canonical_of(locale)
    }

    /// The alias of a locale, or of the current one for [`LocaleArg::Null`]; `None` for an empty
    /// locale.
    ///
    /// PHP: `Locales::toAlias($locale = null)`. A string that is no canonical code comes back as
    /// it is.
    #[must_use]
    pub fn to_alias<'a>(&self, locale: impl Into<LocaleArg<'a>>) -> Option<String> {
        let locale = locale.into();
        if let LocaleArg::Null = locale {
            let current = self.current(true);
            return self.aliases.alias_of(LocaleArg::Code(&current));
        }
        self.aliases.alias_of(locale)
    }

    /// The lists of the service, as locales with their names.
    ///
    /// PHP: `Locales::data()`, which gives a `DataService`.
    #[must_use]
    pub fn data(&self) -> Data<'_> {
        Data { locales: self }
    }

    /// PHP: `LocaleNames`, built on the application's aliases.
    fn names(&self) -> LocaleNames<'_> {
        LocaleNames::new(&self.aliases)
    }

    /// A locale by its code, or by its alias. PHP: `MainService::formatLocale()`.
    fn format(&self, locale: &str, aliased: bool) -> String {
        let formatted = if aliased {
            self.aliases.alias_of(LocaleArg::Code(locale))
        } else {
            self.aliases.canonical_of(LocaleArg::Code(locale))
        };
        formatted.unwrap_or_else(|| locale.to_owned())
    }

    /// The names the language directory gives its entries. PHP: `globIn(lang_path(), '*')` and
    /// `globIn(lang_path('vendor'), '*/*.json')`.
    ///
    /// An entry that leads out of the project root is left out. PHP throws a `SourcePathException`
    /// for it, and refuses the whole list.
    fn discovered(&self) -> Vec<String> {
        let Some(boundary) = self.boundary() else {
            return Vec::new();
        };
        let root = self.app.lang_path();
        let mut names: Vec<String> = entries(root, &boundary)
            .iter()
            .filter_map(|path| stem(path))
            .collect();
        for package in entries(&root.join("vendor"), &boundary) {
            names.extend(
                entries(&package, &boundary)
                    .iter()
                    .filter(|path| {
                        path.file_name()
                            .is_some_and(|name| name.as_encoded_bytes().ends_with(b".json"))
                    })
                    .filter_map(|path| stem(path)),
            );
        }
        names
    }

    /// The directory an entry may lead to: PHP's project root. A language directory outside that
    /// root is the root of its own, so an application can keep its translations anywhere.
    fn boundary(&self) -> Option<PathBuf> {
        let lang = std::fs::canonicalize(self.app.lang_path()).ok()?;
        let root = std::fs::canonicalize(self.app.project_root()).ok()?;
        Some(if lang.starts_with(&root) { root } else { lang })
    }
}

/// The lists of [`Locales`] as locales with their names. PHP: `LaravelLang\Locales\Services\DataService`.
#[derive(Clone, Copy)]
pub struct Data<'a> {
    locales: &'a Locales,
}

impl Data<'_> {
    /// Every locale the project publishes, named in the current locale. PHP: `DataService::available()`.
    #[must_use]
    pub fn available(&self) -> Vec<LocaleData> {
        self.list(Locales::available)
    }

    /// The installed locales, named in the current locale. PHP: `DataService::installed()`.
    #[must_use]
    pub fn installed(&self) -> Vec<LocaleData> {
        self.list(Locales::installed)
    }

    /// The protected locales, named in the current locale. PHP: `DataService::protects()`.
    #[must_use]
    pub fn protects(&self) -> Vec<LocaleData> {
        self.list(Locales::protects)
    }

    /// The locales that aren't installed, named in the current locale. PHP: `DataService::uninstalled()`.
    #[must_use]
    pub fn uninstalled(&self) -> Vec<LocaleData> {
        self.list(Locales::uninstalled)
    }

    /// The current locale with its names, named in itself. PHP: `DataService::current()`.
    #[must_use]
    pub fn current(&self) -> LocaleData {
        self.map(&self.locales.current(false))
    }

    /// The fallback locale with its names, named in the current locale. PHP: `DataService::fallback()`.
    #[must_use]
    pub fn fallback(&self) -> LocaleData {
        self.map(&self.locales.fallback(false))
    }

    /// PHP: `DataService::map()` on each locale of a list.
    fn list(&self, list: fn(&Locales, bool) -> Vec<String>) -> Vec<LocaleData> {
        list(self.locales, false)
            .iter()
            .map(|code| self.map(code))
            .collect()
    }

    /// PHP: `DataService::map()`: named in the current locale, by its code.
    fn map(&self, code: &str) -> LocaleData {
        self.locales.names().known(&self.locales.current(false), code)
    }
}

/// The entries of a directory whose name doesn't start with a dot and that stay inside
/// `boundary`, a link included, in the order the system gives them. A directory that can't be
/// read has none, as PHP's `glob()` answers nothing.
fn entries(directory: &Path, boundary: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    read.flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .is_none_or(|name| !name.as_encoded_bytes().starts_with(b"."))
        })
        .filter(|path| std::fs::canonicalize(path).is_ok_and(|target| target.starts_with(boundary)))
        .collect()
}

/// A name without its last extension: `en.json` is `en`, and `en.json.bak` is `en.json`. PHP:
/// `pathinfo($path, PATHINFO_FILENAME)`.
fn stem(path: &Path) -> Option<String> {
    path.file_stem()?.to_str().map(str::to_owned)
}
