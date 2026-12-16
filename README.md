# sitinumariah-laravel

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/logo-lockup-dark.svg">
    <img src="assets/logo-lockup.svg" alt="sitinumariah" width="420">
  </picture>
</p>

Indonesian cardinal number spelling (numariah) for [Laravel for Rust](https://crates.io/crates/laravel-rust):
signed integers and finite decimals as words. `numariah(100)` returns `Seratus`.

## Status

| Field | Value |
| --- | --- |
| Version | `0.1.8` |
| Runtime | Rust `1.99`, edition 2024 |
| Framework | `laravel-rust` `0.3.0` with the `database` feature |
| Database | None; the provider registers an empty migration set |
| Maintenance | Experimental; the `0.x` API can change |
| License | MIT |

## What it is

`sitinumariah-laravel` is a Laravel for Rust package whose domain functions are plain Rust
functions with no framework dependency:

- `numariah` and `numariah_with` spell an `i64` as Indonesian cardinal words
  (`src/support/numariah.rs`, `src/support/numariah_with.rs`).
- `numariah_desimal` and `numariah_desimal_with` spell a finite `f64` digit by digit after the
  decimal word (`src/support/numariah_desimal.rs`, `src/support/numariah_desimal_with.rs`).
- `NumariahOptions` carries `capitalize_first` and `locale`; version 1 implements Indonesian
  only and defaults to it (`src/support/types/numariah_options.rs`,
  `src/support/types/numariah_locale.rs`).
- `NumariahError` reports a non-finite or out-of-range decimal input (`src/error.rs`).
- `SitinumariahServiceProvider` registers an empty migration set and calls `discover`
  (`src/provider.rs`). No routes, views, commands, or configuration are registered.

## What it is for

Use the package when an application must print an amount or a measurement in Indonesian words,
for example on a receipt, a letter, or a report: `1500000` becomes `Satu juta lima ratus ribu`,
and `1.5` becomes `Satu koma lima`.

The package does not append currency words, parse formatted text, spell ordinals or fractions,
or implement any locale other than Indonesian in version 1. See [Limits](#limits) and
[`MASTER_BUILD_SPECIFICATION.md`](MASTER_BUILD_SPECIFICATION.md).

## Requirements

- Rust `1.99` or newer, edition 2024 (`Cargo.toml`).
- `laravel-rust` `0.3.0` as a dependency (`Cargo.toml`).
- No external service, no network call, and no package-owned table.
- A database driver only when the application runs migrations; the package does not choose one.

## Install

```toml
[dependencies]
sitinumariah-laravel = "0.1"
```

From a local checkout:

```toml
[dependencies]
sitinumariah-laravel = { path = "../sitinumariah-laravel-rust" }
```

Register the provider when the application runs package migrations:

```rust
use laravel::Application;
use sitinumariah_laravel::SitinumariahServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SitinumariahServiceProvider);
    })
    .create();
```

The provider registers `database/migrations`, which contains no migration at this version.
Registering it is optional for code that only calls the conversion functions, because the
functions need no container registration.

## Quick start

```rust
use sitinumariah_laravel::{numariah, numariah_desimal};

fn main() {
    assert_eq!(numariah(100), "Seratus");
    assert_eq!(numariah(1500000), "Satu juta lima ratus ribu");
    assert_eq!(numariah_desimal(1.5).unwrap(), "Satu koma lima");
    println!("{}", numariah(-1000));
}
```

Expected output:

```text
Minus seribu
```

## Core concepts

### Integers and scales

`numariah` covers the full `i64` range. The absolute value is split into groups of three
digits with the scale words `ribu`, `juta`, `miliar`, `triliun`, `kuadriliun`, and
`kuantiliun`. The irregular forms are `Sebelas` for 11, `Seratus` for 100, and `Seribu` for
1000; every other group of value 1 keeps `Satu`, so 1000000 is `Satu juta`. `i64::MIN` is
spelled through its unsigned magnitude, never by negation.

### Options and locale

`NumariahOptions::default()` capitalizes the first letter and selects Indonesian.
`capitalize_first = false` returns the whole output in lowercase. `locale` exists from version
1 so later locales can be added without changing signatures; only
`NumariahLocale::Indonesian` is implemented in version 1.

### Decimals

`numariah_desimal` spells the fractional digits one by one after `koma`, reading them from the
shortest decimal representation of the `f64`: `1.05` becomes `Satu koma nol lima`. Non-finite
input returns `NumariahError::NotFinite`; a finite value whose integer part reaches 2^63
returns `NumariahError::OutOfRange`. Trailing fractional zeros cannot survive an `f64` and are
not preserved.

## Invariants

- Integer conversion is infallible over the full `i64` range.
- Words are joined with a single space; there is no punctuation and no currency word.
- The sign of a decimal applies to the whole value: `-0.5` becomes `Minus nol koma lima`, and
  `-0.0` becomes `Nol`.
- The package never panics on user-supplied numbers and never substitutes a fallback spelling.
- This package names no consumer. Only a consumer may name this package as a dependency.

## Limits

- No currency suffix (`Rupiah`, `Sen`): callers append their own currency word.
- No locale other than Indonesian in version 1.
- No ordinal spelling, fractions, percent, or Roman numerals.
- No parsing of strings or formatted numbers, and no integers wider than `i64`.
- No all-caps mode: callers apply their own casing when they need it.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --features sqlite
just test
just test-playground
just lint
just docs
just publish-dry-run
```

`just ci` runs lint, tests, the playground smoke test, docs, and the publish dry run.
PostgreSQL and MySQL suites (`just test-pg`, `just test-mysql`) run when Docker services are
available; they exercise the template harness, since this package owns no schema.

## Documentation

- [Introduction](docs/introduction.md)
- [Installation](docs/installation.md)
- [Usage](docs/usage.md)
- [Releasing](docs/releasing.md)
- [Brand assets](docs/brand/sitinumariah.md)
