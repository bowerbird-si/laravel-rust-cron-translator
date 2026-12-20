use crate::CronTranslatorError;

/// Parsed schedule shape of a single five-field cron slot.
///
/// PHP equivalent: `Lorisleiva\CronTranslator\CronType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum CronType {
    /// Wildcard (`*`). PHP: `CronType::every()`.
    Every,
    /// Stepped field (`*/2`, `1/2`, `1,3/4`, `1-3/5`). PHP: `CronType::increment($increment, $count)`.
    Increment {
        /// The step interval after `/`.
        increment: i64,
        /// Number of items before `/` (`1` for `*` or single value, list/range length otherwise).
        count: i64,
    },
    /// Comma list (`1,2,5`) or range (`1-5`) with more than one value. PHP: `CronType::multiple($count)`.
    Multiple {
        /// Number of discrete items or inclusive range length.
        count: i64,
    },
    /// Single fixed integer value (`0`, `15`, or a collapsed range like `8-8`). PHP: `CronType::once($value)`.
    Once {
        /// The fixed numeric value.
        value: i64,
    },
}

impl CronType {
    /// Construct an [`CronType::Every`] value. PHP: `CronType::every()`.
    #[must_use]
    pub const fn every() -> Self {
        Self::Every
    }

    /// Construct a [`CronType::Increment`] value. PHP: `CronType::increment($increment, $count)`.
    #[must_use]
    pub const fn increment(increment: i64, count: i64) -> Self {
        Self::Increment { increment, count }
    }

    /// Construct a [`CronType::Multiple`] value. PHP: `CronType::multiple($count)`.
    #[must_use]
    pub const fn multiple(count: i64) -> Self {
        Self::Multiple { count }
    }

    /// Construct a [`CronType::Once`] value. PHP: `CronType::once($value)`.
    #[must_use]
    pub const fn once(value: i64) -> Self {
        Self::Once { value }
    }

    /// Parse a single cron field token into its [`CronType`].
    ///
    /// PHP equivalent: `CronType::parse($expression)`. One final newline is ignored, because PHP's
    /// patterns end in `$`: `"5\n"` parses like `"5"`, while `"*\n"` and `"5\n\n"` are rejected.
    ///
    /// # Errors
    ///
    /// Returns [`CronTranslatorError::ParseError`] when `expression` does not match `*`,
    /// a fixed integer, a comma list of integers, an integer range, or a single-slash step
    /// expression over one of those shapes. A number wider than 64 bits is rejected too; PHP
    /// saturates it to `PHP_INT_MAX` instead (the README's "Differences from PHP").
    pub fn parse(expression: &str) -> Result<Self, CronTranslatorError> {
        let field = php_field(expression);
        let invalid = || CronTranslatorError::ParseError {
            expression: expression.to_owned(),
        };

        // Parse "*": PHP compares the whole field, newline included.
        if expression == "*" {
            return Ok(Self::Every);
        }

        // Parse fixed values like "1".
        if is_ascii_digits(field) {
            return Ok(Self::Once {
                value: parse_digits(field).ok_or_else(invalid)?,
            });
        }

        // Parse multiple values like "1,2,5".
        if is_discrete_number_list(field) {
            return Ok(Self::Multiple {
                count: i64::try_from(field.split(',').count()).map_err(|_| invalid())?,
            });
        }

        // Parse ranges like "1-5".
        if let Some((start_str, end_str)) = field.split_once('-')
            && is_ascii_digits(start_str)
            && is_ascii_digits(end_str)
        {
            let (Some(start), Some(end)) = (parse_digits(start_str), parse_digits(end_str)) else {
                return Err(invalid());
            };
            // A range whose length overflows `i64` has no count to translate.
            let Some(count) = end.checked_sub(start).and_then(|diff| diff.checked_add(1)) else {
                return Err(invalid());
            };
            return Ok(if count > 1 {
                Self::Multiple { count }
            } else {
                Self::Once { value: start }
            });
        }

        // Parse increments like "*/2", "1/2", "1,3/4", "1-4/10". PHP's `.+` before the slash
        // matches anything but a newline.
        if let Some((base, step_str)) = field.rsplit_once('/')
            && !base.is_empty()
            && !base.contains('\n')
            && is_ascii_digits(step_str)
        {
            let Some(step) = parse_digits(step_str) else {
                return Err(invalid());
            };
            return match Self::parse(base).map_err(|_| invalid())? {
                Self::Every | Self::Once { .. } => Ok(Self::Increment {
                    increment: step,
                    count: 1,
                }),
                Self::Multiple { count } => Ok(Self::Increment {
                    increment: step,
                    count,
                }),
                Self::Increment { .. } => Err(invalid()),
            };
        }

        Err(invalid())
    }

    /// Return `true` when this field is [`CronType::Every`].
    #[must_use]
    pub const fn is_every(self) -> bool {
        matches!(self, Self::Every)
    }

    /// Return `true` when this field is [`CronType::Increment`].
    #[must_use]
    pub const fn is_increment(self) -> bool {
        matches!(self, Self::Increment { .. })
    }

    /// Return `true` when this field is [`CronType::Multiple`].
    #[must_use]
    pub const fn is_multiple(self) -> bool {
        matches!(self, Self::Multiple { .. })
    }

    /// Return `true` when this field is [`CronType::Once`].
    #[must_use]
    pub const fn is_once(self) -> bool {
        matches!(self, Self::Once { .. })
    }

    /// Return the fixed value when this field is [`CronType::Once`]. PHP: `Field::getValue()`.
    #[must_use]
    pub const fn value(self) -> Option<i64> {
        match self {
            Self::Once { value } => Some(value),
            _ => None,
        }
    }

    /// Return the count when this field is [`CronType::Multiple`] or [`CronType::Increment`].
    /// PHP: `Field::getCount()`.
    #[must_use]
    pub const fn count(self) -> Option<i64> {
        match self {
            Self::Increment { count, .. } | Self::Multiple { count } => Some(count),
            _ => None,
        }
    }

    /// Return the step increment when this field is [`CronType::Increment`].
    /// PHP: `Field::getIncrement()`.
    #[must_use]
    pub const fn increment_value(self) -> Option<i64> {
        match self {
            Self::Increment { increment, .. } => Some(increment),
            _ => None,
        }
    }

    /// Return the PHP type name (`"Every"`, `"Increment"`, `"Multiple"`, or `"Once"`).
    #[must_use]
    pub const fn type_name(self) -> &'static str {
        match self {
            Self::Every => "Every",
            Self::Increment { .. } => "Increment",
            Self::Multiple { .. } => "Multiple",
            Self::Once { .. } => "Once",
        }
    }
}

/// A field as PHP's patterns see it. They end in `$`, which also matches right before one final
/// newline: `5\n` parses like `5`. `"*"` is compared with `===` and keeps its newline.
pub(crate) fn php_field(raw: &str) -> &str {
    raw.strip_suffix('\n').unwrap_or(raw)
}

pub(crate) fn is_ascii_digits(input: &str) -> bool {
    !input.is_empty() && input.bytes().all(|b| b.is_ascii_digit())
}

pub(crate) fn is_discrete_number_list(input: &str) -> bool {
    let mut count = 0usize;
    for part in input.split(',') {
        if !is_ascii_digits(part) {
            return false;
        }
        count += 1;
    }
    count >= 2
}

/// Parse an ASCII digit string; `None` when it is wider than 64 bits.
pub(crate) fn parse_digits(digits: &str) -> Option<i64> {
    digits.parse::<i64>().ok()
}
