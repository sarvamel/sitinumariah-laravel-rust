use crate::support::locales::LocaleWords;

/// Spell a non-negative magnitude in lowercase words, highest group first.
pub(crate) fn spell_magnitude(magnitude: u64, locale: &dyn LocaleWords) -> String {
    if magnitude == 0 {
        return locale.zero_word().to_string();
    }

    let mut remaining = magnitude;
    let mut groups: Vec<String> = Vec::new();
    let mut group_index = 0_usize;
    while remaining > 0 {
        let group = u16::try_from(remaining % 1000).unwrap_or(0);
        if group > 0 {
            groups.push(locale.group_word(group, group_index));
        }
        remaining /= 1000;
        group_index += 1;
    }

    groups.reverse();
    groups.join(" ")
}

/// Spell a signed integer in lowercase words.
pub(crate) fn spell_integer(value: i64, locale: &dyn LocaleWords) -> String {
    let words = spell_magnitude(value.unsigned_abs(), locale);
    if value < 0 {
        format!("{} {}", locale.minus_word(), words)
    } else {
        words
    }
}
