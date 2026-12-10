# laravel-rust-locales

Rust port of [`laravel-lang/locales`](https://github.com/Laravel-Lang/locales): the canonical code of every locale of the Laravel-Lang project, the name of each locale as every locale writes it, and a service that tells which locales are installed and protected, resolves aliases and sets the locale.

Laravel-Lang publishes translations for 129 locales, each known by a canonical code such as `fr`,
`pt_BR` or `sr_Latn_ME`. This package brings its three locale packages to Rust:

- **The codes.** [`Locale`](https://github.com/bowerbird-si/laravel-rust-locales/blob/main/docs/locales.md#the-codes)
  is an enum with one case per locale.
- **The names.** Every locale's name in every other locale: `Deutsch` in German, `Allemand` in
  French, `Німецька` in Ukrainian. The native names are one list of them.
- **The service.** Which locales the application has installed, which are protected because they
  are the current or the fallback locale, which aliases the application uses for them, and how to
  switch the locale.

The data is that of `laravel-lang/locale-list` 20.2.0, `laravel-lang/native-locale-names` 2.10.0
and `laravel-lang/locales` 20.2.0, compiled into the binary. The tests compare every list with
fixtures that the PHP packages generated.

| If you want to… | Read |
| --- | --- |
| Install the package and use it for the first time | [Getting started](getting-started.md) |
| Understand the codes, the names, the lists and the locale of a request | [Locales and names](locales.md) |
| Set the locale, the fallback, the aliases or the language directory | [Configuration](configuration.md) |
| Build a language picker, switch languages or use the names without Laravel | [Cookbook](cookbook.md) |
| Find the Rust equivalent of a PHP call | [Migrating from PHP](migrating-from-php.md) |
| Solve a problem | [Troubleshooting](troubleshooting.md) |

Community package, not affiliated with Laravel.
