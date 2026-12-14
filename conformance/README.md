# Conformance

PHP is the oracle. The pinned PHP project in `php/` runs every case through the Laravel-Lang
packages and writes the results to `fixtures/`. The tests compare the package's output with those
fixtures and name the case's id when one differs.

```text
conformance/
├── php/            the Composer project: laravel-lang/locales 20.3.1, laravel-lang/locale-list 20.3.1,
│                   laravel-lang/locale-names 20.3.1, laravel-lang/http-statuses 20.3.1,
│                   laravel-lang/attributes 20.3.1, laravel-lang/library 20.3.1,
│                   laravel-lang/publisher 20.3.1 and laravel-lang/native-locale-names 2.10.0, with
│                   laravel/framework v13.45.0, pinned by composer.lock
│   ├── generate.php  writes every fixture; the cases are the calls it makes
│   └── lang/        the language directory of each scenario, built for a run (never committed)
├── fixtures/       PHP's output, generated and committed, never edited by hand
└── generate.sh     the regeneration command named in parity.toml
```

## The fixtures

Every case is an object with an `"id"`. A `.jsonl` file holds one case per line, for the sweeps
over the 130 files and the 129 locales; a `.json` file holds one pretty-printed document whose
`cases` are the rows of one section. A case that may fail is an outcome: `ok` and `value`, or
`ok: false` with the class and message of PHP's exception.

| File | What PHP did |
| --- | --- |
| `inventory.json` | Every public method and public property the three packages declare. No cases. |
| `manifest.json` | Where the fixtures came from: PHP, the packages, the upstream commits. No cases. |
| `list.json` | `Locale` and `Direction`: their cases, `from()` and `tryFrom()`. |
| `native.jsonl` | `LocaleNames::get()` for every display locale, in each of the three sort orders. |
| `native.json` | The same with an empty, an unknown, an upper-case and a path-like locale; a changed default; what `Path`, `Arr` and `Filesystem` do. |
| `names.jsonl` | `LocaleNames::all()` for every display locale, keyed and in both sorted orders. |
| `names.json`, `names_aliases.json` | `LocaleNames::one()` and `all()` by code, alias and enum, with and without aliases, and their errors. |
| `locales.jsonl` | The `Locales` service in thirteen applications (no files, files in `lang/`, aliases, unknown current locale, no fallback, every locale installed, locale `"0"`, overlapping/shadowed/numeric/native aliases), every method on each, and sweeps of `isAvailable()`, `isInstalled()`, `isProtected()` and `set()` over every locale. |
| `normalize.json` | `Locales::acceptsInput()` and `Locales::normalize()` on every kind of value. |
| `http_statuses.jsonl` | Published `http-statuses.php` (code-keyed) and JSON (phrase-keyed) HTTP status tables for every locale. |
| `http_statuses.json` | HTTP status locales, keys, message keys, lookups, fallback to `en`, and missing-key cases. |
| `attributes.jsonl` | Published `validation.php` `attributes` table for every locale. |
| `attributes.json` | Validation attribute locales, keys, lookups, fallback to `en`, and missing-key cases. |

**A case is one object with an `"id"`, in any fixture file but `inventory.json` and
`manifest.json`.** `parity.toml` gives that number as `[fixtures] count`, and `manifest.json`
repeats it as `cases`.

A case id names its parts separated by colons: `native:<display locale>:<sort>`,
`names:one:<display locale>:<locale>`, `locales:<scenario>:<method>:<input>`. In `locales.jsonl`
a sweep case is `locales:<scenario>:<method>:enum:<code>` or `:string:<code>`.

## Regenerate

Regenerate in the pinned image (`[environment] image` in `parity.toml`), then compare:

```sh
scripts/kit parity regenerate
scripts/kit parity check     # fails if the committed fixtures differ from what PHP generates
```

Without Docker, `scripts/kit parity regenerate --local` runs the PHP on this machine; commit what
the pinned image produced, as CI's `kit parity check` compares against that.

Never edit a fixture by hand. The php-parity skill describes diffs and differences from PHP.

## Rebuild the data

The core crate embeds the names. After a re-pin, rebuild the bundle and the `Locale` enum from
the packages Composer installed, then commit them with the fixtures:

```sh
conformance/generate.sh     # installs the pinned packages into conformance/php/vendor/
scripts/embed-data          # rewrites crates/laravel-rust-locales-core/data/ and src/locale_list.rs
```
