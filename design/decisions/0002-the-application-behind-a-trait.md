# 0002: The application behind a trait, and a locale per request

Date: 2026-12-10.

## Context

PHP's `MainService` reads the application from the container: `app()->getLocale()`,
`app()->getFallbackLocale()`, `lang_path()` and `app()->setLocale()`. Laravel for Rust 0.2 and 0.3
have no application locale, no fallback locale and no translator. PHP sets the locale for the
whole process, which is one request; a Rust server answers many requests at once, so one value
for the process would leak one request's locale into the others.

## Decision

The core crate takes the application through one small trait, `Application`, with four methods,
and ships `LocalApplication` for programs without a framework. The adapter implements it on the
configuration: the locale and the fallback locale are settings (`APP_LOCALE`,
`APP_FALLBACK_LOCALE`), `set()` writes the locale to the hidden values of the context of the
current request, job or command, and dispatches a `LocaleUpdated` event as PHP does.

## Consequences

The core is tested without the framework, against the same fixtures as the adapter. A locale set
in a request lasts for that request, which differs from PHP only where PHP had no concurrency.
When the framework ships an application locale, the adapter's `Application` implementation reads
that instead, and nothing else changes.
