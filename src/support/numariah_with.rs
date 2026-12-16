use crate::support::locales;
use crate::support::types::NumariahOptions;

use super::{capitalize_first::capitalize_first, spell_integer::spell_integer};

/// Spell an integer as cardinal words with explicit options.
pub fn numariah_with(value: i64, options: NumariahOptions) -> String {
    let locale = locales::provider_for(options.locale);
    let words = spell_integer(value, locale);
    capitalize_first(words, options.capitalize_first)
}
