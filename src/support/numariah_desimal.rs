use crate::error::NumariahError;
use crate::support::types::NumariahOptions;

use super::numariah_desimal_with::numariah_desimal_with;

/// Spell a finite decimal number as cardinal words with the default options (Indonesian,
/// first letter capitalized): `numariah_desimal(1.5)` spells one and a half digit by digit.
pub fn numariah_desimal(value: f64) -> Result<String, NumariahError> {
    numariah_desimal_with(value, NumariahOptions::default())
}
