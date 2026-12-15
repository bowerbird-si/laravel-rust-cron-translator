//! Compile- and runtime-verified backing tests for snippets in `docs/home.toml` and `docs/cookbook.md`.

use std::borrow::Cow;

use laravel::{Application, validation::Validate};
use laravel_rust_cron_translator::{
    CronTranslator, CronTranslatorError, CronTranslatorRule, CronTranslatorService,
    CronTranslatorServiceProvider, TranslateOptions, Translations, translate, translate_with_options,
};
use serde::Deserialize;

#[test]
fn home_and_migration_snippets_match() {
    assert_eq!(translate("30 22 * * *").unwrap(), "Every day at 10:30pm");
    assert_eq!(
        translate("0 9 * * 1,3,5").unwrap(),
        "Every Monday, Wednesday and Friday at 9:00am"
    );

    let opts = TranslateOptions::new().locale("fr").time_format_24h(true);
    assert_eq!(
        translate_with_options("30 18 * * *", &opts).unwrap(),
        "Chaque jour à 18:30"
    );
}

#[tokio::test]
async fn cookbook_custom_french_reboot_recipe() {
    let mut fr = Translations::builtin("fr").unwrap();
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
        .try_create()
        .unwrap();
    app.boot().await.unwrap();

    let service = app.resolve::<CronTranslatorService>().await;
    assert_eq!(service.translate("@reboot").unwrap(), "Au démarrage");
}

#[derive(Deserialize, Validate)]
struct ReportScheduleForm {
    #[validate(required, CronTranslatorRule::new())]
    schedule: String,
}

#[tokio::test]
async fn cookbook_validation_recipe() {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(CronTranslatorServiceProvider::new().locale("en"));
        })
        .try_create()
        .unwrap();
    app.boot().await.unwrap();

    app.scope(async || {
        let form = ReportScheduleForm {
            schedule: "0 9 * * 1,3,5".into(),
        };
        form.validate().await.unwrap();
    })
    .await;
}

#[test]
fn cookbook_fallback_and_batch_recipes() {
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
                CronTranslatorError::UnknownLocale { .. } | CronTranslatorError::MissingTranslation { .. },
            ) => {
                let fallback = TranslateOptions::new().locale("en").time_format_24h(use_24h);
                translate_with_options(expression, &fallback)
            }
            Err(other) => Err(other),
        }
    }

    assert_eq!(
        describe_for_user("@reboot", "fr", false).unwrap(),
        "Run once at startup"
    );
    assert_eq!(
        describe_for_user("30 18 * * *", "xx", true).unwrap(),
        "Every day at 18:30"
    );
    assert!(matches!(
        describe_for_user("not-a-cron", "fr", false),
        Err(CronTranslatorError::ParseError { .. })
    ));

    let translator = CronTranslator::for_locale("de")
        .unwrap()
        .with_time_format_24h(true);
    let jobs = [("nightly", "0 2 * * *"), ("hourly", "@hourly")];
    let summaries: Vec<String> = jobs
        .iter()
        .map(|(name, expr)| format!("{name}: {}", translator.translate_expression(expr).unwrap()))
        .collect();
    assert_eq!(summaries.len(), 2);
    assert!(summaries[0].starts_with("nightly: "));
    assert!(summaries[1].starts_with("hourly: "));
}
