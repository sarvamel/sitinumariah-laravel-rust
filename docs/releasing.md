# Releasing

This package takes the published-crate release path. The template-only path (`publish = false`)
is not used, because this package was created bottom-up as a lower package for the ecosystem:
consumers must be able to depend on a published version.

## Before tagging

1. Bump `version` in `Cargo.toml` and add the matching entry to `CHANGELOG.md`.
2. Run the full gate set and keep every result:

   ```sh
   just ci
   just ci-full
   cargo package -p sitinumariah-laravel --features sqlite --list
   ```

   The package list must include `src/`, `database/migrations/`, `docs/`, `README.md`,
   `LICENSE.md`, `CHANGELOG.md`, and `build.rs`, and must exclude `target/`, `.env`,
   `playground/`, and `assets/`.
3. Raise the `laravel-rust` floor only after testing against the new release.
4. Stop and get explicit manual confirmation from the operator for the exact crate and version.
   A passing dry run is a gate, never authorization to publish.

## Tagging and automation

Push a tag whose name is `vX.Y.Z` matching the `Cargo.toml` version. The Release workflow
verifies the tag against `Cargo.toml`, then runs formatting, clippy, tests, and a publish dry
run. The publish job runs only when the repository variable `PUBLISH_CRATE` is `true`, which an
operator sets deliberately for a confirmed release.

A published crates.io version cannot be replaced. A correction is a new version.

## After publishing

1. Verify the exact version resolves from the registry, for example with `cargo add
   sitinumariah-laravel@X.Y.Z` in a scratch project or `cargo search` output.
2. Remove any temporary local patch that pointed at this checkout.
3. Consumers depend on the crate by name and version from that point on.
