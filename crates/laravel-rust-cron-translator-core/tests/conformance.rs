//! Conformance and unit tests comparing `laravel-rust-cron-translator-core` against PHP fixtures.

use std::borrow::Cow;
use std::path::PathBuf;

use laravel_rust_cron_translator_core::{
    CronExpression, CronTranslator, CronTranslatorError, CronType, FieldPosition, MAX_EXPRESSION_LEN,
    MAX_PLURALIZE_LEN, TranslateOptions, Translations, pluralize, supported_locales, translate,
    translate_with_translations,
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct FixtureFile {
    cases: Vec<FixtureCase>,
}

#[derive(Deserialize)]
struct FixtureCase {
    id: String,
    #[serde(rename = "fn")]
    func: String,
    expression: Option<String>,
    locale: Option<String>,
    #[serde(default)]
    time_format_24h: bool,
    input: Option<String>,
    field: Option<String>,
    out: Value,
}

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures")
        .join(name)
}

fn load_fixture(name: &str) -> FixtureFile {
    let path = fixture_path(name);
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read fixture {}: {e}", path.display()));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("failed to parse fixture {}: {e}", path.display()))
}

fn assert_translate_case(case: &FixtureCase) {
    let expr = case
        .expression
        .as_deref()
        .unwrap_or_else(|| panic!("case {} missing expression", case.id));
    let locale = case.locale.as_deref().unwrap_or("en");
    let options = TranslateOptions::new()
        .locale(locale)
        .time_format_24h(case.time_format_24h);
    let actual = CronTranslator::translate_with_options(expr, &options);

    let expected_ok = case.out["ok"]
        .as_bool()
        .unwrap_or_else(|| panic!("case {} missing out.ok", case.id));
    if expected_ok {
        let expected = case.out["translation"]
            .as_str()
            .unwrap_or_else(|| panic!("case {} missing out.translation", case.id));
        let got = actual.unwrap_or_else(|e| {
            panic!(
                "case {} ({expr:?}, locale={locale:?}, 24h={}): expected Ok({expected:?}), got Err({e:?})",
                case.id, case.time_format_24h
            )
        });
        assert_eq!(
            got, expected,
            "case {} ({expr:?}, locale={locale:?}, 24h={}) mismatch",
            case.id, case.time_format_24h
        );
    } else {
        assert!(
            actual.is_err(),
            "case {} ({expr:?}, locale={locale:?}, 24h={}): expected error, got Ok({actual:?})",
            case.id,
            case.time_format_24h
        );
    }
}

fn assert_parse_type_case(case: &FixtureCase) {
    let field = case
        .field
        .as_deref()
        .unwrap_or_else(|| panic!("case {} missing field", case.id));
    let actual = CronType::parse(field);
    let expected_ok = case.out["ok"]
        .as_bool()
        .unwrap_or_else(|| panic!("case {} missing out.ok", case.id));
    if expected_ok {
        let got =
            actual.unwrap_or_else(|e| panic!("case {} ({field:?}): expected Ok, got Err({e:?})", case.id));
        assert_eq!(
            got.type_name(),
            case.out["type"]
                .as_str()
                .unwrap_or_else(|| panic!("case {} missing out.type", case.id)),
            "case {} type mismatch",
            case.id
        );
        assert_eq!(
            got.value(),
            case.out["value"].as_i64(),
            "case {} value mismatch",
            case.id
        );
        assert_eq!(
            got.count(),
            case.out["count"].as_i64(),
            "case {} count mismatch",
            case.id
        );
        assert_eq!(
            got.increment_value(),
            case.out["increment"].as_i64(),
            "case {} increment mismatch",
            case.id
        );
    } else {
        assert!(
            actual.is_err(),
            "case {} ({field:?}): expected Err, got Ok({actual:?})",
            case.id
        );
    }
}

fn assert_load_locale_case(case: &FixtureCase) {
    let locale = case
        .locale
        .as_deref()
        .unwrap_or_else(|| panic!("case {} missing locale", case.id));
    let actual = Translations::builtin(locale);
    let expected_ok = case.out["ok"]
        .as_bool()
        .unwrap_or_else(|| panic!("case {} missing out.ok", case.id));
    if expected_ok {
        let got = actual.unwrap_or_else(|e| {
            panic!(
                "case {} (locale={locale:?}): expected Ok, got Err({e:?})",
                case.id
            )
        });
        assert_eq!(
            got.locale(),
            case.out["locale"]
                .as_str()
                .unwrap_or_else(|| panic!("case {} missing out.locale", case.id)),
            "case {} locale mismatch",
            case.id
        );
        assert_eq!(
            got.has_extended_reboot(),
            case.out["has_extended_reboot"]
                .as_bool()
                .unwrap_or_else(|| panic!("case {} missing out.has_extended_reboot", case.id)),
            "case {} has_extended_reboot mismatch",
            case.id
        );
        assert_eq!(
            got.has_connector_and(),
            case.out["has_connector_and"]
                .as_bool()
                .unwrap_or_else(|| panic!("case {} missing out.has_connector_and", case.id)),
            "case {} has_connector_and mismatch",
            case.id
        );
    } else {
        assert!(
            matches!(actual, Err(CronTranslatorError::UnknownLocale { .. })),
            "case {} (locale={locale:?}): expected UnknownLocale, got {actual:?}",
            case.id
        );
    }
}

#[test]
fn core_translations_and_field_types_match_php() {
    let fixture = load_fixture("core.json");
    assert_eq!(fixture.cases.len(), 131);
    for case in &fixture.cases {
        match case.func.as_str() {
            "translate" => assert_translate_case(case),
            "parse_type" => assert_parse_type_case(case),
            other => panic!("case {} unexpected fn {other}", case.id),
        }
    }
}

#[test]
fn all_twenty_locales_match_php() {
    let fixture = load_fixture("locales.json");
    assert_eq!(fixture.cases.len(), 280);
    assert_eq!(supported_locales().len(), 20);
    for case in &fixture.cases {
        assert_eq!(case.func, "translate", "case {} unexpected fn", case.id);
        assert_translate_case(case);
    }
}

#[test]
fn pluralize_matches_php() {
    let fixture = load_fixture("pluralize.json");
    assert_eq!(fixture.cases.len(), 20);
    for case in &fixture.cases {
        assert_eq!(case.func, "pluralize", "case {} unexpected fn", case.id);
        let input = case
            .input
            .as_deref()
            .unwrap_or_else(|| panic!("case {} missing input", case.id));
        let got =
            pluralize(input).unwrap_or_else(|e| panic!("case {} ({input:?}) unexpected err: {e:?}", case.id));
        let expected = case.out["output"]
            .as_str()
            .unwrap_or_else(|| panic!("case {} missing out.output", case.id));
        assert_eq!(got, expected, "case {} ({input:?}) mismatch", case.id);
    }
}

#[test]
fn errors_and_locale_loader_match_php() {
    let fixture = load_fixture("errors.json");
    assert_eq!(fixture.cases.len(), 24);
    for case in &fixture.cases {
        match case.func.as_str() {
            "translate" => assert_translate_case(case),
            "load_locale" => assert_load_locale_case(case),
            other => panic!("case {} unexpected fn {other}", case.id),
        }
    }
}

#[test]
fn input_length_bounds_are_enforced() {
    let ok_expr = format!("* * * * * {}", "x".repeat(MAX_EXPRESSION_LEN - 10));
    assert_eq!(ok_expr.len(), MAX_EXPRESSION_LEN);
    assert_eq!(translate(&ok_expr).unwrap(), "Every minute");

    let too_long_expr = format!("* * * * * {}", "x".repeat(MAX_EXPRESSION_LEN - 9));
    assert_eq!(too_long_expr.len(), MAX_EXPRESSION_LEN + 1);
    assert!(matches!(
        translate(&too_long_expr),
        Err(CronTranslatorError::InputTooLong { len, max })
            if len == MAX_EXPRESSION_LEN + 1 && max == MAX_EXPRESSION_LEN
    ));

    let ok_plural = "a".repeat(MAX_PLURALIZE_LEN);
    assert_eq!(pluralize(&ok_plural).unwrap(), ok_plural);

    let too_long_plural = "a".repeat(MAX_PLURALIZE_LEN + 1);
    assert!(matches!(
        pluralize(&too_long_plural),
        Err(CronTranslatorError::InputTooLong { len, max })
            if len == MAX_PLURALIZE_LEN + 1 && max == MAX_PLURALIZE_LEN
    ));
}

#[test]
fn custom_translations_and_instance_api_work() {
    let mut custom = Translations::builtin("fr").unwrap().with_locale("fr-custom");
    custom.fields_mut().extended_reboot = Some(Cow::Borrowed("au démarrage"));

    assert_eq!(
        translate_with_translations("@reboot", &custom, false).unwrap(),
        "Au démarrage"
    );

    let translator = CronTranslator::with_translations(custom).with_time_format_24h(true);
    assert_eq!(translator.locale(), "fr-custom");
    assert!(translator.is_time_format_24h());
    assert_eq!(
        translator.translate_expression("30 18 * * *").unwrap(),
        "Chaque jour à 18:30"
    );
}

#[test]
fn parsed_expression_exposes_fields_and_positions() {
    let expr = CronExpression::parse("0 9 * * 1,3,5").unwrap();
    assert_eq!(expr.raw(), "0 9 * * 1,3,5");
    assert_eq!(expr.minute().position(), FieldPosition::Minute);
    assert_eq!(expr.hour().position(), FieldPosition::Hour);
    assert_eq!(expr.day().position(), FieldPosition::DayOfMonth);
    assert_eq!(expr.month().position(), FieldPosition::Month);
    assert_eq!(expr.weekday().position(), FieldPosition::DayOfWeek);
    assert!(expr.weekday().is_discrete_list());
    assert_eq!(expr.fields().len(), 5);
}

#[test]
fn missing_translation_keys_return_typed_error() {
    assert!(matches!(
        CronTranslator::translate_in("@reboot", "fr"),
        Err(CronTranslatorError::MissingTranslation { locale, key })
            if locale == "fr" && key == "extended.@reboot"
    ));

    assert!(matches!(
        CronTranslator::translate_in("0 9 * * 1,4", "pl"),
        Err(CronTranslatorError::MissingTranslation { locale, key })
            if locale == "pl" && key == "connector.and"
    ));

    assert!(matches!(
        CronTranslator::translate_in("* * * * *", "../lang/en"),
        Err(CronTranslatorError::UnknownLocale { .. })
    ));
}
