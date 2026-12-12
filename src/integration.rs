//! The consumer integration surface for contacts.
//!
//! A higher-level package stores an opaque [`ContactId`] and implements [`HasContact`] on its own
//! model. The owner never names that package or model.

use laravel::db::schema::Blueprint;

/// The table that stores contacts.
pub const CONTACT_TABLE: &str = "salakbali_contacts";

/// The reference column a consumer adds for a contact.
pub const CONTACT_COLUMN: &str = "contact_id";

/// A typed contact identifier.
///
/// The wrapper keeps a contact ID from being passed where a member, outlet, or order ID belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ContactId(i64);

impl ContactId {
    /// Wraps a stored contact ID.
    pub const fn new(value: i64) -> Self {
        Self(value)
    }

    /// Returns the stored value.
    pub const fn get(self) -> i64 {
        self.0
    }
}

impl From<ContactId> for i64 {
    fn from(id: ContactId) -> Self {
        id.get()
    }
}

impl From<i64> for ContactId {
    fn from(value: i64) -> Self {
        Self::new(value)
    }
}

/// A consumer model that refers to a contact.
///
/// Implement this on the consumer's own model. The contact package calls the method; it never
/// imports the model.
pub trait HasContact {
    /// The contact the model refers to, when one is set.
    fn contact_id(&self) -> Option<ContactId>;
}

/// Adds the indexed nullable contact column to a consumer table.
///
/// Call it inside `Schema::create`, for example `contact_column(table)`. The fragment adds no
/// cross-package foreign key.
pub fn contact_column(table: &mut Blueprint) {
    table.big_integer(CONTACT_COLUMN).nullable();
    table.index([CONTACT_COLUMN]);
}
