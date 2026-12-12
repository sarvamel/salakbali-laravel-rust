use crate::error::{SalakError, SalakResult};
use crate::events::ContactArchived;
use crate::models::Contact;

use super::Contacts;

impl Contacts {
    /// Marks a contact inactive. Contacts are never deleted.
    pub async fn deactivate(&self, id: i64) -> SalakResult<()> {
        let exists = Contact::query().filter(Contact::id.eq(id)).exists().await?;

        if !exists {
            return Err(SalakError::NotFound(id));
        }

        Contact::query()
            .filter(Contact::id.eq(id))
            .update()
            .active(false)
            .await?;

        ContactArchived { contact_id: id }.dispatch().await?;

        Ok(())
    }
}
