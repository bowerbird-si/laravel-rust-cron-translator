//! Quick start example for `laravel-rust-cron-translator`.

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
