//! Quick start: the README shows this program, and CI builds and runs it.
//!
//! The names need no application. The service needs one: this program uses the application of
//! the core crate, which keeps its locale in itself; in a Laravel for Rust application the
//! provider registers the service.

use std::sync::Arc;

use laravel_rust_locales::{CoreLocales, LocalApplication, Locale, LocaleArg, LocaleNames, SortBy, native};

fn main() -> Result<(), laravel_rust_locales::LocaleError> {
    // The name of every locale, as French writes them.
    let french = native::get(Some("fr"), SortBy::Key);
    let german = french.iter().find(|name| name.code == "de").map(|name| name.name);
    println!("German, as the French write it: {}", german.unwrap_or_default());
    println!("{} locales have names", french.len());

    // One locale with its native name and its name in a display locale.
    let aliases = Default::default();
    let names = LocaleNames::new(&aliases);
    let japanese = names.one(Locale::Dutch, Locale::Japanese)?;
    println!(
        "{}: {}, in Dutch {}",
        japanese.code, japanese.native, japanese.localized
    );

    // The service: Dutch with an English fallback, and no translations installed.
    let app = Arc::new(LocalApplication::new("nl", "en", "/path/to/lang"));
    let locales = CoreLocales::new(app, Default::default());
    println!(
        "Current: {}, fallback: {}",
        locales.current(true),
        locales.fallback(true)
    );
    println!("{} locales are available", locales.available(false).len());
    let current = locales.info(LocaleArg::Null)?;
    println!("The current locale calls itself {}", current.native);
    println!("Installed: {}", locales.installed(true).join(", "));

    #[cfg(feature = "http-statuses")]
    if let Some(text) = laravel_rust_locales::http_statuses::code(Locale::French, 404) {
        println!("404 in French: {text}");
    }

    #[cfg(feature = "attributes")]
    if let Some(label) = laravel_rust_locales::attributes::get(Locale::French, "first_name") {
        println!("First name in French: {label}");
    }

    Ok(())
}
