//! Locale word providers. The grouping core in `support::numariah` is locale-independent;
//! everything language-specific sits behind this private trait.

mod indonesian;

use crate::support::types::NumariahLocale;

/// Words and group spelling rules for one locale. Providers return lowercase words;
/// capitalization is applied once by the caller after composition.
pub trait LocaleWords {
    /// Word for zero.
    fn zero_word(&self) -> &'static str;
    /// Word placed before a negative value.
    fn minus_word(&self) -> &'static str;
    /// Word placed before the fractional digits of a decimal value.
    fn decimal_word(&self) -> &'static str;
    /// Word for one digit, used for spelled-out fractional digits.
    fn digit_word(&self, digit: u8) -> &'static str;
    /// Scale word for a three-digit group index (`0` is the units group).
    fn scale_word(&self, group_index: usize) -> &'static str;
    /// Words for a value from 0 to 999, without any scale word.
    fn below_thousand_word(&self, value: u16) -> String;
    /// Words for one three-digit group including its scale word, when the scale has one.
    fn group_word(&self, value: u16, group_index: usize) -> String;
}

/// Return the shared provider for a locale.
pub fn provider_for(locale: NumariahLocale) -> &'static dyn LocaleWords {
    match locale {
        NumariahLocale::Indonesian => &indonesian::INDONESIAN,
    }
}
