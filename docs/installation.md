# Installation

## Requirements

- Rust `1.99` or newer, edition 2024.
- `laravel-rust` `0.3.0` in the application. This package does not select a database driver;
  the application enables its own driver feature.

## In an application

```toml
[dependencies]
sitinumariah-laravel = "0.1"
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
Code that only calls `numariah`, `numariah_with`, `numariah_desimal`, or
`numariah_desimal_with` does not need the provider, because the functions are plain functions
with no container registration.

## From a local checkout

```toml
[dependencies]
sitinumariah-laravel = { path = "../sitinumariah-laravel-rust" }
```

Publishable manifests declare dependencies by crate name and version, never by path. A local
path dependency or a temporary `[patch.crates-io]` block is for development only and is removed
before commit and publish.

## While developing the package

SQLite needs no Docker:

```sh
cargo test -p sitinumariah-laravel --all-targets --features sqlite
just setup
just serve
```

`just setup` prepares the playground application under `playground/`. PostgreSQL and MySQL
suites need the Docker services from `docker-compose.yml`.
