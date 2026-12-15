# Troubleshooting

Diagnose common errors from `laravel-rust-cron-translator`, including parse failures, unknown locales, missing translation keys, boot failures, and length limits.

## `CronTranslatorError::ParseError` on valid-looking cron expressions

**Symptom:** Expressions such as `1,2-3 * * * *`, `0 9 * * MON-FRI`, `0 0 L * *`, or `@DAILY` return `CronTranslatorError::ParseError`.

**Cause:** `lorisleiva/cron-translator` uses a compact five-field numeric grammar (`*`, `N`, `N,M`, `N-M`, and single-slash steps) and exact lowercase `@`-macros. It does not accept mixed list-and-range tokens (`1,2-3`), weekday/month names (`MON-FRI`, `JAN`), `L`/`W`/`#`/`?` modifiers, leading spaces, or uppercase macros (`@DAILY`).

**Fix:** Normalize expressions to numeric fields and lowercase macros before calling `translate`. If you need full Vixie/Quartz schedule evaluation (`L`, `W`, `#`, `?`, `MON-FRI`), use [laravel-rust-cron](https://oss.bowerbird.si/cron/) alongside this crate.

## `CronTranslatorError::MissingTranslation` for `@reboot` or Polish weekday lists

**Symptom:** Translating `@reboot` in `fr` (or 12 other locales) returns `MissingTranslation { locale: "fr", key: "extended.@reboot" }`, or translating `0 9 * * 1,4` in `pl` returns `MissingTranslation { locale: "pl", key: "connector.and" }`.

**Cause:** Upstream `lorisleiva/cron-translator` v0.5.2 omits those keys in those locale files (PHP fails with `CronParsingException`).

**Fix:** Either catch `CronTranslatorError::MissingTranslation` and fall back to `"en"`, or clone the built-in bundle and populate the missing field through `Translations::fields_mut()` (see [Cookbook Recipe 1](cookbook.md#recipe-1-override-missing-locale-keys-in-a-laravel-app)).

## `CronTranslatorError::UnknownLocale`

**Symptom:** `translate_in` or `Translations::builtin` fails with `UnknownLocale`.

**Cause:** Locale lookup is exact and case-sensitive against the 20 bundled codes (`supported_locales()`). Passing `"zh-tw"` instead of `"zh-TW"`, `"uk"` instead of `"ua"`, or a region tag like `"en-US"` fails.

**Fix:** Map your application locale tags to one of the 20 bundled codes listed in [Locales and syntax](locales-and-syntax.md#bundled-locales) (for example `"uk"` -> `"ua"`, `"en-US"` -> `"en"`), or register a custom bundle on `CronTranslatorServiceProvider::custom_locale`.

## Application fails during `app.boot().await`

**Symptom:** Booting the Laravel application fails with HTTP 500 and `failed to load translations for unknown locale [...]`.

**Cause:** `CronTranslatorServiceProvider::boot` eagerly resolves `CronTranslatorService` so an invalid `.locale(...)` configuration fails at startup instead of on the first request.

**Fix:** Pass a valid bundled locale code to `.locale(...)`, or register that code with `.custom_locale(...)` on the same provider.

## `CronTranslatorError::InputTooLong`

**Symptom:** `translate` or `pluralize` returns `InputTooLong { len, max }`.

**Cause:** Inputs longer than `MAX_EXPRESSION_LEN` (4096 bytes) for cron expressions or `MAX_PLURALIZE_LEN` (16384 bytes) for `pluralize` are rejected to bound memory and CPU work on untrusted strings.

**Fix:** Validate and trim user input before calling `translate` or `pluralize`.
