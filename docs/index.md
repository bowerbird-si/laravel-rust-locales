# laravel-rust-locales

Rust port of [`laravel-lang/locales`](https://github.com/Laravel-Lang/locales), [`laravel-lang/http-statuses`](https://github.com/Laravel-Lang/http-statuses) and [`laravel-lang/attributes`](https://github.com/Laravel-Lang/attributes) for Laravel for Rust.

Laravel-Lang publishes translations for 129 locales, each known by a canonical code such as `fr`,
`pt_BR` or `sr_Latn_ME`. This package brings five Laravel-Lang data and locale packages to Rust:

- **The codes.** [`Locale`](locales.md#the-codes) is an enum with one case per locale.
- **The names.** Every locale's name in every other locale: `Deutsch` in German, `Allemand` in
  French, `Німецька` in Ukrainian. The native names are one list of them.
- **HTTP status text.** Translated reason phrases for 78 status keys and 76 English status phrases
  across all 129 locales (`http_statuses`), behind the default `http-statuses` feature.
- **Validation attributes.** Translated form field names for 127 common validation attributes
  across all 129 locales (`attributes`), behind the default `attributes` feature.
- **The service.** Which locales the application has installed, which are protected because they
  are the current or the fallback locale, which aliases the application uses for them, and how to
  switch the locale and look up status text and attribute labels for the current request.

The data is that of `laravel-lang/locale-list` 20.3.1, `laravel-lang/native-locale-names` 2.10.0,
`laravel-lang/locales` 20.3.1, `laravel-lang/http-statuses` 20.3.1, `laravel-lang/attributes`
20.3.1 and `laravel-lang/library` 20.3.1, compiled into the binary. The tests compare every table
with fixtures that the PHP packages generated.

| If you want to… | Read |
| --- | --- |
| Install the package and use it for the first time | [Getting started](getting-started.md) |
| Understand the codes, names, HTTP status texts, validation attributes and lists | [Locales and data](locales.md) |
| Set the locale, fallback, aliases, language directory or Cargo features | [Configuration](configuration.md) |
| Build a language picker, localize validation labels or HTTP error pages, or run without Laravel | [Cookbook](cookbook.md) |
| Find the Rust equivalent of a PHP call | [Migrating from PHP](migrating-from-php.md) |
| Solve a problem | [Troubleshooting](troubleshooting.md) |

Community package, not affiliated with Laravel.
