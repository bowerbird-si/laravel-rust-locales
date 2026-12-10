//! The aliases of an application: the names it uses for locales instead of their canonical codes.
//!
//! PHP: `config('localization_main.aliases')`, a map from canonical code to alias, read through
//! `LaravelLang\Config\Services\AliasLangConfig`. Matching is case-sensitive.

use std::collections::BTreeMap;

use crate::LocaleArg;
use crate::list::Locale;

/// The map from canonical code to alias, and its reverse.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Aliases {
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
    /// PHP has no such check; there such a pair only makes the locale its alias names unavailable.
    pub fn insert(&mut self, canonical: impl Into<String>, alias: impl Into<String>) -> bool {
        let canonical = canonical.into();
        if Locale::from_code(&canonical).is_none() {
            return false;
        }
        let alias = alias.into();
        let retired = self
            .canonical_to_alias
            .insert(canonical.clone(), alias.clone())
            .filter(|retired| *retired != alias);
        self.alias_to_canonical.insert(alias, canonical);
        // The alias a code had before is no alias any more, unless another code still has it.
        if let Some(retired) = retired {
            let holder = self
                .canonical_to_alias
                .iter()
                .rev()
                .find(|(_, other)| **other == retired)
                .map(|(code, _)| code.clone());
            if let Some(holder) = holder {
                self.alias_to_canonical.insert(retired, holder);
            } else {
                self.alias_to_canonical.remove(&retired);
            }
        }
        true
    }

    /// Whether no locale has an alias.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.canonical_to_alias.is_empty()
    }

    /// The number of canonical codes with an alias.
    #[must_use]
    pub fn len(&self) -> usize {
        self.canonical_to_alias.len()
    }

    /// Every pair of canonical code and alias, by code.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.canonical_to_alias
            .iter()
            .map(|(canonical, alias)| (canonical.as_str(), alias.as_str()))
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
