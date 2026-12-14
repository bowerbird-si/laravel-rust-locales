# Locales and data

This page explains what the package gives: locale codes, locale names, HTTP status text, validation attribute names, the service lists, and the locale of a request.

## The codes

Laravel-Lang knows 129 locales, each with a canonical code. `Locale` is an enum with one case per
locale, in the order PHP declares them, and every method that asks for a locale takes a code, an
alias, a `Locale`, or the data of a locale through `LocaleArg`.

```rust
use laravel_rust_locales::{Direction, Locale, LocaleArg};

assert_eq!(Locale::French.as_str(), "fr"); // PHP: Locale::French->value
assert_eq!(Locale::French.name(), "French"); // PHP: Locale::French->name
assert_eq!(Locale::from_code("pt_BR"), Some(Locale::PortugueseBrazil)); // PHP: Locale::tryFrom()
assert_eq!(Locale::from_code("PT_BR"), None);
assert_eq!(Locale::cases().len(), 129); // PHP: Locale::cases()
assert_eq!(Locale::values()[0], "af"); // PHP: Locale::values()
assert_eq!(Direction::RightToLeft.as_str(), "rtl");

// The three kinds of argument, and PHP's `null`.
let _ = LocaleArg::from("fr_FR");
let _ = LocaleArg::from(Locale::French);
assert_eq!(LocaleArg::Null.code(), None);
assert_eq!(LocaleArg::from("fr").code(), Some("fr"));
```

A code that isn't one of the 129 is never a `Locale`: `from_code` gives `None`, where PHP's
`Locale::from()` throws. `Direction` is the other enum of the package: the writing direction of a
locale, `LeftToRight` (`ltr`) or `RightToLeft` (`rtl`).

## The names

Every locale has a name in every locale. `native::get` gives one list: the name of all 129 locales
as one display locale writes them. `_native` is the list of native names, where each locale is
named in its own language.

```rust
use laravel_rust_locales::{Locale, LocaleNames, SortBy, SortDirection, native};

fn main() -> Result<(), laravel_rust_locales::LocaleError> {
    let native = native::get(None, SortBy::None);
    assert_eq!(native.iter().find(|name| name.code == "ja").unwrap().name, "日本語");

    let ukrainian = native::get(Some("uk"), SortBy::Key);
    assert_eq!(ukrainian.iter().find(|name| name.code == "de").unwrap().name, "Німецька");

    // An unknown locale gives the native names, as PHP falls back to its default file.
    assert_eq!(native::get(Some("qwerty"), SortBy::None), native);

    // `SortBy::Value` sorts by name; equal names keep the order of the file, as PHP's stable sort does.
    let english = native::get(Some("en"), SortBy::Value);
    assert!(english.windows(2).all(|pair| pair[0].name <= pair[1].name));

    // PHP: app(LocaleNames::class)->one('de', 'fr') and ->all('de')
    let aliases = Default::default();
    let names = LocaleNames::new(&aliases);
    let french = names.one("de", "fr")?;
    assert_eq!(french.localized, "Französisch");
    assert_eq!(french.native, "Français");
    let all = names.all("de", Some(SortDirection::Ascending))?;
    assert_eq!(all.len(), 129);
    assert!(all.windows(2).all(|pair| pair[0].localized <= pair[1].localized));
    let _ = Locale::French;
    Ok(())
}
```

The lists are static: `native::get` gives back a reference into the binary, and nothing is read
from disk. `LocaleNames::one` returns a `LocaleData` with the code, the application's alias for
it, the native name and the localized name. An unknown display locale is
`LocaleError::UnknownLocale`.

## HTTP status text

The `http_statuses` module (enabled by the default `http-statuses` Cargo feature) embeds the
translated HTTP status tables of `laravel-lang/http-statuses` 20.3.1 for all 129 canonical locales:

- 78 status keys from `http-statuses.php`: `"unknownError"`, `"0"`, and 76 numeric HTTP codes from
  `"100"` to `"599"`;
- 76 English status phrases from `http-statuses.json` (for JSON translation lookups such as
  `"Not Found"`).

An empty, `"0"`, `None`, or unrecognized locale falls back to `en` (`http_statuses::DEFAULT`). An
unknown status key or phrase returns `None`; `code_or_unknown` falls back to that locale's
`"unknownError"` text.

```rust
use laravel_rust_locales::{Locale, http_statuses};

assert_eq!(http_statuses::locales().len(), 129);
assert!(http_statuses::has_locale("fr"));
assert!(!http_statuses::has_locale("fr_FR"));
assert_eq!(http_statuses::get("fr", "404"), Some("Non trouvé"));
assert_eq!(http_statuses::code(Locale::German, 418), Some("Ich bin eine Teekanne"));
assert_eq!(http_statuses::code_or_unknown("fr", 999), "Erreur inconnue");
assert_eq!(http_statuses::message("fr", "Not Found"), Some("Non trouvé"));
assert_eq!(http_statuses::code("unknown", 404), Some("Not Found"));
assert_eq!(http_statuses::all("fr").len(), 78);
assert_eq!(http_statuses::messages("fr").len(), 76);
```

On the `Locales` service, `http_status(code)`, `http_status_key(key)`, `http_status_message(phrase)`,
`http_statuses()` and the framework helper `http_status_text(StatusCode)` read the current
application locale.

## Validation attribute names

The `attributes` module (enabled by the default `attributes` Cargo feature) embeds the 127
translated validation attribute names of `laravel-lang/attributes` 20.3.1 (`validation.php`'s
`attributes` array) for all 129 canonical locales.

An empty, `"0"`, `None`, or unrecognized locale falls back to `en` (`attributes::DEFAULT`). An
unknown attribute key returns `None`.

```rust
use laravel_rust_locales::{Locale, attributes};

assert_eq!(attributes::locales().len(), 129);
assert!(attributes::has_locale("de"));
assert_eq!(attributes::get(Locale::French, "first_name"), Some("prénom"));
assert_eq!(attributes::get("de", "date_of_birth"), Some("Geburtsdatum"));
assert_eq!(attributes::get("unknown", "first_name"), Some("first name"));
assert_eq!(attributes::get("fr", "nonexistent_field"), None);
assert_eq!(attributes::all("fr").len(), 127);
```

On the `Locales` service, `attribute(key)` and `attributes()` read the current application locale,
and `apply_validation_labels(rules, fields)` attaches those localized labels to a
`laravel::validation::Rules` builder.

## The lists of the service

The service reads the application. It has four lists, each by canonical code or by alias:

| List | What it holds |
| --- | --- |
| `available()` | All 129 locales, sorted. |
| `installed()` | The locales whose translations are in the language directory, and the protected ones. |
| `uninstalled()` | The other ones. |
| `protects()` | The current locale and the fallback locale, once each. |

Which locales are installed comes from the names of the entries of the language directory:
`resources/lang` when that directory exists, and `lang` in the application's base path otherwise,
unless `lang_path` says otherwise. An entry that leads out of the base path, a link included, is
left out.

- an entry directly in it: a directory `lang/fr` or a file `lang/fr.json` installs `fr`; the name
  without its last extension counts, so `lang/sv.txt` installs `sv`;
- a JSON file one level below `vendor`: `lang/vendor/acme/nl.json` installs `nl`.

A name that starts with a dot is skipped, and so is a name that isn't a canonical code or an alias
of one. A PHP file under `vendor`, such as `lang/vendor/acme/auth.php`, doesn't count: PHP reads
only `*.json` there.

```rust
use laravel::Application;
use laravel_rust_locales::{LocalizationConfig, LocalesServiceProvider};

#[tokio::main]
async fn main() {
    let lang = std::env::temp_dir().join("laravel-rust-locales-docs/installed");
    let _ = std::fs::remove_dir_all(&lang);
    std::fs::create_dir_all(lang.join("fr")).unwrap();
    std::fs::create_dir_all(lang.join("vendor/acme")).unwrap();
    std::fs::write(lang.join("de.json"), "{}").unwrap();
    std::fs::write(lang.join("vendor/acme/nl.json"), "{}").unwrap();
    std::fs::write(lang.join("xx.json"), "{}").unwrap();
    std::fs::write(lang.join(".hidden.json"), "{}").unwrap();

    let application = Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_providers(|providers| {
            providers.add(LocalesServiceProvider::new());
        })
        .with_config(move |config, _| {
            config.section_mut::<LocalizationConfig>().lang_path = Some(lang.clone());
        })
        .create();

    application
        .scope(async || {
            // de, fr and nl come from the directory; en is the current and the fallback locale.
            assert_eq!(
                laravel_rust_locales::installed(false).await?,
                vec!["de".to_owned(), "en".to_owned(), "fr".to_owned(), "nl".to_owned()]
            );
            assert_eq!(laravel_rust_locales::uninstalled(false).await?.len(), 125);
            assert_eq!(laravel_rust_locales::protects(false).await?, vec!["en".to_owned()]);
            assert!(laravel_rust_locales::is_installed("fr").await?);
            assert!(!laravel_rust_locales::is_installed("xx").await?);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
```

## The locale of a request

The service reads the current locale and the fallback locale from the configuration, `APP_LOCALE`
and `APP_FALLBACK_LOCALE`. `current()` gives the current locale when the project publishes it, and
the fallback locale otherwise; `fallback()` gives `en` when the fallback locale isn't published
either.

`set()` changes the locale of the current request, job or command only, when the locale is
installed, and dispatches a `LocaleUpdated` event. A job or listener dispatched from there starts
with the same locale, as the framework copies the context into it; the next request starts with
the configured locale again. PHP sets the locale of the whole process, which serves one request; a
Rust server answers many at once, so one value for the process would leak one request's language
into the others.

```rust
use laravel::Application;
use laravel_rust_locales::{LocaleUpdated, LocalesServiceProvider};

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
            let locales = laravel_rust_locales::locales().await?;
            // Nothing is installed in a fresh application, so nothing changes.
            assert_eq!(locales.set("fr").await?, None::<LocaleUpdated>);
            assert_eq!(locales.current(false), "en");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
```

[Cookbook](cookbook.md) shows the switch with an installed locale and the listener, and
[Configuration](configuration.md) the settings.
