# Configuration

This page lists every setting of the package: the locale and the fallback locale, the aliases, and where the installed locales are found.

## Settings

After `locales.set("fr").await?`, `laravel::lang::locale()` returns `"fr"`.
Calling `laravel::lang::set_locale("en")` also changes `locales.current(false)`.
The package checks installed languages on a switch. Laravel can select any language.
A different default set in the package keeps the two languages separate. In that case,
use both setters or move the default to the application to share one language.

The settings live in one section, `LocalizationConfig`. The provider registers it.

| Setting | Variable | Default | What it does |
| --- | --- | --- | --- |
| `locale` | `APP_LOCALE` | `en` | The application's locale. PHP: `app.locale`. |
| `fallback_locale` | `APP_FALLBACK_LOCALE` | `en` | The fallback locale, used when the current one isn't one of the 129. PHP: `app.fallback_locale`. |
| `aliases` | none | empty | A canonical code to the name the application uses for it. PHP: `localization_main.aliases`. |
| `lang_path` | none | `resources/lang` when it exists, else `lang` in the base path | The directory of the application's translations. PHP: `lang_path()`. |

The two variables are read when the application is configured. The other two are set in code, in
the application's `with_config`:

```rust
use laravel::Application;
use laravel_rust_locales::{LocalizationConfig, LocalesServiceProvider};

let _builder = Application::configure()
    .with_providers(|providers| {
        providers.add(LocalesServiceProvider::new());
    })
    .with_config(|config, _| {
        let config = &mut config.section_mut::<LocalizationConfig>();
        config.aliases.insert("de_CH", "de-CH");
        config.aliases.insert("pt_BR", "pt-br");
        config.lang_path = Some(std::path::PathBuf::from("/srv/app/resources/lang"));
    });
```

## Aliases

An alias is the name an application uses for a locale instead of its canonical code, for example
`de-CH` in a URL for `de_CH`. Matching is case-sensitive, as in PHP. Every list method takes one
argument: `true` to get aliases, `false` to get codes.

```rust
use laravel::Application;
use laravel_rust_locales::{LocalizationConfig, LocalesServiceProvider};

#[tokio::main]
async fn main() {
    let application = Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_providers(|providers| {
            providers.add(LocalesServiceProvider::new());
        })
        .with_config(|config, _| {
            config.section_mut::<LocalizationConfig>().aliases.insert("de_CH", "de-CH");
        })
        .create();

    application
        .scope(async || {
            // PHP: Locales::available(), Locales::toAlias(), Locales::fromAlias()
            let available = laravel_rust_locales::available(true).await?;
            assert!(available.contains(&"de-CH".to_owned()) && !available.contains(&"de_CH".to_owned()));
            let codes = laravel_rust_locales::available(false).await?;
            assert!(codes.contains(&"de_CH".to_owned()));
            assert_eq!(laravel_rust_locales::to_alias("de_CH").await?.as_deref(), Some("de-CH"));
            assert_eq!(laravel_rust_locales::from_alias("de-CH").await?.as_deref(), Some("de_CH"));

            // An alias is accepted wherever a locale is.
            assert!(laravel_rust_locales::is_available("de-CH").await?);
            assert_eq!(laravel_rust_locales::info("de-CH").await?.code, "de_CH");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
```

Give each locale a distinct alias that is no other locale's canonical code, as PHP's documentation
asks: with the same alias for two codes, the later pair wins, and a code named like another's
alias resolves to that other locale.

`Aliases::insert` stores nothing for a code that isn't one of the 129, and returns `false` then:
an alias is only ever for a locale the project publishes.

## Cargo features

Both `laravel-rust-locales` and `laravel-rust-locales-core` enable two optional data features by
default:

| Feature | Default | What it compiles into the binary |
| --- | --- | --- |
| `http-statuses` | yes | `http_statuses` module and HTTP status helpers (`laravel-lang/http-statuses` 20.3.1, 129 locales) |
| `attributes` | yes | `attributes` module, attribute helpers and `apply_validation_labels` (`laravel-lang/attributes` 20.3.1, 129 locales) |

Disable default features to omit tables your application does not use:

```toml
[dependencies]
laravel-rust-locales = { version = "0.7", default-features = false, features = ["attributes"] }
```

## The language directory

`installed()` lists the locales whose translations are in the language directory: `resources/lang`
when that directory exists, and `lang` in the application's base path (`APP_BASE_PATH`) otherwise,
unless `lang_path` says otherwise. An entry that leads out of the base path, a link included, is
left out.
[Locales and data](locales.md#the-lists-of-the-service) says which entries count.
