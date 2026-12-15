//! Framework-free Rust port of [`lorisleiva/cron-translator`](https://github.com/lorisleiva/cron-translator):
//! turn five-field cron expressions and `@`-macros into human-readable sentences across 20 locales.
//!
//! Community package, not affiliated with Laravel.
//!
//! ```
//! use laravel_rust_cron_translator_core::{TranslateOptions, translate, translate_with_options};
//!
//! assert_eq!(translate("30 22 * * *").unwrap(), "Every day at 10:30pm");
//!
//! let opts = TranslateOptions::new().locale("fr").time_format_24h(true);
//! assert_eq!(translate_with_options("30 18 * * *", &opts).unwrap(), "Chaque jour à 18:30");
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod cron_type;
mod error;
mod expression;
mod locales_data;
mod pluralize;
mod translations;
mod translator;

pub use cron_type::CronType;
pub use error::CronTranslatorError;
pub use expression::{CronExpression, CronField, FieldPosition};
pub use pluralize::pluralize;
pub use translations::{
    CountableTable, FieldTemplates, FlatCountable, GrammaticalCase, Translations, supported_locales,
};
pub use translator::{
    CronTranslator, TranslateOptions, translate, translate_in, translate_with_options,
    translate_with_translations,
};

/// Default locale used when no locale is specified (`"en"`).
pub const DEFAULT_LOCALE: &str = "en";

/// Maximum allowed byte length for a cron expression input.
pub const MAX_EXPRESSION_LEN: usize = 4096;

/// Maximum allowed byte length for a direct [`pluralize`] input string.
pub const MAX_PLURALIZE_LEN: usize = 16_384;

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_cron_translator_core::version().is_empty());
/// ```
#[must_use]
pub const fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
