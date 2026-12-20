use crate::cron_type::{is_discrete_number_list, parse_digits, php_field};
use crate::{CronTranslatorError, CronType, GrammaticalCase, MAX_EXPRESSION_LEN, Translations};

/// Position of a field in a standard five-field cron expression.
///
/// PHP equivalent: `Field::$position` (`0` = minutes .. `4` = days of week).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum FieldPosition {
    /// Position `0`: minutes (`MinutesField`).
    Minute = 0,
    /// Position `1`: hours (`HoursField`).
    Hour = 1,
    /// Position `2`: days of month (`DaysOfMonthField`).
    DayOfMonth = 2,
    /// Position `3`: months (`MonthsField`).
    Month = 3,
    /// Position `4`: days of week (`DaysOfWeekField`).
    DayOfWeek = 4,
}

/// One parsed field of a five-field [`CronExpression`].
///
/// PHP equivalent: `Lorisleiva\CronTranslator\Field` and its five subclasses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronField {
    position: FieldPosition,
    raw: String,
    cron_type: CronType,
}

impl CronField {
    fn parse(position: FieldPosition, raw: &str, full_expression: &str) -> Result<Self, CronTranslatorError> {
        let cron_type = CronType::parse(raw).map_err(|_| CronTranslatorError::ParseError {
            expression: full_expression.to_owned(),
        })?;
        Ok(Self {
            position,
            raw: raw.to_owned(),
            cron_type,
        })
    }

    /// Position of this field (`0..=4`). PHP: `Field::$position`.
    #[must_use]
    pub const fn position(&self) -> FieldPosition {
        self.position
    }

    /// Raw text token of this field.
    #[must_use]
    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// Parsed [`CronType`] of this field. PHP: `Field::$type`.
    #[must_use]
    pub const fn cron_type(&self) -> CronType {
        self.cron_type
    }

    /// Return `true` when this field is a discrete comma-separated weekday list such as `"1,3,5"`.
    /// PHP equivalent: `DaysOfWeekField::isDiscreteList()`.
    #[must_use]
    pub fn is_discrete_list(&self) -> bool {
        self.cron_type.is_multiple() && is_discrete_number_list(php_field(&self.raw))
    }
}

/// Parsed five-field cron expression ready for translation.
///
/// PHP equivalent: `Lorisleiva\CronTranslator\CronExpression`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronExpression {
    raw: String,
    minute: CronField,
    hour: CronField,
    day: CronField,
    month: CronField,
    weekday: CronField,
}

impl CronExpression {
    /// Parse a five-field cron expression (space-separated, matching PHP's `new CronExpression($cron)`).
    ///
    /// For `@`-macros (`@daily`, `@reboot`, etc.), use [`crate::CronTranslator::translate`] or
    /// [`crate::translate`].
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError::InputTooLong`] if `expression.len()` exceeds
    /// [`MAX_EXPRESSION_LEN`], or [`CronTranslatorError::ParseError`] if fewer than five fields are
    /// present or any field token fails [`CronType::parse`].
    pub fn parse(expression: &str) -> Result<Self, CronTranslatorError> {
        if expression.len() > MAX_EXPRESSION_LEN {
            return Err(CronTranslatorError::InputTooLong {
                len: expression.len(),
                max: MAX_EXPRESSION_LEN,
            });
        }

        let mut parts = expression.split(' ');
        let (Some(minute), Some(hour), Some(day), Some(month), Some(weekday)) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            return Err(CronTranslatorError::ParseError {
                expression: expression.to_owned(),
            });
        };

        Ok(Self {
            raw: expression.to_owned(),
            minute: CronField::parse(FieldPosition::Minute, minute, expression)?,
            hour: CronField::parse(FieldPosition::Hour, hour, expression)?,
            day: CronField::parse(FieldPosition::DayOfMonth, day, expression)?,
            month: CronField::parse(FieldPosition::Month, month, expression)?,
            weekday: CronField::parse(FieldPosition::DayOfWeek, weekday, expression)?,
        })
    }

    /// Raw expression string passed to [`CronExpression::parse`]. PHP: `CronExpression::$raw`.
    #[must_use]
    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// Minute field (`position = 0`). PHP: `CronExpression::$minute`.
    #[must_use]
    pub fn minute(&self) -> &CronField {
        &self.minute
    }

    /// Hour field (`position = 1`). PHP: `CronExpression::$hour`.
    #[must_use]
    pub fn hour(&self) -> &CronField {
        &self.hour
    }

    /// Day-of-month field (`position = 2`). PHP: `CronExpression::$day`.
    #[must_use]
    pub fn day(&self) -> &CronField {
        &self.day
    }

    /// Month field (`position = 3`). PHP: `CronExpression::$month`.
    #[must_use]
    pub fn month(&self) -> &CronField {
        &self.month
    }

    /// Day-of-week field (`position = 4`). PHP: `CronExpression::$weekday`.
    #[must_use]
    pub fn weekday(&self) -> &CronField {
        &self.weekday
    }

    /// Return all five parsed fields in position order. PHP: `CronExpression::getFields()`.
    #[must_use]
    pub fn fields(&self) -> [&CronField; 5] {
        [&self.minute, &self.hour, &self.day, &self.month, &self.weekday]
    }

    /// Translate this parsed expression using `translations` and `time_format_24h`.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError::ParseError`] if a `Once` month is outside `1..=12` or a
    /// `Once` weekday is outside `0..=7`; [`CronTranslatorError::MissingTranslation`] if a
    /// required template (such as `connector.and`) is absent from `translations`; and
    /// [`CronTranslatorError::MissingPluralForm`] if a plural token lacks the form its count needs.
    pub fn translate(
        &self,
        translations: &Translations,
        time_format_24h: bool,
    ) -> Result<String, CronTranslatorError> {
        let fields = self.fields();
        let (ordered, dropped) = order_fields(fields);

        let mut parts = Vec::with_capacity(ordered.len());
        for pos in ordered {
            if let Some(chunk) = self.translate_field(pos, &dropped, translations, time_format_24h)?
                && !is_php_empty(&chunk)
            {
                parts.push(chunk);
            }
        }

        Ok(mb_ucfirst(&parts.join(" ")))
    }

    fn translate_field(
        &self,
        position: FieldPosition,
        dropped: &[bool; 5],
        translations: &Translations,
        time_format_24h: bool,
    ) -> Result<Option<String>, CronTranslatorError> {
        match position {
            FieldPosition::Minute => self.translate_minute(translations),
            FieldPosition::Hour => self.translate_hour(translations, time_format_24h),
            FieldPosition::DayOfMonth => self.translate_day(dropped, translations),
            FieldPosition::Month => self.translate_month(translations),
            FieldPosition::DayOfWeek => self.translate_weekday(dropped, translations),
        }
    }

    fn translate_minute(&self, translations: &Translations) -> Result<Option<String>, CronTranslatorError> {
        let f = translations.fields();
        Ok(match self.minute.cron_type {
            CronType::Every => Some(translations.render_template(&f.minutes_every, &[])?),
            CronType::Increment { increment, count } => {
                let inc_s = increment.to_string();
                if count > 1 {
                    let times = translations.times().format(count, GrammaticalCase::Nominative);
                    Some(translations.render_template(
                        &f.minutes_times_per_increment,
                        &[("times", &times), ("increment", &inc_s)],
                    )?)
                } else {
                    Some(translations.render_template(&f.minutes_increment, &[("increment", &inc_s)])?)
                }
            }
            CronType::Multiple { count } => {
                let times = translations.times().format(count, GrammaticalCase::Nominative);
                Some(translations.render_template(&f.minutes_multiple, &[("times", &times)])?)
            }
            CronType::Once { .. } => None,
        })
    }

    fn translate_hour(
        &self,
        translations: &Translations,
        time_format_24h: bool,
    ) -> Result<Option<String>, CronTranslatorError> {
        let f = translations.fields();
        Ok(match self.hour.cron_type {
            CronType::Every => {
                if self.minute.cron_type.is_once() {
                    Some(translations.render_template(&f.hours_once_an_hour, &[])?)
                } else {
                    Some(translations.render_template(&f.hours_every, &[])?)
                }
            }
            CronType::Increment { increment, count } => {
                let inc_s = increment.to_string();
                if self.minute.cron_type.is_once() {
                    let times = translations.times().format(count, GrammaticalCase::Nominative);
                    Some(translations.render_template(
                        &f.hours_times_per_increment,
                        &[("times", &times), ("increment", &inc_s)],
                    )?)
                } else if count > 1 {
                    let count_s = count.to_string();
                    Some(translations.render_template(
                        &f.hours_multiple_per_increment,
                        &[("count", &count_s), ("increment", &inc_s)],
                    )?)
                } else if self.minute.cron_type.is_every() {
                    Some(translations.render_template(&f.hours_increment_chained, &[("increment", &inc_s)])?)
                } else {
                    Some(translations.render_template(&f.hours_increment, &[("increment", &inc_s)])?)
                }
            }
            CronType::Multiple { count } => {
                if self.minute.cron_type.is_once() {
                    let times = translations.times().format(count, GrammaticalCase::Nominative);
                    Some(translations.render_template(&f.hours_times_per_day, &[("times", &times)])?)
                } else {
                    let count_s = count.to_string();
                    Some(translations.render_template(&f.hours_multiple_per_day, &[("count", &count_s)])?)
                }
            }
            CronType::Once { value } => {
                let minute_val = self.minute.cron_type.value();
                let time = format_hour(value, minute_val, translations, time_format_24h)?;
                Some(translations.render_template(&f.hours_once_at_time, &[("time", &time)])?)
            }
        })
    }

    fn translate_day(
        &self,
        dropped: &[bool; 5],
        translations: &Translations,
    ) -> Result<Option<String>, CronTranslatorError> {
        let f = translations.fields();
        match self.day.cron_type {
            CronType::Every => {
                if self.weekday.cron_type.is_once() {
                    let weekday = self.format_weekday(GrammaticalCase::Nominative, translations)?;
                    Ok(Some(translations.render_template(
                        &f.days_of_week_every,
                        &[("weekday", &weekday)],
                    )?))
                } else if self.weekday.is_discrete_list() {
                    let weekday = self.format_weekday_discrete_list(translations)?;
                    Ok(Some(translations.render_template(
                        &f.days_of_week_every,
                        &[("weekday", &weekday)],
                    )?))
                } else {
                    Ok(Some(translations.render_template(&f.days_of_month_every, &[])?))
                }
            }
            CronType::Increment { increment, count } => {
                let inc_s = increment.to_string();
                if count > 1 {
                    let count_s = count.to_string();
                    Ok(Some(translations.render_template(
                        &f.days_of_month_multiple_per_increment,
                        &[("count", &count_s), ("increment", &inc_s)],
                    )?))
                } else {
                    Ok(Some(translations.render_template(
                        &f.days_of_month_increment,
                        &[("increment", &inc_s)],
                    )?))
                }
            }
            CronType::Multiple { count } => {
                let count_s = count.to_string();
                Ok(Some(translations.render_template(
                    &f.days_of_month_multiple_per_month,
                    &[("count", &count_s)],
                )?))
            }
            CronType::Once { .. } => {
                let month_dropped = dropped[FieldPosition::Month as usize];
                if self.month.cron_type.is_once() {
                    return Ok(None);
                }
                if self.month.cron_type.is_every() && !month_dropped {
                    return Ok(None);
                }
                if self.month.cron_type.is_every() && month_dropped {
                    let day = self.format_day(GrammaticalCase::Dative, translations);
                    return Ok(Some(
                        translations.render_template(&f.days_of_month_every_on_day, &[("day", &day)])?,
                    ));
                }
                let day = self.format_day(GrammaticalCase::Nominative, translations);
                Ok(Some(translations.render_template(
                    &f.days_of_month_once_on_day,
                    &[("day", &day)],
                )?))
            }
        }
    }

    fn translate_month(&self, translations: &Translations) -> Result<Option<String>, CronTranslatorError> {
        let f = translations.fields();
        match self.month.cron_type {
            CronType::Every => {
                if self.day.cron_type.is_once() {
                    let day = self.format_day(GrammaticalCase::Nominative, translations);
                    Ok(Some(
                        translations.render_template(&f.months_every_on_day, &[("day", &day)])?,
                    ))
                } else {
                    Ok(Some(translations.render_template(&f.months_every, &[])?))
                }
            }
            CronType::Increment { increment, count } => {
                if count > 1 {
                    // Matches upstream MonthsField::translateIncrement() v0.5.2, which passes
                    // $this->getCount() for both :count and :increment.
                    let count_s = count.to_string();
                    Ok(Some(translations.render_template(
                        &f.months_multiple_per_increment,
                        &[("count", &count_s), ("increment", &count_s)],
                    )?))
                } else {
                    let inc_s = increment.to_string();
                    Ok(Some(translations.render_template(
                        &f.months_increment,
                        &[("increment", &inc_s)],
                    )?))
                }
            }
            CronType::Multiple { count } => {
                let count_s = count.to_string();
                Ok(Some(translations.render_template(
                    &f.months_multiple_per_year,
                    &[("count", &count_s)],
                )?))
            }
            CronType::Once { .. } => {
                let month = self.format_month(GrammaticalCase::Nominative, translations)?;
                if self.day.cron_type.is_once() {
                    let day = self.format_day(GrammaticalCase::Dative, translations);
                    Ok(Some(translations.render_template(
                        &f.months_once_on_day,
                        &[("month", &month), ("day", &day)],
                    )?))
                } else {
                    Ok(Some(translations.render_template(
                        &f.months_once_on_month,
                        &[("month", &month)],
                    )?))
                }
            }
        }
    }

    fn translate_weekday(
        &self,
        dropped: &[bool; 5],
        translations: &Translations,
    ) -> Result<Option<String>, CronTranslatorError> {
        let f = translations.fields();
        match self.weekday.cron_type {
            CronType::Every => Ok(Some(translations.render_template(&f.years_every, &[])?)),
            CronType::Increment { increment, count } => {
                let inc_s = increment.to_string();
                if count > 1 {
                    let count_s = count.to_string();
                    Ok(Some(translations.render_template(
                        &f.days_of_week_multiple_per_increment,
                        &[("count", &count_s), ("increment", &inc_s)],
                    )?))
                } else {
                    Ok(Some(translations.render_template(
                        &f.days_of_week_increment,
                        &[("increment", &inc_s)],
                    )?))
                }
            }
            CronType::Multiple { count } => {
                let day_dropped = dropped[FieldPosition::DayOfMonth as usize];
                if self.day.cron_type.is_every() && !day_dropped && self.weekday.is_discrete_list() {
                    return Ok(None);
                }
                let count_s = count.to_string();
                Ok(Some(translations.render_template(
                    &f.days_of_week_multiple_days_a_week,
                    &[("count", &count_s)],
                )?))
            }
            CronType::Once { .. } => {
                let day_dropped = dropped[FieldPosition::DayOfMonth as usize];
                if self.day.cron_type.is_every() && !day_dropped {
                    return Ok(None);
                }
                let day = self.format_weekday(GrammaticalCase::Dative, translations)?;
                Ok(Some(translations.render_template(
                    &f.days_of_week_once_on_day,
                    &[("day", &day)],
                )?))
            }
        }
    }

    fn format_day(&self, case: GrammaticalCase, translations: &Translations) -> String {
        let value = self.day.cron_type.value().unwrap_or(0);
        translations.ordinals().format(value, case)
    }

    fn format_month(
        &self,
        case: GrammaticalCase,
        translations: &Translations,
    ) -> Result<String, CronTranslatorError> {
        let value = self.month.cron_type.value().unwrap_or(0);
        if !(1..=12).contains(&value) {
            return Err(CronTranslatorError::ParseError {
                expression: self.raw.clone(),
            });
        }
        Ok(translations.months().format(value, case))
    }

    fn format_weekday(
        &self,
        case: GrammaticalCase,
        translations: &Translations,
    ) -> Result<String, CronTranslatorError> {
        let raw_value = self.weekday.cron_type.value().unwrap_or(0);
        let weekday = if raw_value == 0 { 7 } else { raw_value };
        if !(1..=7).contains(&weekday) {
            return Err(CronTranslatorError::ParseError {
                expression: self.raw.clone(),
            });
        }
        Ok(translations.days().format(weekday, case))
    }

    fn format_weekday_discrete_list(
        &self,
        translations: &Translations,
    ) -> Result<String, CronTranslatorError> {
        let mut day_names = Vec::new();
        for part in php_field(&self.weekday.raw).split(',') {
            // PHP casts each day with `(int)`, so a number wider than 64 bits saturates there and
            // falls outside the week like any other out-of-range day.
            let Some(day_value) = parse_digits(part) else {
                continue;
            };
            let weekday = if day_value == 0 { 7 } else { day_value };
            if (1..=7).contains(&weekday) {
                day_names.push(translations.days().format(weekday, GrammaticalCase::Nominative));
            }
        }

        if day_names.len() > 1 {
            let connector_tpl = translations.connector_and()?;
            let connector = translations.render_template(connector_tpl, &[])?;
            if let Some(last_day) = day_names.pop() {
                return Ok(format!("{} {} {}", day_names.join(", "), connector, last_day));
            }
        }

        Ok(day_names.into_iter().next().unwrap_or_default())
    }
}

fn order_fields(fields: [&CronField; 5]) -> (Vec<FieldPosition>, [bool; 5]) {
    let mut onces = Vec::new();
    let mut everys = Vec::new();
    let mut incs_and_mults = Vec::new();

    for field in fields {
        match field.cron_type {
            CronType::Once { .. } => onces.push(field.position),
            CronType::Every => everys.push(field.position),
            CronType::Increment { .. } | CronType::Multiple { .. } => {
                incs_and_mults.push(field.position);
            }
        }
    }

    let first_every = everys.first().map_or(i32::MIN, |p| *p as i32);
    let first_inc_or_mult = incs_and_mults.first().map_or(i32::MAX, |p| *p as i32);
    let kept_everys = if first_inc_or_mult < first_every {
        0
    } else {
        1.min(everys.len())
    };

    let mut dropped = [false; 5];
    for &pos in &everys[kept_everys..] {
        dropped[pos as usize] = true;
    }

    let mut ordered = Vec::with_capacity(5);
    ordered.extend_from_slice(&everys[..kept_everys]);
    ordered.extend_from_slice(&incs_and_mults);
    ordered.extend(onces.into_iter().rev());

    (ordered, dropped)
}

fn format_minute(value: i64) -> String {
    if value < 10 {
        format!("0{value}")
    } else {
        value.to_string()
    }
}

fn format_hour(
    value: i64,
    minute: Option<i64>,
    translations: &Translations,
    time_format_24h: bool,
) -> Result<String, CronTranslatorError> {
    if time_format_24h {
        return Ok(match minute {
            Some(m) => format!("{value}:{}", format_minute(m)),
            None => format!("{value}:00"),
        });
    }

    let f = translations.fields();
    let am_or_pm_tpl = if value < 12 { &f.times_am } else { &f.times_pm };
    let am_or_pm = translations.render_template(am_or_pm_tpl, &[])?;
    let hour = match value % 12 {
        0 => 12,
        h => h,
    };

    Ok(match minute {
        Some(m) => format!("{hour}:{}{am_or_pm}", format_minute(m)),
        None => format!("{hour}{am_or_pm}"),
    })
}

fn is_php_empty(s: &str) -> bool {
    s.is_empty() || s == "0"
}

pub(crate) fn mb_ucfirst(s: &str) -> String {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::with_capacity(s.len());
    for upper in first.to_uppercase() {
        out.push(upper);
    }
    out.push_str(chars.as_str());
    out
}
