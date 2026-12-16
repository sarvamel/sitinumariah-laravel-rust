use crate::support::types::NumariahOptions;

use super::numariah_with::numariah_with;

/// Spell an integer as cardinal words with the default options (Indonesian, first letter
/// capitalized): `numariah(100)` is `"Seratus"`.
pub fn numariah(value: i64) -> String {
    numariah_with(value, NumariahOptions::default())
}
