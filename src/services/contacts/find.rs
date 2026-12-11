use crate::error::SalakResult;
use crate::models::Contact;

use super::Contacts;

impl Contacts {
    /// Finds a contact by ID.
    pub async fn find(&self, id: i64) -> SalakResult<Option<Contact>> {
        Ok(Contact::query().filter(Contact::id.eq(id)).first().await?)
    }
}
