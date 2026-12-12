use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// What a contact is used for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ContactKind {
    /// A customer who buys from the cafe.
    Customer,
    /// A supplier who sells ingredients.
    Supplier,
    /// A staff member.
    Staff,
}

impl ContactKind {
    /// The name stored in the `kind` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Customer => "customer",
            Self::Supplier => "supplier",
            Self::Staff => "staff",
        }
    }
}

/// A customer, supplier, or staff member.
#[model(table = "salakbali_contacts")]
pub struct Contact {
    /// The primary key.
    pub id: i64,
    /// What the contact is used for.
    pub kind: ContactKind,
    /// The name shown in the application.
    pub display_name: String,
    /// The email address, unique within a kind.
    pub email: Option<String>,
    /// The phone number.
    pub phone: Option<String>,
    /// The tax or business registration number.
    pub tax_id: Option<String>,
    /// The postal address.
    pub address: Option<String>,
    /// An identifier from an external system.
    pub external_ref: Option<String>,
    /// Whether the contact can be used in new documents.
    #[default]
    pub active: bool,
    /// When the contact was created.
    pub created_at: Timestamp,
    /// When the contact was last updated.
    pub updated_at: Timestamp,
}
