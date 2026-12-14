# Cookbook

Each recipe solves one task from start to finish. They assume the provider is registered, as [Getting started](getting-started.md) shows.

## A language picker

**Goal:** show every installed locale under its native name, with the alias as the submitted value.

**Setup:** none beyond the provider. The native name is what a reader recognises whatever the
current locale is.

```rust
use laravel::container::Inject;
use laravel_rust_locales::Locales;

/// An option of the picker.
pub struct Language {
    /// The value to submit: the alias, or the canonical code when there is none.
    pub value: String,
    /// The name of the locale in its own language.
    pub label: String,
}

/// One option per installed locale, and which of them is selected.
pub async fn picker(locales: Inject<Locales>) -> (Vec<Language>, String) {
    let current = locales.current(true);
    let options = locales
        .data()
        .installed()
        .into_iter()
        .map(|locale| Language {
            value: locale.alias,
            label: locale.native,
        })
        .collect();
    (options, current)
}
```

**How it works:** `data().installed()` gives `LocaleData` values, each with `code`, `alias`,
`native` and `localized`. The current and the fallback locale are always in the list, because they
are protected. Use `localized` instead of `native` to name each language in the visitor's language.

## Switch the language of a request

**Goal:** change the locale for the rest of a request, after a visitor picked a language.

**Setup:** the locale's translations have to be in the language directory, or the locale is the
current or the fallback one; otherwise it isn't installed and `set()` does nothing.

```rust
use laravel::container::Inject;
use laravel::event::{Event, listener};
use laravel_rust_locales::{LocaleUpdated, Locales};

/// Switch to `locale` when it is installed. PHP: `Locales::set($locale)`.
pub async fn switch(locales: Inject<Locales>, locale: &str) -> laravel::Result<bool> {
    // An alias is accepted: `fr_FR` sets `fr` when that is its alias.
    Ok(locales.set(locale).await?.is_some())
}

/// Whether the switch can work. PHP: `Locales::isInstalled($locale)`.
pub fn can_switch(locales: &Locales, locale: &str) -> bool {
    locales.is_installed(locale)
}

/// Hear of every switch: the listener takes the event, and services as `Inject` arguments.
#[listener]
pub async fn record(event: Event<LocaleUpdated>) {
    // The `LocaleUpdated` that was dispatched: its fields are `locale` and `previous_locale`.
    let _ = (&event.locale, &event.previous_locale);
}
```

Register the listener with `events.listen(record)` in the application's `with_events`.

**Pitfalls:**

- The locale lasts for the request, job or command that set it, and for a job or listener
  dispatched from there. To keep it for the next visit, store the visitor's choice in the session
  and call `set()` again in a middleware.
- `set()` also dispatches the event when the locale was already the application's, as PHP does.
- The event's `previous_locale` is the locale as it was configured, before the switch.

## Names in the visitor's language

**Goal:** sort or group locales by their name in the current locale.

**Setup:** none. `LocaleNames` takes the application's aliases, which the service gives back.

```rust
use laravel::container::Inject;
use laravel_rust_locales::{LocaleNames, Locales, SortDirection};

/// Every installed locale, named in the current locale, from A to Z.
pub fn alphabetical(locales: &Locales) -> Result<Vec<String>, laravel_rust_locales::LocaleError> {
    let current = locales.current(false);
    let all = LocaleNames::new(locales.aliases()).all(&current, Some(SortDirection::Ascending))?;
    let installed = locales.installed(false);
    Ok(all
        .into_iter()
        .filter(|locale| installed.contains(&locale.code))
        .map(|locale| locale.localized)
        .collect())
}
```

**How it works:** `all()` returns the 129 `LocaleData` values of one display locale. A direction
sorts by the localized name, and names that are equal keep the order of PHP's data, as its stable
sort does. To group by the first letter, take `localized.chars().next()`. The unused `Inject`
import isn't needed here: the function takes the service, so a handler passes it on.

## Localize validation field labels

**Goal:** replace `:attribute` placeholders in `laravel::validation::Rules` errors with translated
field names for the current request's locale.

**Setup:** the default `attributes` feature must be enabled. `laravel-rust` 0.3 has no framework
translator or automatic attribute-label hook on `Rules`, so pass the field names to
`Locales::apply_validation_labels` before calling `validate`.

```rust
use laravel::Application;
use laravel::validation::{Rule, Rules, ValidationError};
use laravel_rust_locales::LocalesServiceProvider;
use serde_json::json;

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_envs([("APP_LOCALE", "fr")])
        .with_providers(|providers| {
            providers.add(LocalesServiceProvider::new());
        })
        .create();

    app.scope(async || {
        let locales = laravel_rust_locales::locales().await?;
        let rules = locales.apply_validation_labels(
            Rules::new()
                .field("first_name", [Rule::required().message("The :attribute field is required.")])
                .field("custom_code", [Rule::required().message("The :attribute field is required.")]),
            ["first_name", "custom_code"],
        );

        let input = serde_json::from_value(json!({})).unwrap();
        let Err(ValidationError::Invalid(errors)) = rules.validate(&input).await else {
            panic!("expected validation errors");
        };

        assert_eq!(errors.errors()["first_name"], ["The prénom field is required."]);
        assert_eq!(errors.errors()["custom_code"], ["The custom code field is required."]);
        Ok(())
    })
    .await
}
```

**How it works:** `apply_validation_labels` looks up each named field in `attributes::get` using
the current request's locale (falling back to `en`) and calls `Rules::label` when a translation
exists. Fields not listed in `laravel-lang/attributes` (such as `custom_code`) keep the framework's
default label.

## Localized HTTP status text for error responses

**Goal:** return translated HTTP status messages for the current request's locale.

**Setup:** the default `http-statuses` feature must be enabled. Because `laravel-rust` 0.3
hardcodes English status reasons in its default HTML error pages, use `locales.http_status_text`
(or `laravel_rust_locales::http_status`) in your response builder, `Errors::render` callback, or
custom error views.

```rust
use laravel::Application;
use laravel::http::StatusCode;
use laravel_rust_locales::LocalesServiceProvider;

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_envs([("APP_LOCALE", "de")])
        .with_providers(|providers| {
            providers.add(LocalesServiceProvider::new());
        })
        .create();

    app.scope(async || {
        let locales = laravel_rust_locales::locales().await?;
        let text = locales.http_status_text(StatusCode::NOT_FOUND);
        assert_eq!(text, Some("Nicht gefunden"));
        assert_eq!(
            laravel_rust_locales::http_status_message("Internal Server Error").await?,
            Some("Interner Serverfehler")
        );
        Ok(())
    })
    .await
}
```

**How it works:** `http_status_text` maps a `laravel::http::StatusCode` to its numeric code and
looks it up in the current request's locale, falling back to `en` when the locale is unavailable.
For unmapped custom status codes, pass the current locale to `http_statuses::code_or_unknown`.

In a synchronous `Errors::render` callback (where you cannot `.await` the crate-root helpers),
publish the resolved request locale into visible request context from your locale middleware (or a
`LocaleUpdated` listener) with `context::add("locale", locales.current(false))`, then read it in
the renderer and return a response that preserves `status`:

```rust
use laravel::context;
use laravel::errors::Errors;
use laravel::http::{IntoResponse, Json};
use laravel_rust_locales::{Locales, http_statuses};
use serde_json::json;

#[derive(Debug)]
struct MissingOrder;

impl std::fmt::Display for MissingOrder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("missing order")
    }
}

impl std::error::Error for MissingOrder {}

/// Call once per request in locale middleware (and after `locales.set(...)`).
fn record_request_locale(locales: &Locales) {
    context::add("locale", locales.current(false));
}

fn configure_errors(errors: &mut Errors) {
    errors
        .status::<MissingOrder>(404)
        .render(|_: &MissingOrder, request, status| {
            let locale = context::get::<String>("locale");
            let text = http_statuses::code_or_unknown(locale.as_deref(), status.as_u16());
            if request.expects_json() {
                return Some((status, Json(json!({ "message": text }))).into_response());
            }
            Some((status, text).into_response())
        });
}
```

## Without Laravel for Rust

**Goal:** use the same service in a program that doesn't run on the framework: a command-line tool,
a job worker, a test.

**Setup:** depend on `laravel-rust-locales-core` alone. It needs one thing from the program: where
the current locale, the fallback locale and the translations are. `LocalApplication` keeps them in
itself.

```rust
use std::sync::Arc;

use laravel_rust_locales_core::{Locale, LocaleArg, Locales, LocalApplication};

fn main() -> Result<(), laravel_rust_locales_core::LocaleError> {
    let app = Arc::new(LocalApplication::new("fr", "en", "/path/to/lang"));
    let locales = Locales::new(app.clone(), Default::default());

    assert_eq!(locales.current(false), "fr");
    assert_eq!(locales.info(Locale::French)?.native, "Français");
    assert_eq!(locales.from_alias(LocaleArg::Null).as_deref(), Some("fr"));

    // `en` is installed, because it is the fallback locale: `set()` changes `app` itself, and
    // every `Locales` on it reads the new value.
    assert_eq!(locales.set("en").map(|change| change.locale), Some("en".to_owned()));
    assert_eq!(locales.current(false), "en");
    Ok(())
}
```

**How it works:** in the core crate, `set()` changes the locale of the `Application` and returns
what changed, without an event. For a state of your own, implement the `Application` trait: four
methods, `locale`, `fallback_locale`, `lang_path` and `set_locale`.
