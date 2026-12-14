//! Translated validation attribute names from Laravel-Lang.
//!
//! The embedded bundle uses `laravel-lang/attributes` 20.3.1
//! (`b59f4b4d94ebaae6edff50f1e77300d9f298d2b0`) and `laravel-lang/library` 20.3.1
//! (`1181b800218b37985e338792c71405d5c741f4a6`), both MIT. The PHP equivalent is
//! the `attributes` array of the published `validation.php` file.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use crate::{Locale, LocaleArg, data};

/// The fallback locale for attribute names. PHP uses `en` as its default fallback.
pub const DEFAULT: &str = "en";

/// One entry in PHP's `validation.attributes` table.
///
/// ```
/// use laravel_rust_locales_core::attributes;
///
/// let entry = attributes::all("fr")[0];
/// assert_eq!((entry.key(), entry.name()), ("address", "adresse"));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Entry {
    /// The PHP attribute key, such as `"address"`.
    pub key: &'static str,
    /// The translated PHP attribute name, such as `"adresse"`.
    pub name: &'static str,
}

impl Entry {
    /// The PHP attribute key. For example, `all("fr")[0].key()` gives `"address"`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        self.key
    }

    /// The translated name. For example, `all("fr")[0].name()` gives `"adresse"`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.name
    }
}

struct Bundle {
    keys: Vec<String>,
    locales: BTreeMap<String, Vec<String>>,
}

static BUNDLE: LazyLock<Bundle> = LazyLock::new(|| {
    let text = data::decompress_bytes(include_bytes!("../data/attributes.json.gz"), 512 * 1024);
    let mut fields = data::parse(&text);
    let bundle = Bundle {
        keys: data::take_field(&mut fields, "keys"),
        locales: data::take_field(&mut fields, "locales"),
    };
    if bundle.keys.len() != 127 || bundle.locales.len() != Locale::VALUES.len() {
        data::corrupt("invalid validation attribute tables");
    }
    for locale in Locale::VALUES {
        match bundle.locales.get(locale) {
            Some(row) if row.len() == bundle.keys.len() => {}
            _ => data::corrupt(format_args!("invalid validation attribute row for {locale}")),
        }
    }
    bundle
});

static TABLES: LazyLock<BTreeMap<&str, Box<[Entry]>>> = LazyLock::new(|| {
    BUNDLE
        .locales
        .iter()
        .map(|(locale, row)| {
            let entries = keys()
                .iter()
                .zip(row)
                .map(|(&key, name)| Entry { key, name })
                .collect();
            (locale.as_str(), entries)
        })
        .collect()
});

static LOCALES: LazyLock<Vec<&str>> = LazyLock::new(|| BUNDLE.locales.keys().map(String::as_str).collect());
static KEYS: LazyLock<Vec<&str>> = LazyLock::new(|| BUNDLE.keys.iter().map(String::as_str).collect());

/// Canonical locales with published PHP attribute names, sorted by code.
///
/// ```
/// assert_eq!(laravel_rust_locales_core::attributes::locales().len(), 129);
/// ```
#[must_use]
pub fn locales() -> &'static [&'static str] {
    &LOCALES
}

/// Whether PHP publishes attribute names for this exact canonical locale.
///
/// ```
/// use laravel_rust_locales_core::attributes;
///
/// assert!(attributes::has_locale("fr"));
/// assert!(!attributes::has_locale("fr_FR"));
/// ```
#[must_use]
pub fn has_locale(locale: &str) -> bool {
    BUNDLE.locales.contains_key(locale)
}

/// The attribute keys of PHP's `validation.php`, in upstream source order.
///
/// ```
/// assert_eq!(laravel_rust_locales_core::attributes::keys()[0], "address");
/// ```
#[must_use]
pub fn keys() -> &'static [&'static str] {
    &KEYS
}

/// Look up an attribute name, like PHP's `__('validation.attributes.email', [], $locale)`.
///
/// An absent or unrecognized locale uses English. An unknown key returns `None`.
///
/// ```
/// use laravel_rust_locales_core::attributes;
///
/// assert_eq!(attributes::get("fr", "first_name"), Some("prénom"));
/// assert_eq!(attributes::get(None, "first_name"), Some("first name"));
/// ```
#[must_use]
pub fn get<'a>(locale: impl Into<LocaleArg<'a>>, key: &str) -> Option<&'static str> {
    all(locale)
        .iter()
        .find(|entry| entry.key == key)
        .map(|entry| entry.name)
}

/// The published PHP `validation.attributes` entries in source order, with an English fallback.
///
/// ```
/// assert_eq!(laravel_rust_locales_core::attributes::all("fr").len(), 127);
/// ```
#[must_use]
pub fn all<'a>(locale: impl Into<LocaleArg<'a>>) -> &'static [Entry] {
    match locale
        .into()
        .code()
        .and_then(|code| TABLES.get(code))
        .or_else(|| TABLES.get(DEFAULT))
    {
        Some(entries) => entries,
        None => data::corrupt("missing English validation attributes"),
    }
}
