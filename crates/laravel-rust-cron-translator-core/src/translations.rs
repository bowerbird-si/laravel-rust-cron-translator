use std::borrow::Cow;

use crate::CronTranslatorError;
use crate::locales_data::{
    SUPPORTED_LOCALES, StaticCountable, StaticFields, StaticFlat, StaticLocale, lookup_builtin,
};
use crate::pluralize::pluralize_unchecked;

/// Grammatical case used when formatting localized weekdays, months, and ordinals.
///
/// PHP equivalent: the `$case` argument (`'nominative'` or `'dative'`) on
/// `CronExpression::langCountable()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum GrammaticalCase {
    /// Nominative case (`'nominative'`, default).
    #[default]
    Nominative,
    /// Dative case (`'dative'`), used by inflected locales such as `cs`, `pl`, `ru`, `tr`, and `ua`.
    Dative,
}

/// Mapping of integer keys to localized strings, with an optional `:number` default template.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatCountable {
    entries: Cow<'static, [(i64, Cow<'static, str>)]>,
    static_entries: Option<&'static [(i64, &'static str)]>,
    default: Option<Cow<'static, str>>,
}

impl FlatCountable {
    /// Create a flat countable table from owned `(number, text)` entries and an optional default template.
    #[must_use]
    pub fn new(entries: Vec<(i64, String)>, default: Option<String>) -> Self {
        let owned = entries
            .into_iter()
            .map(|(k, v)| (k, Cow::Owned(v)))
            .collect::<Vec<_>>();
        Self {
            entries: Cow::Owned(owned),
            static_entries: None,
            default: default.map(Cow::Owned),
        }
    }

    const fn from_static(s: StaticFlat) -> Self {
        Self {
            entries: Cow::Borrowed(&[]),
            static_entries: Some(s.entries),
            default: match s.default {
                Some(d) => Some(Cow::Borrowed(d)),
                None => None,
            },
        }
    }

    fn make_owned(&mut self) -> &mut Vec<(i64, Cow<'static, str>)> {
        if let Some(entries) = self.static_entries.take() {
            let owned = entries.iter().map(|(k, v)| (*k, Cow::Borrowed(*v))).collect();
            self.entries = Cow::Owned(owned);
        }
        self.entries.to_mut()
    }

    /// Iterate over all `(number, text)` entries defined in this table.
    pub fn entries(&self) -> impl Iterator<Item = (i64, &str)> + '_ {
        let static_iter = self
            .static_entries
            .into_iter()
            .flat_map(|entries| entries.iter().map(|(k, v)| (*k, *v)));
        let owned_iter = if self.static_entries.is_none() {
            Some(self.entries.iter().map(|(k, v)| (*k, v.as_ref())))
        } else {
            None
        }
        .into_iter()
        .flatten();
        static_iter.chain(owned_iter)
    }

    /// Return the optional `:number` default fallback template.
    #[must_use]
    pub fn default_template(&self) -> Option<&str> {
        self.default.as_deref()
    }

    /// Insert or replace the localized text for `number`.
    pub fn set(&mut self, number: i64, value: impl Into<String>) {
        let owned = self.make_owned();
        let value = Cow::Owned(value.into());
        if let Some((_, existing)) = owned.iter_mut().find(|(k, _)| *k == number) {
            *existing = value;
        } else {
            owned.push((number, value));
        }
    }

    /// Set or clear the optional `:number` default fallback template.
    pub fn set_default_template(&mut self, default: Option<impl Into<String>>) {
        self.default = default.map(|s| Cow::Owned(s.into()));
    }

    fn lookup(&self, number: i64) -> Option<&str> {
        if let Some(entries) = self.static_entries {
            if let Some((_, val)) = entries.iter().find(|(k, _)| *k == number) {
                return Some(val);
            }
        } else if let Some((_, val)) = self.entries.iter().find(|(k, _)| *k == number) {
            return Some(val.as_ref());
        }
        self.default.as_deref()
    }
}

/// Countable translation table, either case-insensitive (flat) or split into nominative and dative cases.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CountableTable {
    /// Single flat table used for both grammatical cases.
    Flat(FlatCountable),
    /// Distinct tables for [`GrammaticalCase::Nominative`] and [`GrammaticalCase::Dative`].
    Cased {
        /// Nominative forms.
        nominative: FlatCountable,
        /// Dative forms.
        dative: FlatCountable,
    },
}

impl CountableTable {
    /// Create a case-insensitive countable table from a [`FlatCountable`].
    #[must_use]
    pub const fn flat(table: FlatCountable) -> Self {
        Self::Flat(table)
    }

    /// Create a cased countable table with distinct nominative and dative forms.
    #[must_use]
    pub const fn cased(nominative: FlatCountable, dative: FlatCountable) -> Self {
        Self::Cased { nominative, dative }
    }

    /// Access the underlying [`FlatCountable`] for `case`.
    #[must_use]
    pub const fn table(&self, case: GrammaticalCase) -> &FlatCountable {
        match self {
            Self::Flat(flat) => flat,
            Self::Cased { nominative, dative } => match case {
                GrammaticalCase::Nominative => nominative,
                GrammaticalCase::Dative => dative,
            },
        }
    }

    /// Mutably access the underlying [`FlatCountable`] for `case`.
    pub const fn table_mut(&mut self, case: GrammaticalCase) -> &mut FlatCountable {
        match self {
            Self::Flat(flat) => flat,
            Self::Cased { nominative, dative } => match case {
                GrammaticalCase::Nominative => nominative,
                GrammaticalCase::Dative => dative,
            },
        }
    }

    /// Insert or replace the localized text for `number` in `case`.
    pub fn set(&mut self, number: i64, case: GrammaticalCase, value: impl Into<String>) {
        self.table_mut(case).set(number, value);
    }

    const fn from_static(s: StaticCountable) -> Self {
        match s {
            StaticCountable::Flat(flat) => Self::Flat(FlatCountable::from_static(flat)),
            StaticCountable::Cased { nominative, dative } => Self::Cased {
                nominative: FlatCountable::from_static(nominative),
                dative: FlatCountable::from_static(dative),
            },
        }
    }

    /// Format a countable value for `number` and `case`, replacing `:number` with `number`.
    ///
    /// PHP equivalent: `CronExpression::langCountable($type, $number, $case = 'nominative')`.
    #[must_use]
    pub fn format(&self, number: i64, case: GrammaticalCase) -> String {
        let template = match self {
            Self::Flat(flat) => flat.lookup(number),
            Self::Cased { nominative, dative } => match case {
                GrammaticalCase::Nominative => nominative.lookup(number),
                GrammaticalCase::Dative => dative.lookup(number),
            },
        };
        match template {
            Some(tpl) => tpl.replace(":number", &number.to_string()),
            None => String::new(),
        }
    }
}

/// Template strings for one locale's `fields.php` table.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldTemplates {
    /// `extended.@reboot` (omitted by 13 of the 20 upstream locales).
    pub extended_reboot: Option<Cow<'static, str>>,
    /// `connector.and` (omitted by `pl` upstream).
    pub connector_and: Option<Cow<'static, str>>,
    /// `minutes.every`.
    pub minutes_every: Cow<'static, str>,
    /// `minutes.increment`.
    pub minutes_increment: Cow<'static, str>,
    /// `minutes.times_per_increment`.
    pub minutes_times_per_increment: Cow<'static, str>,
    /// `minutes.multiple`.
    pub minutes_multiple: Cow<'static, str>,
    /// `hours.every`.
    pub hours_every: Cow<'static, str>,
    /// `hours.once_an_hour`.
    pub hours_once_an_hour: Cow<'static, str>,
    /// `hours.increment`.
    pub hours_increment: Cow<'static, str>,
    /// `hours.increment_chained`.
    pub hours_increment_chained: Cow<'static, str>,
    /// `hours.times_per_increment`.
    pub hours_times_per_increment: Cow<'static, str>,
    /// `hours.multiple_per_increment`.
    pub hours_multiple_per_increment: Cow<'static, str>,
    /// `hours.times_per_day`.
    pub hours_times_per_day: Cow<'static, str>,
    /// `hours.multiple_per_day`.
    pub hours_multiple_per_day: Cow<'static, str>,
    /// `hours.once_at_time`.
    pub hours_once_at_time: Cow<'static, str>,
    /// `days_of_month.every`.
    pub days_of_month_every: Cow<'static, str>,
    /// `days_of_month.increment`.
    pub days_of_month_increment: Cow<'static, str>,
    /// `days_of_month.multiple_per_increment`.
    pub days_of_month_multiple_per_increment: Cow<'static, str>,
    /// `days_of_month.multiple_per_month`.
    pub days_of_month_multiple_per_month: Cow<'static, str>,
    /// `days_of_month.once_on_day`.
    pub days_of_month_once_on_day: Cow<'static, str>,
    /// `days_of_month.every_on_day`.
    pub days_of_month_every_on_day: Cow<'static, str>,
    /// `months.every`.
    pub months_every: Cow<'static, str>,
    /// `months.every_on_day`.
    pub months_every_on_day: Cow<'static, str>,
    /// `months.increment`.
    pub months_increment: Cow<'static, str>,
    /// `months.multiple_per_increment`.
    pub months_multiple_per_increment: Cow<'static, str>,
    /// `months.multiple_per_year`.
    pub months_multiple_per_year: Cow<'static, str>,
    /// `months.once_on_month`.
    pub months_once_on_month: Cow<'static, str>,
    /// `months.once_on_day`.
    pub months_once_on_day: Cow<'static, str>,
    /// `days_of_week.every`.
    pub days_of_week_every: Cow<'static, str>,
    /// `days_of_week.increment`.
    pub days_of_week_increment: Cow<'static, str>,
    /// `days_of_week.multiple_per_increment`.
    pub days_of_week_multiple_per_increment: Cow<'static, str>,
    /// `days_of_week.multiple_days_a_week`.
    pub days_of_week_multiple_days_a_week: Cow<'static, str>,
    /// `days_of_week.once_on_day`.
    pub days_of_week_once_on_day: Cow<'static, str>,
    /// `years.every`.
    pub years_every: Cow<'static, str>,
    /// `times.am`.
    pub times_am: Cow<'static, str>,
    /// `times.pm`.
    pub times_pm: Cow<'static, str>,
}

impl FieldTemplates {
    const fn from_static(f: StaticFields) -> Self {
        Self {
            extended_reboot: match f.extended_reboot {
                Some(s) => Some(Cow::Borrowed(s)),
                None => None,
            },
            connector_and: match f.connector_and {
                Some(s) => Some(Cow::Borrowed(s)),
                None => None,
            },
            minutes_every: Cow::Borrowed(f.minutes_every),
            minutes_increment: Cow::Borrowed(f.minutes_increment),
            minutes_times_per_increment: Cow::Borrowed(f.minutes_times_per_increment),
            minutes_multiple: Cow::Borrowed(f.minutes_multiple),
            hours_every: Cow::Borrowed(f.hours_every),
            hours_once_an_hour: Cow::Borrowed(f.hours_once_an_hour),
            hours_increment: Cow::Borrowed(f.hours_increment),
            hours_increment_chained: Cow::Borrowed(f.hours_increment_chained),
            hours_times_per_increment: Cow::Borrowed(f.hours_times_per_increment),
            hours_multiple_per_increment: Cow::Borrowed(f.hours_multiple_per_increment),
            hours_times_per_day: Cow::Borrowed(f.hours_times_per_day),
            hours_multiple_per_day: Cow::Borrowed(f.hours_multiple_per_day),
            hours_once_at_time: Cow::Borrowed(f.hours_once_at_time),
            days_of_month_every: Cow::Borrowed(f.days_of_month_every),
            days_of_month_increment: Cow::Borrowed(f.days_of_month_increment),
            days_of_month_multiple_per_increment: Cow::Borrowed(f.days_of_month_multiple_per_increment),
            days_of_month_multiple_per_month: Cow::Borrowed(f.days_of_month_multiple_per_month),
            days_of_month_once_on_day: Cow::Borrowed(f.days_of_month_once_on_day),
            days_of_month_every_on_day: Cow::Borrowed(f.days_of_month_every_on_day),
            months_every: Cow::Borrowed(f.months_every),
            months_every_on_day: Cow::Borrowed(f.months_every_on_day),
            months_increment: Cow::Borrowed(f.months_increment),
            months_multiple_per_increment: Cow::Borrowed(f.months_multiple_per_increment),
            months_multiple_per_year: Cow::Borrowed(f.months_multiple_per_year),
            months_once_on_month: Cow::Borrowed(f.months_once_on_month),
            months_once_on_day: Cow::Borrowed(f.months_once_on_day),
            days_of_week_every: Cow::Borrowed(f.days_of_week_every),
            days_of_week_increment: Cow::Borrowed(f.days_of_week_increment),
            days_of_week_multiple_per_increment: Cow::Borrowed(f.days_of_week_multiple_per_increment),
            days_of_week_multiple_days_a_week: Cow::Borrowed(f.days_of_week_multiple_days_a_week),
            days_of_week_once_on_day: Cow::Borrowed(f.days_of_week_once_on_day),
            years_every: Cow::Borrowed(f.years_every),
            times_am: Cow::Borrowed(f.times_am),
            times_pm: Cow::Borrowed(f.times_pm),
        }
    }
}

/// Complete translation bundle for one locale.
///
/// PHP equivalent: `Lorisleiva\CronTranslator\LanguageLoader`.
///
/// All 20 upstream locales are embedded statically and require no filesystem access.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Translations {
    locale: Cow<'static, str>,
    days: CountableTable,
    months: CountableTable,
    ordinals: CountableTable,
    times: CountableTable,
    fields: FieldTemplates,
}

impl Translations {
    /// Load one of the 20 bundled locales by exact code (for example `"en"`, `"fr"`, `"zh-TW"`).
    ///
    /// PHP equivalent: `new LanguageLoader($locale)`.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError::UnknownLocale`] when `locale` does not match any bundled locale.
    pub fn builtin(locale: &str) -> Result<Self, CronTranslatorError> {
        let Some(data) = lookup_builtin(locale) else {
            return Err(CronTranslatorError::UnknownLocale {
                locale: locale.to_owned(),
            });
        };
        Ok(Self::from_static(data))
    }

    const fn from_static(data: &'static StaticLocale) -> Self {
        Self {
            locale: Cow::Borrowed(data.code),
            days: CountableTable::from_static(data.days),
            months: CountableTable::from_static(data.months),
            ordinals: CountableTable::from_static(data.ordinals),
            times: CountableTable::from_static(data.times),
            fields: FieldTemplates::from_static(data.fields),
        }
    }

    /// Return the locale code (for example `"en"` or `"zh-TW"`).
    #[must_use]
    pub fn locale(&self) -> &str {
        self.locale.as_ref()
    }

    /// Return a new bundle cloned with a different locale identifier (useful when customizing a built-in locale).
    #[must_use]
    pub fn with_locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Cow::Owned(locale.into());
        self
    }

    /// Return whether this locale defines `extended.@reboot`.
    #[must_use]
    pub fn has_extended_reboot(&self) -> bool {
        self.fields.extended_reboot.is_some()
    }

    /// Return whether this locale defines `connector.and`.
    #[must_use]
    pub fn has_connector_and(&self) -> bool {
        self.fields.connector_and.is_some()
    }

    /// Access the localized weekday table (`days.php`).
    #[must_use]
    pub fn days(&self) -> &CountableTable {
        &self.days
    }

    /// Mutably access the localized weekday table (`days.php`) for customization.
    pub fn days_mut(&mut self) -> &mut CountableTable {
        &mut self.days
    }

    /// Return a new bundle with the weekday table (`days.php`) replaced.
    #[must_use]
    pub fn with_days(mut self, days: CountableTable) -> Self {
        self.days = days;
        self
    }

    /// Access the localized month table (`months.php`).
    #[must_use]
    pub fn months(&self) -> &CountableTable {
        &self.months
    }

    /// Mutably access the localized month table (`months.php`) for customization.
    pub fn months_mut(&mut self) -> &mut CountableTable {
        &mut self.months
    }

    /// Return a new bundle with the month table (`months.php`) replaced.
    #[must_use]
    pub fn with_months(mut self, months: CountableTable) -> Self {
        self.months = months;
        self
    }

    /// Access the localized ordinal table (`ordinals.php`).
    #[must_use]
    pub fn ordinals(&self) -> &CountableTable {
        &self.ordinals
    }

    /// Mutably access the localized ordinal table (`ordinals.php`) for customization.
    pub fn ordinals_mut(&mut self) -> &mut CountableTable {
        &mut self.ordinals
    }

    /// Return a new bundle with the ordinal table (`ordinals.php`) replaced.
    #[must_use]
    pub fn with_ordinals(mut self, ordinals: CountableTable) -> Self {
        self.ordinals = ordinals;
        self
    }

    /// Access the localized repetition table (`times.php`).
    #[must_use]
    pub fn times(&self) -> &CountableTable {
        &self.times
    }

    /// Mutably access the localized repetition table (`times.php`) for customization.
    pub fn times_mut(&mut self) -> &mut CountableTable {
        &mut self.times
    }

    /// Return a new bundle with the repetition table (`times.php`) replaced.
    #[must_use]
    pub fn with_times(mut self, times: CountableTable) -> Self {
        self.times = times;
        self
    }

    /// Access the localized field templates (`fields.php`).
    #[must_use]
    pub fn fields(&self) -> &FieldTemplates {
        &self.fields
    }

    /// Mutably access the localized field templates (`fields.php`) for customization.
    pub fn fields_mut(&mut self) -> &mut FieldTemplates {
        &mut self.fields
    }

    /// Render a template string with `:key` placeholder replacements and pluralization.
    ///
    /// PHP equivalent: `CronExpression::lang($key, $replacements)`.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError::MissingPluralForm`] when a plural token in the rendered string
    /// has one form and its count needs another, for example `2 {day}`.
    pub fn render_template(
        &self,
        template: &str,
        replacements: &[(&str, &str)],
    ) -> Result<String, CronTranslatorError> {
        let mut out = template.to_owned();
        for (key, value) in replacements {
            let needle = format!(":{key}");
            out = out.replace(&needle, value);
        }
        pluralize_unchecked(&out)
    }

    pub(crate) fn extended_reboot(&self) -> Result<&str, CronTranslatorError> {
        self.fields
            .extended_reboot
            .as_deref()
            .ok_or_else(|| CronTranslatorError::MissingTranslation {
                locale: self.locale().to_owned(),
                key: "extended.@reboot".to_owned(),
            })
    }

    pub(crate) fn connector_and(&self) -> Result<&str, CronTranslatorError> {
        self.fields
            .connector_and
            .as_deref()
            .ok_or_else(|| CronTranslatorError::MissingTranslation {
                locale: self.locale().to_owned(),
                key: "connector.and".to_owned(),
            })
    }
}

/// Return all 20 bundled locale codes in sorted order.
///
/// ```
/// use laravel_rust_cron_translator_core::supported_locales;
///
/// assert_eq!(supported_locales().len(), 20);
/// assert!(supported_locales().contains(&"en"));
/// assert!(supported_locales().contains(&"zh-TW"));
/// ```
#[must_use]
pub const fn supported_locales() -> &'static [&'static str] {
    SUPPORTED_LOCALES
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::translate_with_translations;

    #[test]
    fn countable_table_read_and_override_flat_and_cased() {
        let mut en = Translations::builtin("en").unwrap_or_else(|e| panic!("builtin en: {e}"));
        let entries: Vec<(i64, &str)> = en.days().table(GrammaticalCase::Nominative).entries().collect();
        assert_eq!(entries.len(), 7);
        assert!(entries.contains(&(1, "Monday")));
        assert_eq!(
            en.days().table(GrammaticalCase::Nominative).default_template(),
            None
        );
        assert_eq!(
            en.ordinals()
                .table(GrammaticalCase::Nominative)
                .default_template(),
            Some(":numberth")
        );

        en.days_mut().set(1, GrammaticalCase::Nominative, "Mon");
        en.months_mut().set(1, GrammaticalCase::Nominative, "Jan");
        en.ordinals_mut()
            .table_mut(GrammaticalCase::Nominative)
            .set_default_template(Some("#:number"));
        en.times_mut().set(2, GrammaticalCase::Nominative, "2x");

        let updated_entries: Vec<(i64, &str)> =
            en.days().table(GrammaticalCase::Nominative).entries().collect();
        assert!(updated_entries.contains(&(1, "Mon")));
        assert_eq!(
            en.ordinals()
                .table(GrammaticalCase::Nominative)
                .default_template(),
            Some("#:number")
        );
        assert_eq!(
            translate_with_translations("0 9 * * 1", &en, false).unwrap_or_else(|e| panic!("{e}")),
            "Every Mon at 9:00am"
        );
        assert_eq!(
            translate_with_translations("0 0 1 1 *", &en, false).unwrap_or_else(|e| panic!("{e}")),
            "Every year on Jan the 1st at 12:00am"
        );

        let replaced = en.with_days(CountableTable::flat(FlatCountable::new(
            vec![(1, "CustomMon".to_owned())],
            Some("Day :number".to_owned()),
        )));
        assert_eq!(
            translate_with_translations("0 9 * * 1", &replaced, false).unwrap_or_else(|e| panic!("{e}")),
            "Every CustomMon at 9:00am"
        );

        let mut ru = Translations::builtin("ru").unwrap_or_else(|e| panic!("builtin ru: {e}"));
        ru.days_mut().set(1, GrammaticalCase::Dative, "понед.");
        assert_eq!(ru.days().format(1, GrammaticalCase::Dative), "понед.");
        assert_ne!(ru.days().format(1, GrammaticalCase::Nominative), "понед.");
    }
}
