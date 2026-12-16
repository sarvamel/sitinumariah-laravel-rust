# Introduction

`sitinumariah-laravel` spells numbers as Indonesian cardinal words (numariah):
`numariah(100)` returns `Seratus`, `numariah(1500000)` returns
`Satu juta lima ratus ribu`, and `numariah_desimal(1.5)` returns `Satu koma lima`.

## Status

| Field | Value |
| --- | --- |
| Crate | `sitinumariah-laravel` |
| Repository | `sitinumariah-laravel-rust` |
| Self-reference | `sitinumariah` |
| Version | `0.1.1` |
| Runtime | Rust `1.99`, edition 2024 |
| Framework | `laravel-rust` `0.3.0` with the `database` feature |
| Database | None; the provider registers an empty migration set |
| License | MIT |

## Scope

The package owns the Indonesian spelling rules for cardinal numbers, the shared three-digit
grouping core, the decimal digit spelling, and the capitalization and locale options.

The package does not own currency words, other locales (version 1 implements Indonesian
only), ordinals, fractions, text parsing, or any persistence. The full contract, including the
search that produced this package shape, is in
[`MASTER_BUILD_SPECIFICATION.md`](../MASTER_BUILD_SPECIFICATION.md).

## Reading order

1. [Installation](installation.md) puts the crate in an application.
2. [Usage](usage.md) documents the four functions, the options, and the errors.
3. [Releasing](releasing.md) describes the published-crate release path.
4. [Brand assets](brand/sitinumariah.md) record the logo construction.
