use thiserror::Error;

/// Errors returned when a decimal number cannot be spelled as words.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum NumariahError {
    /// The value was not finite (`NaN` or an infinity).
    #[error("number is not finite")]
    NotFinite,
    /// The integer part of the finite value does not fit the `i64` range.
    #[error("number is out of range")]
    OutOfRange,
}
