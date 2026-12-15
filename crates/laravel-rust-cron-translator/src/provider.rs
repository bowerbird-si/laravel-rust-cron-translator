use std::collections::BTreeMap;
use std::sync::Arc;

use laravel::{
    container::{Container, Registrar},
    foundation::ServiceProvider,
};

use crate::{CronTranslatorService, DEFAULT_LOCALE, Translations};

/// Register one shared [`CronTranslatorService`] per Laravel application.
///
/// Configure the default locale, 12-hour vs 24-hour preference, and optional custom or
/// overridden [`Translations`] bundles during application startup. An unknown default locale
/// fails fast when the application boots.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_cron_translator::CronTranslatorServiceProvider;
///
/// let builder = Application::configure().with_providers(|providers| {
///     providers.add(
///         CronTranslatorServiceProvider::new()
///             .locale("fr")
///             .time_format_24h(true),
///     );
/// });
/// # let _ = builder;
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct CronTranslatorServiceProvider {
    default_locale: String,
    time_format_24h: bool,
    custom_locales: BTreeMap<String, Translations>,
}

impl Default for CronTranslatorServiceProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl CronTranslatorServiceProvider {
    /// Create a provider defaulting to English (`"en"`) and 12-hour formatting.
    #[must_use]
    pub fn new() -> Self {
        Self {
            default_locale: DEFAULT_LOCALE.to_owned(),
            time_format_24h: false,
            custom_locales: BTreeMap::new(),
        }
    }

    /// Set the default locale used by [`CronTranslatorService::translate`].
    #[must_use]
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.default_locale = locale.into();
        self
    }

    /// Enable or disable 24-hour time formatting by default.
    #[must_use]
    pub const fn time_format_24h(mut self, time_format_24h: bool) -> Self {
        self.time_format_24h = time_format_24h;
        self
    }

    /// Register a custom or overridden [`Translations`] bundle under `translations.locale()`.
    #[must_use]
    pub fn custom_locale(mut self, translations: Translations) -> Self {
        self.custom_locales
            .insert(translations.locale().to_owned(), translations);
        self
    }
}

impl ServiceProvider for CronTranslatorServiceProvider {
    fn register(&self, app: &mut Registrar) {
        let default_locale: Arc<str> = self.default_locale.clone().into();
        let time_format_24h = self.time_format_24h;
        let custom_locales = Arc::new(self.custom_locales.clone());

        app.singleton(move |_| {
            let default_locale = Arc::clone(&default_locale);
            let custom_locales = Arc::clone(&custom_locales);
            async move {
                CronTranslatorService::from_config(
                    default_locale.as_ref(),
                    time_format_24h,
                    (*custom_locales).clone(),
                )
                .map_err(|error| laravel::abort_with(500, error.to_string()))
            }
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.resolve::<CronTranslatorService>().await?;
        Ok(())
    }
}
