use crate::expression::mb_ucfirst;
use crate::{CronExpression, CronTranslatorError, DEFAULT_LOCALE, MAX_EXPRESSION_LEN, Translations};

/// Options controlling locale and 12-hour vs 24-hour time formatting.
///
/// ```
/// use laravel_rust_cron_translator_core::{TranslateOptions, translate_with_options};
///
/// let options = TranslateOptions::new().locale("fr").time_format_24h(true);
/// assert_eq!(
///     translate_with_options("30 18 * * *", &options).unwrap(),
///     "Chaque jour à 18:30"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TranslateOptions {
    locale: String,
    time_format_24h: bool,
}

impl Default for TranslateOptions {
    fn default() -> Self {
        Self {
            locale: DEFAULT_LOCALE.to_owned(),
            time_format_24h: false,
        }
    }
}

impl TranslateOptions {
    /// Create default options (`locale = "en"`, `time_format_24h = false`).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the target locale code (for example `"en"`, `"fr"`, `"zh-TW"`).
    #[must_use]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = locale.into();
        self
    }

    /// Set whether to render times in 24-hour format instead of 12-hour format.
    #[must_use]
    pub const fn time_format_24h(mut self, time_format_24h: bool) -> Self {
        self.time_format_24h = time_format_24h;
        self
    }

    /// Return the configured locale code.
    #[must_use]
    pub fn locale_name(&self) -> &str {
        &self.locale
    }

    /// Return whether 24-hour time formatting is enabled.
    #[must_use]
    pub const fn is_time_format_24h(&self) -> bool {
        self.time_format_24h
    }
}

/// Cron expression translator holding a locale and time-format preference, plus static
/// convenience methods matching PHP's `Lorisleiva\CronTranslator\CronTranslator`.
///
/// ```
/// use laravel_rust_cron_translator_core::CronTranslator;
///
/// assert_eq!(CronTranslator::translate("* * * * *").unwrap(), "Every minute");
/// assert_eq!(
///     CronTranslator::translate_with("30 18 * * *", "fr", true).unwrap(),
///     "Chaque jour à 18:30"
/// );
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronTranslator {
    translations: Translations,
    time_format_24h: bool,
}

impl Default for CronTranslator {
    fn default() -> Self {
        Self::new()
    }
}

impl CronTranslator {
    /// Create a translator configured for English (`"en"`) and 12-hour time format.
    #[must_use]
    pub fn new() -> Self {
        // `"en"` is always present in the bundled static table.
        let translations = match Translations::builtin(DEFAULT_LOCALE) {
            Ok(t) => t,
            Err(_) => unreachable!("bundled default locale `en` is always present"),
        };
        Self {
            translations,
            time_format_24h: false,
        }
    }

    /// Create a translator configured for one of the 20 bundled locales.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError::UnknownLocale`] if `locale` is not bundled.
    pub fn for_locale(locale: &str) -> Result<Self, CronTranslatorError> {
        Ok(Self {
            translations: Translations::builtin(locale)?,
            time_format_24h: false,
        })
    }

    /// Create a translator backed by a custom or modified [`Translations`] bundle.
    #[must_use]
    pub const fn with_translations(translations: Translations) -> Self {
        Self {
            translations,
            time_format_24h: false,
        }
    }

    /// Configure whether this translator formats times in 24-hour mode.
    #[must_use]
    pub const fn with_time_format_24h(mut self, time_format_24h: bool) -> Self {
        self.time_format_24h = time_format_24h;
        self
    }

    /// Return the configured locale code.
    #[must_use]
    pub fn locale(&self) -> &str {
        self.translations.locale()
    }

    /// Return whether 24-hour time formatting is enabled.
    #[must_use]
    pub const fn is_time_format_24h(&self) -> bool {
        self.time_format_24h
    }

    /// Return the underlying [`Translations`] bundle.
    #[must_use]
    pub const fn translations(&self) -> &Translations {
        &self.translations
    }

    /// Translate `expression` using this translator's locale and time format.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError`] if `expression` is invalid, exceeds [`MAX_EXPRESSION_LEN`],
    /// needs a translation template omitted by this locale, or a plural token lacks the form its
    /// count needs.
    pub fn translate_expression(&self, expression: &str) -> Result<String, CronTranslatorError> {
        translate_with_translations(expression, &self.translations, self.time_format_24h)
    }

    /// Translate `expression` in English with 12-hour time formatting.
    ///
    /// PHP equivalent: `CronTranslator::translate($cron)`.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError`] when parsing fails or the input exceeds [`MAX_EXPRESSION_LEN`].
    pub fn translate(expression: &str) -> Result<String, CronTranslatorError> {
        translate(expression)
    }

    /// Translate `expression` in `locale` with 12-hour time formatting.
    ///
    /// PHP equivalent: `CronTranslator::translate($cron, $locale)`.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError`] when `locale` is unknown, a key is missing, parsing fails,
    /// or a plural token lacks the form its count needs.
    pub fn translate_in(expression: &str, locale: &str) -> Result<String, CronTranslatorError> {
        translate_in(expression, locale)
    }

    /// Translate `expression` in `locale` with explicit 12-hour or 24-hour time formatting.
    ///
    /// PHP equivalent: `CronTranslator::translate($cron, $locale, $timeFormat24hours)`.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError`] when `locale` is unknown, a key is missing, parsing fails,
    /// or a plural token lacks the form its count needs.
    pub fn translate_with(
        expression: &str,
        locale: &str,
        time_format_24h: bool,
    ) -> Result<String, CronTranslatorError> {
        let translations = Translations::builtin(locale)?;
        translate_with_translations(expression, &translations, time_format_24h)
    }

    /// Translate `expression` using [`TranslateOptions`].
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError`] when the locale is unknown, a key is missing, parsing fails,
    /// or a plural token lacks the form its count needs.
    pub fn translate_with_options(
        expression: &str,
        options: &TranslateOptions,
    ) -> Result<String, CronTranslatorError> {
        translate_with_options(expression, options)
    }
}

/// Translate `expression` into English with 12-hour time formatting.
///
/// PHP equivalent: `CronTranslator::translate($cron)`.
///
/// # Errors
///
/// Returns [`CronTranslatorError`] when `expression` is invalid or exceeds [`MAX_EXPRESSION_LEN`].
pub fn translate(expression: &str) -> Result<String, CronTranslatorError> {
    CronTranslator::translate_with(expression, DEFAULT_LOCALE, false)
}

/// Translate `expression` into `locale` with 12-hour time formatting.
///
/// PHP equivalent: `CronTranslator::translate($cron, $locale)`.
///
/// # Errors
///
/// Returns [`CronTranslatorError`] when `locale` is unknown, a key is missing, parsing fails, or a
/// plural token lacks the form its count needs.
pub fn translate_in(expression: &str, locale: &str) -> Result<String, CronTranslatorError> {
    CronTranslator::translate_with(expression, locale, false)
}

/// Translate `expression` with explicit [`TranslateOptions`].
///
/// PHP equivalent: `CronTranslator::translate($cron, $locale, $timeFormat24hours)`.
///
/// # Errors
///
/// Returns [`CronTranslatorError`] when the locale is unknown, a key is missing, parsing fails, or a
/// plural token lacks the form its count needs.
pub fn translate_with_options(
    expression: &str,
    options: &TranslateOptions,
) -> Result<String, CronTranslatorError> {
    CronTranslator::translate_with(expression, options.locale_name(), options.is_time_format_24h())
}

/// Translate `expression` using a pre-loaded or custom [`Translations`] bundle.
///
/// # Errors
///
/// Returns [`CronTranslatorError`] when `expression` is invalid, exceeds [`MAX_EXPRESSION_LEN`],
/// requires a translation template omitted by `translations`, or holds a plural token that lacks the
/// form its count needs.
pub fn translate_with_translations(
    expression: &str,
    translations: &Translations,
    time_format_24h: bool,
) -> Result<String, CronTranslatorError> {
    if expression.len() > MAX_EXPRESSION_LEN {
        return Err(CronTranslatorError::InputTooLong {
            len: expression.len(),
            max: MAX_EXPRESSION_LEN,
        });
    }

    let mapped = expand_extended_macro(expression);

    if mapped.starts_with('@') {
        if mapped == "@reboot" {
            let reboot = translations.extended_reboot()?;
            return Ok(mb_ucfirst(reboot));
        }
        return Err(CronTranslatorError::ParseError {
            expression: mapped.to_owned(),
        });
    }

    let parsed = CronExpression::parse(mapped)?;
    parsed.translate(translations, time_format_24h)
}

fn expand_extended_macro(cron: &str) -> &str {
    match cron {
        "@reboot" => "@reboot",
        "@yearly" | "@annually" => "0 0 1 1 *",
        "@monthly" => "0 0 1 * *",
        "@weekly" => "0 0 * * 0",
        "@daily" | "@midnight" => "0 0 * * *",
        "@hourly" => "0 * * * *",
        other => other,
    }
}
