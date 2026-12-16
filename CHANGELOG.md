# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.1 - 2026-12-16

### Changed

- Replace the `numariah` crate keyword with `terbilang` so the crate is easier to find by the
  Indonesian name of the conversion. The public API keeps the `numariah` names.

## 0.1.0 - 2026-12-16

### Added

- Indonesian cardinal number spelling (numariah) for signed `i64` values and finite `f64`
  decimals: `numariah`, `numariah_with`, `numariah_desimal`, and `numariah_desimal_with`.
- `NumariahOptions` with `capitalize_first` and `locale` fields; version 1 implements
  `NumariahLocale::Indonesian` only, with the grouping core kept locale-independent.
- `NumariahError` (`NotFinite`, `OutOfRange`) for decimal inputs that cannot be spelled.
- `SitinumariahServiceProvider` registering an empty migration set, created from the
  `sarvamel/everything-laravel-rust` template and ported to `laravel-rust` 0.3.0.
- Logo asset set in `assets/`, consumer documentation in `docs/`, and a usage skill under
  `.opencode/skills/sitinumariah-laravel/`.

This is the first release of the crate. The version starts at 0.1.0 rather than carrying over
the template version.
