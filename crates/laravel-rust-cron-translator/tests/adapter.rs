//! Integration tests for the Laravel for Rust adapter (`CronTranslatorServiceProvider`,
//! `CronTranslatorService`, and `CronTranslatorRule`).

use std::borrow::Cow;

use laravel::{Application, validation::Validate};
use laravel_rust_cron_translator::{
    CronTranslatorRule, CronTranslatorService, CronTranslatorServiceProvider, TranslateOptions, Translations,
};
use serde::Deserialize;

#[derive(Deserialize, Validate)]
struct ScheduleForm {
    #[validate(required, CronTranslatorRule::new())]
    schedule: String,
}

#[derive(Deserialize, Validate)]
struct FrenchScheduleForm {
    #[validate(required, CronTranslatorRule::new().with_locale("fr"))]
    schedule: String,
}

#[derive(Deserialize, Validate)]
struct CustomMessageForm {
    #[validate(required, CronTranslatorRule::new().with_message("Provide a valid cron string for :attribute."))]
    schedule: String,
}

#[tokio::test]
async fn provider_registers_configured_service_with_custom_locale() {
    let mut custom_fr = Translations::builtin("fr").unwrap();
    custom_fr.fields_mut().extended_reboot = Some(Cow::Borrowed("au démarrage"));

    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(
                CronTranslatorServiceProvider::new()
                    .locale("fr")
                    .time_format_24h(true)
                    .custom_locale(custom_fr),
            );
        })
        .try_create()
        .unwrap();
    app.boot().await.unwrap();

    let service = app.resolve::<CronTranslatorService>().await;
    assert_eq!(service.default_locale(), "fr");
    assert!(service.is_time_format_24h());
    assert!(service.locale_exists("fr"));
    assert!(service.available_locales().len() >= 20);
    assert_eq!(service.translate("30 18 * * *").unwrap(), "Chaque jour à 18:30");
    assert_eq!(service.translate("@reboot").unwrap(), "Au démarrage");
    assert_eq!(
        service.translate_in("30 18 * * *", "en").unwrap(),
        "Every day at 18:30"
    );
    assert_eq!(
        service
            .translate_with_options(
                "30 18 * * *",
                &TranslateOptions::new().locale("en").time_format_24h(false),
            )
            .unwrap(),
        "Every day at 6:30pm"
    );
}

#[tokio::test]
async fn provider_fails_boot_on_unknown_default_locale() {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(CronTranslatorServiceProvider::new().locale("xx-unknown"));
        })
        .try_create()
        .unwrap();

    assert!(app.boot().await.is_err());
}

#[tokio::test]
async fn validation_rule_uses_app_service_and_explicit_locales() {
    let mut custom_fr = Translations::builtin("fr").unwrap();
    custom_fr.fields_mut().extended_reboot = Some(Cow::Borrowed("au démarrage"));

    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(
                CronTranslatorServiceProvider::new()
                    .locale("fr")
                    .custom_locale(custom_fr),
            );
        })
        .try_create()
        .unwrap();
    app.boot().await.unwrap();

    app.scope(async || {
        // Uses app's overridden `fr` locale, which supports `@reboot`.
        let ok_form = ScheduleForm {
            schedule: "@reboot".into(),
        };
        ok_form.validate().await.unwrap();

        let bad_form = ScheduleForm {
            schedule: "1,2-3 * * * *".into(),
        };
        assert!(bad_form.validate().await.is_err());

        let custom_msg_form = CustomMessageForm {
            schedule: "not-a-cron".into(),
        };
        let err = custom_msg_form.validate().await.unwrap_err();
        assert!(err.to_string().contains("Provide a valid cron string"));
    })
    .await;
}

#[tokio::test]
async fn validation_rule_works_outside_app_context() {
    let ok_form = ScheduleForm {
        schedule: "0 9 * * 1,3,5".into(),
    };
    ok_form.validate().await.unwrap();

    // Bundled `fr` omits `extended.@reboot`, so explicit `fr` rule rejects `@reboot` outside app overrides.
    let reboot_fr = FrenchScheduleForm {
        schedule: "@reboot".into(),
    };
    assert!(reboot_fr.validate().await.is_err());
}
