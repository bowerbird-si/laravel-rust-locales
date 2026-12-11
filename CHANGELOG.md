# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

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
