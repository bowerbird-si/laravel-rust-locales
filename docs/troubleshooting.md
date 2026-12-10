# Troubleshooting

Each entry is a symptom, its cause and its fix.

## `set()` does nothing

**Symptom:** `locales.set("fr").await?` returns `None`, and `current()` hasn't changed.

**Cause:** the locale isn't installed. `set()` changes the locale only when translations of it are
in the language directory, or it is the current or the fallback locale.

**Fix:** add `lang/fr` or `lang/fr.json`, check with `is_installed("fr").await?`, or set
`APP_LOCALE`. See [Configuration](configuration.md#the-language-directory).

## The locale is back to `APP_LOCALE` in the next request

**Symptom:** after `set()`, the next request gives the configured locale again.

**Cause:** the locale lasts for the request, job or command that set it. A Rust server answers many
requests at once, so the package keeps one locale per request, where PHP has one per process.

**Fix:** that is by design. Store the visitor's choice in the session and call `set()` in a
middleware on every request. See [Switch the language of a request](cookbook.md#switch-the-language-of-a-request).

## A file in `lang` doesn't count as installed

**Symptom:** `installed()` leaves out a locale whose file is in the language directory.

**Cause:** one of three things. The name starts with a dot. The name isn't a canonical code or an
alias of one, as `fr-FR` is not when the alias wasn't configured. Or the file is deeper than the
service reads: only entries directly in the directory and `*.json` files one level below `vendor`
count.

**Fix:** rename the entry to the code or to a configured alias, or move it. The name without its
last extension counts, so `fr.json.bak` installs `fr.json`, which is no locale.

## `info()` fails with `Unknown locale`

**Symptom:** `info("de-DE").await?` gives `LocaleError::UnknownLocale`.

**Cause:** `de-DE` is neither a canonical code nor one of the application's aliases. Codes are
case-sensitive: `de_DE` and `DE` aren't locales either.

**Fix:** use the canonical code `de`, or add the alias in `LocalizationConfig`:
`aliases.insert("de_CH", "de-CH")` for a code that has none. See [Aliases](configuration.md#aliases).

## The helpers panic outside the application

**Symptom:** `current(true).await` panics with a message that names `laravel::resolve`.

**Cause:** the helpers read the service from the container of the current request, job or command,
and the call ran outside the application: in a task spawned with `tokio::spawn`, or before the
application runs.

**Fix:** run the code inside the application. Spawn with `laravel::task::spawn`, which carries the
context, or run it in `Application::scope`. Outside an application altogether, use the core crate
with `LocalApplication`; see [Without Laravel for Rust](cookbook.md#without-laravel-for-rust).
