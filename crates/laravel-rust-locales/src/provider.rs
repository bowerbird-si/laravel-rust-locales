//! The service provider.

use std::sync::Arc;

use laravel::config::{Config, Env};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel_rust_locales_core::Locales as CoreLocales;

use crate::config::LocalizationConfig;
use crate::service::{LaravelApplication, Locales};

/// Registers the `LocalizationConfig` section and the [`Locales`] service.
///
/// Add it to the application's providers:
///
/// ```
/// use laravel::Application;
/// use laravel_rust_locales::LocalesServiceProvider;
///
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(LocalesServiceProvider::new());
/// });
/// ```
///
/// The service is built the first time something asks for it, from the final configuration.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
pub struct LocalesServiceProvider;

impl LocalesServiceProvider {
    /// The provider.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl ServiceProvider for LocalesServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move {
            let config = app.config().section::<LocalizationConfig>().clone();
            let lang_path = config.lang_path.clone().unwrap_or_else(|| {
                // PHP: `resources/lang` when that directory exists, and `lang` in the base
                // path otherwise.
                let base = &app.config().app.base_path;
                let resources = base.join("resources").join("lang");
                if resources.is_dir() {
                    resources
                } else {
                    base.join("lang")
                }
            });
            let project_root = app.config().app.base_path.clone();
            let application = Arc::new(LaravelApplication {
                locale: config.locale,
                fallback_locale: config.fallback_locale,
                lang_path,
                project_root,
            });
            Ok(Locales::new(CoreLocales::new(application, config.aliases)))
        });
    }
}
