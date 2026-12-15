use thiserror::Error;

/// Errors returned when parsing or translating a cron expression or loading a locale.
///
/// PHP equivalents: `Lorisleiva\CronTranslator\CronParsingException` and
/// `Lorisleiva\CronTranslator\TranslationFileMissingException`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum CronTranslatorError {
    /// The cron expression could not be parsed or contained an out-of-range month or weekday.
    #[error("failed to parse the following CRON expression: {expression}")]
    ParseError {
        /// The raw cron expression or field that failed to parse.
        expression: String,
    },

    /// The requested locale code is not in the bundled locale registry.
    #[error("failed to load translations for unknown locale [{locale}]")]
    UnknownLocale {
        /// The requested locale code.
        locale: String,
    },

    /// A required translation key is missing from the selected locale (for example
    /// `extended.@reboot` in locales that omit it, or `connector.and` in `pl`).
    #[error("missing translation key [{key}] for locale [{locale}]")]
    MissingTranslation {
        /// The locale being rendered.
        locale: String,
        /// The dot-separated translation key that was missing.
        key: String,
    },

    /// The input string exceeded the configured safety length limit.
    #[error("input length {len} exceeds maximum allowed length {max}")]
    InputTooLong {
        /// Actual byte length of the input.
        len: usize,
        /// Maximum allowed byte length.
        max: usize,
    },
}
