# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.7.0] - 2026-12-30

### Changed

- **Breaking:** Locale switches now affect Laravel translations in the same request by default.

### Migration from 0.6

Before, changing the translator left the locale service unchanged. After upgrading, use one switch.

After `locales.set("fr").await?`, `laravel::lang::locale()` returns `"fr"`.
Calling `laravel::lang::set_locale("en")` also changes `locales.current(false)`.
The package checks installed languages on a switch. Laravel can select any language.
A different default set in the package keeps the two languages separate. In that case,
use both setters or move the default to the application to share one language.

## [0.6.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.5
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-locales = "0.5"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-locales = "0.6"
```

If you use only `laravel-rust-locales-core`, update it to `"0.6"`. The core crate remains independent of Laravel.

## [0.5.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.4

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-locales = "0.4"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-locales = "0.5"
```

If you use only `laravel-rust-locales-core`, update it to `"0.5"`. The core crate remains independent of Laravel.

## [0.4.0] - 2026-12-17

Requires `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `laravel-rust` 0.4 (was 0.3).

### Migration from 0.3

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-locales = "0.3"
```

After:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-locales = "0.4"
```

If you use only `laravel-rust-locales-core`, update it to `"0.4"`. The core crate remains independent of Laravel.

## [0.3.0] - 2026-12-14

### Added

- `http_statuses` module (behind the default `http-statuses` feature): translated HTTP status text
  for 78 status keys and 76 English status phrases across all 129 canonical locales in published
  `ksort()` order, with fallback to `en`, generated from `laravel-lang/http-statuses` 20.3.1 and
  `laravel-lang/library` 20.3.1.
- `attributes` module (behind the default `attributes` feature): 127 translated validation
  attribute names across all 129 canonical locales in published `ksort()` order, with fallback to
  `en`, generated from `laravel-lang/attributes` 20.3.1 and `laravel-lang/library` 20.3.1.
- Current-locale methods on `Locales` (`http_status`, `http_status_key`, `http_status_message`,
  `http_statuses`, `attribute`, `attributes`), Laravel adapter helpers (`http_status_text`,
  `apply_validation_labels`, and async crate-root helpers), and 426+ new PHP parity fixtures
  (4,582 total) covering every locale.

### Changed

- Upgraded the package kit pin to `v0.3.23` and aligned the `laravel-lang/*` 20.x oracle pin to
  `20.3.1` (existing `locales`, `locale-list`, `locale-names` and `native-locale-names` outputs are
  unchanged).

## [0.2.0] - 2026-12-11

Requires `laravel-rust` 0.3 (was 0.2).

### Changed

- **Breaking:** requires `laravel-rust` 0.3 (was 0.2).

### Migration from 0.1

Update both dependencies in `Cargo.toml`, keeping any existing feature flags.

Before:

```toml
[dependencies]
laravel-rust = "0.2"
laravel-rust-locales = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.3"
laravel-rust-locales = "0.2"
```

## [0.1.0] - 2026-12-11

### Added

- `Locale`: the enum of every locale of the Laravel-Lang project, with its code, its name and a
  lookup by code. A port of `laravel-lang/locale-list` 20.2.0.
- `native::get`: the name of every locale as every locale writes it, in three sort orders. A port
  of `laravel-lang/native-locale-names` 2.10.0.
- `LocaleNames::one` and `LocaleNames::all`: a locale with its code, alias, native name and
  localized name. The objects of `laravel-lang/locale-names` 20.2.0.
- `Locales`: the service of `laravel-lang/locales` 20.2.0, with and without Laravel for Rust. It
  lists the available, installed, uninstalled and protected locales, resolves aliases, names the
  current locale and sets it.
- `LocalesServiceProvider`, `LocalizationConfig` and the `LocaleUpdated` event for Laravel for
  Rust, with a helper for each method of the `Locales` facade.
