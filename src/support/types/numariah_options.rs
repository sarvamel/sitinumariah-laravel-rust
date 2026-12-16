use super::NumariahLocale;

/// Options for one conversion: output capitalization and output language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumariahOptions {
    /// Uppercase the first letter of the whole output. Every other letter stays lowercase.
    pub capitalize_first: bool,
    /// Language of the output words.
    pub locale: NumariahLocale,
}

impl Default for NumariahOptions {
    fn default() -> Self {
        Self {
            capitalize_first: true,
            locale: NumariahLocale::Indonesian,
        }
    }
}
