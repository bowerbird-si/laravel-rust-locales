//! The locale service of Laravel for Rust: the core service on an application of the framework.

use std::ops::Deref;
use std::path::{Path, PathBuf};

use laravel::context::{self, Context};
use laravel_rust_locales_core::{Application, LocaleArg, Locales as CoreLocales};

use crate::event::LocaleUpdated;

/// Used only for a package-specific default that differs from the translator.
const LOCALE: &str = "laravel-rust-locales.locale";

/// The service, registered by [`crate::LocalesServiceProvider`]. Inject it with
/// `Inject<Locales>`, or call the helpers in the crate's root.
///
/// Every method of [`laravel_rust_locales_core::Locales`] is here, and [`set`](Self::set) also
/// dispatches a [`LocaleUpdated`] event, as PHP's `app()->setLocale()` does.
///
/// PHP: `LaravelLang\Locales\Services\MainService`, behind the `Locales` facade.
#[derive(Clone)]
pub struct Locales(CoreLocales);

impl std::fmt::Debug for Locales {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Locales")
            .field("current", &self.0.current(false))
            .finish()
    }
}

impl Locales {
    pub(crate) fn new(core: CoreLocales) -> Self {
        Self(core)
    }

    /// The service without the framework: everything but [`set`](Self::set).
    #[must_use]
    pub fn core(&self) -> &CoreLocales {
        &self.0
    }

    /// Translate a framework status code in the current locale. PHP: `__('http-statuses.404')`.
    ///
    /// ```
    /// use laravel::http::StatusCode;
    /// use laravel_rust_locales::Locales;
    ///
    /// fn not_found(locales: &Locales) -> Option<&'static str> {
    ///     locales.http_status_text(StatusCode::NOT_FOUND)
    /// }
    /// ```
    #[cfg(feature = "http-statuses")]
    #[must_use]
    pub fn http_status_text(&self, status: laravel::http::StatusCode) -> Option<&'static str> {
        self.http_status(status.as_u16())
    }

    /// Apply the current locale's attribute names to the given fields' `:attribute` placeholders.
    ///
    /// PHP uses `validation.attributes` for these names. An unknown field keeps its existing label.
    ///
    /// ```
    /// use laravel::validation::{Rule, Rules};
    /// use laravel_rust_locales::Locales;
    ///
    /// fn signup_rules(locales: &Locales) -> Rules {
    ///     let rules = Rules::new().field("first_name", [Rule::required()]);
    ///     locales.apply_validation_labels(rules, ["first_name"])
    /// }
    /// ```
    #[cfg(feature = "attributes")]
    #[must_use]
    pub fn apply_validation_labels<'a>(
        &self,
        mut rules: laravel::validation::Rules,
        fields: impl IntoIterator<Item = &'a str>,
    ) -> laravel::validation::Rules {
        for field in fields {
            if let Some(label) = self.attribute(field) {
                rules = rules.label(field, label);
            }
        }
        rules
    }

    /// Make a locale the application's, when it is installed, and tell the listeners.
    ///
    /// PHP: `Locales::set($locale)`. The locale becomes the locale of the current request, job or
    /// command only: one request must not change what another request reads. A job or listener
    /// dispatched from there starts with the same locale, as the framework propagates the language; the next request starts with the configured locale. Nothing happens
    /// for a locale that isn't installed, and outside the application (in a task spawned with
    /// `tokio::spawn`), and `None` comes back; otherwise the event that was dispatched does.
    pub async fn set<'a>(&self, locale: impl Into<LocaleArg<'a>>) -> laravel::Result<Option<LocaleUpdated>> {
        let Some(change) = self.0.set(locale) else {
            return Ok(None);
        };
        let event = LocaleUpdated {
            locale: change.locale,
            previous_locale: change.previous,
        };
        event.clone().dispatch().await?;
        Ok(Some(event))
    }
}

impl Deref for Locales {
    type Target = CoreLocales;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// The application as the core service reads it: the configured locale, changed per context.
pub(crate) struct LaravelApplication {
    pub(crate) shared: bool,
    pub(crate) locale: String,
    pub(crate) fallback_locale: String,
    pub(crate) lang_path: PathBuf,
    pub(crate) project_root: PathBuf,
}

impl Application for LaravelApplication {
    fn locale(&self) -> Option<String> {
        match Context::current() {
            Some(_) if self.shared => Some(laravel::lang::locale()),
            Some(_) => context::get_hidden::<String>(LOCALE).or_else(|| Some(self.locale.clone())),
            None => Some(self.locale.clone()),
        }
    }

    fn fallback_locale(&self) -> Option<String> {
        Some(self.fallback_locale.clone())
    }

    fn lang_path(&self) -> &Path {
        &self.lang_path
    }

    /// PHP's project root: the application's base path.
    fn project_root(&self) -> &Path {
        &self.project_root
    }

    fn set_locale(&self, locale: &str) -> bool {
        // Outside the application there is no request whose locale this could change.
        if Context::current().is_none() {
            return false;
        }
        if self.shared {
            laravel::lang::set_locale(locale);
        } else {
            context::add_hidden(LOCALE, locale);
        }
        true
    }
}
