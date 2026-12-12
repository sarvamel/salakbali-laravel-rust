//! Contact events dispatched after the write commits.

use laravel::event::Event;

/// A contact was created.
#[derive(Clone, Debug, Event)]
pub struct ContactCreated {
    /// The new contact.
    pub contact_id: i64,
}

/// A contact was marked inactive.
#[derive(Clone, Debug, Event)]
pub struct ContactArchived {
    /// The archived contact.
    pub contact_id: i64,
}
