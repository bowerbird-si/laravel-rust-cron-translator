# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.3.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.2
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-cron-translator = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-cron-translator = "0.3"
```

If you use only `laravel-rust-cron-translator-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Migration from 0.1

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-cron-translator = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-cron-translator = "0.2"
```

If you use only `laravel-rust-cron-translator-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.1] - 2026-12-22

### Added

- Mutable accessors (`days_mut`, `months_mut`, `ordinals_mut`, `times_mut`) and builder setters (`with_days`, `with_months`, `with_ordinals`, `with_times`) on `Translations`, plus `CountableTable::flat`, `cased`, `table`, `table_mut`, `set` and `FlatCountable::entries`, `default_template`, `set`, `set_default_template` so consumers can inspect and override countable tables (closes #9).

### Changed

- Replaced hand-written fixture counts in `README.md`, `docs/index.md`, `docs/home.toml`, and `docs/migrating-from-php.md` with references to the generated parity table, and noted the `MAX_EXPRESSION_LEN` difference alongside the Go twin in `README.md`.

## [0.1.0] - 2026-12-20

### Added

- Framework-free `laravel-rust-cron-translator-core` crate porting `lorisleiva/cron-translator` v0.5.2 across all 20 bundled locales (`ar`, `cs`, `da`, `de`, `en`, `es`, `fr`, `hi`, `lv`, `nl`, `pl`, `pt`, `ro`, `ru`, `sk`, `tr`, `ua`, `vi`, `zh`, `zh-TW`), grammatical cases (`nominative` and `dative`), extended `@`-macros, 12-hour and 24-hour formatting, and Slavic/2-form pluralization.
- Laravel for Rust 0.4 adapter crate `laravel-rust-cron-translator` with `CronTranslatorServiceProvider`, `CronTranslatorService`, custom locale overrides, `CronTranslatorRule` form validation, and a runnable `quickstart` example.
- 561 deterministic PHP 8.5 conformance fixtures across the 12-row coverage matrix (`full` parity: 11 covered, 1 diverged).
- One documented difference from PHP: a number wider than 64 bits is a parse error where PHP saturates it to `PHP_INT_MAX` (`parse.integer_range`). The README's "Differences from PHP" lists it with the three structural ones.
- User documentation in `docs/` (`getting-started`, `locales-and-syntax`, `cookbook`, `migrating-from-php`, `troubleshooting`, and `home.toml`).
