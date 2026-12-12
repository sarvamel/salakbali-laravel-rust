//! Contact services.

mod by_kind;
mod create;
mod deactivate;
mod find;
mod integration;
mod update;

/// Creates, reads, updates, and deactivates contacts.
#[derive(Clone, Copy, Debug, Default)]
pub struct Contacts;

impl Contacts {
    /// A contact service with no state.
    pub fn new() -> Self {
        Self
    }
}
