//! The aliases of an application: the names it uses for locales instead of their canonical codes.
//!
//! PHP: `config('localization_main.aliases')`, a map from canonical code to alias, read through
//! `LaravelLang\Config\Services\AliasLangConfig`. Matching is case-sensitive.

use std::collections::BTreeMap;

use crate::LocaleArg;
use crate::list::Locale;

/// The map from canonical code to alias, in the order the pairs were added, and its reverse.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Aliases {
    /// The codes in the order their aliases were added, as PHP keeps an array's keys.
    order: Vec<String>,
    canonical_to_alias: BTreeMap<String, String>,
    alias_to_canonical: BTreeMap<String, String>,
}

impl Aliases {
    /// No aliases: every locale keeps its canonical code. PHP's default configuration.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Give a canonical code an alias. A second alias for the same code, or the same alias for a
    /// second code, replaces the earlier one, as a PHP array does, and the alias a code had
    /// before stops being one.
    ///
    /// A code the project doesn't publish has no alias: nothing is stored and `false` comes back.
    /// PHP has no such check; there such a pair can make a locale unavailable, or put it in a
    /// list twice.
    pub fn insert(&mut self, canonical: impl Into<String>, alias: impl Into<String>) -> bool {
        let canonical = canonical.into();
        if Locale::from_code(&canonical).is_none() {
            return false;
        }
        if !self.canonical_to_alias.contains_key(&canonical) {
            self.order.push(canonical.clone());
        }
        self.canonical_to_alias.insert(canonical, alias.into());
        // PHP flips the whole map every time it resolves an alias: the last code in the map
        // that has an alias wins it.
        self.alias_to_canonical = self
            .order
            .iter()
            .filter_map(|code| {
                self.canonical_to_alias
                    .get(code)
                    .map(|alias| (alias.clone(), code.clone()))
            })
            .collect();
        true
    }

    /// Whether no locale has an alias.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.order.is_empty()
    }

    /// The number of canonical codes with an alias.
    #[must_use]
    pub fn len(&self) -> usize {
        self.order.len()
    }

    /// Every pair of canonical code and alias, in the order the aliases were added.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.order.iter().filter_map(|code| {
            self.canonical_to_alias
                .get(code)
                .map(|alias| (code.as_str(), alias.as_str()))
        })
    }

    /// The alias of a canonical code. PHP: `AliasLangConfig::to($value)`.
    #[must_use]
    pub fn alias(&self, canonical: &str) -> Option<&str> {
        self.canonical_to_alias.get(canonical).map(String::as_str)
    }

    /// The canonical code of an alias. PHP: `AliasLangConfig::from($value)`.
    #[must_use]
    pub fn canonical(&self, alias: &str) -> Option<&str> {
        self.alias_to_canonical.get(alias).map(String::as_str)
    }

    /// The canonical code of an argument, `None` when it is empty. PHP: `AliasLangConfig::from($value)`,
    /// which takes the `code` of a `LocaleData` as it is and answers any other unknown string
    /// with itself.
    pub(crate) fn canonical_of(&self, arg: LocaleArg<'_>) -> Option<String> {
        match arg {
            LocaleArg::Data(data) => Some(data.code.clone()),
            _ => arg
                .code()
                .filter(|code| !code.is_empty() && *code != "0")
                .map(|code| {
                    self.alias_to_canonical
                        .get(code)
                        .cloned()
                        .unwrap_or_else(|| code.to_owned())
                }),
        }
    }

    /// The alias of an argument, `None` when it is empty. PHP: `AliasLangConfig::to($value)`,
    /// which takes the `alias` of a `LocaleData` as it is and answers any other unknown string
    /// with itself.
    pub(crate) fn alias_of(&self, arg: LocaleArg<'_>) -> Option<String> {
        match arg {
            LocaleArg::Data(data) => Some(data.alias.clone()),
            _ => arg
                .code()
                .filter(|code| !code.is_empty() && *code != "0")
                .map(|code| {
                    self.canonical_to_alias
                        .get(code)
                        .cloned()
                        .unwrap_or_else(|| code.to_owned())
                }),
        }
    }
}

impl<K, V> FromIterator<(K, V)> for Aliases
where
    K: Into<String>,
    V: Into<String>,
{
    fn from_iter<I: IntoIterator<Item = (K, V)>>(pairs: I) -> Self {
        let mut aliases = Self::new();
        for (canonical, alias) in pairs {
            aliases.insert(canonical, alias);
        }
        aliases
    }
}

impl<const N: usize> From<[(&str, &str); N]> for Aliases {
    fn from(pairs: [(&str, &str); N]) -> Self {
        pairs.into_iter().collect()
    }
}
