//! The event PHP's `app()->setLocale()` dispatches.

use laravel::event::Event;

/// The application's locale was set, as [`crate::Locales::set`] does.
///
/// PHP: `Illuminate\Foundation\Events\LocaleUpdated`. Listen for it with `#[listener]`, as for
/// any event of Laravel for Rust.
#[derive(Clone, Debug, PartialEq, Eq, Event)]
pub struct LocaleUpdated {
    /// The locale that was set: a canonical code.
    pub locale: String,
    /// The application's locale before, as it was configured.
    pub previous_locale: Option<String>,
}
