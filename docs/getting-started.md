# Getting started

This page shows how to add laravel-rust-locales to a project, register it in a Laravel for Rust application, and make the first calls.

## Install

Add the Laravel adapter to your project:

```toml
[dependencies]
laravel-rust-locales = "0.3"
```

The adapter needs `laravel-rust` 0.3 and Rust 1.99 or later. For names and codes without
the framework, use `laravel-rust-locales-core` at the same version.

## Register the provider

In the application's `src/app.rs`, add the provider to the builders:

```rust
use laravel::Application;
use laravel_rust_locales::LocalesServiceProvider;

fn configure() -> laravel::foundation::ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(LocalesServiceProvider::new());
    })
}
```

That is the whole setup. The provider reads `APP_LOCALE` and `APP_FALLBACK_LOCALE`, both `en` when
they aren't set, and registers the `Locales` service.

## First calls

The helpers in the crate's root work anywhere inside the application: in a handler, a job, a
command or a listener. They are `async`, because they read the service from the container.

```rust
use laravel::Application;
use laravel_rust_locales::LocalesServiceProvider;

#[tokio::main]
async fn main() {
    let application = Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_providers(|providers| {
            providers.add(LocalesServiceProvider::new());
        })
        .create();

    application
        .scope(async || {
            // PHP: Locales::available(), Locales::current(), Locales::fallback()
            assert_eq!(laravel_rust_locales::available(false).await?.len(), 129);
            assert_eq!(laravel_rust_locales::current(false).await?, "en");
            assert_eq!(laravel_rust_locales::fallback(false).await?, "en");

            // PHP: Locales::info('fr')
            let french = laravel_rust_locales::info("fr").await?;
            assert_eq!(french.native, "Français");
            assert_eq!(french.localized, "French");

            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
```

`info("fr")` names French in the current locale, English here, and carries its own name too.
`info(LocaleArg::Null)` gives the current locale.

## The names, HTTP statuses and attributes without an application

The names, codes, HTTP status texts and validation attribute labels need no service. They are
static data:

```rust
use laravel_rust_locales::{Locale, LocaleNames, SortBy, attributes, http_statuses, native};

fn main() -> Result<(), laravel_rust_locales::LocaleError> {
    // PHP: LocaleNames::get(Locale::French, SortBy::Key)
    let french = native::get(Some("fr"), SortBy::Key);
    let german = french.iter().find(|name| name.code == "de").unwrap();
    assert_eq!(german.name, "Allemand");

    // PHP: app(LocaleNames::class)->one('de', 'fr')
    let aliases = Default::default();
    let names = LocaleNames::new(&aliases);
    let french = names.one("de", Locale::French)?;
    assert_eq!(french.localized, "Französisch");

    // PHP: __('http-statuses.404', [], 'fr') and __('validation.attributes.first_name', [], 'fr')
    assert_eq!(http_statuses::code(Locale::French, 404), Some("Non trouvé"));
    assert_eq!(attributes::get(Locale::French, "first_name"), Some("prénom"));

    assert_eq!(Locale::from_code("pt_BR"), Some(Locale::PortugueseBrazil));
    assert_eq!(Locale::French.as_str(), "fr");
    assert_eq!(Locale::values().len(), 129);
    Ok(())
}
```

## Next

[Locales and data](locales.md) explains the codes, names, HTTP status texts, validation attributes
and the locale of a request; [Configuration](configuration.md) has the settings and Cargo features.
