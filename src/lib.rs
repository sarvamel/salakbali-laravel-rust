//! Contacts for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package stores customers, suppliers, and staff as rows in
//! `salakbali_contacts`. It keeps a Laravel for Rust [`SalakBaliServiceProvider`]
//! and a [`Contacts`] service; it does not know about users, roles, or HTTP.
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
//!
//! ```no_run
//! use salakbali_laravel::{ContactKind, Contacts, NewContact};
//!
//! async fn add_customer(contacts: Contacts) -> Result<(), salakbali_laravel::SalakError> {
//!     let contact = contacts
//!         .create(NewContact::new(ContactKind::Customer, "Ayu").email("ayu@example.com"))
//!         .await?;
//!
//!     assert_eq!(contact.display_name, "Ayu");
//!     Ok(())
//! }
//! ```

mod error;
mod models;
mod provider;
mod services;
mod support;

pub use error::{SalakError, SalakResult};
pub use models::{Contact, ContactKind};
pub use provider::SalakBaliServiceProvider;
pub use services::contacts::Contacts;
pub use support::{ContactQuery, NewContact, UpdateContact};
