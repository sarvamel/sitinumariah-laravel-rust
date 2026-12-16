//! Indonesian cardinal number spelling (numariah) for
//! [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`SitinumariahServiceProvider`] registers an empty migration set, and the conversion
//! functions stay independent of the framework. Version 1 implements Indonesian only (`100`
//! becomes `Seratus`); the locale option keeps the API ready for more languages.
//!
//! ```no_run
//! use laravel::Application;
//! use sitinumariah_laravel::SitinumariahServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SitinumariahServiceProvider);
//!     })
//!     .create();
//! ```

mod error;
mod provider;
mod support;

pub use error::NumariahError;
pub use provider::SitinumariahServiceProvider;
pub use support::types::{NumariahLocale, NumariahOptions};
pub use support::{numariah, numariah_desimal, numariah_desimal_with, numariah_with};
