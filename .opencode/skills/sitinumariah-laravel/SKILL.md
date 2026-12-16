---
name: sitinumariah-laravel
description: Use when a Laravel for Rust application needs Indonesian cardinal number words (numariah) from integers or finite decimals with sitinumariah-laravel 0.1.8: spell an i64 amount, spell a decimal digit by digit after koma, or pass capitalization and locale options.
---

# sitinumariah-laravel usage

Package `sitinumariah-laravel` `0.1.8`, Rust `1.99`, edition 2024, `laravel-rust` `0.3.0`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application must print an integer or a finite
decimal measurement as Indonesian words. The package supplies `numariah`, `numariah_with`,
`numariah_desimal`, `numariah_desimal_with`, `NumariahOptions`, `NumariahLocale`, and
`NumariahError` (`src/lib.rs`).

Do not use it for currency suffixes, locales other than Indonesian (version 1 implements
Indonesian only), ordinal numbers, fractions, parsing formatted text, or integers wider than
`i64`. Those are outside the package (see `MASTER_BUILD_SPECIFICATION.md`).

## 2. Fast path

1. Install `sitinumariah-laravel = "0.1"` and keep `laravel-rust = "0.3.0"` in the application.
2. Call the plain functions; no container registration is needed for them. Register
   `SitinumariahServiceProvider` only when the application runs package migrations; the
   migration set is empty (`src/provider.rs`).
3. Use `numariah(value)` for an `i64` and `numariah_desimal(value)` for a finite `f64`.
4. Pass `NumariahOptions` only through the `_with` functions when lowercase output is required.
5. Verify with `cargo test -p sitinumariah-laravel --all-targets --features sqlite`.

```rust
use sitinumariah_laravel::{numariah, numariah_desimal};

assert_eq!(numariah(100), "Seratus");
assert_eq!(numariah(1500000), "Satu juta lima ratus ribu");
assert_eq!(numariah_desimal(1.5).unwrap(), "Satu koma lima");
```

## 3. Non-negotiable rules

- Default options are Indonesian with the first letter capitalized
  (`src/support/types/numariah_options.rs`). `capitalize_first = false` lowercases everything.
- Irregular forms stay irregular: 11 is `Sebelas`, 100 is `Seratus`, 1000 is `Seribu`, and
  1000000 is `Satu juta`, never `Sejuta` (`src/support/locales/indonesian.rs`).
- Scales stop at `kuantiliun` because the integer core is `i64`
  (`src/support/locales/indonesian.rs`).
- Decimal digits are spelled one by one after `koma` from the shortest `f64` representation
  (`src/support/spell_decimal.rs`). Trailing fractional zeros are not preserved.
- The sign applies to the whole decimal: `-0.5` becomes `Minus nol koma lima`; `-0.0` becomes
  `Nol`.
- Never catch the decimal errors by substituting a fallback spelling. Handle
  `NumariahError::NotFinite` and `NumariahError::OutOfRange` explicitly (`src/error.rs`).
- Pass locale selection only through `NumariahOptions.locale`; in version 1 the only value is
  `NumariahLocale::Indonesian`, which is also the default.
- Do not rename the public functions after the stem. The API names are functional domain words
  (`numariah`, `NumariahOptions`); the stem-derived name is only the provider,
  `SitinumariahServiceProvider`.

## 4. Errors

| Variant | Trigger | Handling |
| --- | --- | --- |
| `NumariahError::NotFinite` | `NaN` or an infinity passed to a decimal function | Reject or replace the input before spelling |
| `NumariahError::OutOfRange` | Finite value with integer part at or above 2^63 | Reject, or spell the integer part with `numariah` and handle the fraction separately |

## 5. Verification

```sh
cargo test -p sitinumariah-laravel --all-targets --features sqlite
cargo test -p sitinumariah-laravel --doc --features sqlite
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

The locked example tables live in `tests/numariah.rs`; they are the contract for word forms,
capitalization, locale equivalence, and decimal errors.
