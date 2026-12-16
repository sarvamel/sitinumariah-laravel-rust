# Usage

## Functions

```rust
pub fn numariah(value: i64) -> String;
pub fn numariah_with(value: i64, options: NumariahOptions) -> String;
pub fn numariah_desimal(value: f64) -> Result<String, NumariahError>;
pub fn numariah_desimal_with(value: f64, options: NumariahOptions) -> Result<String, NumariahError>;
```

The convenience functions use `NumariahOptions::default()`: Indonesian output with the first
letter capitalized. The `_with` functions take explicit options. Locale selection is available
only through the `_with` functions.

```rust
use sitinumariah_laravel::{numariah, numariah_desimal};

assert_eq!(numariah(100), "Seratus");
assert_eq!(numariah(115), "Seratus lima belas");
assert_eq!(numariah(1500000), "Satu juta lima ratus ribu");
assert_eq!(numariah_desimal(1.05).unwrap(), "Satu koma nol lima");
```

## Options

| Field | Default | Meaning |
| --- | --- | --- |
| `capitalize_first` | `true` | Uppercase the first letter of the whole output; every other letter stays lowercase |
| `locale` | `NumariahLocale::Indonesian` | Language of the output words |

```rust
use sitinumariah_laravel::{NumariahOptions, numariah_with};

let options = NumariahOptions {
    capitalize_first: false,
    ..NumariahOptions::default()
};

assert_eq!(numariah_with(100, options), "seratus");
assert_eq!(numariah_with(-1000, options), "minus seribu");
```

Version 1 implements `NumariahLocale::Indonesian` only. The grouping core behind the functions
is locale-independent, and each locale supplies its own provider (`src/support/locales/`), so a
later locale adds one enum variant and one provider without changing these signatures.

## Integer rules

- The full `i64` range is covered and the conversion is infallible. `i64::MIN` is spelled
  through its unsigned magnitude.
- Groups of three digits take the scale words `ribu`, `juta`, `miliar`, `triliun`,
  `kuadriliun`, and `kuantiliun`.
- Irregular forms: 11 is `Sebelas`, 100 is `Seratus`, and a lone group of value 1 at the
  thousand scale is `Seribu`. At every other scale, value 1 keeps `Satu` (`Satu juta`, never
  `Sejuta`).
- `0` is `Nol`; negatives take the prefix `Minus`. Words are joined with a single space.

Locked examples with default options include `0` → `Nol`, `999` →
`Sembilan ratus sembilan puluh sembilan`, `1100` → `Seribu seratus`, and `1000000000000000000`
→ `Satu kuantiliun`. The full table, including the `i64::MIN` and `i64::MAX` literals, is in
`tests/numariah.rs` and in `MASTER_BUILD_SPECIFICATION.md`.

## Decimal rules

- Non-finite input (`NaN`, infinities) returns `NumariahError::NotFinite`.
- A finite value whose integer part reaches 2^63 in absolute value returns
  `NumariahError::OutOfRange`.
- Fractional digits are spelled one by one after `koma`, read from the shortest decimal
  representation of the `f64`: `2.675` becomes `Dua koma enam tujuh lima`.
- The sign applies to the whole value: `-0.5` becomes `Minus nol koma lima`. Negative zero
  becomes `Nol`.
- Trailing fractional zeros do not survive an `f64` (`1.50` is `1.5`) and are not preserved.

## Errors

| Variant | When | Caller action |
| --- | --- | --- |
| `NotFinite` | The `f64` is `NaN` or infinite | Reject or replace the input before spelling |
| `OutOfRange` | The integer part reaches 2^63 in absolute value | Spell the integer part with `numariah` and handle the fraction separately, or reject |

## Limits

No currency suffix, no locale other than Indonesian, no ordinal or fraction spelling, no text
parsing, no integers wider than `i64`, and no all-caps mode in version 1. Callers append
currency words and apply their own casing when they need them.

## Testing

Integration tests live in `tests/numariah.rs` (public contract) and `tests/template.rs`
(provider boot). Run them with:

```sh
cargo test -p sitinumariah-laravel --all-targets --features sqlite
```
