# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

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

This first implementation is not published yet. Publishing requires explicit operator
confirmation of the exact crate and version (see `docs/releasing.md`).
