use crate::error::SalakResult;
use crate::integration::{ContactId, HasContact};
use crate::models::Contact;

use super::Contacts;

impl Contacts {
    /// Finds a contact by its typed ID.
    pub async fn find_by_id(&self, id: ContactId) -> SalakResult<Option<Contact>> {
        self.find(id.get()).await
    }

    /// Looks up the contact a consumer model refers to.
    pub async fn for_owner(&self, owner: &impl HasContact) -> SalakResult<Option<Contact>> {
        match owner.contact_id() {
            Some(id) => self.find_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Loads several contacts in one query.
    pub async fn by_ids(&self, ids: &[ContactId]) -> SalakResult<Vec<Contact>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Contact::query()
            .filter(Contact::id.is_in(raw))
            .order_by(Contact::display_name)
            .get()
            .await?)
    }
}
