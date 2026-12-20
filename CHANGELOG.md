# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-20

### Added

- Framework-free `laravel-rust-cron-translator-core` crate porting `lorisleiva/cron-translator` v0.5.2 across all 20 bundled locales (`ar`, `cs`, `da`, `de`, `en`, `es`, `fr`, `hi`, `lv`, `nl`, `pl`, `pt`, `ro`, `ru`, `sk`, `tr`, `ua`, `vi`, `zh`, `zh-TW`), grammatical cases (`nominative` and `dative`), extended `@`-macros, 12-hour and 24-hour formatting, and Slavic/2-form pluralization.
- Laravel for Rust 0.4 adapter crate `laravel-rust-cron-translator` with `CronTranslatorServiceProvider`, `CronTranslatorService`, custom locale overrides, `CronTranslatorRule` form validation, and a runnable `quickstart` example.
- 561 deterministic PHP 8.5 conformance fixtures across the 12-row coverage matrix (`full` parity: 11 covered, 1 diverged).
- One documented difference from PHP: a number wider than 64 bits is a parse error where PHP saturates it to `PHP_INT_MAX` (`parse.integer_range`). The README's "Differences from PHP" lists it with the three structural ones.
- User documentation in `docs/` (`getting-started`, `locales-and-syntax`, `cookbook`, `migrating-from-php`, `troubleshooting`, and `home.toml`).
