# Getting started

Install `laravel-rust-cron-translator`, translate five-field cron expressions and `@`-macros in English or any of the 20 bundled locales, and register the Laravel service provider.

## Prerequisites

- Rust 1.99 or newer (edition 2024).
- `laravel-rust` 0.4 if you use the adapter crate; `laravel-rust-cron-translator-core` has no framework dependency.

## Install

For a Laravel for Rust application:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-cron-translator laravel-rust-cron-translator
```

For a CLI, worker, or library without Laravel:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-cron-translator laravel-rust-cron-translator-core
```

## Translate your first expressions

Call `translate` for English 12-hour output, `translate_in` for another locale, or `translate_with_options` to switch between 12-hour and 24-hour times:

```rust
use laravel_rust_cron_translator::{
    CronTranslatorError, TranslateOptions, translate, translate_in, translate_with_options,
};

fn main() -> Result<(), CronTranslatorError> {
    println!("{}", translate("* * * * *")?);
    println!("{}", translate("30 22 * * *")?);
    println!("{}", translate("0 9 * * 1,3,5")?);
    println!("{}", translate_in("30 18 * * *", "fr")?);

    let options = TranslateOptions::new().locale("fr").time_format_24h(true);
    println!("{}", translate_with_options("30 18 * * *", &options)?);
    Ok(())
}
```

Output:

```text
Every minute
Every day at 10:30pm
Every Monday, Wednesday and Friday at 9:00am
Chaque jour à 6:30pm
Chaque jour à 18:30
```

## Register the Laravel service provider

Add `CronTranslatorServiceProvider` to your `Application` builder to configure a shared default locale and time format across your app. The provider validates the default locale during `boot()` so misconfigurations fail early:

```rust
use laravel::Application;
use laravel_rust_cron_translator::{CronTranslatorService, CronTranslatorServiceProvider};

async fn boot_translator() -> laravel::Result<String> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(
                CronTranslatorServiceProvider::new()
                    .locale("fr")
                    .time_format_24h(true),
            );
        })
        .try_create()?;
    app.boot().await?;

    let service = app.resolve::<CronTranslatorService>().await;
    service
        .translate("30 18 * * *")
        .map_err(|err| laravel::abort_with(422, err.to_string()))
}
```

## Next

- Read [Locales and syntax](locales-and-syntax.md) for the full locale list, `@`-macros, and supported cron field shapes.
- Browse [Cookbook](cookbook.md) for custom locales, form validation with `CronTranslatorRule`, and pairing with `laravel-rust-cron`.
- See [Migrating from PHP](migrating-from-php.md) if you are porting code from `lorisleiva/cron-translator`.
