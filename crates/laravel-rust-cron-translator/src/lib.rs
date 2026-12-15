//! Human-readable cron expression translation across 20 locales for Laravel for Rust.
//!
//! Upstream: <https://github.com/lorisleiva/cron-translator>
//!
//! ```
//! use laravel_rust_cron_translator::{TranslateOptions, translate, translate_with_options};
//!
//! assert_eq!(translate("30 22 * * *").unwrap(), "Every day at 10:30pm");
//!
//! let options = TranslateOptions::new().locale("fr").time_format_24h(true);
//! assert_eq!(translate_with_options("30 18 * * *", &options).unwrap(), "Chaque jour à 18:30");
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod provider;
mod rule;
mod service;

pub use laravel_rust_cron_translator_core::{
    CountableTable, CronExpression, CronField, CronTranslator, CronTranslatorError, CronType, DEFAULT_LOCALE,
    FieldPosition, FieldTemplates, FlatCountable, GrammaticalCase, MAX_EXPRESSION_LEN, MAX_PLURALIZE_LEN,
    TranslateOptions, Translations, pluralize, supported_locales, translate, translate_in,
    translate_with_options, translate_with_translations,
};
pub use provider::CronTranslatorServiceProvider;
pub use rule::{CronTranslatorRule, DEFAULT_VALIDATION_MESSAGE};
pub use service::CronTranslatorService;

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_cron_translator::version().is_empty());
/// ```
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
