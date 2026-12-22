# laravel-rust-cron-translator

Rust port of [`lorisleiva/cron-translator`](https://github.com/lorisleiva/cron-translator): translate cron expressions into human-readable sentences across 20 locales.

It ships two crates: `laravel-rust-cron-translator-core` for framework-free translation with embedded static locale tables, and `laravel-rust-cron-translator` for Laravel for Rust service-provider configuration and form validation. Output is verified against the shared PHP 8.5 conformance suite (see the parity table in the README).

| If you want to… | Read |
| --- | --- |
| Install the crate, translate your first expression, and register the provider | [Getting started](getting-started.md) |
| Check all 20 locales, supported cron syntax, macros, 12h/24h formatting, and limits | [Locales and syntax](locales-and-syntax.md) |
| Copy end-to-end recipes for Laravel providers, validation, CLIs, and custom locales | [Cookbook](cookbook.md) |
| Map PHP calls, exceptions, and locale quirks to Rust | [Migrating from PHP](migrating-from-php.md) |
| Fix parse errors, missing keys, unknown locales, boot failures, and length limits | [Troubleshooting](troubleshooting.md) |

See the [README](../README.md#differences-from-php) for the summary of implementation differences from PHP, and [laravel-rust-cron](https://oss.bowerbird.si/cron/) when you also need next/previous run date evaluation across IANA timezones.

Community package, not affiliated with Laravel.
