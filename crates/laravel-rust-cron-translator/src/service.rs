use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::{
    CronTranslatorError, DEFAULT_LOCALE, TranslateOptions, Translations, supported_locales,
    translate_with_translations,
};

/// Application-scoped cron translator service registered by [`crate::CronTranslatorServiceProvider`].
///
/// Holds the application's default locale, 12-hour vs 24-hour preference, and any custom or
/// overridden [`Translations`] bundles.
///
/// ```
/// use laravel_rust_cron_translator::CronTranslatorService;
///
/// let service = CronTranslatorService::new();
/// assert_eq!(service.translate("30 22 * * *").unwrap(), "Every day at 10:30pm");
/// assert_eq!(service.translate_in("30 22 * * *", "fr").unwrap(), "Chaque jour à 10:30pm");
/// ```
#[derive(Clone, Debug)]
pub struct CronTranslatorService {
    default_locale: String,
    time_format_24h: bool,
    custom_locales: Arc<BTreeMap<String, Translations>>,
}

impl Default for CronTranslatorService {
    fn default() -> Self {
        Self::new()
    }
}

impl CronTranslatorService {
    /// Create a service using English (`"en"`), 12-hour formatting, and the 20 bundled locales.
    #[must_use]
    pub fn new() -> Self {
        Self {
            default_locale: DEFAULT_LOCALE.to_owned(),
            time_format_24h: false,
            custom_locales: Arc::new(BTreeMap::new()),
        }
    }

    /// Construct a service from explicit defaults and optional custom locale bundles.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError::UnknownLocale`] if `default_locale` is neither in
    /// `custom_locales` nor in the 20 bundled locales.
    pub fn from_config(
        default_locale: impl Into<String>,
        time_format_24h: bool,
        custom_locales: BTreeMap<String, Translations>,
    ) -> Result<Self, CronTranslatorError> {
        let default_locale = default_locale.into();
        let service = Self {
            default_locale,
            time_format_24h,
            custom_locales: Arc::new(custom_locales),
        };
        // Validate that the configured default locale resolves cleanly.
        let _ = service.translations(&service.default_locale)?;
        Ok(service)
    }

    /// Return the configured default locale code.
    #[must_use]
    pub fn default_locale(&self) -> &str {
        &self.default_locale
    }

    /// Return whether 24-hour formatting is enabled by default on this service.
    #[must_use]
    pub const fn is_time_format_24h(&self) -> bool {
        self.time_format_24h
    }

    /// Return `true` when `locale` matches either a custom registered bundle or a bundled locale.
    #[must_use]
    pub fn locale_exists(&self, locale: &str) -> bool {
        self.custom_locales.contains_key(locale) || Translations::builtin(locale).is_ok()
    }

    /// Return all available locale codes (bundled plus custom), sorted alphabetically.
    #[must_use]
    pub fn available_locales(&self) -> Vec<String> {
        let mut all: BTreeSet<String> = supported_locales().iter().map(|&s| s.to_owned()).collect();
        for key in self.custom_locales.keys() {
            all.insert(key.clone());
        }
        all.into_iter().collect()
    }

    /// Resolve the [`Translations`] bundle for `locale`, checking custom overrides before bundled tables.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError::UnknownLocale`] when `locale` is not registered or bundled.
    pub fn translations(&self, locale: &str) -> Result<Translations, CronTranslatorError> {
        if let Some(custom) = self.custom_locales.get(locale) {
            return Ok(custom.clone());
        }
        Translations::builtin(locale)
    }

    /// Translate `expression` using this service's default locale and 12h/24h setting.
    ///
    /// PHP equivalent: `CronTranslator::translate($cron)` with app defaults.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError`] if parsing fails or a required template is absent.
    pub fn translate(&self, expression: &str) -> Result<String, CronTranslatorError> {
        let translations = self.translations(&self.default_locale)?;
        translate_with_translations(expression, &translations, self.time_format_24h)
    }

    /// Translate `expression` in `locale` using this service's 12h/24h setting.
    ///
    /// PHP equivalent: `CronTranslator::translate($cron, $locale, $timeFormat24hours)`.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError`] if `locale` is unknown, a key is missing, or parsing fails.
    pub fn translate_in(&self, expression: &str, locale: &str) -> Result<String, CronTranslatorError> {
        let translations = self.translations(locale)?;
        translate_with_translations(expression, &translations, self.time_format_24h)
    }

    /// Translate `expression` with explicit [`TranslateOptions`], honoring any custom locales
    /// registered on this service.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError`] if the locale is unknown, a key is missing, or parsing fails.
    pub fn translate_with_options(
        &self,
        expression: &str,
        options: &TranslateOptions,
    ) -> Result<String, CronTranslatorError> {
        let translations = self.translations(options.locale_name())?;
        translate_with_translations(expression, &translations, options.is_time_format_24h())
    }

    /// Return `true` when `expression` translates cleanly under this service's default locale.
    #[must_use]
    pub fn is_translatable(&self, expression: &str) -> bool {
        self.translate(expression).is_ok()
    }

    /// Return `true` when `expression` translates cleanly under `locale`.
    #[must_use]
    pub fn is_translatable_in(&self, expression: &str, locale: &str) -> bool {
        self.translate_in(expression, locale).is_ok()
    }
}
