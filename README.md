# laravel-rust-locales

<!-- kit:badges -->
[![CI](https://img.shields.io/github/actions/workflow/status/bowerbird-si/laravel-rust-locales/ci.yml?branch=main&style=flat&logo=githubactions&logoColor=white&label=CI)](https://github.com/bowerbird-si/laravel-rust-locales/actions/workflows/ci.yml) [![status: alpha](https://img.shields.io/badge/status-alpha-orange?style=flat)](#status-and-licence) [![crates.io](https://img.shields.io/crates/v/laravel-rust-locales?style=flat&logo=rust&label=crates.io)](https://crates.io/crates/laravel-rust-locales) [![docs.rs](https://img.shields.io/docsrs/laravel-rust-locales?style=flat&logo=docsdotrs&label=docs.rs)](https://docs.rs/laravel-rust-locales) [![PHP parity: full](https://img.shields.io/badge/parity-full%20%C2%B7%204%2C147%20fixtures-brightgreen?style=flat&logo=php)](#php-parity) [![MSRV 1.99](https://img.shields.io/badge/MSRV-1.99-blue?style=flat&logo=rust)](#compatibility) [![unsafe forbidden](https://img.shields.io/badge/unsafe-forbidden-brightgreen?style=flat&logo=rust)](https://github.com/bowerbird-si/laravel-rust-locales/blob/main/crates/laravel-rust-locales/src/lib.rs)
<!-- /kit:badges -->

Rust port of [`laravel-lang/locales`](https://github.com/Laravel-Lang/locales),
[`laravel-lang/locale-list`](https://github.com/Laravel-Lang/locale-list) and
[`laravel-lang/native-locale-names`](https://github.com/Laravel-Lang/native-locale-names): the
canonical code of every locale the Laravel-Lang project publishes, the name of each locale as every
locale writes it, and a service that tells which locales are installed and protected, resolves
aliases and sets the locale. It runs on Laravel for Rust and on plain Rust. The names are compiled
into the binary, and the tests compare every list with fixtures that the PHP packages generate.

## Quick start

```toml
[dependencies]
laravel-rust-locales = "0.2"
```

```rust
//! Quick start: the README shows this program, and CI builds and runs it.
//!
//! The names need no application. The service needs one: this program uses the application of
//! the core crate, which keeps its locale in itself; in a Laravel for Rust application the
//! provider registers the service.

use std::sync::Arc;

use laravel_rust_locales::{CoreLocales, Locale, LocaleArg, LocaleNames, LocalApplication, SortBy, native};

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
    println!("{}: {}, in Dutch {}", japanese.code, japanese.native, japanese.localized);

    // The service: Dutch with an English fallback, and no translations installed.
    let app = Arc::new(LocalApplication::new("nl", "en", "/path/to/lang"));
    let locales = CoreLocales::new(app, Default::default());
    println!("Current: {}, fallback: {}", locales.current(true), locales.fallback(true));
    println!("{} locales are available", locales.available(false).len());
    let current = locales.info(LocaleArg::Null)?;
    println!("The current locale calls itself {}", current.native);
    println!("Installed: {}", locales.installed(true).join(", "));

    Ok(())
}
```

This is [`crates/laravel-rust-locales/examples/quickstart.rs`](https://github.com/bowerbird-si/laravel-rust-locales/blob/main/crates/laravel-rust-locales/examples/quickstart.rs);
CI runs it. It prints that German is `Allemand` in French, that Japanese is `日本語` and `Japans`
in Dutch, and that of 129 locales the current one (`nl`) and the fallback (`en`) are the installed
ones when the language directory has no translations.

In a Laravel for Rust application, register the provider and inject the service:

```rust
use laravel::Application;
use laravel::container::Inject;
use laravel_rust_locales::{Locales, LocalesServiceProvider};

fn app() -> laravel::foundation::ApplicationBuilder {
    Application::configure().with_providers(|providers| {
        providers.add(LocalesServiceProvider::new());
    })
}

/// Every installed locale with its native name: the options of a language picker.
async fn picker(locales: Inject<Locales>) -> Vec<String> {
    locales.data().installed().iter().map(|locale| locale.native.clone()).collect()
}

/// Switch the language of this request, when the locale is installed.
async fn switch(locales: Inject<Locales>, locale: &str) -> laravel::Result<bool> {
    Ok(locales.set(locale).await?.is_some())
}
```

The [guide](https://github.com/bowerbird-si/laravel-rust-locales/blob/main/docs/index.md) covers the
names, the lists, the aliases and the event.

## PHP parity

<!-- kit:parity -->
Follows [laravel-lang/locales](https://github.com/Laravel-Lang/locales) 20.2.0 (commit `bb32600286b8`).

| Parity level | Abilities | Covered | Diverged | Planned | PHP fixtures | Last verified |
| --- | --- | --- | --- | --- | --- | --- |
| full | 45 | 38 | 7 | 0 | 4,147 | 2026-12-11 |

Fixtures are generated by PHP itself: PHP 8.5, laravel-lang/config 20.2.0, laravel-lang/exceptions 20.2.0, laravel-lang/filesystem 20.2.0, laravel-lang/library 20.2.0, laravel-lang/locale-list 20.2.0, laravel-lang/locale-names 20.2.0, laravel-lang/locales 20.2.0, laravel-lang/native-locale-names 2.10.0, laravel/framework v13.45.0.

Every ability is listed in [`parity.toml`](https://github.com/bowerbird-si/laravel-rust-locales/blob/main/parity.toml), with the tests that cover it or the reason it differs.
<!-- /kit:parity -->

## Differences from PHP

Every deliberate difference is listed here and in [`parity.toml`](https://github.com/bowerbird-si/laravel-rust-locales/blob/main/parity.toml).

PHP builds the names and the lists from files. The port compiles them into the binary, so four
groups of helpers have nothing to do:

- **No files to resolve, read or write.** PHP's `Path::resolve()`, `Path::exists()`,
  `Filesystem::load()` and `Filesystem::store()` find, read and write the package's JSON files. An
  empty or unknown locale gives the default list in both. A path in the locale, such as
  `LocaleNames::get('../data/en')`, reaches another file in PHP and gives the default list here.
- **No sort helpers for other arrays.** `Arr::sortBy()`, `Arr::sort()` and `Arr::ksort()` wrap
  PHP's `asort()` and `ksort()` for any array. Rust slices sort themselves; `SortBy` gives the
  same three orders to the names.
- **Nothing to reload.** `Locales::reload()` forgets the application's translator, and the framework
  has none. The names are already in memory.
- **No check of the input type.** `Locales::acceptsInput()` says whether an untyped value is one of
  the four types the service takes. In Rust the argument has the type `LocaleArg`, so every
  argument is accepted; `LocaleArg::code()` is `Locales::normalize()`.

Four come from Rust and from the framework:

- **The locale is set for one request.** `Locales::set()` changes the locale of the whole PHP
  process, which serves one request. `Locales::set()` here changes the locale of the current
  request, job or command, in the context, and dispatches the same `LocaleUpdated` event. A job or
  listener dispatched from there starts with the same locale, as the framework copies the context
  into it; the next request starts with `APP_LOCALE` again. Outside the application, in a task
  spawned with `tokio::spawn`, nothing is set and `None` comes back.
- **No facade.** `Locales::available()` becomes `laravel_rust_locales::available().await?`, or
  `locales.available()` on the injected service.
- **`null` is spelled.** PHP's methods take `null` for the current locale or for none; here that is
  `LocaleArg::Null`, and `&str`, `Locale` and `&LocaleData` convert on their own.
- **A missing row is an error.** `LocaleNames::one()` with a locale that has no row makes PHP read
  an undefined array key, a warning that Laravel turns into an exception. The port returns
  `LocaleError::UnknownLocale`.

One is a check PHP makes for a filesystem that also writes:

- **Any language directory.** `Locales::installed()` throws a `SourcePathException` for an entry
  of the language directory that leads out of the project root, and for a language directory of
  its own outside that root, because PHP's filesystem helper also writes there. The port leaves
  such an entry out and lists the rest, opens no file, and takes a language directory wherever
  the application puts it.

Two are about a configuration PHP doesn't check:

- **An alias for an unknown code is refused.** `Aliases::insert` stores nothing for a code that
  isn't one of the 129 and returns `false`. PHP has no such check; there such a pair can make a
  locale unavailable, or put it in a list twice.
- **A default without names gives an empty list.** `native::get_or` with a default that has no
  names gives an empty list; PHP throws a `TypeError` there.

One is a limit of PHP's own sort:

- **Aliases with no consistent order.** PHP's `sort()` compares two numbers as numbers and any
  other two strings as text, so aliases such as `"2"`, `"10"` and `"1a"` have no order it defines:
  its answer comes from its own sort algorithm. The port's lists keep the same values, in another
  order, where Rust's sort would panic.

Getters drop PHP's `get` prefix, and [Migrating from PHP](https://github.com/bowerbird-si/laravel-rust-locales/blob/main/docs/migrating-from-php.md) maps every call.

## Installation and configuration

```toml
[dependencies]
laravel-rust-locales = "0.2"
```

Code that doesn't use Laravel for Rust can depend on `laravel-rust-locales-core` the same way: the
same data and the same service, on an application of its own.

Register `LocalesServiceProvider` in the application's providers. It reads two variables:
`APP_LOCALE` and `APP_FALLBACK_LOCALE`, both `en` by default. The aliases go in the configuration:

```rust
use laravel::Application;
use laravel_rust_locales::{LocalizationConfig, LocalesServiceProvider};

let _builder = Application::configure()
    .with_providers(|providers| {
        providers.add(LocalesServiceProvider::new());
    })
    .with_config(|config, _| {
        // PHP: 'aliases' => ['de_CH' => 'de-CH']
        config.section_mut::<LocalizationConfig>().aliases.insert("de_CH", "de-CH");
    });
```

[Configuration](https://github.com/bowerbird-si/laravel-rust-locales/blob/main/docs/configuration.md)
lists every setting, the aliases, and how the installed locales are found.

## Compatibility

<!-- kit:compatibility -->
| Crate | Framework | Lowest supported | Latest tested | MSRV |
| --- | --- | --- | --- | --- |
| `laravel-rust-locales` | `laravel-rust` 0.3 | 0.3.0 | 0.3.0 | 1.99 |
| `laravel-rust-locales-core` | none | — | — | 1.99 |
<!-- /kit:compatibility -->

<!-- kit:counts -->
22 tests · 4,147 PHP fixtures (counted by `kit readme`)
<!-- /kit:counts -->

<!-- kit:related -->
## Related packages

- [`laravel-go-locales`](https://github.com/bowerbird-si/laravel-go-locales): the Go version of this package.
<!-- /kit:related -->

## Contributing

Issues and pull requests are welcome, of any size: bug reports, failing test cases, docs fixes, new
features. Contributions written with AI coding agents are welcome too; please say what you checked. Run
`scripts/kit ci` before opening a pull request, and see [CONTRIBUTING.md](CONTRIBUTING.md). If you aren't
sure, open an issue first.

## Credits

Based on [`laravel-lang/locales`](https://github.com/Laravel-Lang/locales) 20.2.0,
[`laravel-lang/locale-list`](https://github.com/Laravel-Lang/locale-list) 20.2.0 and
[`laravel-lang/native-locale-names`](https://github.com/Laravel-Lang/native-locale-names) 2.10.0,
all MIT, which supply the API and all of the data, and on the `LocaleData` objects of
[`laravel-lang/locale-names`](https://github.com/Laravel-Lang/locale-names) 20.2.0. Their licence
notices are in [NOTICE](NOTICE).

## Status and licence

<!-- kit:licence -->
Licence: [MIT](LICENSE).
<!-- /kit:licence -->

Maintenance status: active.

Community package, not affiliated with Laravel.
