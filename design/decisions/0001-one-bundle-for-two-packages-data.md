# 0001: One bundle for two packages' data

Date: 2026-12-10.

## Context

`laravel-lang/locales` returns the objects of `laravel-lang/locale-names`: a code, an alias, a
native name and a localized name. That package ships 130 files, one per display locale, each row
holding the native name and the name in the display locale. `laravel-lang/native-locale-names`
ships the same 130 files as plain maps from code to name, where `_native` is the native name and
every other file names every locale in one display locale.

## Decision

Embed only the `native-locale-names` files, and build every `LocaleData` from them: `native` is
the `_native` file's name and `localized` is the display locale's. `scripts/embed-data` stops when
the installed `locale-names` package disagrees with that rule, and the core tests compare the
result with fixtures PHP generated from `locale-names` itself, for every display locale.

## Consequences

One bundle of 97 KB instead of two, one source to re-pin, and no way for the two to drift apart
inside the crate. If a future `locale-names` release adds a row that isn't one of the two names,
the script stops and the bundle grows a second file.
