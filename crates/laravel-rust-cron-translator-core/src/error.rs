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

    /// A plural token has one form where its count needs another, for example `2 {day}`; the token
    /// needs a second form, `{day|days}`. PHP throws a `TypeError` from
    /// `CronExpression::declineCount()` in the same situation.
    #[error("plural form {form} for count {count} is missing from token {token}")]
    MissingPluralForm {
        /// The count the token was declined for.
        count: u64,
        /// The zero-based form the count needs (`1` or `2`).
        form: usize,
        /// The token as it appears in the template, braces included.
        token: String,
    },
}
