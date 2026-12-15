# Cookbook

End-to-end recipes for configuring Laravel locales and overrides, validating cron fields in forms, formatting schedules per user, and running framework-free translations in CLIs.

## Recipe 1: Override missing locale keys in a Laravel app

**Goal:** Supply `extended.@reboot` for French (`fr`) or `connector.and` for Polish (`pl`) across your Laravel application without waiting on an upstream locale update.

**Setup:** Depends on `laravel-rust-cron-translator` and `laravel-rust`.

```rust
use std::borrow::Cow;

use laravel::Application;
use laravel_rust_cron_translator::{
    CronTranslatorService, CronTranslatorServiceProvider, Translations,
};

async fn boot_with_custom_french() -> laravel::Result<String> {
    let mut fr = Translations::builtin("fr")
        .map_err(|err| laravel::abort_with(500, err.to_string()))?;
    fr.fields_mut().extended_reboot = Some(Cow::Borrowed("au démarrage"));

    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(
                CronTranslatorServiceProvider::new()
                    .locale("fr")
                    .time_format_24h(true)
                    .custom_locale(fr),
            );
        })
        .try_create()?;
    app.boot().await?;

    let service = app.resolve::<CronTranslatorService>().await;
    service
        .translate("@reboot")
        .map_err(|err| laravel::abort_with(422, err.to_string()))
}
```

**How it works and pitfalls:** `custom_locale` registers the bundle under `translations.locale()`. Because `fr` keeps the `"fr"` key, it overrides the bundled French table inside `CronTranslatorService` while leaving all other 19 locales untouched. Call `with_locale("fr-BE")` if you want a separate custom locale code instead of overriding `"fr"`.

## Recipe 2: Validate user-entered schedules in a form

**Goal:** Reject cron expressions that cannot be translated into human-readable text before saving a scheduled job.

**Setup:** Depends on `laravel-rust-cron-translator`, `laravel-rust`, and `serde`.

```rust
use laravel::{Application, validation::Validate};
use laravel_rust_cron_translator::{CronTranslatorRule, CronTranslatorServiceProvider};
use serde::Deserialize;

#[derive(Deserialize, Validate)]
struct ReportScheduleForm {
    #[validate(required, CronTranslatorRule::new())]
    schedule: String,
}

async fn validate_schedule_input(raw: &str) -> laravel::Result<()> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(CronTranslatorServiceProvider::new().locale("en"));
        })
        .try_create()?;
    app.boot().await?;

    app.scope(async || {
        let form = ReportScheduleForm {
            schedule: raw.to_owned(),
        };
        form.validate().await?;
        Ok(())
    })
    .await
}
```

**How it works and pitfalls:** `CronTranslatorRule` reads the active `CronTranslatorService` from the Laravel context when running inside `app.scope(...)` or an HTTP request. Remember that `cron-translator` only translates the subset of cron syntax supported by `lorisleiva/cron-translator` (for example `1,2-3` or `MON-FRI` fails validation). Pair with `required` so empty strings are rejected.

## Recipe 3: Render schedules in a user's locale with English fallback

**Goal:** Show a localized schedule description for every user, falling back cleanly to English when the user's locale is unsupported or lacks a template such as `@reboot`.

**Setup:** Works with `laravel-rust-cron-translator-core` alone (no framework needed).

```rust
use laravel_rust_cron_translator::{
    CronTranslatorError, TranslateOptions, translate_with_options,
};

fn describe_for_user(
    expression: &str,
    user_locale: &str,
    use_24h: bool,
) -> Result<String, CronTranslatorError> {
    let primary = TranslateOptions::new()
        .locale(user_locale)
        .time_format_24h(use_24h);

    match translate_with_options(expression, &primary) {
        Ok(sentence) => Ok(sentence),
        Err(
            CronTranslatorError::UnknownLocale { .. }
            | CronTranslatorError::MissingTranslation { .. },
        ) => {
            let fallback = TranslateOptions::new()
                .locale("en")
                .time_format_24h(use_24h);
            translate_with_options(expression, &fallback)
        }
        Err(parse_or_limit_error) => Err(parse_or_limit_error),
    }
}
```

**How it works and pitfalls:** Because `CronTranslatorError` distinguishes `UnknownLocale` and `MissingTranslation` from `ParseError` and `InputTooLong`, you can fall back to English on missing localization without swallowing genuine syntax errors.

## Recipe 4: Reuse a configured translator in a CLI or batch job

**Goal:** Format a list of job definitions once per locale without repeating locale lookup on every call.

**Setup:** Works with `laravel-rust-cron-translator-core` alone.

```rust
use laravel_rust_cron_translator::{CronTranslator, CronTranslatorError};

fn summarize_jobs(
    jobs: &[(&str, &str)],
    locale: &str,
    use_24h: bool,
) -> Result<Vec<String>, CronTranslatorError> {
    let translator = CronTranslator::for_locale(locale)?.with_time_format_24h(use_24h);
    let mut lines = Vec::with_capacity(jobs.len());
    for (name, expression) in jobs {
        let summary = translator.translate_expression(expression)?;
        lines.push(format!("{name}: {summary}"));
    }
    Ok(lines)
}
```

**How it works and pitfalls:** `CronTranslator::for_locale` validates the locale once up front and holds a zero-allocation handle to the embedded static locale tables. If you also need next/previous run timestamps across IANA timezones, pair this summary with [laravel-rust-cron](https://oss.bowerbird.si/cron/).
