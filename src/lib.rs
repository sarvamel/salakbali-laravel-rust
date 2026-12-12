//! Contacts for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! The package stores customers, suppliers, and staff as rows in
//! `salakbali_contacts`. It keeps a Laravel for Rust [`SalakbaliServiceProvider`]
//! and a [`Contacts`] service; it does not know about users, roles, or HTTP.
//!
//! ```no_run
//! use laravel::Application;
//! use salakbali_laravel::SalakbaliServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(SalakbaliServiceProvider);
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
mod events;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use error::{SalakError, SalakResult};
pub use events::{ContactArchived, ContactCreated};
pub use integration::{CONTACT_COLUMN, CONTACT_TABLE, ContactId, HasContact, contact_column};
pub use models::{Contact, ContactKind};
pub use provider::SalakbaliServiceProvider;
pub use services::contacts::Contacts;
pub use support::{ContactQuery, NewContact, UpdateContact};
