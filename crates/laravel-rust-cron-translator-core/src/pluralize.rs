use crate::{CronTranslatorError, MAX_PLURALIZE_LEN};

/// The largest count that declines: PHP casts the count with `(int)`, which saturates, so every
/// wider number declines like `PHP_INT_MAX`.
const PHP_INT_MAX: u64 = i64::MAX as u64;

/// Decline count-annotated placeholders in a translated string.
///
/// Matches `<digits><whitespace>{form1|form2}` and `<digits><whitespace>{form1|form2|form3}`
/// using the Slavic 3-form declension table (with 2-form fallback) from PHP's
/// `CronExpression::pluralize($inputString)`.
///
/// # Errors
///
/// Returns [`CronTranslatorError::InputTooLong`] if `input.len()` exceeds [`MAX_PLURALIZE_LEN`], and
/// [`CronTranslatorError::MissingPluralForm`] when a token has one form and its count needs another.
///
/// ```
/// use laravel_rust_cron_translator_core::{CronTranslatorError, pluralize};
///
/// assert_eq!(
///     pluralize("1 {day|days} 2 {hour|hours} 5 {minute|minutes}").unwrap(),
///     "1 day 2 hours 5 minutes"
/// );
/// assert!(matches!(
///     pluralize("2 {day}"),
///     Err(CronTranslatorError::MissingPluralForm { count: 2, form: 1, .. })
/// ));
/// ```
pub fn pluralize(input: &str) -> Result<String, CronTranslatorError> {
    if input.len() > MAX_PLURALIZE_LEN {
        return Err(CronTranslatorError::InputTooLong {
            len: input.len(),
            max: MAX_PLURALIZE_LEN,
        });
    }

    pluralize_unchecked(input)
}

pub(crate) fn pluralize_unchecked(input: &str) -> Result<String, CronTranslatorError> {
    let bytes = input.as_bytes();
    let len = bytes.len();
    let mut replacements: Vec<(String, String)> = Vec::new();

    let mut i = 0;
    while i < len {
        if !bytes[i].is_ascii_digit() {
            i += 1;
            continue;
        }

        let d_start = i;
        while i < len && bytes[i].is_ascii_digit() {
            i += 1;
        }
        let d_end = i;

        let w_start = i;
        while i < len && is_pcre_whitespace(bytes[i]) {
            i += 1;
        }
        let w_end = i;

        if w_end == w_start || w_end >= len || bytes[w_end] != b'{' {
            continue;
        }

        let form_start = w_end + 1;
        let mut scan = form_start;
        let mut close_idx = None;
        while scan < len && bytes[scan] != b'\n' {
            if bytes[scan] == b'}' && scan > form_start {
                close_idx = Some(scan);
                break;
            }
            scan += 1;
        }

        let Some(end_brace) = close_idx else {
            i = d_end;
            continue;
        };

        let count_str = &input[d_start..d_end];
        let count = count_str
            .parse::<u64>()
            .map_or(PHP_INT_MAX, |count| count.min(PHP_INT_MAX));
        let forms = &input[form_start..end_brace];
        // The last occurrence of a token decides, as in PHP's conversion table.
        let declined =
            decline_count(count, forms).map_err(|form| CronTranslatorError::MissingPluralForm {
                count,
                form,
                token: format!("{{{forms}}}"),
            })?;

        let token = format!("{{{forms}}}");
        if let Some(existing) = replacements.iter_mut().find(|(k, _)| *k == token) {
            existing.1 = declined.to_owned();
        } else {
            replacements.push((token, declined.to_owned()));
        }

        i = end_brace + 1;
    }

    if replacements.is_empty() {
        return Ok(input.to_owned());
    }

    Ok(apply_strtr(input, &replacements))
}

fn is_pcre_whitespace(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

/// The form a count takes: 0, 1 or 2 (PHP's `$cases` table).
fn form_index(count: u64) -> usize {
    let cases: [usize; 6] = [2, 0, 1, 1, 1, 2];
    let mod100 = count % 100;
    if mod100 > 4 && mod100 < 20 {
        2
    } else {
        cases[(count % 10).min(5) as usize]
    }
}

/// Pick the form for `count` from a token's `|`-separated forms. A token with two forms uses its
/// second form for the third as well. With one form, the result is the index of the missing form.
fn decline_count(count: u64, forms: &str) -> Result<&str, usize> {
    let mut parts = forms.split('|');
    let first = parts.next().unwrap_or("");
    let Some(second) = parts.next() else {
        return if form_index(count) == 0 {
            Ok(first)
        } else {
            Err(form_index(count))
        };
    };
    let third = parts.next().unwrap_or(second);

    Ok(match form_index(count) {
        0 => first,
        1 => second,
        _ => third,
    })
}

/// Replace every occurrence of each `{forms}` token with its declined form, longest token first, never
/// rescanning replaced text: PHP's `strtr($input, $replacements)`.
fn apply_strtr(input: &str, replacements: &[(String, String)]) -> String {
    let mut out = String::with_capacity(input.len());
    let mut pos = 0;
    let bytes = input.as_bytes();

    while pos < bytes.len() {
        if bytes[pos] == b'{' {
            let mut best: Option<(&str, &str)> = None;
            let rest = &input[pos..];
            for (key, val) in replacements {
                if !key.is_empty() && rest.starts_with(key.as_str()) {
                    match best {
                        Some((best_key, _)) if best_key.len() >= key.len() => {}
                        _ => best = Some((key.as_str(), val.as_str())),
                    }
                }
            }
            if let Some((key, val)) = best {
                out.push_str(val);
                pos += key.len();
                continue;
            }
        }

        let Some(ch) = input[pos..].chars().next() else {
            break;
        };
        out.push(ch);
        pos += ch.len_utf8();
    }

    out
}
