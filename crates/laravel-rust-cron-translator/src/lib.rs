//! Rust port of lorisleiva/cron-translator: translate cron expressions into human-readable sentences across 20 locales.
//!
//! Upstream: <https://github.com/lorisleiva/cron-translator>
//!
//! ```
//! assert_eq!(laravel_rust_cron_translator::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_cron_translator::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
