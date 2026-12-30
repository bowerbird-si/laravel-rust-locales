//! The package's settings. PHP: `localization_main.aliases`, and `locale` and `fallback_locale`
//! in `config/app.php`.

use std::path::PathBuf;

use laravel::config::Section;
use laravel_rust_locales_core::Aliases;

/// The settings of the locale service, read from the environment and changed in code.
///
/// PHP reads the locale and the fallback locale from `config/app.php` (`APP_LOCALE` and
/// `APP_FALLBACK_LOCALE`) and the aliases from `config/localization_main.php`. Laravel supplies
/// both languages unless the package config explicitly changes them.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_locales::{Aliases, LocalizationConfig};
///
/// let _builder = Application::configure().with_config(|config, _| {
///     config.section_mut::<LocalizationConfig>().aliases.insert("de_CH", "de-CH");
/// });
/// ```
#[derive(Debug, Clone, Section)]
#[non_exhaustive]
pub struct LocalizationConfig {
    pub(crate) initial_locale: String,
    pub(crate) initial_fallback: String,
    /// The application's locale (`APP_LOCALE`), as `app.locale` in PHP. The default is `en`.
    #[env("APP_LOCALE", default = "en")]
    pub locale: String,
    /// The fallback locale (`APP_FALLBACK_LOCALE`), as `app.fallback_locale` in PHP. The default
    /// is `en`.
    #[env("APP_FALLBACK_LOCALE", default = "en")]
    pub fallback_locale: String,
    /// The aliases of the application: a canonical code to the name it uses for it. PHP:
    /// `localization_main.aliases`, empty by default. Set them in code.
    pub aliases: Aliases,
    /// The directory of the application's translations, as PHP's `lang_path()`. `None`, the
    /// default, is the `lang` directory of the application's base path.
    pub lang_path: Option<PathBuf>,
}
