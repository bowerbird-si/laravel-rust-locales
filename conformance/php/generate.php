<?php

/**
 * The PHP oracle for this port's conformance fixtures.
 *
 * Runs against the pinned laravel-lang packages and laravel/framework in `composer.lock`, inside
 * the image named in `parity.toml`. Run it through `scripts/kit parity regenerate`, never by hand
 * for fixtures that get committed.
 *
 * Output contract (format version 1):
 * - `manifest.json` records where the fixtures came from;
 * - `inventory.json` lists every public method the three packages declare (it has no cases);
 * - every other file holds cases: objects with an `"id"`, one JSON object per line (`.jsonl`)
 *   or one pretty-printed document (`.json`).
 */

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

// A Laravel application turns every warning into an exception (HandleExceptions). So does the
// oracle: a call that only works because PHP ignores a warning is recorded as a failure.
set_error_handler(static function (int $number, string $message, string $file = '', int $line = 0): bool {
    if ((error_reporting() & $number) && ! in_array($number, [E_DEPRECATED, E_USER_DEPRECATED], true)) {
        throw new ErrorException($message, 0, $number, $file, $line);
    }

    return true;
});

use Composer\InstalledVersions;
use Illuminate\Config\Repository;
use Illuminate\Filesystem\Filesystem as BaseFilesystem;
use Illuminate\Filesystem\FilesystemServiceProvider;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Events\LocaleUpdated;
use Illuminate\Support\Collection;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Facade;
use Illuminate\Translation\TranslationServiceProvider;
use LaravelLang\Config\LangConfigServiceProvider;
use LaravelLang\Filesystem\Filesystem as LangFilesystem;
use LaravelLang\LocaleList\Direction;
use LaravelLang\LocaleList\Locale;
use LaravelLang\LocaleNames\LocaleData;
use LaravelLang\LocaleNames\LocaleNames;
use LaravelLang\Locales\Facades\Locales;
use LaravelLang\Locales\Services\DataService;
use LaravelLang\Locales\Services\MainService;
use LaravelLang\NativeLocaleNames\Enums\SortBy;
use LaravelLang\NativeLocaleNames\Helpers\Arr;
use LaravelLang\NativeLocaleNames\Helpers\Path;
use LaravelLang\NativeLocaleNames\LocaleNames as NativeLocaleNames;
use LaravelLang\NativeLocaleNames\Services\Filesystem;
use LaravelLang\Publisher\Collectors\PluginCollector;
use LaravelLang\Publisher\Collectors\SourceCollector;
use LaravelLang\Publisher\Contracts\Decorator;
use LaravelLang\Publisher\LangPublisherServiceProvider;
use LaravelLang\Publisher\Loaders\TranslationLoader;

const GENERATOR = 'conformance/php/generate.php';
const FORMAT_VERSION = 1;
const WITHOUT_CASES = ['manifest.json', 'inventory.json'];
const SORTS = ['none' => SortBy::None, 'key' => SortBy::Key, 'value' => SortBy::Value];

$outDir = dirname(__DIR__) . '/fixtures';
if (! is_dir($outDir)) {
    mkdir($outDir, 0775, true);
}

/**
 * Encode for a fixture. Escapes nothing that JSON allows unescaped and fails loudly on bad input.
 */
function j(mixed $value, int $flags = 0): string
{
    return json_encode($value, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_THROW_ON_ERROR | $flags);
}

/** The files this run wrote, to count their cases and to delete anything left over. */
$written = [];

function writeJson(string $name, mixed $data): void
{
    file_put_contents(dirname(__DIR__) . "/fixtures/{$name}", j($data, JSON_PRETTY_PRINT) . "\n");
    $GLOBALS['written'][] = $name;
}

/** One case per line: stable, diffable and greppable by case id. */
function writeJsonl(string $name, iterable $rows): void
{
    $text = '';
    foreach ($rows as $row) {
        $text .= j($row) . "\n";
    }
    file_put_contents(dirname(__DIR__) . "/fixtures/{$name}", $text);
    $GLOBALS['written'][] = $name;
}

/**
 * Run a call that is expected to succeed or to fail. Unexpected failures propagate and stop the
 * run; the caller says which with `$mayFail`.
 */
function outcome(callable $call, bool $mayFail = false): array
{
    try {
        return ['ok' => true, 'value' => $call()];
    } catch (Throwable $e) {
        if (! $mayFail) {
            throw $e;
        }
        return ['ok' => false, 'error' => $e::class, 'message' => $e->getMessage()];
    }
}

/** Turn `[id => value]` into `[{id, value}]` rows. */
function rows(array $cases): array
{
    return array_map(fn ($id, $value) => ['id' => $id, 'value' => $value], array_keys($cases), $cases);
}

/** A `LocaleData` object as the four values a fixture can compare. */
function data(LocaleData $value): array
{
    return get_object_vars($value);
}

/** A collection of `LocaleData` objects as those four values. */
function dataList(Collection $value): array
{
    return $value->map(data(...))->values()->all();
}

/** An ordered array as `[key, value]` rows, in its order. */
function pairs(array $values): array
{
    return array_map(fn ($key, $value) => [$key, $value], array_keys($values), $values);
}

/** An ordered array as `[string_key, value]` rows, preserving numeric status-code keys as strings. */
function stringPairs(array $values): array
{
    return array_map(fn ($key, $value) => [(string) $key, $value], array_keys($values), $values);
}

/** The id of a locale in a case id: `null` for none, `enum-<name>` for an enum case. */
function locale_id(Locale|string|null $locale): string
{
    return $locale instanceof Locale ? 'enum-' . $locale->name : ($locale ?? 'null');
}

$codes = Locale::values();

// ---------------------------------------------------------------------------
// 1. Inventory: every public method the three packages declare, so a test can check that the
//    coverage matrix leaves nothing out.
// ---------------------------------------------------------------------------
$inventory = ['methods' => [], 'properties' => []];
$classes = [
    Locale::class,
    Direction::class,
    SortBy::class,
    Arr::class,
    Path::class,
    Filesystem::class,
    NativeLocaleNames::class,
    LocaleData::class,
    LocaleNames::class,
    MainService::class,
    DataService::class,
];
foreach ($classes as $class) {
    $reflection = new ReflectionClass($class);
    foreach ($reflection->getMethods(ReflectionMethod::IS_PUBLIC) as $method) {
        if ($method->getDeclaringClass()->getName() !== $class) {
            continue;
        }
        $inventory['methods'][] = [
            'method' => $class . '::' . $method->getName(),
            'parameters' => array_map(fn ($p) => '$' . $p->getName(), $method->getParameters()),
            'return' => (string) $method->getReturnType(),
        ];
    }
    foreach ($reflection->getProperties(ReflectionProperty::IS_PUBLIC) as $property) {
        $inventory['properties'][] = $class . '::$' . $property->getName();
    }
}
writeJson('inventory.json', $inventory);

// ---------------------------------------------------------------------------
// 2. locale-list: the enum and its helpers.
// ---------------------------------------------------------------------------
$listCases = [
    'list:locale-cases' => array_map(fn (Locale $locale) => [$locale->name, $locale->value], Locale::cases()),
    'list:locale-values' => Locale::values(),
    'list:locale-collection-values' => Locale::collection()->values()->all(),
    'list:locale-collection-cases' => array_map(fn (Locale $locale) => $locale->value, Locale::collection(false)->all()),
    'list:locale-collection-default' => Locale::collection()->values()->all(),
    'list:direction-cases' => array_map(fn (Direction $direction) => [$direction->name, $direction->value], Direction::cases()),
    'list:sort-by-cases' => array_map(fn (SortBy $sort) => [$sort->name, $sort->value], SortBy::cases()),
];
foreach (['qwerty', '', 'FR', 'fr_FR', '0', '_native'] as $code) {
    $listCases["list:try-from:{$code}"] = Locale::tryFrom($code)?->name;
}
foreach ($codes as $code) {
    $listCases["list:from:{$code}"] = Locale::from($code)->name;
}
$listCases['list:from:unknown'] = outcome(fn () => Locale::from('qwerty')->name, mayFail: true);
writeJson('list.json', ['cases' => rows($listCases)]);

// ---------------------------------------------------------------------------
// 3. native-locale-names: every file in every sort order, then the edge cases.
// ---------------------------------------------------------------------------
$nativePackage = dirname((new ReflectionClass(NativeLocaleNames::class))->getFileName());
$files = array_map(fn ($file) => basename($file, '.json'), glob("{$nativePackage}/../data/*.json") ?: []);
sort($files);

$native = [];
foreach ($files as $file) {
    foreach (SORTS as $sort => $sortBy) {
        $native["native:{$file}:{$sort}"] = pairs(NativeLocaleNames::get($file, $sortBy));
    }
}
writeJsonl('native.jsonl', rows($native));

$nativeCases = [];
foreach (['null' => null, 'empty' => '', 'zero' => '0', 'en' => 'en', 'upper' => 'EN', 'native' => '_native', 'unknown' => 'qwerty'] as $id => $locale) {
    foreach (SORTS as $sort => $sortBy) {
        $nativeCases["native:get:{$id}:{$sort}"] = pairs(NativeLocaleNames::get($locale, $sortBy));
    }
}
$nativeCases['native:get:enum:key'] = pairs(NativeLocaleNames::get(Locale::French, SortBy::Key));
// A path in the locale reaches another file of the package, as a plain code does.
$nativeCases['native:get:path'] = pairs(NativeLocaleNames::get('../data/en'));
$nativeCases['native:get:path-is-english'] = NativeLocaleNames::get('../data/en') === NativeLocaleNames::get('en');
$nativeCases['native:get:default-is-not-english'] = NativeLocaleNames::get() !== NativeLocaleNames::get('en');
$nativeCases['native:get:count'] = count(NativeLocaleNames::get());

NativeLocaleNames::$default = 'fr';
$nativeCases['native:default-changed:null'] = pairs(NativeLocaleNames::get());
$nativeCases['native:default-changed:unknown-is-french'] = NativeLocaleNames::get('qwerty') === NativeLocaleNames::get('fr');
$nativeCases['native:default-changed:null-key'] = pairs(NativeLocaleNames::get(null, SortBy::Key));
NativeLocaleNames::$default = '_native';

foreach (['en' => true, '_native' => true, 'unknown' => false, '' => false, '0' => false, '../data/en' => true] as $code => $expected) {
    $nativeCases["native:path-exists:{$code}"] = [Path::exists((string) $code), $expected];
}
$nativeCases['native:path-resolve-real'] = str_ends_with((string) Path::resolve('en'), '/data/en.json');
$nativeCases['native:path-resolve-plain'] = str_ends_with((string) Path::resolve('en', false), '/data/en.json');
$nativeCases['native:path-resolve-unknown'] = Path::resolve('qwerty');
$nativeCases['native:filesystem-load-missing'] = Filesystem::load('/nonexistent/laravel-rust-locales.json');
$nativeCases['native:filesystem-load-directory'] = Filesystem::load(__DIR__);
$nativeCases['native:filesystem-load-native'] = count(Filesystem::load(Path::resolve('_native')));
$nativeCases['native:arr-sort-by-none'] = pairs(Arr::sortBy(['b' => '2', 'a' => '10', 'c' => 'x'], SortBy::None));
$nativeCases['native:arr-sort-by-key'] = pairs(Arr::sortBy(['b' => '2', 'a' => '10', 'c' => 'x'], SortBy::Key));
$nativeCases['native:arr-sort-by-value'] = pairs(Arr::sortBy(['b' => '2', 'a' => '10', 'c' => 'x'], SortBy::Value));
$nativeCases['native:arr-sort'] = pairs(Arr::sort(['b' => '2', 'a' => '10', 'c' => 'x']));
$nativeCases['native:arr-ksort'] = pairs(Arr::ksort(['b' => '2', 'a' => '10', 'c' => 'x']));
writeJson('native.json', ['cases' => rows($nativeCases)]);

// ---------------------------------------------------------------------------
// 4. locale-names: `all()` for every display locale, its sorted orders, and `one()`.
// ---------------------------------------------------------------------------
$app = makeApp('en', 'en', [], []);
$namesService = $app->make(LocaleNames::class);

$namesCases = [];
foreach ($files as $file) {
    $namesCases["names:all:{$file}"] = dataList($namesService->all($file));
    $namesCases["names:all-keyed:{$file}"] = array_keys($namesService->all($file)->all());
    $namesCases["names:sorted:{$file}:ascending"] = $namesService->all($file, SortDirection::Ascending)->keys()->all();
    $namesCases["names:sorted:{$file}:descending"] = $namesService->all($file, SortDirection::Descending)->keys()->all();
}
writeJsonl('names.jsonl', rows($namesCases));

$namesCases = [];
foreach (['en', '_native', 'de', 'fr'] as $display) {
    foreach (['en', '_native', 'fr', 'de_CH', 'qwerty', '../data/de', ''] as $target) {
        $namesCases["names:one:{$display}:{$target}"] = outcome(fn () => data($namesService->one($display, $target)), mayFail: true);
    }
}
$namesCases['names:one:enum:enum'] = data($namesService->one(Locale::German, Locale::French));
$namesCases['names:one:null:enum'] = data($namesService->one(null, Locale::French));
$namesCases['names:one:empty-equals-native'] = outcome(fn () => data($namesService->one('', '')) === data($namesService->one('_native', '_native')), mayFail: true);
foreach (['', 'qwerty', '../data/de', '0'] as $display) {
    $namesCases["names:all-unknown:{$display}"] = outcome(fn () => $namesService->all($display)->count(), mayFail: true);
}
writeJson('names.json', ['cases' => rows($namesCases)]);

$app = makeApp('en', 'en', ['de' => 'de_DE', 'fr' => 'fr_FR', 'pt_BR' => 'pt-br'], []);
$namesService = $app->make(LocaleNames::class);
$namesCases = [];
foreach ([['de', 'fr'], ['de_DE', 'fr_FR'], [Locale::German, Locale::French], ['_native', 'fr_FR'], [null, 'fr_FR'], ['de', 'pt-br'], ['de', 'pt_BR'], ['fr_FR', 'de_DE']] as [$display, $target]) {
    $namesCases['names:one-aliases:' . locale_id($display) . ':' . locale_id($target)] = outcome(fn () => data($namesService->one($display, $target)), mayFail: true);
}
$namesCases['names:all-aliases:de_DE:fr'] = data($namesService->all('de_DE')->get('fr'));
$namesCases['names:all-aliases:de_DE:keys'] = array_keys($namesService->all('de_DE')->all());
$namesCases['names:all-aliases:de_DE:count'] = $namesService->all('de_DE')->count();
$namesCases['names:all-aliases:de_DE:fr_FR'] = $namesService->all('de_DE')->has('fr_FR');
writeJson('names_aliases.json', ['cases' => rows($namesCases)]);

// ---------------------------------------------------------------------------
// 5. locales: every scenario builds an application of its own, then records every method.
// ---------------------------------------------------------------------------
$scenarios = [
    'plain' => ['en', 'en', [], []],
    'installed' => ['fr', 'de', [], ['dir:en', 'file:fr.json', 'dir:de', 'file:vendor/acme/nl.json', 'file:vendor/acme/pt_BR.json', 'dir:vendor/other', 'file:sv.txt', 'file:xx.json', 'dir:foo', 'file:.hidden.json', 'dir:.dotdir', 'file:sub/nl.json', 'file:en.json.bak', 'file:fr.json.bak']],
    'aliases' => ['fr', 'de_CH', ['fr' => 'fr_FR', 'de_CH' => 'de-CH', 'pt_BR' => 'pt-br'], ['file:fr_FR.json', 'file:de-CH.json', 'file:pt-br.json', 'file:de.json']],
    'unknown' => ['qwerty', 'bar', [], ['file:en.json']],
    'null-fallback' => ['sv', null, [], ['file:sv.json']],
    'info-display' => ['de', 'en', [], ['file:de.json']],
    'all-installed' => ['sv', 'zu', [], array_map(fn ($code) => "file:{$code}.json", $codes)],
    'zero-locale' => ['0', 'en', [], ['file:0']],
    // Aliases that are other locales' codes, a code hidden behind an alias, and aliases that are
    // numbers: every method resolves its argument as PHP does, once more in `DataService`.
    'overlapping' => ['fr', 'en', ['fr' => 'de', 'de' => 'fr', 'pt' => 'pt_BR'], ['file:fr.json', 'file:de.json', 'file:pt.json']],
    'shadowed' => ['en', 'en', ['en' => 'fr'], ['file:en.json', 'file:fr.json']],
    'numeric' => ['fr', 'en', ['fr' => '1', 'en' => '01'], ['file:fr.json']],
    // An alias that is the reserved display locale, and numbers next to text.
    'native-alias' => ['fr', 'en', ['fr' => '_native'], ['file:fr.json']],
    'numeric-mixed' => ['fr', 'fr', ['fr' => '1', 'en' => '01', 'de' => '0a'], ['file:de.json', 'file:vendor/pkg/en.json']],
];

$localesCases = [];
foreach ($scenarios as $name => [$locale, $fallback, $aliases, $entries]) {
    $app = makeApp($locale, $fallback, $aliases, $entries);
    $service = $app->make(MainService::class);

    foreach ([['aliased', true], ['canonical', false]] as [$suffix, $aliased]) {
        foreach (['available', 'installed', 'uninstalled', 'protects'] as $method) {
            $localesCases["locales:{$name}:{$method}:{$suffix}"] = $service->{$method}($aliased)->values()->all();
        }
        $localesCases["locales:{$name}:current:{$suffix}"] = Locales::current($aliased);
        $localesCases["locales:{$name}:fallback:{$suffix}"] = Locales::fallback($aliased);
    }

    $dataService = Locales::data();
    foreach (['available', 'current', 'fallback', 'installed', 'protects', 'uninstalled'] as $method) {
        $value = $dataService->{$method}();
        $localesCases["locales:{$name}:data:{$method}"] = $value instanceof Collection ? dataList($value) : data($value);
    }

    foreach (localesInputs() as $input => $value) {
        foreach (['isAvailable', 'isInstalled', 'isProtected', 'fromAlias', 'toAlias'] as $method) {
            $localesCases["locales:{$name}:{$method}:{$input}"] = Locales::{$method}($value);
        }
        $localesCases["locales:{$name}:info:{$input}"] = outcome(fn () => data(Locales::info($value)), mayFail: true);
    }
    $localesCases["locales:{$name}:info:default"] = data(Locales::info());

    foreach (localesInputs() as $input => $value) {
        $localesCases["locales:{$name}:set:{$input}"] = setOutcome($app, $value, $locale);
    }

    $translator = $app->make('translator');
    $localesCases["locales:{$name}:reload"] = outcome(function () use ($app, $translator): bool {
        Locales::reload();

        return $app->make('translator') !== $translator;
    });

    if (in_array($name, ['plain', 'all-installed'], true)) {
        foreach (Locale::cases() as $case) {
            $localesCases["locales:{$name}:is-available:enum:{$case->value}"] = Locales::isAvailable($case);
            $localesCases["locales:{$name}:is-available:string:{$case->value}"] = Locales::isAvailable($case->value);
            $localesCases["locales:{$name}:is-installed:enum:{$case->value}"] = Locales::isInstalled($case);
            $localesCases["locales:{$name}:is-installed:string:{$case->value}"] = Locales::isInstalled($case->value);
            $localesCases["locales:{$name}:is-protected:enum:{$case->value}"] = Locales::isProtected($case);
            $localesCases["locales:{$name}:set:enum:{$case->value}"] = setOutcome($app, $case, $locale);
        }
    }
}
writeJsonl('locales.jsonl', rows($localesCases));

$normalizeCases = [];
foreach ([null, Locale::French, new LocaleData('fr', 'fr_FR', 'Français', 'French'), 'de', '0', '', ['fr'], 123, true, 1.5] as $index => $value) {
    $normalizeCases[sprintf('normalize:%s:%d', get_debug_type($value), $index)] = [Locales::acceptsInput($value), Locales::normalize($value)];
}
writeJson('normalize.json', ['cases' => rows($normalizeCases)]);

// ---------------------------------------------------------------------------
// 6. http-statuses and 7. attributes: published through laravel-lang/publisher
//    and laravel-lang/filesystem from laravel-lang/http-statuses,
//    laravel-lang/attributes and laravel-lang/library.
// ---------------------------------------------------------------------------
$pubApp = makeApp('en', 'en', [], []);
$pubApp->register(LangPublisherServiceProvider::class);
$langFs = $pubApp->make(LangFilesystem::class);
$plugins = $pubApp->make(PluginCollector::class)->find();
$sources = $pubApp->make(SourceCollector::class)->all($plugins);
$translationLoader = $pubApp->make(TranslationLoader::class);
$decorator = $pubApp->make(Decorator::class);
$libraryPath = $langFs->libraryPath();
if ($libraryPath === null) {
    throw new RuntimeException('laravel-lang/library path could not be resolved');
}

$httpCodeSource = $sources['{locale}/http-statuses.php'][0]['items'] ?? null;
$httpMsgSource = $sources['{locale}.json'][0]['items'] ?? null;
$attrSourceDotted = $sources['{locale}/validation.php'][0]['items'] ?? null;
if (! is_array($httpCodeSource) || ! is_array($httpMsgSource) || ! is_array($attrSourceDotted)) {
    throw new RuntimeException('expected http-statuses and attributes sources from PluginCollector');
}

$attrSource = [];
foreach ($attrSourceDotted as $key => $english) {
    if (! is_string($key) || ! str_starts_with($key, 'attributes.')) {
        throw new RuntimeException("unexpected validation.php source key: {$key}");
    }
    $attrSource[substr($key, strlen('attributes.'))] = $english;
}

$translateMap = static function (array $source, array $library, Decorator $decorator, string $locale): array {
    $out = [];
    foreach ($source as $key => $english) {
        $translated = $library[(string) $english] ?? (string) $english;
        $out[(string) $key] = $decorator->convert($locale, (string) $translated);
    }

    return $out;
};

$sortedCodes = $codes;
sort($sortedCodes, SORT_STRING);

$langDir = dirname(__DIR__) . '/lang';
$httpByLocale = [];
$httpMsgByLocale = [];
$attrByLocale = [];
$httpJsonl = [];
$attrJsonl = [];

foreach ($sortedCodes as $locale) {
    $library = $translationLoader->get($libraryPath, $locale);

    $httpTranslated = $translateMap($httpCodeSource, $library, $decorator, $locale);
    $httpMsgTranslated = $translateMap($httpMsgSource, $library, $decorator, $locale);
    $attrTranslated = $translateMap($attrSource, $library, $decorator, $locale);

    // Publish through LaravelLang\Filesystem so key ordering matches `lang:update` output.
    $httpPhpPath = "{$langDir}/{$locale}/http-statuses.php";
    $httpJsonPath = "{$langDir}/{$locale}.json";
    $validationPath = "{$langDir}/{$locale}/validation.php";
    $langFs->storeArray($httpPhpPath, $httpTranslated);
    $langFs->storeArray($httpJsonPath, $httpMsgTranslated);
    $langFs->storeArray($validationPath, ['attributes' => $attrTranslated]);

    $publishedHttp = $langFs->fromPhp($httpPhpPath);
    $publishedHttpMsg = $langFs->fromJson($httpJsonPath);
    $publishedValidation = $langFs->fromPhp($validationPath);
    $publishedAttrs = is_array($publishedValidation['attributes'] ?? null) ? $publishedValidation['attributes'] : [];

    $httpByLocale[$locale] = $publishedHttp;
    $httpMsgByLocale[$locale] = $publishedHttpMsg;
    $attrByLocale[$locale] = $publishedAttrs;

    $httpJsonl["http-statuses:codes:{$locale}"] = stringPairs($publishedHttp);
    $httpJsonl["http-statuses:messages:{$locale}"] = stringPairs($publishedHttpMsg);
    $attrJsonl["attributes:all:{$locale}"] = stringPairs($publishedAttrs);
}

writeJsonl('http_statuses.jsonl', rows($httpJsonl));
writeJsonl('attributes.jsonl', rows($attrJsonl));

// Raw Laravel Translator lookups against the published files (default en/en app, and fr/de app).
$translatorEn = $pubApp->make('translator');
$pubAppFrDe = new Application(dirname(__DIR__));
$pubAppFrDe->instance('config', new Repository([
    'app' => ['locale' => 'fr', 'fallback_locale' => 'de'],
]));
$pubAppFrDe->register(FilesystemServiceProvider::class);
$pubAppFrDe->register(TranslationServiceProvider::class);
$pubAppFrDe->useLangPath($langDir);
$translatorFrDe = $pubAppFrDe->make('translator');

$httpCases = [
    'http-statuses:locales' => $sortedCodes,
    'http-statuses:keys' => array_map('strval', array_keys($httpByLocale['en'])),
    'http-statuses:message-keys' => array_map('strval', array_keys($httpMsgByLocale['en'])),
    'http-statuses:lookup:en:200' => $httpByLocale['en']['200'],
    'http-statuses:lookup:fr:404' => $httpByLocale['fr']['404'],
    'http-statuses:lookup:fr:unknownError' => $httpByLocale['fr']['unknownError'],
    'http-statuses:lookup:fr:0' => $httpByLocale['fr']['0'],
    'http-statuses:lookup:fr:520' => $httpByLocale['fr']['520'],
    'http-statuses:lookup:de:418' => $httpByLocale['de']['418'],
    'http-statuses:lookup:ja:503' => $httpByLocale['ja']['503'],
    'http-statuses:lookup:ar:403' => $httpByLocale['ar']['403'],
    'http-statuses:message:en:Unknown Error' => $httpMsgByLocale['en']['Unknown Error'],
    'http-statuses:message:fr:Not Found' => $httpMsgByLocale['fr']['Not Found'],
    'http-statuses:message:de:I\'m a teapot' => $httpMsgByLocale['de']['I\'m a teapot'],
    'http-statuses:translator:unknown:404' => $translatorEn->get('http-statuses.404', [], 'qwerty', true),
    'http-statuses:translator:empty:404' => $translatorEn->get('http-statuses.404', [], '', true),
    'http-statuses:translator:null:404' => $translatorEn->get('http-statuses.404', [], null, true),
    'http-statuses:translator:zero:404' => $translatorEn->get('http-statuses.404', [], '0', true),
    'http-statuses:translator:path:404' => $translatorEn->get('http-statuses.404', [], '../en', true),
    'http-statuses:translator:unknown:message:Not Found' => $translatorEn->get('Not Found', [], 'qwerty', true),
    'http-statuses:translator:missing:en:999' => $translatorEn->get('http-statuses.999', [], 'en', true),
    'http-statuses:translator:missing:fr:not-a-code' => $translatorEn->get('http-statuses.not-a-code', [], 'fr', true),
    'http-statuses:translator:missing:fr:message:Not A Real Status' => $translatorEn->get('Not A Real Status', [], 'fr', true),
    'http-statuses:translator-fr-de:null:404' => $translatorFrDe->get('http-statuses.404', [], null, true),
    'http-statuses:translator-fr-de:empty:404' => $translatorFrDe->get('http-statuses.404', [], '', true),
    'http-statuses:translator-fr-de:zero:404' => $translatorFrDe->get('http-statuses.404', [], '0', true),
    'http-statuses:translator-fr-de:unknown:404' => $translatorFrDe->get('http-statuses.404', [], 'qwerty', true),
    'http-statuses:translator-fr-de:unknown:message:Not Found' => $translatorFrDe->get('Not Found', [], 'qwerty', true),
];
writeJson('http_statuses.json', ['cases' => rows($httpCases)]);

$attrCases = [
    'attributes:locales' => $sortedCodes,
    'attributes:keys' => array_map('strval', array_keys($attrByLocale['en'])),
    'attributes:lookup:en:affiliate_url' => $attrByLocale['en']['affiliate_url'],
    'attributes:lookup:fr:first_name' => $attrByLocale['fr']['first_name'],
    'attributes:lookup:fr:password_confirmation' => $attrByLocale['fr']['password_confirmation'],
    'attributes:lookup:fr:email' => $attrByLocale['fr']['email'],
    'attributes:lookup:de:date_of_birth' => $attrByLocale['de']['date_of_birth'],
    'attributes:lookup:es:postal_code' => $attrByLocale['es']['postal_code'],
    'attributes:lookup:ja:address' => $attrByLocale['ja']['address'],
    'attributes:translator:unknown:first_name' => $translatorEn->get('validation.attributes.first_name', [], 'qwerty', true),
    'attributes:translator:empty:email' => $translatorEn->get('validation.attributes.email', [], '', true),
    'attributes:translator:null:password' => $translatorEn->get('validation.attributes.password', [], null, true),
    'attributes:translator:zero:email' => $translatorEn->get('validation.attributes.email', [], '0', true),
    'attributes:translator:path:email' => $translatorEn->get('validation.attributes.email', [], '../en', true),
    'attributes:translator:missing:en:nonexistent_field' => $translatorEn->get('validation.attributes.nonexistent_field', [], 'en', true),
    'attributes:translator:missing:fr:nonexistent_field' => $translatorEn->get('validation.attributes.nonexistent_field', [], 'fr', true),
    'attributes:translator-fr-de:null:first_name' => $translatorFrDe->get('validation.attributes.first_name', [], null, true),
    'attributes:translator-fr-de:empty:email' => $translatorFrDe->get('validation.attributes.email', [], '', true),
    'attributes:translator-fr-de:zero:email' => $translatorFrDe->get('validation.attributes.email', [], '0', true),
    'attributes:translator-fr-de:unknown:first_name' => $translatorFrDe->get('validation.attributes.first_name', [], 'qwerty', true),
];
writeJson('attributes.json', ['cases' => rows($attrCases)]);

// A file from an earlier run that this run didn't write is stale: it isn't a result of this oracle.
foreach (glob($outDir . '/*') ?: [] as $path) {
    if (! in_array(basename($path), [...$written, ...WITHOUT_CASES], true)) {
        unlink($path);
    }
}

$caseCount = 0;
foreach ($written as $name) {
    $caseCount += substr_count((string) file_get_contents("{$outDir}/{$name}"), '"id":');
}

$packages = [];
foreach (InstalledVersions::getInstalledPackages() as $package) {
    if (str_starts_with($package, 'laravel-lang/') || $package === 'laravel/framework') {
        $packages[$package] = InstalledVersions::getPrettyVersion($package);
    }
}
ksort($packages);
$commits = [];
foreach ([
    'laravel-lang/native-locale-names',
    'laravel-lang/locale-list',
    'laravel-lang/locales',
    'laravel-lang/locale-names',
    'laravel-lang/http-statuses',
    'laravel-lang/attributes',
    'laravel-lang/library',
    'laravel-lang/publisher',
] as $package) {
    $commits[$package] = InstalledVersions::getReference($package);
}
writeJson('manifest.json', [
    'generator' => GENERATOR,
    'php' => PHP_VERSION,
    'packages' => $packages,
    'upstream_commits' => $commits,
    'format_version' => FORMAT_VERSION,
    'cases' => $caseCount,
]);

echo "Generated conformance fixtures in {$outDir} ({$caseCount} cases)\n";

// ---------------------------------------------------------------------------
// Helpers of the oracle.
// ---------------------------------------------------------------------------

/**
 * An application with a project of its own: a `lang` directory holding the given entries, a
 * locale, a fallback locale and the aliases of `localization_main.aliases`.
 *
 * The project is this Composer project: the packages read their data from `vendor/`, which has
 * to be inside the application's base path.
 *
 * @param array<string, string> $aliases
 * @param list<string> $entries `dir:<name>` makes a directory, `file:<name>` an empty file, under `lang/`
 */
function makeApp(?string $locale, ?string $fallback, array $aliases, array $entries): Application
{
    $project = dirname(__DIR__);
    $lang = "{$project}/lang";

    $files = new BaseFilesystem;
    $files->deleteDirectory($lang);
    $files->ensureDirectoryExists($lang);
    foreach ($entries as $entry) {
        [$kind, $path] = explode(':', $entry, 2);
        if ($kind === 'dir') {
            $files->ensureDirectoryExists("{$lang}/{$path}");
        } else {
            $files->ensureDirectoryExists(dirname("{$lang}/{$path}"));
            $files->put("{$lang}/{$path}", '{}');
        }
    }

    $app = new Application($project);
    $app->instance('config', new Repository([]));
    $app->register(FilesystemServiceProvider::class);
    $app->register(TranslationServiceProvider::class);
    $app->register(LangConfigServiceProvider::class);
    $app->useLangPath($lang);

    $app['config']->set('app.locale', $locale);
    $app['config']->set('app.fallback_locale', $fallback);
    $app['config']->set('localization_main.aliases', $aliases);

    Facade::clearResolvedInstances();
    Facade::setFacadeApplication($app);

    Event::listen(LocaleUpdated::class, static function (LocaleUpdated $event): void {
        $GLOBALS['locale_events'][] = ['locale' => $event->locale, 'previousLocale' => $event->previousLocale];
    });

    return $app;
}

/**
 * Call `Locales::set()`, then record the application's locale and the `LocaleUpdated` events it
 * dispatched. The scenario's own locale is put back afterwards, without an event.
 *
 * @return array{locale: mixed, events: list<array{locale: string, previousLocale: ?string}>}
 */
function setOutcome(Application $app, mixed $value, ?string $locale): array
{
    $GLOBALS['locale_events'] = [];
    Locales::set($value);
    $outcome = ['locale' => $app->getLocale(), 'events' => $GLOBALS['locale_events']];
    $app['config']->set('app.locale', $locale);

    return $outcome;
}

/** Every kind of value the service takes, keyed by a stable id. @return array<string, mixed> */
function localesInputs(): array
{
    return [
        'null' => null,
        'empty' => '',
        'zero' => '0',
        'en' => 'en',
        'upper' => 'EN',
        'fr' => 'fr',
        'fr_FR' => 'fr_FR',
        'de-CH' => 'de-CH',
        'enum-fr' => Locale::French,
        'data-fr' => new LocaleData('fr', 'fr_FR', 'Français', 'French'),
        'native' => '_native',
        'unknown' => 'qwerty',
        'path' => '../data/de',
    ];
}
