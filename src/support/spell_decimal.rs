use crate::error::NumariahError;
use crate::support::locales::LocaleWords;

use super::spell_integer::spell_magnitude;

/// Spell a finite decimal value in lowercase words.
///
/// Fractional digits are read one by one from the shortest decimal representation of the
/// value (the `Display` output), so binary floating-point artifacts never leak into words.
pub(crate) fn spell_decimal(value: f64, locale: &dyn LocaleWords) -> Result<String, NumariahError> {
    if !value.is_finite() {
        return Err(NumariahError::NotFinite);
    }
    if value == 0.0 {
        return Ok(locale.zero_word().to_string());
    }
    // 2^63, the first integer that does not fit an `i64`.
    if value.abs() >= 9_223_372_036_854_775_808.0 {
        return Err(NumariahError::OutOfRange);
    }

    let text = value.to_string();
    let (negative, unsigned) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.as_str()),
    };
    let (integer_text, fraction_text) = match unsigned.split_once('.') {
        Some((integer, fraction)) => (integer, Some(fraction)),
        None => (unsigned, None),
    };
    let integer: u64 = integer_text.parse().map_err(|_| NumariahError::OutOfRange)?;
    let integer_words = spell_magnitude(integer, locale);

    let words = match fraction_text {
        None => integer_words,
        Some("") => integer_words,
        Some(fraction) => {
            let fraction_words = fraction
                .chars()
                .filter_map(|c| c.to_digit(10))
                .map(|digit| locale.digit_word(u8::try_from(digit).unwrap_or(0)))
                .collect::<Vec<_>>()
                .join(" ");
            format!("{} {} {}", integer_words, locale.decimal_word(), fraction_words)
        }
    };

    Ok(if negative {
        format!("{} {}", locale.minus_word(), words)
    } else {
        words
    })
}
