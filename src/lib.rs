//! Contacts and contact kinds for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`SalakBaliServiceProvider`] registers the package's migrations. Register it in
//! your application:
//!
//! ```no_run
//! use laravel::Application;
//! use salakbali_laravel::SalakBaliServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SalakBaliServiceProvider);
//!     })
//!     .create();
//! ```

mod provider;

pub use provider::SalakBaliServiceProvider;
