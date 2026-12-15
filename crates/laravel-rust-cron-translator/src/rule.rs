use laravel::{
    context::Context,
    validation::{Field, Rule, RuleError, ValidationRule},
};

use crate::{CronTranslator, CronTranslatorService};

/// Default validation error template. Laravel replaces `:attribute` with the field label.
pub const DEFAULT_VALIDATION_MESSAGE: &str = "The :attribute must be a valid cron expression.";

/// Validate that a string field is a cron expression accepted by `cron-translator`.
///
/// When running inside a Laravel application with [`crate::CronTranslatorServiceProvider`]
/// registered, the rule validates against that application's [`CronTranslatorService`]
/// (including custom locales and default locale). Otherwise it falls back to the bundled
/// locale tables. Pair with `required` for a mandatory field.
///
/// ```
/// use laravel::validation::{Rule, Rules};
/// use laravel_rust_cron_translator::CronTranslatorRule;
///
/// let rules = Rules::new().field("schedule", [Rule::required(), CronTranslatorRule::new().into()]);
/// # let _ = rules;
/// ```
#[derive(Clone, Debug, Default)]
pub struct CronTranslatorRule {
    locale: Option<String>,
    message: Option<String>,
}

impl CronTranslatorRule {
    /// Create a rule using the default message and the application's configured locale (or `"en"`).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Validate translatability in an explicit locale (for example `.with_locale("fr")`).
    #[must_use]
    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    /// Set a custom validation message template while keeping the builder.
    #[must_use]
    pub fn with_message(mut self, message: impl Into<String>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// Set a custom validation message template and convert into a Laravel [`Rule`].
    #[must_use]
    pub fn message(self, message: impl Into<String>) -> Rule {
        Rule::from(self).message(message)
    }

    async fn accepts(&self, expression: &str) -> bool {
        if Context::current().is_some()
            && let Ok(service) = laravel::resolve::<CronTranslatorService>().await
        {
            return match &self.locale {
                Some(locale) => service.is_translatable_in(expression, locale),
                None => service.is_translatable(expression),
            };
        }

        match &self.locale {
            Some(locale) => CronTranslator::translate_in(expression, locale).is_ok(),
            None => CronTranslator::translate(expression).is_ok(),
        }
    }
}

impl ValidationRule for CronTranslatorRule {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let Some(value) = field.value.filter(|value| !value.is_null()) else {
            return Ok(());
        };

        if let Some(text) = value.as_str()
            && (text.is_empty() || self.accepts(text).await)
        {
            return Ok(());
        }

        Err(field.reject(self.message.as_deref().unwrap_or(DEFAULT_VALIDATION_MESSAGE)))
    }
}

impl From<CronTranslatorRule> for Rule {
    fn from(rule: CronTranslatorRule) -> Self {
        Self::custom(rule)
    }
}
