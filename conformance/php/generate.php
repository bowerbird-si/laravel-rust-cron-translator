<?php

// Runs every case in ../cases through lorisleiva/cron-translator and writes ../fixtures/<group>.json
// plus ../fixtures/manifest.json with provenance.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Lorisleiva\CronTranslator\CronExpression;
use Lorisleiva\CronTranslator\CronTranslator;
use Lorisleiva\CronTranslator\CronType;
use Lorisleiva\CronTranslator\LanguageLoader;

date_default_timezone_set('UTC');

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true, flags: JSON_THROW_ON_ERROR);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

$caseFiles = glob($casesDir . '/*.json') ?: [];
sort($caseFiles);

$manifestFiles = [];
$totalCases = 0;

foreach ($caseFiles as $file) {
    $group = basename($file, '.json');
    $decoded = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($decoded['cases'] as $case) {
        $entry = $case;
        $entry['out'] = dispatch($case);
        $out[] = $entry;
    }

    $fixture = [
        'generated_by' => [
            'format_version' => 1,
            'generator' => 'conformance/php/generate.php',
            'php' => PHP_VERSION,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];

    $filename = "$group.json";
    file_put_contents(
        "$outDir/$filename",
        json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n"
    );
    $manifestFiles[$filename] = count($out);
    $totalCases += count($out);
}

ksort($manifestFiles);

$manifest = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => $versions,
    'files' => $manifestFiles,
    'total_cases' => $totalCases,
];

file_put_contents(
    "$outDir/manifest.json",
    json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n"
);

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function dispatch(array $case): array
{
    return match ($case['fn']) {
        'translate' => runTranslate($case),
        'pluralize' => runPluralize($case),
        'parse_type' => runParseType($case),
        'load_locale' => runLoadLocale($case),
        default => throw new InvalidArgumentException("unknown fn {$case['fn']}"),
    };
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runTranslate(array $case): array
{
    $expression = (string) $case['expression'];
    $locale = isset($case['locale']) ? (string) $case['locale'] : 'en';
    $timeFormat24h = (bool) ($case['time_format_24h'] ?? false);

    set_error_handler(static fn (): bool => true);
    try {
        $translation = CronTranslator::translate($expression, $locale, $timeFormat24h);
        return [
            'ok' => true,
            'translation' => $translation,
        ];
    } catch (Throwable $e) {
        return [
            'ok' => false,
            'error_class' => get_class($e),
            'error_message' => $e->getMessage(),
        ];
    } finally {
        restore_error_handler();
    }
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runPluralize(array $case): array
{
    $input = (string) $case['input'];
    $expr = new CronExpression('*/5 * * * *');

    set_error_handler(static fn (): bool => true);
    try {
        return [
            'ok' => true,
            'output' => $expr->pluralize($input),
        ];
    } catch (Throwable $e) {
        return [
            'ok' => false,
            'error_class' => get_class($e),
            'error_message' => $e->getMessage(),
        ];
    } finally {
        restore_error_handler();
    }
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runParseType(array $case): array
{
    $field = (string) $case['field'];
    try {
        $type = CronType::parse($field);
        return [
            'ok' => true,
            'type' => $type->type,
            'value' => $type->value,
            'count' => $type->count,
            'increment' => $type->increment,
        ];
    } catch (Throwable $e) {
        return [
            'ok' => false,
            'error_class' => get_class($e),
            'error_message' => $e->getMessage(),
        ];
    }
}

/**
 * @param array<string, mixed> $case
 * @return array<string, mixed>
 */
function runLoadLocale(array $case): array
{
    $locale = (string) $case['locale'];
    try {
        $loader = new LanguageLoader($locale);
        $fields = $loader->translations['fields'] ?? [];
        return [
            'ok' => true,
            'locale' => $loader->locale,
            'has_extended_reboot' => isset($fields['extended']['@reboot']),
            'has_connector_and' => isset($fields['connector']['and']),
        ];
    } catch (Throwable $e) {
        return [
            'ok' => false,
            'error_class' => get_class($e),
            'error_message' => $e->getMessage(),
        ];
    }
}
