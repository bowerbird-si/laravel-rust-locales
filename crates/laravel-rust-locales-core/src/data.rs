//! The embedded names, their caches and the shared bundle readers.
//!
//! Provenance: `data/native-names.json.gz` holds the 130 JSON files of `laravel-lang/native-locale-names`
//! 2.10.0 (`29d247897855a7bff9910090c94a262e7933d86d`, MIT), each as the pairs of code and name
//! in the file's own order: `_native` is the native name of every locale, and every other file
//! names them all in one display locale. `scripts/embed-data` rebuilds the bundle and records
//! the hashes in `data/PROVENANCE.json`. The data of `laravel-lang/locale-names` 20.3.1 is the
//! same data seen twice (`native` is the `_native` file, `localized` is the display locale's
//! file), so [`crate::LocaleData`] is built from this one bundle.
//!
//! The bundle is a compile-time constant that the tests compare with the PHP fixtures. A bundle
//! that fails to decompress or parse is therefore a packaging error: it panics at first use
//! instead of making every accessor fallible.

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::{LazyLock, OnceLock};

use flate2::read::GzDecoder;
use serde::Deserialize;

use crate::native::{Name, SortBy};

/// The display locale whose names are the native names. PHP: `LocaleNames::$default`.
pub(crate) const DEFAULT: &str = "_native";

/// The decompressed bundle. Its text is borrowed by [`FILES`] for the life of the process.
static TEXT: LazyLock<String> =
    LazyLock::new(|| decompress_bytes(include_bytes!("../data/native-names.json.gz"), 512 * 1024));

/// One display locale: its names in the file's order, and a sorted order once it is asked for.
pub(crate) struct File {
    /// The display locale: `_native` or a canonical code.
    pub locale: &'static str,
    /// The names, in the file's order.
    pub names: Box<[Name]>,
    /// The names by code, built the first time that order is asked for.
    by_key: OnceLock<Box<[Name]>>,
    /// The names by name, in the order of PHP's stable `asort`, built the first time it is asked for.
    by_value: OnceLock<Box<[Name]>>,
}

impl File {
    /// The name of a code. The bundle lists every canonical code, so `None` means it is corrupt.
    pub fn name(&self, code: &str) -> Option<&'static str> {
        self.names
            .iter()
            .find(|name| name.code == code)
            .map(|name| name.name)
    }

    /// The names in the order a sort asks for. PHP: `Arr::sortBy()`.
    pub fn sorted(&self, sort: SortBy) -> &[Name] {
        match sort {
            SortBy::None => &self.names,
            SortBy::Key => self.by_key.get_or_init(|| sorted(self, |name| name.code)),
            SortBy::Value => self.by_value.get_or_init(|| sorted(self, |name| name.name)),
        }
    }
}

fn sorted(file: &File, by: fn(&Name) -> &'static str) -> Box<[Name]> {
    let mut names: Vec<Name> = file.names.to_vec();
    crate::php::sort_with(&mut names, |a, b| crate::php::compare(by(a), by(b)));
    names.into_boxed_slice()
}

static FILES: LazyLock<Vec<File>> = LazyLock::new(|| {
    let tables: BTreeMap<&str, Vec<(&str, &str)>> = parse(&TEXT);
    tables
        .into_iter()
        .map(|(locale, names)| File {
            locale,
            names: names
                .into_iter()
                .map(|(code, name)| Name { code, name })
                .collect(),
            by_key: OnceLock::new(),
            by_value: OnceLock::new(),
        })
        .collect()
});

/// The file of a display locale.
pub(crate) fn file(locale: &str) -> Option<&'static File> {
    FILES.iter().find(|file| file.locale == locale)
}

/// Fail because the bundle isn't what `scripts/embed-data` writes. Unreachable otherwise; see the
/// module docs.
#[cold]
pub(crate) fn corrupt(message: impl std::fmt::Display) -> ! {
    panic!("the embedded locale data is corrupt: {message}")
}

/// Decode a gzip bundle while limiting how much text can be read.
pub(crate) fn decompress_bytes(compressed: &[u8], max_bytes: u64) -> String {
    let mut text = String::new();
    let mut reader = GzDecoder::new(compressed).take(max_bytes.saturating_add(1));
    if let Err(error) = reader.read_to_string(&mut text) {
        corrupt(error);
    }
    if text.len() as u64 > max_bytes {
        corrupt("bundle exceeds its decompressed size limit");
    }
    text
}

pub(crate) fn parse<'t, T: Deserialize<'t>>(text: &'t str) -> T {
    match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => corrupt(error),
    }
}

/// Read one field of a parsed bundle into its expected type.
#[cfg(any(feature = "http-statuses", feature = "attributes"))]
pub(crate) fn take_field<T: serde::de::DeserializeOwned>(
    fields: &mut BTreeMap<&str, serde_json::Value>,
    key: &str,
) -> T {
    let Some(value) = fields.remove(key) else {
        corrupt(format_args!("missing bundle field {key}"));
    };
    match serde_json::from_value(value) {
        Ok(value) => value,
        Err(error) => corrupt(format_args!("{key}: {error}")),
    }
}
