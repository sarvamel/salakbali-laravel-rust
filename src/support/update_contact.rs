/// A partial update to a contact.
///
/// A `None` field is left unchanged. A nullable field uses `Option<Option<T>>`:
/// `Some(Some(value))` sets it, `Some(None)` clears it, and `None` leaves it.
#[derive(Clone, Debug, Default)]
pub struct UpdateContact {
    /// A new display name.
    pub display_name: Option<String>,
    /// A new email address, or `Some(None)` to clear it.
    pub email: Option<Option<String>>,
    /// A new phone number, or `Some(None)` to clear it.
    pub phone: Option<Option<String>>,
    /// A new tax ID, or `Some(None)` to clear it.
    pub tax_id: Option<Option<String>>,
    /// A new address, or `Some(None)` to clear it.
    pub address: Option<Option<String>>,
    /// A new external reference, or `Some(None)` to clear it.
    pub external_ref: Option<Option<String>>,
    /// A new active flag.
    pub active: Option<bool>,
}

impl UpdateContact {
    /// An update that changes nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the display name.
    pub fn display_name(mut self, name: impl Into<String>) -> Self {
        self.display_name = Some(name.into());
        self
    }

    /// Set the email.
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(Some(email.into()));
        self
    }

    /// Clear the email.
    pub fn clear_email(mut self) -> Self {
        self.email = Some(None);
        self
    }

    /// Set the phone.
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(Some(phone.into()));
        self
    }

    /// Clear the phone.
    pub fn clear_phone(mut self) -> Self {
        self.phone = Some(None);
        self
    }

    /// Set the tax ID.
    pub fn tax_id(mut self, tax_id: impl Into<String>) -> Self {
        self.tax_id = Some(Some(tax_id.into()));
        self
    }

    /// Set the address.
    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = Some(Some(address.into()));
        self
    }

    /// Set the active flag.
    pub fn active(mut self, active: bool) -> Self {
        self.active = Some(active);
        self
    }
}
