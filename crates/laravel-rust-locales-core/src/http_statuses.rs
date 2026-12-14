//! Translated HTTP statuses from Laravel-Lang.
//!
//! The embedded bundle uses `laravel-lang/http-statuses` 20.3.1
//! (`db2dea20bca4f4d3038152f2df9d9b3ac3e6f0d1`) and `laravel-lang/library` 20.3.1
//! (`1181b800218b37985e338792c71405d5c741f4a6`), both MIT. The PHP equivalents are
//! the published `http-statuses.php` and JSON translation files.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use crate::{Locale, LocaleArg, data};

/// The fallback locale for HTTP status translations. PHP uses `en` as its default fallback.
pub const DEFAULT: &str = "en";

/// One entry in a published PHP HTTP status table.
///
/// ```
/// use laravel_rust_locales_core::http_statuses;
///
/// let entry = http_statuses::all("fr")[0];
/// assert_eq!((entry.key(), entry.text()), ("0", "Erreur inconnue"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    /// The PHP translation key, either a status key or an English phrase.
    pub key: &'static str,
    /// The text that PHP publishes for that key.
    pub text: &'static str,
}

impl Entry {
    /// The PHP translation key. For example, `all("en")[0].key()` gives `"0"`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.key
    }

    /// The translated text. For example, `all("en")[0].text()` gives `"Unknown Error"`.
    #[must_use]
    pub const fn text(self) -> &'static str {
        self.text
    }
}

struct Bundle {
    keys: Vec<String>,
    message_keys: Vec<String>,
    key_to_message: Vec<usize>,
    unknown_index: usize,
    locales: BTreeMap<String, Vec<String>>,
}

static BUNDLE: LazyLock<Bundle> = LazyLock::new(|| {
    let text = data::decompress_bytes(include_bytes!("../data/http-statuses.json.gz"), 512 * 1024);
    let mut fields = data::parse(&text);
    let keys: Vec<String> = data::take_field(&mut fields, "keys");
    let message_keys: Vec<String> = data::take_field(&mut fields, "message_keys");
    let key_to_message: Vec<usize> = data::take_field(&mut fields, "key_to_message");
    let locales: BTreeMap<String, Vec<String>> = data::take_field(&mut fields, "locales");
    let Some(unknown_index) = keys.iter().position(|key| key == "unknownError") else {
        data::corrupt("missing unknownError key in HTTP status tables");
    };
    let bundle = Bundle {
        keys,
        message_keys,
        key_to_message,
        unknown_index,
        locales,
    };
    if bundle.keys.len() != 78
        || bundle.message_keys.len() != 76
        || bundle.key_to_message.len() != bundle.keys.len()
        || bundle
            .key_to_message
            .iter()
            .any(|&i| i >= bundle.message_keys.len())
        || bundle.locales.len() != Locale::VALUES.len()
    {
        data::corrupt("invalid HTTP status tables");
    }
    for locale in Locale::VALUES {
        match bundle.locales.get(locale) {
            Some(row) if row.len() == bundle.message_keys.len() => {}
            _ => data::corrupt(format_args!("invalid HTTP status row for {locale}")),
        }
    }
    bundle
});

struct Tables {
    codes: Box<[Entry]>,
    messages: Box<[Entry]>,
}

static TABLES: LazyLock<BTreeMap<&str, Tables>> = LazyLock::new(|| {
    BUNDLE
        .locales
        .iter()
        .map(|(locale, row)| {
            let codes = keys()
                .iter()
                .zip(&BUNDLE.key_to_message)
                .map(|(&key, &index)| Entry {
                    key,
                    text: &row[index],
                })
                .collect();
            let messages = message_keys()
                .iter()
                .zip(row)
                .map(|(&key, text)| Entry { key, text })
                .collect();
            (locale.as_str(), Tables { codes, messages })
        })
        .collect()
});

static LOCALES: LazyLock<Vec<&str>> = LazyLock::new(|| BUNDLE.locales.keys().map(String::as_str).collect());
static KEYS: LazyLock<Vec<&str>> = LazyLock::new(|| BUNDLE.keys.iter().map(String::as_str).collect());
static MESSAGE_KEYS: LazyLock<Vec<&str>> =
    LazyLock::new(|| BUNDLE.message_keys.iter().map(String::as_str).collect());

fn tables(locale: LocaleArg<'_>) -> &'static Tables {
    match locale
        .code()
        .and_then(|code| TABLES.get(code))
        .or_else(|| TABLES.get(DEFAULT))
    {
        Some(tables) => tables,
        None => data::corrupt("missing English HTTP statuses"),
    }
}

fn find(entries: &[Entry], key: &str) -> Option<&'static str> {
    entries
        .iter()
        .find(|entry| entry.key == key)
        .map(|entry| entry.text)
}

/// Canonical locales with published PHP HTTP status translations, sorted by code.
///
/// ```
/// assert_eq!(laravel_rust_locales_core::http_statuses::locales().len(), 129);
/// ```
#[must_use]
pub fn locales() -> &'static [&'static str] {
    &LOCALES
}

/// Whether PHP publishes HTTP status translations for this exact canonical locale.
///
/// ```
/// use laravel_rust_locales_core::http_statuses;
///
/// assert!(http_statuses::has_locale("pt_BR"));
/// assert!(!http_statuses::has_locale("pt-BR"));
/// ```
#[must_use]
pub fn has_locale(locale: &str) -> bool {
    BUNDLE.locales.contains_key(locale)
}

/// The keys of PHP's published `http-statuses.php`, in PHP `ksort()` order.
///
/// ```
/// assert_eq!(&laravel_rust_locales_core::http_statuses::keys()[..2], &["0", "100"]);
/// assert_eq!(laravel_rust_locales_core::http_statuses::keys().last(), Some(&"unknownError"));
/// ```
#[must_use]
pub fn keys() -> &'static [&'static str] {
    &KEYS
}

/// The English keys of the published PHP JSON translations, in PHP `ksort()` order.
///
/// ```
/// assert!(laravel_rust_locales_core::http_statuses::message_keys().contains(&"Not Found"));
/// ```
#[must_use]
pub fn message_keys() -> &'static [&'static str] {
    &MESSAGE_KEYS
}

/// Look up a status key, like PHP's `__('http-statuses.404', [], $locale)`.
///
/// An absent or unrecognized locale uses English. An unknown key returns `None`.
///
/// ```
/// use laravel_rust_locales_core::http_statuses;
///
/// assert_eq!(http_statuses::get("fr", "404"), Some("Non trouvé"));
/// assert_eq!(http_statuses::get(None, "404"), Some("Not Found"));
/// ```
#[must_use]
pub fn get<'a>(locale: impl Into<LocaleArg<'a>>, key: &str) -> Option<&'static str> {
    find(all(locale), key)
}

/// Look up a numeric status as a key in PHP's `http-statuses.php`.
///
/// An absent or unrecognized locale uses English. A status absent from the table returns `None`.
///
/// ```
/// use laravel_rust_locales_core::http_statuses;
///
/// assert_eq!(http_statuses::code("de", 418), Some("Ich bin eine Teekanne"));
/// assert_eq!(http_statuses::code("de", 999), None);
/// ```
#[must_use]
pub fn code<'a>(locale: impl Into<LocaleArg<'a>>, status: u16) -> Option<&'static str> {
    get(locale, &status.to_string())
}

/// Look up a numeric status, using PHP's `http-statuses.unknownError` when it is absent.
///
/// An absent or unrecognized locale uses English for both lookups.
///
/// ```
/// assert_eq!(
///     laravel_rust_locales_core::http_statuses::code_or_unknown("fr", 999),
///     "Erreur inconnue",
/// );
/// ```
#[must_use]
pub fn code_or_unknown<'a>(locale: impl Into<LocaleArg<'a>>, status: u16) -> &'static str {
    let entries = all(locale);
    match find(entries, &status.to_string()) {
        Some(text) => text,
        None => entries[BUNDLE.unknown_index].text,
    }
}

/// Look up an English phrase, like PHP's JSON translation lookup `__('Not Found', [], $locale)`.
///
/// An absent or unrecognized locale uses English. An unknown phrase returns `None`.
///
/// ```
/// use laravel_rust_locales_core::http_statuses;
///
/// assert_eq!(http_statuses::message("fr", "Not Found"), Some("Non trouvé"));
/// assert_eq!(http_statuses::message("fr", "not found"), None);
/// ```
#[must_use]
pub fn message<'a>(locale: impl Into<LocaleArg<'a>>, phrase: &str) -> Option<&'static str> {
    find(messages(locale), phrase)
}

/// The published PHP `http-statuses.php` entries in published `ksort()` order, with an English fallback.
///
/// ```
/// assert_eq!(laravel_rust_locales_core::http_statuses::all("fr").len(), 78);
/// ```
#[must_use]
pub fn all<'a>(locale: impl Into<LocaleArg<'a>>) -> &'static [Entry] {
    &tables(locale.into()).codes
}

/// The published PHP JSON status translations in published `ksort()` order, with an English fallback.
///
/// ```
/// assert_eq!(laravel_rust_locales_core::http_statuses::messages("fr").len(), 76);
/// ```
#[must_use]
pub fn messages<'a>(locale: impl Into<LocaleArg<'a>>) -> &'static [Entry] {
    &tables(locale.into()).messages
}
