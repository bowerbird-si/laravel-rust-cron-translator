use crate::{CronTranslatorError, MAX_PLURALIZE_LEN};

/// Decline count-annotated placeholders in a translated string.
///
/// Matches `<digits><whitespace>{form1|form2}` and `<digits><whitespace>{form1|form2|form3}`
/// using the Slavic 3-form declension table (with 2-form fallback) from PHP's
/// `CronExpression::pluralize($inputString)`.
///
/// # Errors
///
/// Returns [`CronTranslatorError::InputTooLong`] if `input.len()` exceeds [`MAX_PLURALIZE_LEN`].
///
/// ```
/// use laravel_rust_cron_translator_core::pluralize;
///
/// assert_eq!(
///     pluralize("1 {day|days} 2 {hour|hours} 5 {minute|minutes}").unwrap(),
///     "1 day 2 hours 5 minutes"
/// );
/// ```
pub fn pluralize(input: &str) -> Result<String, CronTranslatorError> {
    if input.len() > MAX_PLURALIZE_LEN {
        return Err(CronTranslatorError::InputTooLong {
            len: input.len(),
            max: MAX_PLURALIZE_LEN,
        });
    }

    Ok(pluralize_unchecked(input))
}

pub(crate) fn pluralize_unchecked(input: &str) -> String {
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
        let count = count_str.parse::<u64>().unwrap_or(u64::MAX);
        let forms = &input[form_start..end_brace];
        let declined = decline_count(count, forms);

        let token = format!("{{{forms}}}");
        if let Some(existing) = replacements.iter_mut().find(|(k, _)| *k == token) {
            existing.1 = declined;
        } else {
            replacements.push((token, declined));
        }

        i = end_brace + 1;
    }

    if replacements.is_empty() {
        return input.to_owned();
    }

    apply_strtr(input, &replacements)
}

fn is_pcre_whitespace(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c)
}

fn decline_count(count: u64, forms: &str) -> String {
    let parts: Vec<&str> = forms.split('|').collect();
    let f0 = parts.first().copied().unwrap_or("");
    let f1 = parts.get(1).copied().unwrap_or("");
    let f2 = parts.get(2).copied().unwrap_or(f1);

    let cases: [usize; 6] = [2, 0, 1, 1, 1, 2];
    let mod100 = count % 100;
    let form_index = if mod100 > 4 && mod100 < 20 {
        2
    } else {
        let mod10 = (count % 10).min(5) as usize;
        cases[mod10]
    };

    match form_index {
        0 => f0.to_owned(),
        1 => f1.to_owned(),
        _ => f2.to_owned(),
    }
}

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
