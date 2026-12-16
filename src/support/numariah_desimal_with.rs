use crate::error::NumariahError;
use crate::support::locales;
use crate::support::types::NumariahOptions;

use super::{capitalize_first::capitalize_first, spell_decimal::spell_decimal};

/// Spell a finite decimal number as cardinal words with explicit options.
pub fn numariah_desimal_with(value: f64, options: NumariahOptions) -> Result<String, NumariahError> {
    let locale = locales::provider_for(options.locale);
    let words = spell_decimal(value, locale)?;
    Ok(capitalize_first(words, options.capitalize_first))
}
