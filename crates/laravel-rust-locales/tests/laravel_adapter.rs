//! The adapter against the same fixtures as the core: through the provider, the helpers and the
//! event, in a Laravel for Rust application.
//!
//! Every comparison names its case, so a failure points at the call PHP made.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use laravel::config::Env;
use laravel::event::{Event, listener};
use laravel::foundation::{Application, ApplicationBuilder};
use laravel_rust_locales::{
    Aliases, Locale, LocaleArg, LocaleData, LocaleUpdated, Locales, LocalesServiceProvider,
    LocalizationConfig,
};
use serde_json::{Value, json};

static CASES: LazyLock<Vec<(String, Value)>> = LazyLock::new(|| {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/locales.jsonl");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    text.lines()
        .map(|line| {
            let row: Value =
                serde_json::from_str(line).unwrap_or_else(|error| panic!("locales.jsonl: {error}"));
            (
                row["id"]
                    .as_str()
                    .unwrap_or_else(|| panic!("a case has no id"))
                    .to_owned(),
                row["value"].clone(),
            )
        })
        .collect()
});

/// The cases of one scenario, in id order.
fn cases_of(name: &str) -> Vec<(String, Value)> {
    let prefix = format!("locales:{name}:");
    CASES
        .iter()
        .filter(|(id, _)| id.starts_with(&prefix))
        .cloned()
        .collect()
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

/// An application of the oracle: the scenario's locale, fallback locale, aliases and language
/// directory.
struct Scenario {
    name: &'static str,
    locale: &'static str,
    fallback: &'static str,
    aliases: &'static [(&'static str, &'static str)],
    entries: &'static [&'static str],
}

const INSTALLED: Scenario = Scenario {
    name: "installed",
    locale: "fr",
    fallback: "de",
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
};

const ALIASES: Scenario = Scenario {
    name: "aliases",
    locale: "fr",
    fallback: "de_CH",
    aliases: &[("fr", "fr_FR"), ("de_CH", "de-CH"), ("pt_BR", "pt-br")],
    entries: &[
        "file:fr_FR.json",
        "file:de-CH.json",
        "file:pt-br.json",
        "file:de.json",
    ],
};

static BUILT: AtomicUsize = AtomicUsize::new(0);

/// A base path of its own for one application, removed when it's dropped.
struct Root(PathBuf);

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// An application with the provider and the scenario's files.
fn app(scenario: &Scenario) -> (Application, Root) {
    app_with(scenario, |builder| builder)
}

fn app_with(
    scenario: &Scenario,
    configure: impl FnOnce(ApplicationBuilder) -> ApplicationBuilder,
) -> (Application, Root) {
    let root = Root(std::env::temp_dir().join(format!(
        "laravel-rust-locales-adapter/{}-{}-{}",
        scenario.name,
        std::process::id(),
        BUILT.fetch_add(1, Ordering::Relaxed),
    )));
    let lang = root.0.join("lang");
    std::fs::create_dir_all(&lang).unwrap_or_else(|error| panic!("{}: {error}", lang.display()));
    for entry in scenario.entries {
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
    let aliases = Aliases::from_iter(scenario.aliases.iter().copied());
    let application = configure(
        Application::configure()
            .replace_env(Env::from_iter([
                ("APP_BASE_PATH", root.0.to_string_lossy().to_string()),
                (
                    "APP_KEY",
                    "base64:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=".to_owned(),
                ),
                ("APP_ENV", "testing".to_owned()),
                ("APP_LOCALE", scenario.locale.to_owned()),
                ("APP_FALLBACK_LOCALE", scenario.fallback.to_owned()),
            ]))
            .with_config(move |config, _| {
                config.section_mut::<LocalizationConfig>().aliases = aliases;
            })
            .with_providers(|providers| {
                providers.add(LocalesServiceProvider::new());
            }),
    )
    .create();
    (application, root)
}

/// Replay one case through the helpers of the crate and compare.
async fn replay(id: &str, expected: &Value) {
    let parts: Vec<&str> = id.split(':').skip(2).collect();
    let aliased = |suffix: &str| suffix == "aliased";
    match parts.as_slice() {
        ["available" | "installed" | "uninstalled" | "protects", suffix] => {
            let list = match parts[0] {
                "available" => laravel_rust_locales::available(aliased(suffix)).await,
                "installed" => laravel_rust_locales::installed(aliased(suffix)).await,
                "uninstalled" => laravel_rust_locales::uninstalled(aliased(suffix)).await,
                _ => laravel_rust_locales::protects(aliased(suffix)).await,
            }
            .unwrap_or_else(|error| panic!("case {id}: {error}"));
            assert_eq!(json!(list), *expected, "case {id}");
        }
        ["current" | "fallback", suffix] => {
            let actual = if parts[0] == "current" {
                laravel_rust_locales::current(aliased(suffix)).await
            } else {
                laravel_rust_locales::fallback(aliased(suffix)).await
            }
            .unwrap_or_else(|error| panic!("case {id}: {error}"));
            assert_eq!(json!(actual), *expected, "case {id}");
        }
        ["data", method] => {
            let locales = laravel_rust_locales::locales()
                .await
                .unwrap_or_else(|error| panic!("case {id}: {error}"));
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
            assert_eq!(actual, expected, "case {id}");
        }
        ["info", "default"] => assert_info(laravel_rust_locales::info(LocaleArg::Null).await, id, expected),
        ["reload"] => {}
        ["set", _] => {}
        [
            method @ ("isAvailable" | "isInstalled" | "isProtected" | "fromAlias" | "toAlias" | "info"),
            name,
        ] => {
            let arg = input(name);
            let actual = match *method {
                "isAvailable" => laravel_rust_locales::is_available(arg)
                    .await
                    .map(|found| json!(found)),
                "isInstalled" => laravel_rust_locales::is_installed(arg)
                    .await
                    .map(|found| json!(found)),
                "isProtected" => laravel_rust_locales::is_protected(arg)
                    .await
                    .map(|found| json!(found)),
                "fromAlias" => laravel_rust_locales::from_alias(arg)
                    .await
                    .map(|found| json!(found)),
                "toAlias" => laravel_rust_locales::to_alias(arg)
                    .await
                    .map(|found| json!(found)),
                _ => return assert_info(laravel_rust_locales::info(arg).await, id, expected),
            }
            .unwrap_or_else(|error| panic!("case {id}: {error}"));
            assert_eq!(actual, *expected, "case {id}");
        }
        _ => {
            let sweep = parts.iter().any(|part| *part == "enum" || *part == "string");
            assert!(sweep, "no replay for case {id}");
        }
    }
}

/// Compare `info()` with a PHP outcome.
fn assert_info(result: laravel::Result<LocaleData>, id: &str, expected: &Value) {
    match result {
        Ok(data) => {
            // A case that PHP answered with a plain value is a success.
            let value = if expected.get("ok").is_some() {
                &expected["value"]
            } else {
                expected
            };
            assert_eq!(
                json!({ "ok": true, "value": as_data(&data) }),
                json!({ "ok": true, "value": data_value(value) }),
                "case {id}"
            );
        }
        Err(error) => {
            assert_eq!(
                expected["ok"],
                json!(false),
                "case {id}: PHP succeeded, the port gave {error}"
            );
            if expected["error"] == json!("LaravelLang\\Exceptions\\UnknownLocaleException") {
                assert_eq!(json!(error.to_string()), expected["message"], "case {id}");
            }
        }
    }
}

/// Replay the lists and the lookups of a scenario, one application scope per case.
async fn replay_lists(spec: &Scenario) -> usize {
    let (application, _root) = app(spec);
    let mut replayed = 0;
    for (id, expected) in cases_of(spec.name) {
        if id.contains(":enum:") || id.contains(":string:") || id.contains(":set:") {
            continue;
        }
        application
            .scope(async move || replay(&id, &expected).await)
            .await;
        replayed += 1;
    }
    replayed
}

#[tokio::test]
async fn provider_registers_the_service() {
    let (application, _root) = app(&INSTALLED);
    application
        .scope(async || {
            let locales = laravel::resolve::<Locales>().await?;
            assert_eq!(locales.available(false).len(), 129);
            assert_eq!(locales.current(true), "fr");
            assert_eq!(locales.fallback(true), "de");
            assert_eq!(locales.aliases().len(), 0);
            assert_eq!(
                locales.core().application().lang_path(),
                laravel::config().app.base_path.join("lang")
            );
            assert!(locales.is_installed("nl"));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn helpers_match_the_facade() {
    // The PHP fixtures of two scenarios, through the helpers and the provider.
    assert_eq!(replay_lists(&INSTALLED).await, 111 - 13);
    assert_eq!(replay_lists(&ALIASES).await, 111 - 13);
}

#[tokio::test]
async fn aliases_come_from_the_configuration() {
    // The `aliases` scenario ran with its aliases in the configuration. An application can also
    // add one after the provider ran.
    let (application, _root) = app_with(&INSTALLED, |builder| {
        builder.with_config(|config, _| {
            config
                .section_mut::<LocalizationConfig>()
                .aliases
                .insert("en", "en-US");
        })
    });
    application
        .scope(async || {
            assert_eq!(laravel_rust_locales::current(true).await?, "fr");
            assert_eq!(
                laravel_rust_locales::to_alias("en").await?,
                Some("en-US".to_owned())
            );
            assert_eq!(
                laravel_rust_locales::from_alias("en-US").await?,
                Some("en".to_owned())
            );
            assert!(
                laravel_rust_locales::installed(true)
                    .await?
                    .contains(&"en-US".to_owned())
            );
            let available = laravel_rust_locales::available(true).await?;
            assert!(available.contains(&"en-US".to_owned()) && !available.contains(&"en".to_owned()));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn the_language_directory_defaults_like_php() {
    // PHP's `lang_path()` is `resources/lang` when that directory exists, and `lang` in the
    // base path otherwise.
    let root = Root(std::env::temp_dir().join(format!(
        "laravel-rust-locales-adapter/lang-path-{}-{}",
        std::process::id(),
        BUILT.fetch_add(1, Ordering::Relaxed),
    )));
    for directory in ["resources/lang", "lang"] {
        std::fs::create_dir_all(root.0.join(directory)).unwrap_or_else(|error| panic!("{error}"));
    }
    std::fs::write(root.0.join("resources/lang/nl.json"), "{}").unwrap();
    std::fs::write(root.0.join("lang/sv.json"), "{}").unwrap();
    let application = Application::configure()
        .replace_env(Env::from_iter([
            ("APP_BASE_PATH", root.0.to_string_lossy().to_string()),
            (
                "APP_KEY",
                "base64:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=".to_owned(),
            ),
            ("APP_ENV", "testing".to_owned()),
        ]))
        .with_providers(|providers| {
            providers.add(LocalesServiceProvider::new());
        })
        .create();
    application
        .scope(async || {
            let locales = laravel_rust_locales::locales().await?;
            assert_eq!(
                locales.core().application().lang_path(),
                laravel::config().app.base_path.join("resources/lang")
            );
            // `nl` comes from `resources/lang`; `sv` sits in the other directory, which PHP
            // doesn't read either.
            assert_eq!(
                laravel_rust_locales::installed(false).await?,
                vec!["en".to_owned(), "nl".to_owned()]
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

/// PHP throws a `SourcePathException` for an entry of the language directory that leads out of
/// the project; the port leaves the entry out, so nothing outside the base path is read.
#[cfg(unix)]
#[tokio::test]
async fn a_link_out_of_the_project_is_left_out() {
    let (application, root) = app(&INSTALLED);
    let outside = std::env::temp_dir().join(format!(
        "laravel-rust-locales-adapter/outside-{}",
        BUILT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("ja.json"), "{}").unwrap();
    std::os::unix::fs::symlink(&outside, root.0.join("lang/vendor/linked")).unwrap();
    std::os::unix::fs::symlink(outside.join("ja.json"), root.0.join("lang/ko.json")).unwrap();
    let _ = std::fs::remove_dir_all(std::env::temp_dir().join("laravel-rust-locales-adapter/outside"));

    application
        .scope(async || {
            let installed = laravel_rust_locales::installed(false).await?;
            assert!(
                installed.contains(&"nl".to_owned()),
                "the package inside the project counts"
            );
            assert!(
                !installed.contains(&"ja".to_owned()),
                "the linked directory doesn't"
            );
            assert!(!installed.contains(&"ko".to_owned()), "the linked file doesn't");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
    let _ = std::fs::remove_dir_all(&outside);
}

#[tokio::test]
async fn set_changes_the_locale_of_the_request() {
    let (application, _root) = app(&INSTALLED);
    for (id, expected) in cases_of("installed") {
        if !id.contains(":set:") || id.contains(":enum:") {
            continue;
        }
        let name = id.rsplit(':').next().unwrap_or_default().to_owned();
        let full = id.clone();
        application
            .scope(async move || {
                let locales = laravel_rust_locales::locales().await?;
                let changed = locales.set(input(&name)).await?;
                let events: Vec<Value> = changed
                    .iter()
                    .map(|event| json!({ "locale": event.locale, "previousLocale": event.previous_locale }))
                    .collect();
                let locale = locales.core().application().locale().unwrap_or_default();
                assert_eq!(
                    json!({ "locale": locale, "events": events }),
                    expected,
                    "case {full}"
                );
                Ok::<(), laravel::Error>(())
            })
            .await
            .unwrap_or_else(|error| panic!("case {id}: {error}"));
    }

    // A locale that was set lasts for the request only, and the listeners hear of it.
    let seen: Seen = Arc::default();
    let (application, _root) = app_with(&INSTALLED, |builder| {
        let seen = Arc::clone(&seen);
        builder
            .with_events(|events, _| {
                events.listen(record_locale_update);
            })
            .with_services(move |app| {
                app.instance(seen);
            })
    });
    application
        .scope(async || {
            let locales = laravel_rust_locales::locales().await?;
            assert_eq!(locales.current(false), "fr");
            let event = locales.set("en").await?;
            assert_eq!(laravel::lang::locale(), "en");
            laravel::lang::set_locale("fr");
            assert_eq!(locales.current(false), "fr");
            laravel::lang::set_locale("en");
            assert_eq!(
                event,
                Some(LocaleUpdated {
                    locale: "en".to_owned(),
                    previous_locale: Some("fr".to_owned())
                })
            );
            assert_eq!(locales.current(false), "en");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
    application
        .scope(async || {
            // The next request starts with the configured locale again.
            assert_eq!(laravel_rust_locales::current(false).await?, "fr");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
    assert_eq!(
        seen.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).len(),
        1
    );

    // Outside the application, in a task spawned the plain way, `set()` does nothing and
    // doesn't panic, on the adapter and on the core service it holds: there is no request whose
    // locale it could change.
    let locales = application
        .scope(async || laravel_rust_locales::locales().await.unwrap())
        .await;
    let outside = tokio::spawn(async move {
        let core = locales.core().set("en").map(|change| change.locale);
        locales.set("en").await.unwrap();
        core
    })
    .await
    .unwrap();
    assert_eq!(outside, None);
}

/// What the listener below heard.
type Seen = Arc<std::sync::Mutex<Vec<LocaleUpdated>>>;

/// A listener of the package's event, as an application writes one with `#[listener]`.
#[listener]
pub async fn record_locale_update(event: Event<LocaleUpdated>, seen: laravel::container::Inject<Seen>) {
    seen.lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .push((*event).clone());
}

#[cfg(feature = "http-statuses")]
#[tokio::test]
async fn http_status_helpers_follow_the_current_locale() -> laravel::Result<()> {
    use laravel::http::StatusCode;
    use laravel_rust_locales::{http_status, http_status_key, http_status_message, http_statuses};

    let (application, _root) = app(&INSTALLED);
    application
        .scope(async || {
            let locales = laravel_rust_locales::locales().await?;
            assert_eq!(http_status(404).await?, Some("Non trouvé"));
            assert_eq!(http_status_key("unknownError").await?, Some("Erreur inconnue"));
            assert_eq!(http_status_message("Not Found").await?, Some("Non trouvé"));
            assert_eq!(
                locales.http_status_text(StatusCode::NOT_FOUND),
                Some("Non trouvé")
            );
            assert_eq!(http_status(999).await?, None);
            assert_eq!(http_status_message("Not A Real Status").await?, None);

            assert!(locales.set("de").await?.is_some());
            assert_eq!(http_status(404).await?, Some("Nicht gefunden"));
            assert_eq!(http_status_key("unknownError").await?, Some("Unbekannter Fehler"));
            assert_eq!(http_status_message("Not Found").await?, Some("Nicht gefunden"));
            assert_eq!(
                locales.http_status_text(StatusCode::NOT_FOUND),
                http_statuses::code("de", 404)
            );
            Ok(())
        })
        .await
}

#[cfg(feature = "attributes")]
#[tokio::test]
async fn validation_uses_the_current_locale_for_attribute_labels() -> laravel::Result<()> {
    use laravel::validation::{Rule, Rules, ValidationError};
    use laravel_rust_locales::{attribute, attributes};

    let (application, _root) = app(&INSTALLED);
    application
        .scope(async || {
            let locales = laravel_rust_locales::locales().await?;
            let rules = || {
                Rules::new()
                    .field("address", [Rule::required().message("Missing :attribute.")])
                    .field("custom_field", [Rule::required().message("Missing :attribute.")])
                    .label("custom_field", "custom label")
            };
            let input = serde_json::Map::new();

            assert_eq!(attribute("address").await?, Some("adresse"));
            assert_eq!(attribute("custom_field").await?, None);
            let french = locales.apply_validation_labels(rules(), ["address", "custom_field"]);
            let Err(ValidationError::Invalid(errors)) = french.validate(&input).await else {
                panic!("expected invalid input in French");
            };
            assert_eq!(errors.errors()["address"], ["Missing adresse."]);
            assert_eq!(errors.errors()["custom_field"], ["Missing custom label."]);

            assert!(locales.set("de").await?.is_some());
            assert_eq!(attribute("address").await?, Some("Adresse"));
            assert_eq!(attribute("address").await?, attributes::get("de", "address"));
            let german = locales.apply_validation_labels(rules(), ["address"]);
            let Err(ValidationError::Invalid(errors)) = german.validate(&input).await else {
                panic!("expected invalid input in German");
            };
            assert_eq!(errors.errors()["address"], ["Missing Adresse."]);
            Ok(())
        })
        .await
}
