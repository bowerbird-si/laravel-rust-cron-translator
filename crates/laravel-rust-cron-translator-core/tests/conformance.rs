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

/// Cases where PHP goes on with a number saturated to `PHP_INT_MAX`. The port rejects a number wider
/// than 64 bits instead (the README's "Differences from PHP").
const PHP_SATURATES: &[&str] = &[
    "wider-than-64-bit-minute",
    "wider-than-64-bit-hour-12h",
    "wider-than-64-bit-hour-24h",
    "wider-than-64-bit-day",
    "wider-than-64-bit-range-with-one-value",
    "wider-than-64-bit-field",
    "wider-than-64-bit-range-start",
];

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

/// A case's `out.<key>`. A missing key names the case.
fn out<'a>(case: &'a FixtureCase, key: &str) -> &'a Value {
    case.out
        .get(key)
        .unwrap_or_else(|| panic!("case {} missing out.{key}", case.id))
}

fn out_str<'a>(case: &'a FixtureCase, key: &str) -> &'a str {
    out(case, key)
        .as_str()
        .unwrap_or_else(|| panic!("case {} out.{key} is not a string", case.id))
}

fn out_bool(case: &FixtureCase, key: &str) -> bool {
    out(case, key)
        .as_bool()
        .unwrap_or_else(|| panic!("case {} out.{key} is not a boolean", case.id))
}

/// An integer member of `out`, or `None` where PHP wrote `null`.
fn out_i64(case: &FixtureCase, key: &str) -> Option<i64> {
    match out(case, key) {
        Value::Null => None,
        value => Some(
            value
                .as_i64()
                .unwrap_or_else(|| panic!("case {} out.{key} is not an integer", case.id)),
        ),
    }
}

fn parse_error(expression: &str) -> CronTranslatorError {
    CronTranslatorError::ParseError {
        expression: expression.to_owned(),
    }
}

/// The cases where PHP fails because the locale lacks a template; the port's error names the key.
fn missing_translation_key(case_id: &str) -> Option<&'static str> {
    const WITHOUT_REBOOT: &[&str] = &[
        "error-reboot-locale-without-key",
        "locale-ar-reboot",
        "locale-de-reboot",
        "locale-es-reboot",
        "locale-fr-reboot",
        "locale-hi-reboot",
        "locale-lv-reboot",
        "locale-nl-reboot",
        "locale-pt-reboot",
        "locale-ro-reboot",
        "locale-sk-reboot",
        "locale-vi-reboot",
        "locale-zh-reboot",
        "locale-zh_tw-reboot",
    ];
    const WITHOUT_CONNECTOR: &[&str] = &[
        "error-weekday-list-locale-without-connector",
        "locale-pl-discrete-mon-wed-fri",
    ];

    if WITHOUT_REBOOT.contains(&case_id) {
        Some("extended.@reboot")
    } else if WITHOUT_CONNECTOR.contains(&case_id) {
        Some("connector.and")
    } else {
        None
    }
}

fn assert_translate_case(case: &FixtureCase) {
    let expr = case
        .expression
        .as_deref()
        .unwrap_or_else(|| panic!("case {} missing expression", case.id));
    let locale = case.locale.as_deref().unwrap_or("en");
    let actual = CronTranslator::translate_with_options(
        expr,
        &TranslateOptions::new()
            .locale(locale)
            .time_format_24h(case.time_format_24h),
    );
    let context = format!(
        "case {} ({expr:?}, locale={locale:?}, 24h={})",
        case.id, case.time_format_24h
    );

    let expected = if let Some(key) = missing_translation_key(&case.id) {
        Err(CronTranslatorError::MissingTranslation {
            locale: locale.to_owned(),
            key: key.to_owned(),
        })
    } else if PHP_SATURATES.contains(&case.id.as_str()) {
        Err(parse_error(expr))
    } else if out_bool(case, "ok") {
        Ok(out_str(case, "translation").to_owned())
    } else if supported_locales().contains(&locale) {
        Err(parse_error(expr))
    } else {
        Err(CronTranslatorError::UnknownLocale {
            locale: locale.to_owned(),
        })
    };
    assert_eq!(actual, expected, "{context}");
}

fn assert_parse_type_case(case: &FixtureCase) {
    let field = case
        .field
        .as_deref()
        .unwrap_or_else(|| panic!("case {} missing field", case.id));
    let actual = CronType::parse(field);
    let context = format!("case {} ({field:?})", case.id);

    if out_bool(case, "ok") && !PHP_SATURATES.contains(&case.id.as_str()) {
        let got = actual.unwrap_or_else(|e| panic!("{context}: expected Ok, got Err({e:?})"));
        assert_eq!(got.type_name(), out_str(case, "type"), "{context} type mismatch");
        assert_eq!(got.value(), out_i64(case, "value"), "{context} value mismatch");
        assert_eq!(got.count(), out_i64(case, "count"), "{context} count mismatch");
        assert_eq!(
            got.increment_value(),
            out_i64(case, "increment"),
            "{context} increment mismatch"
        );
    } else {
        assert_eq!(
            actual,
            Err(parse_error(field)),
            "{context}: the field is rejected"
        );
    }
}

fn assert_pluralize_case(case: &FixtureCase) {
    let input = case
        .input
        .as_deref()
        .unwrap_or_else(|| panic!("case {} missing input", case.id));
    let actual = pluralize(input);
    let context = format!("case {} ({input:?})", case.id);

    if out_bool(case, "ok") {
        assert_eq!(
            actual.unwrap_or_else(|e| panic!("{context}: Err({e:?})")),
            out_str(case, "output"),
            "{context} mismatch"
        );
    } else {
        // PHP's `declineCount()` returns null for a form the token does not have.
        assert!(
            matches!(actual, Err(CronTranslatorError::MissingPluralForm { .. })),
            "{context}: expected MissingPluralForm, got {actual:?}"
        );
    }
}

fn assert_load_locale_case(case: &FixtureCase) {
    let locale = case
        .locale
        .as_deref()
        .unwrap_or_else(|| panic!("case {} missing locale", case.id));
    let actual = Translations::builtin(locale);
    let context = format!("case {} (locale={locale:?})", case.id);

    if out_bool(case, "ok") {
        let got = actual.unwrap_or_else(|e| panic!("{context}: expected Ok, got Err({e:?})"));
        assert_eq!(got.locale(), out_str(case, "locale"), "{context} locale mismatch");
        assert_eq!(
            got.has_extended_reboot(),
            out_bool(case, "has_extended_reboot"),
            "{context} has_extended_reboot mismatch"
        );
        assert_eq!(
            got.has_connector_and(),
            out_bool(case, "has_connector_and"),
            "{context} has_connector_and mismatch"
        );
    } else {
        assert_eq!(
            actual,
            Err(CronTranslatorError::UnknownLocale {
                locale: locale.to_owned(),
            }),
            "{context}: the locale is not bundled"
        );
    }
}

#[test]
fn core_translations_and_field_types_match_php() {
    let fixture = load_fixture("core.json");
    assert_eq!(fixture.cases.len(), 172);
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
    assert_eq!(fixture.cases.len(), 289);
    assert_eq!(supported_locales().len(), 20);
    for case in &fixture.cases {
        assert_eq!(case.func, "translate", "case {} unexpected fn", case.id);
        assert_translate_case(case);
    }
}

#[test]
fn pluralize_matches_php() {
    let fixture = load_fixture("pluralize.json");
    assert_eq!(fixture.cases.len(), 48);
    for case in &fixture.cases {
        assert_eq!(case.func, "pluralize", "case {} unexpected fn", case.id);
        assert_pluralize_case(case);
    }
}

#[test]
fn errors_and_locale_loader_match_php() {
    let fixture = load_fixture("errors.json");
    assert_eq!(fixture.cases.len(), 52);
    for case in &fixture.cases {
        match case.func.as_str() {
            "translate" => assert_translate_case(case),
            "parse_type" => assert_parse_type_case(case),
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

    // A `@`-input never reaches the field parser, which has its own limit.
    let too_long_macro = format!("@{}", "x".repeat(MAX_EXPRESSION_LEN));
    assert_eq!(too_long_macro.len(), MAX_EXPRESSION_LEN + 1);
    assert_eq!(
        translate(&too_long_macro),
        Err(CronTranslatorError::InputTooLong {
            len: MAX_EXPRESSION_LEN + 1,
            max: MAX_EXPRESSION_LEN,
        })
    );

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

#[test]
fn missing_plural_form_is_a_typed_error() {
    // PHP's `declineCount()` returns null where a one-form token needs another form, and throws.
    assert_eq!(
        pluralize("2 {day}"),
        Err(CronTranslatorError::MissingPluralForm {
            count: 2,
            form: 1,
            token: "{day}".to_owned(),
        })
    );
    assert_eq!(
        pluralize("11 {day}"),
        Err(CronTranslatorError::MissingPluralForm {
            count: 11,
            form: 2,
            token: "{day}".to_owned(),
        })
    );

    // A custom template reaches the same check through `translate`.
    let mut custom = Translations::builtin("en").unwrap();
    custom.fields_mut().minutes_increment = Cow::Borrowed("every :increment {minute}");
    assert_eq!(
        translate_with_translations("*/15 * * * *", &custom, false),
        Err(CronTranslatorError::MissingPluralForm {
            count: 15,
            form: 2,
            token: "{minute}".to_owned(),
        })
    );

    custom.fields_mut().minutes_increment = Cow::Borrowed("every :increment {minute|minutes}");
    assert_eq!(
        translate_with_translations("*/15 * * * *", &custom, false).unwrap(),
        "Every 15 minutes"
    );
}

/// xorshift64*: small, deterministic and dependency-free.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

#[test]
fn untrusted_input_never_panics() {
    const PIECES: &[&str] = &[
        "*",
        "/",
        "-",
        ",",
        " ",
        "\n",
        "\r",
        "\t",
        "\0",
        "{",
        "}",
        "|",
        ":",
        "@",
        "0",
        "1",
        "7",
        "9",
        "007",
        "-1",
        "9223372036854775807",
        "9223372036854775808",
        "99999999999999999999",
        "*/",
        "1-3/5",
        "1,2,3",
        "@reboot",
        "@daily",
        "a",
        "A",
        "day",
        "день",
        "五",
        "٥",
        "\u{7f}",
        "é",
        "🦀",
    ];

    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    let mut input = String::new();
    for _ in 0..30_000 {
        input.clear();
        for _ in 0..=(rng.next() % 24) {
            input.push_str(PIECES[(rng.next() % PIECES.len() as u64) as usize]);
        }
        for locale in supported_locales() {
            let options = TranslateOptions::new().locale(*locale).time_format_24h(true);
            let _ = CronTranslator::translate_with_options(&input, &options);
        }
        let _ = CronType::parse(&input);
        let _ = CronExpression::parse(&input);
        let _ = pluralize(&input);
    }

    // Inputs at and around both length limits.
    let pairs = "1,".repeat(MAX_EXPRESSION_LEN / 2 + 1);
    for len in [MAX_EXPRESSION_LEN - 1, MAX_EXPRESSION_LEN, MAX_EXPRESSION_LEN + 1] {
        let long = &pairs[..len];
        for locale in supported_locales() {
            let _ = CronTranslator::translate_with_options(long, &TranslateOptions::new().locale(*locale));
        }
        let _ = CronExpression::parse(long);
    }
    let tokens = "1 {a|b} ".repeat(MAX_PLURALIZE_LEN / 8 + 1);
    let _ = pluralize(&tokens[..MAX_PLURALIZE_LEN - 1]);
    let _ = pluralize(&tokens[..MAX_PLURALIZE_LEN + 7]);
}
