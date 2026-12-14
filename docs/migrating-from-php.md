# Migrating from PHP

This page maps each call of the PHP packages to Rust, for code moving from `laravel-lang/locales`, `laravel-lang/locale-list`, `laravel-lang/native-locale-names`, `laravel-lang/http-statuses` and `laravel-lang/attributes`. It ends with every deliberate difference.

## Calls

The service is `Locales`. Inject it with `Inject<Locales>`, or call the helper of the same name in the crate's root, which is `async` and returns a `Result`.

| PHP | Rust |
| --- | --- |
| `Locale::French->value` | `Locale::French.as_str()` |
| `Locale::French->name` | `Locale::French.name()` |
| `Locale::tryFrom('pt_BR')` | `Locale::from_code("pt_BR")` |
| `Locale::from('pt_BR')` | `"pt_BR".parse::<Locale>()` |
| `Locale::cases()` | `Locale::cases()` |
| `Locale::values()` | `Locale::values()` |
| `Locale::collection()` | `Locale::values()` |
| `Locale::collection(false)` | `Locale::cases()` |
| `Direction::LeftToRight->value` | `Direction::LeftToRight.as_str()` |
| `LocaleNames::get($locale, $sortBy)` | `native::get(locale, sort)` |
| `LocaleNames::get()` | `native::get(None, SortBy::None)` |
| `LocaleNames::get(Locale::French, SortBy::Key)` | `native::get(Some("fr"), SortBy::Key)` |
| `LocaleNames::$default = 'en'` | `native::get_or("en", locale, sort)` |
| `app(LocaleNames::class)->one($for, $locale)` | `LocaleNames::new(&aliases).one(for, locale)?` |
| `app(LocaleNames::class)->all($for, $direction)` | `LocaleNames::new(&aliases).all(for, direction)?` |
| `Locales::available()` | `available(true).await?`, or `locales.available(true)` |
| `Locales::installed(false)` | `installed(false).await?` |
| `Locales::uninstalled()` | `uninstalled(true).await?` |
| `Locales::protects()` | `protects(true).await?` |
| `Locales::current()` | `current(true).await?` |
| `Locales::fallback()` | `fallback(true).await?` |
| `Locales::isAvailable($locale)` | `is_available(locale).await?` |
| `Locales::isInstalled($locale)` | `is_installed(locale).await?` |
| `Locales::isProtected($locale)` | `is_protected(locale).await?` |
| `Locales::info('fr')` | `info("fr").await?` |
| `Locales::info()` | `info(LocaleArg::Null).await?` |
| `Locales::set($locale)` | `locales.set(locale).await?` |
| `Locales::fromAlias($locale)` | `from_alias(locale).await?` |
| `Locales::toAlias($locale)` | `to_alias(locale).await?` |
| `Locales::data()->installed()` | `locales.data().installed()` |
| `Locales::data()->available()`, `->uninstalled()`, `->protects()` | the same names on `locales.data()` |
| `Locales::data()->current()`, `->fallback()` | the same names on `locales.data()` |
| `Locales::normalize($value)` | `LocaleArg::code()` |
| `config('localization_main.aliases')` | `LocalizationConfig.aliases` |
| `__('http-statuses.404', [], 'fr')` | `http_statuses::get("fr", "404")` or `http_statuses::code("fr", 404)` |
| `__('http-statuses.404')` | `http_status(404).await?` or `locales.http_status(404)` |
| `__('http-statuses.unknownError', [], 'fr')` | `http_statuses::get("fr", "unknownError")` or `http_statuses::code_or_unknown("fr", code)` |
| `__('Not Found', [], 'fr')` | `http_statuses::message("fr", "Not Found")` |
| `__('Not Found')` | `http_status_message("Not Found").await?` or `locales.http_status_message("Not Found")` |
| `__('validation.attributes.first_name', [], 'fr')` | `attributes::get("fr", "first_name")` |
| `__('validation.attributes.first_name')` | `attribute("first_name").await?` or `locales.attribute("first_name")` |
| Automatic `validation.php` attribute labels | `locales.apply_validation_labels(rules, ["first_name", ...])` |

A few of them, side by side:

```php
// PHP
use LaravelLang\Locales\Facades\Locales;
use LaravelLang\NativeLocaleNames\LocaleNames;

$installed = Locales::installed();
$info = Locales::info('fr');           // LaravelLang\LocaleNames\LocaleData
$names = LocaleNames::get(Locale::French, SortBy::Key);
```

```rust
use laravel::container::Inject;
use laravel_rust_locales::{Locale, LocaleArg, Locales, LocaleNames, SortBy, native};

async fn php_calls(locales: Inject<Locales>) -> Result<(), laravel_rust_locales::LocaleError> {
    let installed = locales.installed(true);
    let info = locales.info("fr")?;
    let names = native::get(Some(Locale::French.as_str()), SortBy::Key);
    assert_eq!(installed.len(), locales.data().installed().len());
    assert_eq!(names.len(), 129);
    assert_eq!(info.alias, locales.to_alias("fr").unwrap_or_default());
    let _ = LocaleArg::Null;
    let _ = LocaleNames::new(locales.aliases()).one("de", "fr")?;
    Ok(())
}
```

## Arguments

- PHP's union type `Locale|LocaleData|string|null` is `LocaleArg`. A `&str`, a `Locale` and a
  `&LocaleData` convert on their own; `null` is `LocaleArg::Null`.
- PHP's boolean argument `$aliased` stays one argument: `available(true)` gives aliases, and
  `available(false)` canonical codes.
- A method that answers `null` in PHP returns `Option`. A method that throws returns `Result`
  with `LocaleError::UnknownLocale`, whose message is PHP's: `Unknown locale: qwerty`.

## Differences from PHP

Every difference is `diverged` in `parity.toml`, and the README lists them.

- **The locale is set for one request.** `Locales::set()` changes the locale of the current
  request, job or command, in the context, and dispatches `LocaleUpdated`. A job or listener
  dispatched from there starts with the same locale. PHP changes the locale of the whole process.
- **No reload.** `Locales::reload()` forgets the translator; there is none to forget, and the names
  are already in memory.
- **Manual validation and error-page wiring.** `laravel-rust` 0.3 has no framework translator, no
  global validation attribute-label hook, and no localized HTTP error-page status reason hook. Call
  `locales.apply_validation_labels(rules, fields)` to apply translated `:attribute` labels and
  `locales.http_status_text(status)` in custom error renderers or views.
- **No `acceptsInput()`.** The argument has the type `LocaleArg`, so every argument is accepted.
- **No file helpers.** `Path::resolve()`, `Path::exists()`, `Filesystem::load()` and
  `Filesystem::store()` have no file to work on. An empty or unknown locale gives the default list
  in both; a path in the locale, such as `../data/en`, gives the default list here and reaches
  another file in PHP.
- **No `Arr` helpers.** `Arr::sort()`, `Arr::ksort()` and `Arr::sortBy()` wrap PHP's sort functions
  for any array. Rust slices sort themselves, and `SortBy` orders the names.
- **Any language directory.** `installed()` leaves out an entry that leads out of the project
  root, a link included: PHP throws a `SourcePathException` for it, because its filesystem helper
  also writes there, and this package opens no file.
- **A missing row is an error.** `LocaleNames::one()` with a locale that has no row makes PHP read
  an undefined array key (a warning, which Laravel turns into an exception). The port returns
  `LocaleError::UnknownLocale`.
- **Missing status and attribute keys return `None`.** Laravel's `Translator::get()` echoes the
  missing key (`"http-statuses.999"`, `"Not A Real Status"`, `"validation.attributes.unknown"`).
  The Rust lookup functions return `Option<&'static str>` (`None` when the key is absent), and
  `http_statuses::code_or_unknown` falls back to the locale's `unknownError` text.
- **Standalone status and attribute lookups fall back to `en`.** Laravel's `Translator::get()` uses
  the application's current locale for `null`, `""` and `"0"` and its configured `fallback_locale`
  for unknown locales in PHP files, while JSON lookups return the English phrase. The standalone
  `http_statuses` and `attributes` functions have no application state and fall back to `en`; the
  `Locales` service methods (including `http_status_message`) always resolve through the
  application's current and fallback locales.
- **An alias for an unknown code is refused.** `Aliases::insert` stores nothing for a code that
  isn't one of the 129 and returns `false`; PHP has no such check.
- **A default without names gives an empty list.** `native::get_or` gives an empty list where PHP
  throws a `TypeError`.
- **Aliases with no consistent order.** Aliases such as `"2"`, `"10"` and `"1a"` have no order
  PHP's `sort()` defines; the port's lists keep the same values in another order, where Rust's
  sort would panic.

## Traps

- `Locale::from_code()` is case-sensitive, like `Locale::tryFrom()`: `FR` is not a locale.
- `""` and `"0"` are no locales in PHP, and `LocaleArg::Code("")` and `LocaleArg::Code("0")` are
  none here: they are never available and never installed.
- `installed()` reads the directory when it is called. A file added at runtime counts at the next
  call.
- The lists are sorted with PHP's `sort()`, which compares two numeric strings as numbers. An alias
  such as `"10"` sorts after `"9"`.
