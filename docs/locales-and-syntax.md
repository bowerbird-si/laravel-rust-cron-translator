# Locales and syntax

Reference for the 20 bundled locales, supported five-field cron tokens, extended `@`-macros, 12-hour vs 24-hour formatting, pluralization, and safety limits.

## Supported cron syntax

Five-field expressions are split on single ASCII spaces (`minute hour day-of-month month day-of-week`). Each field accepts one of four shapes (`CronType`):

| Shape | Examples | Behaviour |
| --- | --- | --- |
| Every | `*` | Wildcard for the field |
| Once | `0`, `15`, `8-8`, `5-2` | Single integer; ranges where `end <= start` collapse to `Once(start)` |
| Multiple | `0,30`, `1,3,5`, `1-5` | Comma list or ascending range (`end > start`) |
| Increment | `*/2`, `1/2`, `1,3/4`, `1-3/5` | Step applied to `*`, a fixed integer, a comma list, or a range |

Discrete comma-separated weekday lists (`0 9 * * 1,3,5`) format weekday names joined with the locale's `connector.and` template whenever the day-of-month field is an undropped `*`. Both `0` and `7` represent Sunday.

Mixed tokens such as `1,2-3`, stacked slashes such as `1/2/3`, month values outside `1..=12` (when formatted as `Once`), and weekday values outside `0..=7` (when formatted as `Once`) return `CronTranslatorError::ParseError`. So does a number wider than 64 bits, where PHP saturates it ([Migrating from PHP](migrating-from-php.md#differences-from-php)).

Nothing is trimmed: fields are split on single spaces. As in PHP, one final newline is accepted after a numeric field (`0 9 * * 1` plus a newline) but not after `*`. Trim lines read from files.

## Extended `@`-macros

| Macro | Equivalent or output (`en`) | Notes |
| --- | --- | --- |
| `@reboot` | `Run once at startup` | Supported by locales that define `extended.@reboot` |
| `@yearly`, `@annually` | `0 0 1 1 *` | Every year on January the 1st at 12:00am |
| `@monthly` | `0 0 1 * *` | The 1st of every month at 12:00am |
| `@weekly` | `0 0 * * 0` | Every Sunday at 12:00am |
| `@daily`, `@midnight` | `0 0 * * *` | Every day at 12:00am |
| `@hourly` | `0 * * * *` | Once an hour |

Macro names are case-sensitive (`@DAILY` returns `CronTranslatorError::ParseError`).

## Bundled locales

Call `supported_locales()` to inspect all 20 embedded locale codes at runtime. All tables are compiled into the binary and require no filesystem access.

| Code | Language | Grammatical cases | `@reboot` | `connector.and` | Localized AM/PM |
| --- | --- | --- | --- | --- | --- |
| `ar` | Arabic | Flat | Missing | Yes (`و`) | `am` / `pm` |
| `cs` | Czech | `days` (nominative/dative) | Yes | Yes (`a`) | `am` / `pm` |
| `da` | Danish | Flat | Yes | Yes (`og`) | `am` / `pm` |
| `de` | German | Flat | Missing | Yes (`und`) | `am` / `pm` |
| `en` | English | Flat | Yes | Yes (`and`) | `am` / `pm` |
| `es` | Spanish | Flat | Missing | Yes (`y`) | `am` / `pm` |
| `fr` | French | Flat | Missing | Yes (`et`) | `am` / `pm` |
| `hi` | Hindi | Flat | Missing | Yes (`और`) | `am` / `pm` |
| `lv` | Latvian | Flat | Missing | Yes (`un`) | `am` / `pm` |
| `nl` | Dutch | Flat | Missing | Yes (`en`) | `am` / `pm` |
| `pl` | Polish | `days` (nominative/dative) | Yes | Missing | `am` / `pm` |
| `pt` | Portuguese | Flat | Missing | Yes (`e`) | `am` / `pm` |
| `ro` | Romanian | Flat | Missing | Yes (`și`) | `am` / `pm` |
| `ru` | Russian | `days`, `months`, `ordinals` | Yes | Yes (`и`) | ` утра` / ` вечера` |
| `sk` | Slovak | Flat | Missing | Yes (`a`) | `am` / `pm` |
| `tr` | Turkish | `days`, `months`, `ordinals` | Yes | Yes (`ve`) | ` sabah` / ` akşam` |
| `ua` | Ukrainian | `days`, `months`, `ordinals` | Yes | Yes (`і`) | ` ранку` / ` вечора` |
| `vi` | Vietnamese | Flat | Missing | Yes (`và`) | `am` / `pm` |
| `zh` | Simplified Chinese | Flat | Missing | Yes (`和`) | `am` / `pm` |
| `zh-TW` | Traditional Chinese | Flat | Missing | Yes (`和`) | `am` / `pm` |

Requesting `@reboot` in a locale that omits `extended.@reboot`, or a discrete weekday list in `pl` (which omits `connector.and`), returns `CronTranslatorError::MissingTranslation`. To supply those keys in your app, clone a built-in `Translations` bundle and set the field via `fields_mut()`.

## Time formatting and pluralization

- **12-hour vs 24-hour:** `time_format_24h(false)` formats `30 22 * * *` as `10:30pm` and `* 6 * * *` as `6am`. `time_format_24h(true)` formats them as `22:30` and `6:00`.
- **Pluralization:** `pluralize(input)` resolves `<number> {one|few|many}` and `<number> {one|other}` markers using the Slavic 3-form declension rules (with 2-form fallback) from PHP's `CronExpression::pluralize()`.

## Safety bounds

| Constant | Default | Error when exceeded |
| --- | --- | --- |
| `MAX_EXPRESSION_LEN` | 4096 bytes | `CronTranslatorError::InputTooLong` |
| `MAX_PLURALIZE_LEN` | 16384 bytes | `CronTranslatorError::InputTooLong` |
