//! The port against the fixtures that PHP generated: `conformance/fixtures/`.
//!
//! Every comparison names its case, so a failure points at the call PHP made. The fixture format
//! is in `conformance/README.md`.

use std::collections::BTreeMap;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};

use laravel_rust_locales_core::{
    Aliases, Application, Direction, LocalApplication, Locale, LocaleArg, LocaleChange, LocaleData,
    LocaleError, LocaleNames, Locales, SortBy, SortDirection, native,
};
use serde_json::{Value, json};

type Cases = BTreeMap<String, Value>;

static CASES: LazyLock<Cases> = LazyLock::new(|| {
    let mut cases = Cases::new();
    let read = fixtures_dir()
        .read_dir()
        .unwrap_or_else(|error| panic!("{}: {error}", fixtures_dir().display()));
    for file in read {
        let path = file
            .unwrap_or_else(|error| panic!("{}: {error}", fixtures_dir().display()))
            .path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_else(|| panic!("{} has no name", path.display()));
        // The manifest and the inventory have no cases.
        if name.starts_with('.') || name == "manifest.json" || name == "inventory.json" {
            continue;
        }
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let rows: Vec<Value> = if path.extension().is_some_and(|ext| ext == "jsonl") {
            text.lines()
                .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("{name}: {error}")))
                .collect()
        } else {
            serde_json::from_str::<Value>(&text).unwrap_or_else(|error| panic!("{name}: {error}"))["cases"]
                .as_array()
                .cloned()
                .unwrap_or_else(|| panic!("{name} has no cases"))
        };
        for row in rows {
            let id = row["id"]
                .as_str()
                .unwrap_or_else(|| panic!("{name}: a case has no id"));
            assert!(
                cases.insert(id.to_owned(), row["value"].clone()).is_none(),
                "two cases share an id"
            );
        }
    }
    cases
});

fn fixtures_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures")
        .leak()
}

/// The cases whose id starts with `prefix`, in id order.
fn starting_with(prefix: &str) -> impl Iterator<Item = (&'static str, &'static Value)> {
    CASES
        .iter()
        .filter_map(move |(id, value)| id.strip_prefix(prefix).map(|rest| (rest, value)))
}

fn value(id: &str) -> &'static Value {
    CASES.get(id).unwrap_or_else(|| panic!("no case {id}"))
}

fn pairs(names: &[native::Name]) -> Value {
    json!(
        names
            .iter()
            .map(|name| [name.code, name.name])
            .collect::<Vec<_>>()
    )
}

fn as_data(data: &LocaleData) -> Value {
    json!([data.code, data.alias, data.native, data.localized])
}

fn as_data_list(list: &[LocaleData]) -> Value {
    json!(list.iter().map(as_data).collect::<Vec<_>>())
}

fn data_value(value: &Value) -> Value {
    json!([value["code"], value["alias"], value["native"], value["localized"]])
}

fn data_values(list: &Value) -> Value {
    json!(
        list.as_array()
            .unwrap_or_else(|| panic!("expected a list of locales"))
            .iter()
            .map(data_value)
            .collect::<Vec<_>>()
    )
}

/// Compare a `Result` with a PHP outcome: the same success, or a failure where PHP failed.
fn outcome<T>(result: Result<T, LocaleError>, id: &str, actual: impl Fn(T) -> Value) {
    // A case that PHP answered with a plain value is a success.
    let expected = match value(id).get("ok") {
        Some(_) => value(id).clone(),
        None => json!({ "ok": true, "value": value(id).clone() }),
    };
    match result {
        Ok(ok) => assert_eq!(
            json!({ "ok": true, "value": actual(ok) }),
            json!({ "ok": true, "value": data_value(&expected["value"]) }),
            "case {id}"
        ),
        Err(error) => {
            assert_eq!(
                expected["ok"],
                json!(false),
                "case {id}: PHP succeeded, the port gave {error}"
            );
            // PHP's other failures here are warnings that Laravel turns into errors; the message
            // is compared where PHP throws its own exception.
            if expected["error"] == json!("LaravelLang\\Exceptions\\UnknownLocaleException") {
                assert_eq!(json!(error.to_string()), expected["message"], "case {id}");
            }
        }
    }
}

const SORTS: [(&str, SortBy); 3] = [
    ("none", SortBy::None),
    ("key", SortBy::Key),
    ("value", SortBy::Value),
];

// --- native-locale-names 2.10.0 ---

#[test]
fn native_names_match_php_in_every_file_and_order() {
    let mut checked = 0;
    for (id, expected) in starting_with("native:") {
        // The sweep is `<file>:<sort>`; the edge cases of `native.json` have other names.
        let parts: Vec<&str> = id.split(':').collect();
        let Some(sort) = SORTS
            .iter()
            .find(|(name, _)| parts.len() == 2 && *name == parts[1])
        else {
            continue;
        };
        assert_eq!(
            pairs(native::get(Some(parts[0]), sort.1)),
            *expected,
            "case native:{id}"
        );
        checked += 1;
    }
    assert_eq!(checked, 130 * 3);
}

#[test]
fn native_names_edge_cases_match_php() {
    let inputs: [(&str, Option<&str>); 7] = [
        ("null", None),
        ("empty", Some("")),
        ("zero", Some("0")),
        ("en", Some("en")),
        ("upper", Some("EN")),
        ("native", Some("_native")),
        ("unknown", Some("qwerty")),
    ];
    for (input, locale) in inputs {
        for (name, sort) in SORTS {
            let id = format!("native:get:{input}:{name}");
            assert_eq!(pairs(native::get(locale, sort)), *value(&id), "case {id}");
        }
    }
    assert_eq!(
        pairs(native::get(Some("fr"), SortBy::Key)),
        *value("native:get:enum:key")
    );

    // PHP reads another file through a path in the locale; the port has no file, so a path-like
    // locale gives the default list. That is the `native.path` divergence.
    assert_eq!(*value("native:get:path-is-english"), json!(true));
    let path = native::get(Some("../data/en"), SortBy::None);
    assert_eq!(
        pairs(path),
        *value("native:get:null:none"),
        "a path-like locale gives the default list"
    );
    assert_ne!(pairs(path), *value("native:get:en:none"));

    // The default file, which PHP changes through `LocaleNames::$default`.
    assert_eq!(
        pairs(native::get_or("fr", None, SortBy::None)),
        *value("native:default-changed:null")
    );
    assert_eq!(
        pairs(native::get_or("fr", None, SortBy::Key)),
        *value("native:default-changed:null-key")
    );
    assert_eq!(
        pairs(native::get_or("fr", Some("qwerty"), SortBy::None)),
        pairs(native::get(Some("fr"), SortBy::None)),
        "an unknown locale gives the changed default"
    );
    assert_ne!(
        pairs(native::get_or("fr", Some("en"), SortBy::None)),
        pairs(native::get_or("fr", None, SortBy::None))
    );
    assert!(native::get_or("nowhere", None, SortBy::None).is_empty());

    assert_eq!(
        native::get(None, SortBy::None).len(),
        129,
        "case native:get:count"
    );
    assert_ne!(
        pairs(native::get(None, SortBy::None)),
        pairs(native::get(Some("en"), SortBy::None))
    );
    assert_eq!(*value("native:get:default-is-not-english"), json!(true));
}

/// The diverged rows `native.path`, `native.arr` and `native.filesystem`: what PHP does, and what
/// the port does instead.
#[test]
fn file_helpers_differ_from_php() {
    // PHP resolves a locale to one of its files, and reads and writes those files.
    for (code, [actual, expected]) in [
        ("en", [true, true]),
        ("_native", [true, true]),
        ("unknown", [false, false]),
        ("", [false, false]),
        ("0", [false, false]),
        ("../data/en", [true, true]),
    ] {
        assert_eq!(
            *value(&format!("native:path-exists:{code}")),
            json!([actual, expected])
        );
    }
    assert_eq!(*value("native:path-resolve-real"), json!(true));
    assert_eq!(*value("native:path-resolve-plain"), json!(true));
    assert_eq!(*value("native:path-resolve-unknown"), json!(false));
    assert_eq!(*value("native:filesystem-load-missing"), json!([]));
    assert_eq!(*value("native:filesystem-load-directory"), json!([]));
    assert_eq!(*value("native:filesystem-load-native"), json!(129));

    // The port has the same names without a file: `en` has names; `unknown` and `../data/en` have
    // none and give the default list.
    assert_eq!(
        pairs(native::get(Some("en"), SortBy::None)),
        *value("native:en:none")
    );
    assert_eq!(
        pairs(native::get(Some("unknown"), SortBy::None)),
        *value("native:_native:none")
    );
    assert_eq!(
        pairs(native::get(Some("../data/en"), SortBy::None)),
        *value("native:_native:none")
    );

    // PHP's `Arr` sorts any array with `SORT_REGULAR`: `"2"` and `"10"` compare as numbers, and
    // `"x"` as a string. The port sorts its lists with the same comparison.
    assert_eq!(
        *value("native:arr-sort-by-none"),
        json!([["b", "2"], ["a", "10"], ["c", "x"]])
    );
    assert_eq!(
        *value("native:arr-sort-by-key"),
        json!([["a", "10"], ["b", "2"], ["c", "x"]])
    );
    assert_eq!(
        *value("native:arr-sort-by-value"),
        json!([["b", "2"], ["a", "10"], ["c", "x"]])
    );
    assert_eq!(
        *value("native:arr-sort"),
        json!([["b", "2"], ["a", "10"], ["c", "x"]])
    );
    assert_eq!(
        *value("native:arr-ksort"),
        json!([["a", "10"], ["b", "2"], ["c", "x"]])
    );
    let aliases = Aliases::from([("fr", "10"), ("de", "9"), ("en", "x")]);
    let locales = Locales::new(
        Arc::new(LocalApplication::new("en", "en", "/nonexistent")),
        aliases,
    );
    let available = locales.available(true);
    let position = |code: &str| available.iter().position(|locale| locale == code).unwrap();
    assert!(
        position("9") < position("10") && position("10") < position("x"),
        "numeric aliases compare as numbers"
    );
}

// --- locale-list 20.2.0 ---

#[test]
fn locale_enum_matches_php() {
    let cases = Locale::cases();
    assert_eq!(cases.len(), 129);
    let declared: Vec<Value> = cases
        .iter()
        .map(|locale| json!([locale.name(), locale.as_str()]))
        .collect();
    assert_eq!(json!(declared), *value("list:locale-cases"));
    assert_eq!(json!(Locale::values()), *value("list:locale-values"));
    assert_eq!(json!(Locale::values()), *value("list:locale-collection-values"));
    assert_eq!(json!(Locale::values()), *value("list:locale-collection-default"));
    let codes: Vec<&str> = cases.iter().map(|locale| locale.as_str()).collect();
    assert_eq!(json!(codes), *value("list:locale-collection-cases"));

    let directions: Vec<Value> = Direction::CASES
        .iter()
        .map(|direction| {
            json!([
                if matches!(direction, Direction::LeftToRight) {
                    "LeftToRight"
                } else {
                    "RightToLeft"
                },
                direction.as_str()
            ])
        })
        .collect();
    assert_eq!(json!(directions), *value("list:direction-cases"));
    assert_eq!(Direction::from_code("rtl"), Some(Direction::RightToLeft));
    assert_eq!(Direction::from_code("ltr"), Some(Direction::LeftToRight));
    assert_eq!(Direction::from_code("LTR"), None);

    assert_eq!(
        *value("list:sort-by-cases"),
        json!([["None", 0], ["Key", 1], ["Value", 2]])
    );

    for code in ["qwerty", "", "FR", "fr_FR", "0", "_native"] {
        let found = Locale::from_code(code).map(|locale| locale.name());
        assert_eq!(
            json!(found),
            *value(&format!("list:try-from:{code}")),
            "case list:try-from:{code}"
        );
    }
    for case in cases {
        let code = case.as_str();
        assert_eq!(Locale::from_code(code), Some(*case), "case list:from:{code}");
        assert_eq!(case.to_string(), code, "case list:from:{code}");
        assert_eq!(json!(case.name()), *value(&format!("list:from:{code}")));
    }
    let unknown = "qwerty".parse::<Locale>();
    assert!(matches!(&unknown, Err(LocaleError::UnknownLocale { locale }) if locale == "qwerty"));
    assert_eq!(value("list:from:unknown")["ok"], json!(false));
    // The release gate broke each of these without a test noticing.
    assert_eq!("fr".parse::<Locale>(), Ok(Locale::French));
    assert_eq!(SortBy::default(), SortBy::None);
    assert_eq!(SortDirection::default(), SortDirection::Ascending);
}

// --- locale-names 20.2.0 ---

#[test]
fn names_all_matches_php_for_every_display_locale() {
    let aliases = Aliases::new();
    let names = LocaleNames::new(&aliases);
    let mut checked = 0;
    for (id, expected) in starting_with("names:") {
        let parts: Vec<&str> = id.split(':').collect();
        let (file, direction) = match parts.as_slice() {
            ["all", file] => (*file, ""),
            ["all-keyed", file] => (*file, "keyed"),
            ["sorted", file, direction] => (*file, *direction),
            _ => continue,
        };
        let all = names.all(Some(file), None).unwrap_or_default();
        let codes =
            |list: &[LocaleData]| json!(list.iter().map(|data| data.code.as_str()).collect::<Vec<_>>());
        let actual = match direction {
            "" => {
                assert_eq!(as_data_list(&all), data_values(expected), "case names:{id}");
                checked += 1;
                continue;
            }
            "keyed" => codes(&all),
            "ascending" | "descending" => {
                let sort = if direction == "ascending" {
                    SortDirection::Ascending
                } else {
                    SortDirection::Descending
                };
                codes(&names.all(Some(file), Some(sort)).unwrap_or_default())
            }
            _ => unreachable!(),
        };
        assert_eq!(actual, *expected, "case names:{id}");
        checked += 1;
    }
    assert_eq!(checked, 130 * 4);
}

/// The display locale or the locale of a `one()` case, as the oracle named it.
fn named(id: &'static str) -> LocaleArg<'static> {
    match id {
        "null" => LocaleArg::Null,
        "enum-German" => LocaleArg::Locale(Locale::German),
        "enum-French" => LocaleArg::Locale(Locale::French),
        code => LocaleArg::Code(code),
    }
}

#[test]
fn names_one_matches_php() {
    let aliases = Aliases::new();
    let names = LocaleNames::new(&aliases);
    for display in ["en", "_native", "de", "fr"] {
        for target in ["en", "_native", "fr", "de_CH", "qwerty", "../data/de", ""] {
            let id = format!("names:one:{display}:{target}");
            outcome(names.one(named(display), named(target)), &id, |data| {
                as_data(&data)
            });
        }
    }
    outcome(
        names.one(Locale::German, Locale::French),
        "names:one:enum:enum",
        |data| as_data(&data),
    );
    outcome(
        names.one(LocaleArg::Null, Locale::French),
        "names:one:null:enum",
        |data| as_data(&data),
    );
    assert_eq!(
        names.one("", "").is_err(),
        value("names:one:empty-equals-native")["ok"] == json!(false)
    );
    for display in ["", "qwerty", "../data/de", "0"] {
        let id = format!("names:all-unknown:{display}");
        let result = names.all(named(display), None);
        assert!(
            matches!(&result, Err(LocaleError::UnknownLocale { .. })),
            "case {id}"
        );
        outcome(result.map(|_| ()), &id, |_| json!(null));
    }

    // The same lookups with aliases: PHP's `localization_main.aliases`.
    let configured = Aliases::from([("de", "de_DE"), ("fr", "fr_FR"), ("pt_BR", "pt-br")]);
    let names = LocaleNames::new(&configured);
    for (display, target) in [
        ("de", "fr"),
        ("de_DE", "fr_FR"),
        ("enum-German", "enum-French"),
        ("_native", "fr_FR"),
        ("null", "fr_FR"),
        ("de", "pt-br"),
        ("de", "pt_BR"),
        ("fr_FR", "de_DE"),
    ] {
        let id = format!("names:one-aliases:{display}:{target}");
        outcome(names.one(named(display), named(target)), &id, |data| {
            as_data(&data)
        });
    }
    let all = names.all("de_DE", None).unwrap_or_default();
    let french = all.iter().find(|data| data.code == "fr").unwrap();
    assert_eq!(as_data(french), data_value(value("names:all-aliases:de_DE:fr")));
    assert_eq!(
        json!(all.iter().map(|data| data.code.as_str()).collect::<Vec<_>>()),
        *value("names:all-aliases:de_DE:keys")
    );
    assert_eq!(json!(all.len()), *value("names:all-aliases:de_DE:count"));
    assert!(
        !all.iter().any(|data| data.code == "fr_FR"),
        "case names:all-aliases:de_DE:fr_FR"
    );
}

// --- locales 20.2.0 ---

/// An application of the oracle: its locale, its fallback locale, its aliases and the entries of
/// its `lang` directory.
struct Scenario {
    name: &'static str,
    locale: Option<&'static str>,
    fallback: Option<&'static str>,
    aliases: &'static [(&'static str, &'static str)],
    entries: &'static [&'static str],
}

const SCENARIOS: &[Scenario] = &[
    Scenario {
        name: "plain",
        locale: Some("en"),
        fallback: Some("en"),
        aliases: &[],
        entries: &[],
    },
    Scenario {
        name: "installed",
        locale: Some("fr"),
        fallback: Some("de"),
        aliases: &[],
        entries: &[
            "dir:en",
            "file:fr.json",
            "dir:de",
            "file:vendor/acme/nl.json",
            "file:vendor/acme/pt_BR.json",
            "dir:vendor/other",
            "file:sv.txt",
            "file:xx.json",
            "dir:foo",
            "file:.hidden.json",
            "dir:.dotdir",
            "file:sub/nl.json",
            "file:en.json.bak",
            "file:fr.json.bak",
        ],
    },
    Scenario {
        name: "aliases",
        locale: Some("fr"),
        fallback: Some("de_CH"),
        aliases: &[("fr", "fr_FR"), ("de_CH", "de-CH"), ("pt_BR", "pt-br")],
        entries: &[
            "file:fr_FR.json",
            "file:de-CH.json",
            "file:pt-br.json",
            "file:de.json",
        ],
    },
    Scenario {
        name: "unknown",
        locale: Some("qwerty"),
        fallback: Some("bar"),
        aliases: &[],
        entries: &["file:en.json"],
    },
    Scenario {
        name: "null-fallback",
        locale: Some("sv"),
        fallback: None,
        aliases: &[],
        entries: &["file:sv.json"],
    },
    Scenario {
        name: "info-display",
        locale: Some("de"),
        fallback: Some("en"),
        aliases: &[],
        entries: &["file:de.json"],
    },
    Scenario {
        name: "all-installed",
        locale: Some("sv"),
        fallback: Some("zu"),
        aliases: &[],
        entries: &[],
    },
    Scenario {
        name: "zero-locale",
        locale: Some("0"),
        fallback: Some("en"),
        aliases: &[],
        entries: &["file:0"],
    },
    Scenario {
        name: "overlapping",
        locale: Some("fr"),
        fallback: Some("en"),
        aliases: &[("fr", "de"), ("de", "fr"), ("pt", "pt_BR")],
        entries: &["file:fr.json", "file:de.json", "file:pt.json"],
    },
    Scenario {
        name: "shadowed",
        locale: Some("en"),
        fallback: Some("en"),
        aliases: &[("en", "fr")],
        entries: &["file:en.json", "file:fr.json"],
    },
    Scenario {
        name: "numeric",
        locale: Some("fr"),
        fallback: Some("en"),
        aliases: &[("fr", "1"), ("en", "01")],
        entries: &["file:fr.json"],
    },
    Scenario {
        name: "native-alias",
        locale: Some("fr"),
        fallback: Some("en"),
        aliases: &[("fr", "_native")],
        entries: &["file:fr.json"],
    },
    Scenario {
        name: "numeric-mixed",
        locale: Some("fr"),
        fallback: Some("fr"),
        aliases: &[("fr", "1"), ("en", "01"), ("de", "0a")],
        entries: &["file:de.json", "file:vendor/pkg/en.json"],
    },
];

static DATA_FR: LazyLock<LocaleData> = LazyLock::new(|| LocaleData {
    code: "fr".to_owned(),
    alias: "fr_FR".to_owned(),
    native: "Français".to_owned(),
    localized: "English".to_owned(),
});

/// The value of an input id of the oracle.
fn input<'a>(id: &'a str) -> LocaleArg<'a> {
    match id {
        "null" => LocaleArg::Null,
        "enum-fr" => LocaleArg::Locale(Locale::French),
        "data-fr" => LocaleArg::Data(&DATA_FR),
        "empty" => LocaleArg::Code(""),
        "zero" => LocaleArg::Code("0"),
        "upper" => LocaleArg::Code("EN"),
        "native" => LocaleArg::Code("_native"),
        "unknown" => LocaleArg::Code("qwerty"),
        "path" => LocaleArg::Code("../data/de"),
        code => LocaleArg::Code(code),
    }
}

/// A language directory of its own for one build of a scenario, removed when it's dropped: the
/// tests run in parallel, so two builds of one scenario must not share a directory.
struct Lang(PathBuf);

impl Drop for Lang {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

static BUILT: AtomicUsize = AtomicUsize::new(0);

fn build(scenario: &Scenario) -> (Locales, Arc<LocalApplication>, Lang) {
    let directory = Lang(std::env::temp_dir().join(format!(
        "laravel-rust-locales-core/{}/{}/{}",
        scenario.name,
        std::process::id(),
        BUILT.fetch_add(1, Ordering::Relaxed),
    )));
    let lang = &directory.0;
    std::fs::create_dir_all(lang).unwrap_or_else(|error| panic!("{}: {error}", lang.display()));
    let entries: Vec<String> = match scenario.name {
        "all-installed" => Locale::values()
            .iter()
            .map(|code| format!("file:{code}.json"))
            .collect(),
        _ => scenario.entries.iter().map(|entry| (*entry).to_owned()).collect(),
    };
    for entry in &entries {
        let (kind, path) = entry
            .split_once(':')
            .unwrap_or_else(|| panic!("{entry} isn't an entry"));
        let path = lang.join(path);
        if kind == "dir" {
            std::fs::create_dir_all(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        } else {
            let parent = path
                .parent()
                .unwrap_or_else(|| panic!("{} has no parent", path.display()));
            std::fs::create_dir_all(parent).unwrap_or_else(|error| panic!("{}: {error}", parent.display()));
            std::fs::write(&path, "{}").unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        }
    }
    let app = Arc::new(match (scenario.locale, scenario.fallback) {
        (Some(locale), Some(fallback)) => LocalApplication::new(locale, fallback, lang),
        (Some(locale), None) => LocalApplication::without_fallback(locale, lang),
        _ => unreachable!(),
    });
    let aliases = Aliases::from_iter(scenario.aliases.iter().copied());
    (Locales::new(app.clone(), aliases), app, directory)
}

/// Replay one case of a scenario on the service and compare.
fn replay(
    locales: &Locales,
    app: &LocalApplication,
    default: Option<&str>,
    id: &str,
    expected: &Value,
    full: &str,
) {
    let parts: Vec<&str> = id.split(':').collect();
    let aliased = |suffix: &str| suffix == "aliased";
    match parts.as_slice() {
        ["available" | "installed" | "uninstalled" | "protects", suffix] => {
            let list = match parts[0] {
                "available" => locales.available(aliased(suffix)),
                "installed" => locales.installed(aliased(suffix)),
                "uninstalled" => locales.uninstalled(aliased(suffix)),
                _ => locales.protects(aliased(suffix)),
            };
            assert_eq!(json!(list), *expected, "case locales:{id}");
        }
        ["current" | "fallback", suffix] => {
            let actual = if parts[0] == "current" {
                locales.current(aliased(suffix))
            } else {
                locales.fallback(aliased(suffix))
            };
            assert_eq!(json!(actual), *expected, "case locales:{id}");
        }
        ["data", method] => {
            let data = locales.data();
            let actual = match *method {
                "available" => as_data_list(&data.available()),
                "current" => as_data(&data.current()),
                "fallback" => as_data(&data.fallback()),
                "installed" => as_data_list(&data.installed()),
                "protects" => as_data_list(&data.protects()),
                "uninstalled" => as_data_list(&data.uninstalled()),
                _ => unreachable!(),
            };
            let expected = if expected.is_array() {
                data_values(expected)
            } else {
                data_value(expected)
            };
            assert_eq!(actual, expected, "case locales:{id}");
        }
        ["info", "default"] => outcome(locales.info(LocaleArg::Null), full, |data| as_data(&data)),
        ["reload"] => {}
        ["set", name] => {
            let change = locales.set(input(name));
            assert_eq!(
                json!(locales.application().locale()),
                expected["locale"],
                "case locales:{id}: the application's locale"
            );
            assert_set(&change, default, expected, id);
            app.set_locale(default.unwrap_or(""));
        }
        ["set", "enum", code] => {
            let change = locales.set(Locale::from_code(code).unwrap_or_else(|| panic!("no locale {code}")));
            assert_set(&change, default, expected, id);
            app.set_locale(default.unwrap_or(""));
        }
        [
            method @ ("isAvailable" | "isInstalled" | "isProtected" | "fromAlias" | "toAlias" | "info"),
            name,
        ] => {
            let arg = input(name);
            let actual = match *method {
                "isAvailable" => json!(locales.is_available(arg)),
                "isInstalled" => json!(locales.is_installed(arg)),
                "isProtected" => json!(locales.is_protected(arg)),
                "fromAlias" => json!(locales.from_alias(arg)),
                "toAlias" => json!(locales.to_alias(arg)),
                _ => return outcome(locales.info(arg), full, |data| as_data(&data)),
            };
            assert_eq!(actual, *expected, "case locales:{id}");
        }
        [
            method @ ("is-available" | "is-installed" | "is-protected"),
            kind,
            code,
        ] => {
            let locale = Locale::from_code(code).unwrap_or_else(|| panic!("no locale {code}"));
            let actual = match (*method, *kind) {
                ("is-available", "enum") => locales.is_available(locale),
                ("is-available", "string") => locales.is_available(*code),
                ("is-installed", "enum") => locales.is_installed(locale),
                ("is-installed", "string") => locales.is_installed(*code),
                ("is-protected", "enum") => locales.is_protected(locale),
                _ => unreachable!(),
            };
            assert_eq!(json!(actual), *expected, "case locales:{id}");
        }
        _ => panic!("no replay for case locales:{id}"),
    }
}

/// Compare what `set()` did with PHP's locale and `LocaleUpdated` events.
fn assert_set(change: &Option<LocaleChange>, default: Option<&str>, expected: &Value, id: &str) {
    let actual = match change {
        Some(change) => json!({
            "locale": change.locale,
            "events": [{ "locale": change.locale, "previousLocale": change.previous }],
        }),
        None => json!({ "locale": default.unwrap_or_default(), "events": [] }),
    };
    assert_eq!(actual, *expected, "case locales:{id}");
}

fn replay_scenarios(sweeps: bool) -> usize {
    let mut replayed = 0;
    for scenario in SCENARIOS {
        let (locales, app, _lang) = build(scenario);
        let prefix = format!("locales:{}:", scenario.name);
        for (id, expected) in starting_with(&prefix) {
            let sweep = id.contains(":enum:") || id.contains(":string:");
            if sweep != sweeps {
                continue;
            }
            replay(
                &locales,
                &app,
                scenario.locale,
                id,
                expected,
                &format!("locales:{}:{}", scenario.name, id),
            );
            replayed += 1;
        }
    }
    replayed
}

#[test]
fn locales_scenarios_match_php() {
    assert_eq!(replay_scenarios(false), 13 * 111);
}

#[test]
fn locales_sweeps_match_php() {
    assert_eq!(replay_scenarios(true), 2 * 774);
}

#[test]
fn normalize_matches_php() {
    // PHP's `normalize()` is `LocaleArg::code()`; its `acceptsInput()` has nothing to check in Rust.
    assert_eq!(*value("normalize:null:0"), json!([true, null]));
    assert_eq!(
        json!(LocaleArg::from(Locale::French).code()),
        value("normalize:LaravelLang\\LocaleList\\Locale:1")[1]
    );
    assert_eq!(
        json!(LocaleArg::from(&*DATA_FR).code()),
        value("normalize:LaravelLang\\LocaleNames\\LocaleData:2")[1]
    );
    for (index, code) in [(3, "de"), (4, "0"), (5, "")] {
        let expected = value(&format!("normalize:string:{index}"));
        assert_eq!(expected[0], json!(true));
        assert_eq!(json!(LocaleArg::Code(code).code()), expected[1]);
    }
    // The other types PHP refuses can't be passed in Rust.
    for id in [
        "normalize:array:6",
        "normalize:int:7",
        "normalize:bool:8",
        "normalize:float:9",
    ] {
        assert_eq!(*value(id), json!([false, null]), "case {id}");
    }
}

/// The `locales.installed.outside-root` divergence: PHP throws for an entry that leads out of
/// the project root; the port leaves the entry out, and a directory it can't read has no entries.
#[test]
fn installed_reads_any_directory_it_is_given() {
    let base = std::env::temp_dir().join("laravel-rust-locales-core/outside-root");
    let _ = std::fs::remove_dir_all(&base);
    let lang = base.join("elsewhere/lang");
    std::fs::create_dir_all(lang.join("vendor/pkg")).unwrap();
    std::fs::write(lang.join("vendor/pkg/nl.json"), "{}").unwrap();
    std::fs::create_dir_all(lang.join("ja")).unwrap();
    std::fs::write(lang.join("ko.txt"), "").unwrap();

    let locales = Locales::new(Arc::new(LocalApplication::new("en", "en", &lang)), Aliases::new());
    assert_eq!(json!(locales.installed(false)), json!(["en", "ja", "ko", "nl"]));
    assert!(locales.is_installed("nl"));

    // A link out of the directory is left out: PHP throws a `SourcePathException` for it.
    #[cfg(unix)]
    {
        let outside = base.join("outside");
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("sv.json"), "{}").unwrap();
        std::os::unix::fs::symlink(&outside, lang.join("vendor/linked")).unwrap();
        std::os::unix::fs::symlink(outside.join("sv.json"), lang.join("da.json")).unwrap();
        assert_eq!(json!(locales.installed(false)), json!(["en", "ja", "ko", "nl"]));
    }

    #[cfg(unix)]
    {
        let hidden = base.join("locked");
        std::fs::create_dir_all(&hidden).unwrap();
        let mut permissions = std::fs::metadata(&hidden).unwrap().permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        permissions.set_mode(0o000);
        if std::fs::set_permissions(&hidden, permissions).is_ok() {
            let locales = Locales::new(
                Arc::new(LocalApplication::new("en", "en", &hidden)),
                Aliases::new(),
            );
            assert_eq!(
                locales.installed(false),
                vec!["en".to_owned()],
                "a directory that can't be read has no entries"
            );
        }
        let _ = std::fs::set_permissions(&hidden, std::fs::metadata(&base).unwrap().permissions());
    }
    let _ = std::fs::remove_dir_all(&base);
}

/// The release gate found that PHP's comparison is no total order: `"2"` and `"10"` compare as
/// numbers, `"10"` and `"1a"` as text, and `"1a"` and `"2"` as text. Rust's `sort_by` panics
/// when it notices; the port's sort only asks the comparison.
#[test]
fn aliases_that_sort_inconsistently_never_panic() {
    let aliases = Aliases::from([("fr", "2"), ("de", "10"), ("en", "1a")]);
    let locales = Locales::new(
        Arc::new(LocalApplication::new("en", "en", "/nonexistent")),
        aliases,
    );
    let available = locales.available(true);
    assert_eq!(available.len(), 129);
    for alias in ["2", "10", "1a"] {
        assert_eq!(
            available.iter().filter(|locale| locale.as_str() == alias).count(),
            1,
            "{alias}"
        );
    }
    // A cycle can't be sorted: the order is the insertion sort's, and the list is still a
    // permutation of every alias.
    let mut expected: Vec<String> = Locale::VALUES
        .iter()
        .map(|code| match *code {
            "fr" => "2".to_owned(),
            "de" => "10".to_owned(),
            "en" => "1a".to_owned(),
            code => code.to_owned(),
        })
        .collect();
    expected.sort();
    let mut actual = available.clone();
    actual.sort();
    assert_eq!(actual, expected);
    // The current and fallback locale, aliased `1a`, is installed because it is protected.
    assert_eq!(locales.uninstalled(true).len(), 128);
}

/// The release gate found that a replaced alias stayed an alias.
#[test]
fn replacing_an_alias_retires_the_old_one() {
    let mut aliases = Aliases::new();
    assert!(aliases.insert("fr", "fr-old"));
    assert_eq!(aliases.canonical("fr-old"), Some("fr"));
    assert!(aliases.insert("fr", "fr-new"));
    assert_eq!(
        aliases.canonical("fr-old"),
        None,
        "the retired alias is no alias any more"
    );
    assert_eq!(aliases.canonical("fr-new"), Some("fr"));
    assert_eq!(aliases.alias("fr"), Some("fr-new"));
    assert_eq!(aliases.len(), 1);

    // The same alias for a second code moves it, unless the first code still has it.
    aliases.insert("de", "shared");
    aliases.insert("en", "shared");
    assert_eq!(aliases.canonical("shared"), Some("en"));
    aliases.insert("en", "english");
    assert_eq!(aliases.canonical("shared"), Some("de"));
}

/// The release gate found that an alias for a code the project doesn't publish could make the
/// service panic. Such a pair is refused: PHP has no check, and there it only makes the locale
/// its alias names unavailable.
#[test]
fn an_alias_for_an_unknown_code_is_refused() {
    let mut aliases = Aliases::new();
    assert!(!aliases.insert("not-real", "custom"));
    assert!(!aliases.insert("FR", "french"));
    assert!(aliases.is_empty());
    assert!(aliases.insert("fr", "french"));
    assert_eq!(aliases.canonical("french"), Some("fr"));

    // The configuration the gate used, which made `data().installed()` panic.
    let lang = std::env::temp_dir().join("laravel-rust-locales-core/refused/custom.json");
    let _ = std::fs::remove_dir_all(lang.parent().unwrap());
    std::fs::create_dir_all(lang.parent().unwrap()).unwrap();
    std::fs::write(&lang, "{}").unwrap();
    let locales = Locales::new(
        Arc::new(LocalApplication::new("fr", "en", lang.parent().unwrap())),
        aliases,
    );
    assert_eq!(
        as_data_list(&locales.data().installed()),
        json!([
            ["en", "en", "English", "Anglais"],
            ["fr", "french", "Français", "Français"]
        ])
    );
}

/// The release gate found that an alias could override `_native`, which PHP reserves.
#[test]
fn the_native_display_locale_is_never_an_alias() {
    let aliases = Aliases::from([("fr", "_native"), ("de", "de-DE")]);
    let names = LocaleNames::new(&aliases);
    let native = names
        .all("_native", None)
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(native[0].localized, "Afrikaans");
    let german = names
        .one("_native", "de")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(german.localized, "Deutsch");
    assert_eq!(
        names
            .all(LocaleArg::Null, None)
            .unwrap_or_else(|error| panic!("{error}"))[0]
            .localized,
        "Afrikaans"
    );
    // `_native` as the locale looked up has no row: an error, as PHP's `names:one:de:_native`.
    assert!(names.one("de-DE", "_native").is_err());
    assert_eq!(value("names:one:de:_native")["ok"], json!(false));
}

/// An application that refuses a locale: `set()` reports that nothing happened.
#[test]
fn an_application_that_refuses_a_locale_changes_nothing() {
    struct Refusing;

    impl Application for Refusing {
        fn locale(&self) -> Option<String> {
            Some("fr".to_owned())
        }

        fn fallback_locale(&self) -> Option<String> {
            Some("en".to_owned())
        }

        fn lang_path(&self) -> &Path {
            Path::new("/nonexistent")
        }

        fn set_locale(&self, _locale: &str) -> bool {
            false
        }
    }

    let locales = Locales::new(Arc::new(Refusing), Aliases::new());
    assert_eq!(locales.set("en"), None);
}

/// The recheck of the release gate found the edges of PHP's numeric comparison: integers are
/// compared exactly, `-0` and `0.0` are one number, and an overflow is infinite.
#[test]
fn numeric_aliases_compare_as_php_does() {
    let locales = |aliases: Aliases| {
        Locales::new(
            Arc::new(LocalApplication::new("fr", "en", "/nonexistent")),
            aliases,
        )
    };

    // Two integers PHP can tell apart stay apart.
    let distinct = locales(Aliases::from([
        ("fr", "9007199254740993"),
        ("en", "9007199254740992"),
    ]));
    assert_eq!(distinct.protects(true).len(), 2);

    // `-0` and `0.0` are one number: PHP keeps the first, the current locale's.
    let zeros = locales(Aliases::from([("fr", "0.0"), ("en", "-0")]));
    assert_eq!(zeros.protects(true), vec!["0.0".to_owned()]);

    // An overflow is infinite, so it sorts after every number.
    let overflow = locales(Aliases::from([("fr", "9"), ("en", "2e999")]));
    let available = overflow.available(true);
    let position = |code: &str| available.iter().position(|locale| locale == code).unwrap();
    assert!(position("9") < position("2e999"));
}

#[cfg(any(feature = "http-statuses", feature = "attributes"))]
fn translation_arg<'a>(locale: &'a str) -> LocaleArg<'a> {
    match locale {
        "path" => LocaleArg::Code("../en"),
        "null" | "empty" | "zero" | "unknown" => input(locale),
        _ => LocaleArg::Code(locale),
    }
}

#[cfg(feature = "http-statuses")]
#[test]
fn http_statuses_match_php_for_every_locale() {
    use laravel_rust_locales_core::http_statuses;

    let mut codes = 0;
    let mut messages = 0;
    let mut cases = 0;
    for (id, expected) in starting_with("http-statuses:") {
        let parts: Vec<_> = id.split(':').collect();
        match parts.as_slice() {
            ["locales"] => assert_eq!(json!(http_statuses::locales()), *expected, "case {id}"),
            ["keys"] => assert_eq!(json!(http_statuses::keys()), *expected, "case {id}"),
            ["message-keys"] => {
                assert_eq!(json!(http_statuses::message_keys()), *expected, "case {id}");
            }
            ["codes", locale] => {
                codes += 1;
                assert!(http_statuses::has_locale(locale), "case {id}");
                let service = Locales::new(
                    Arc::new(LocalApplication::new(*locale, "en", "/nonexistent")),
                    Aliases::new(),
                );
                let entries = http_statuses::all(*locale);
                assert_eq!(service.http_statuses(), entries, "case {id}");
                for &entry in entries {
                    let key = entry.key();
                    let text = Some(entry.text());
                    assert_eq!(http_statuses::get(*locale, key), text, "case {id}:{key}");
                    assert_eq!(service.http_status_key(key), text, "case {id}:{key}");
                    if key != "unknownError" {
                        let status = key
                            .parse()
                            .unwrap_or_else(|_| panic!("case {id}: invalid code {key}"));
                        assert_eq!(http_statuses::code(*locale, status), text, "case {id}:{key}");
                        assert_eq!(
                            http_statuses::code_or_unknown(*locale, status),
                            entry.text(),
                            "case {id}:{key}"
                        );
                        assert_eq!(service.http_status(status), text, "case {id}:{key}");
                    }
                }
                let actual = json!(
                    entries
                        .iter()
                        .map(|entry| [entry.key(), entry.text()])
                        .collect::<Vec<_>>()
                );
                assert_eq!(actual, *expected, "case http-statuses:{id}");
            }
            ["messages", locale] => {
                messages += 1;
                let service = Locales::new(
                    Arc::new(LocalApplication::new(*locale, "en", "/nonexistent")),
                    Aliases::new(),
                );
                let entries = http_statuses::messages(*locale);
                for &entry in entries {
                    let (key, text) = (entry.key(), Some(entry.text()));
                    assert_eq!(http_statuses::message(*locale, key), text, "case {id}:{key}");
                    assert_eq!(service.http_status_message(key), text, "case {id}:{key}");
                }
                let actual = json!(
                    entries
                        .iter()
                        .map(|entry| [entry.key(), entry.text()])
                        .collect::<Vec<_>>()
                );
                assert_eq!(actual, *expected, "case http-statuses:{id}");
            }
            ["lookup", locale, key] => {
                let arg = translation_arg(locale);
                let actual = http_statuses::get(arg, key);
                if let Ok(status) = key.parse() {
                    assert_eq!(
                        json!(http_statuses::code(arg, status)),
                        *expected,
                        "case {id}: numeric lookup"
                    );
                }
                assert_eq!(json!(actual), *expected, "case http-statuses:{id}");
            }
            ["message", locale, phrase] => {
                assert_eq!(
                    json!(http_statuses::message(*locale, phrase)),
                    *expected,
                    "case http-statuses:{id}"
                );
            }
            ["translator", "missing", locale, key] => {
                // Deliberate divergence: PHP echoes `"http-statuses.<key>"`; Rust returns `None`.
                assert_eq!(*expected, json!(format!("http-statuses.{key}")), "case {id}");
                assert_eq!(http_statuses::get(*locale, key), None, "case {id}");
                if let Ok(status) = key.parse() {
                    assert_eq!(http_statuses::code(*locale, status), None, "case {id}");
                }
            }
            ["translator", "missing", locale, "message", phrase] => {
                // Deliberate divergence: PHP echoes the phrase; Rust returns `None`.
                assert_eq!(*expected, json!(phrase), "case {id}");
                assert_eq!(http_statuses::message(*locale, phrase), None, "case {id}");
            }
            ["translator", locale, key] => {
                let arg = translation_arg(locale);
                assert_eq!(json!(http_statuses::get(arg, key)), *expected, "case {id}");
                if let Ok(status) = key.parse() {
                    assert_eq!(json!(http_statuses::code(arg, status)), *expected, "case {id}");
                }
            }
            ["translator", locale, "message", phrase] => {
                assert_eq!(
                    json!(http_statuses::message(translation_arg(locale), phrase)),
                    *expected,
                    "case {id}"
                );
            }
            ["translator-fr-de", "unknown", key] => {
                // Deliberate divergence for standalone lookup: PHP falls back to the app's
                // configured fallback (`de`); standalone `http_statuses::get` falls back to `en`.
                // The `Locales` service follows the application's configured fallback (`de`).
                assert_eq!(*expected, json!(http_statuses::get("de", key)), "case {id}");
                assert_eq!(http_statuses::get("qwerty", key), http_statuses::get("en", key));
                let service = Locales::new(
                    Arc::new(LocalApplication::new("qwerty", "de", "/nonexistent")),
                    Aliases::new(),
                );
                assert_eq!(json!(service.http_status_key(key)), *expected, "case {id}");
            }
            ["translator-fr-de", "unknown", "message", phrase] => {
                // PHP's JSON translator returns the English phrase; standalone lookup falls back to `en`,
                // while `Locales::http_status_message` follows the application's configured fallback (`de`).
                assert_eq!(
                    json!(http_statuses::message("qwerty", phrase)),
                    *expected,
                    "case {id}"
                );
                let service = Locales::new(
                    Arc::new(LocalApplication::new("qwerty", "de", "/nonexistent")),
                    Aliases::new(),
                );
                assert_eq!(
                    service.http_status_message(phrase),
                    http_statuses::message("de", phrase),
                    "case {id}: service fallback"
                );
            }
            ["translator-fr-de", locale @ ("null" | "empty" | "zero"), key] => {
                // Deliberate divergence for standalone lookup: PHP uses the app's current locale
                // (`fr`); standalone `http_statuses::get` falls back to `en`, while `Locales`
                // reads the application's current locale (`fr`).
                assert_eq!(*expected, *value("http-statuses:lookup:fr:404"), "case {id}");
                assert_eq!(
                    http_statuses::get(translation_arg(locale), key),
                    http_statuses::get("en", key)
                );
                let service = Locales::new(
                    Arc::new(LocalApplication::new("fr", "de", "/nonexistent")),
                    Aliases::new(),
                );
                assert_eq!(json!(service.http_status_key(key)), *expected, "case {id}");
            }
            _ => panic!("no replay for case http-statuses:{id}"),
        }
        cases += 1;
    }
    assert_eq!((codes, messages, cases), (129, 129, 286));

    for locale in ["", "0", "FR", "qwerty", "fr_FR", "../en"] {
        assert!(!http_statuses::has_locale(locale), "locale {locale:?}");
        assert_eq!(http_statuses::all(locale), http_statuses::all("en"));
        assert_eq!(http_statuses::messages(locale), http_statuses::messages("en"));
    }
    assert_eq!(http_statuses::all(None), http_statuses::all("en"));
    assert_eq!(http_statuses::messages(None), http_statuses::messages("en"));
    assert_eq!(
        json!(http_statuses::code_or_unknown("fr", 999)),
        *value("http-statuses:lookup:fr:unknownError")
    );
    assert_eq!(
        json!(http_statuses::code_or_unknown(None, u16::MAX)),
        *value("http-statuses:message:en:Unknown Error")
    );
    for locale in [input("enum-fr"), input("data-fr")] {
        assert_eq!(
            json!(http_statuses::code(locale, 404)),
            *value("http-statuses:lookup:fr:404")
        );
    }

    let service = Locales::new(
        Arc::new(LocalApplication::new("fr_FR", "en", "/nonexistent")),
        Aliases::from([("fr", "fr_FR")]),
    );
    assert_eq!(
        json!(service.http_status(404)),
        *value("http-statuses:lookup:fr:404")
    );
    assert_eq!(service.http_status(999), None);
    assert_eq!(service.http_status_key("not-a-code"), None);
    assert_eq!(service.http_status_message("Not A Real Status"), None);
}

#[cfg(feature = "attributes")]
#[test]
fn attributes_match_php_for_every_locale() {
    use laravel_rust_locales_core::attributes;

    let mut tables = 0;
    let mut cases = 0;
    for (id, expected) in starting_with("attributes:") {
        let parts: Vec<_> = id.split(':').collect();
        match parts.as_slice() {
            ["locales"] => assert_eq!(json!(attributes::locales()), *expected, "case {id}"),
            ["keys"] => assert_eq!(json!(attributes::keys()), *expected, "case {id}"),
            ["all", locale] => {
                tables += 1;
                assert!(attributes::has_locale(locale), "case {id}");
                let service = Locales::new(
                    Arc::new(LocalApplication::new(*locale, "en", "/nonexistent")),
                    Aliases::new(),
                );
                let entries = attributes::all(*locale);
                assert_eq!(service.attributes(), entries, "case {id}");
                for &entry in entries {
                    let (key, name) = (entry.key(), Some(entry.name()));
                    assert_eq!(attributes::get(*locale, key), name, "case {id}:{key}");
                    assert_eq!(service.attribute(key), name, "case {id}:{key}");
                }
                let actual = json!(
                    entries
                        .iter()
                        .map(|entry| [entry.key(), entry.name()])
                        .collect::<Vec<_>>()
                );
                assert_eq!(actual, *expected, "case attributes:{id}");
            }
            ["lookup", locale, key] => {
                assert_eq!(
                    json!(attributes::get(translation_arg(locale), key)),
                    *expected,
                    "case attributes:{id}"
                );
            }
            ["translator", "missing", locale, key] => {
                // Deliberate divergence: PHP echoes `"validation.attributes.<key>"`; Rust returns `None`.
                assert_eq!(
                    *expected,
                    json!(format!("validation.attributes.{key}")),
                    "case {id}"
                );
                assert_eq!(attributes::get(*locale, key), None, "case {id}");
            }
            ["translator", locale, key] => {
                assert_eq!(
                    json!(attributes::get(translation_arg(locale), key)),
                    *expected,
                    "case attributes:{id}"
                );
            }
            ["translator-fr-de", "unknown", key] => {
                // Deliberate divergence for standalone lookup: PHP falls back to `de`; standalone
                // `attributes::get` falls back to `en`, while `Locales` uses the app's fallback (`de`).
                assert_eq!(*expected, json!(attributes::get("de", key)), "case {id}");
                assert_eq!(attributes::get("qwerty", key), attributes::get("en", key));
                let service = Locales::new(
                    Arc::new(LocalApplication::new("qwerty", "de", "/nonexistent")),
                    Aliases::new(),
                );
                assert_eq!(json!(service.attribute(key)), *expected, "case {id}");
            }
            ["translator-fr-de", locale @ ("null" | "empty" | "zero"), key] => {
                // Deliberate divergence for standalone lookup: PHP uses the app's current locale
                // (`fr`); standalone `attributes::get` falls back to `en`, while `Locales` reads
                // the application's current locale (`fr`).
                assert_eq!(*expected, json!(attributes::get("fr", key)), "case {id}");
                assert_eq!(
                    attributes::get(translation_arg(locale), key),
                    attributes::get("en", key)
                );
                let service = Locales::new(
                    Arc::new(LocalApplication::new("fr", "de", "/nonexistent")),
                    Aliases::new(),
                );
                assert_eq!(json!(service.attribute(key)), *expected, "case {id}");
            }
            _ => panic!("no replay for case attributes:{id}"),
        }
        cases += 1;
    }
    assert_eq!((tables, cases), (129, 149));

    for locale in ["", "0", "FR", "qwerty", "fr_FR", "../en"] {
        assert!(!attributes::has_locale(locale), "locale {locale:?}");
        assert_eq!(attributes::all(locale), attributes::all("en"));
    }
    assert_eq!(attributes::all(None), attributes::all("en"));
    for locale in [input("enum-fr"), input("data-fr")] {
        assert_eq!(
            json!(attributes::get(locale, "first_name")),
            *value("attributes:lookup:fr:first_name")
        );
    }

    let service = Locales::new(
        Arc::new(LocalApplication::new("fr_FR", "en", "/nonexistent")),
        Aliases::from([("fr", "fr_FR")]),
    );
    assert_eq!(
        json!(service.attribute("first_name")),
        *value("attributes:lookup:fr:first_name")
    );
    assert_eq!(service.attribute("nonexistent_field"), None);
}
