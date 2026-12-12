use laravel::model::create;

use crate::error::{SalakError, SalakResult};
use crate::events::ContactCreated;
use crate::models::Contact;
use crate::support::{NewContact, normalize_email, normalize_name, normalize_text};

use super::Contacts;

impl Contacts {
    /// Creates a contact.
    ///
    /// The email is lowercased and must be unique within the contact kind.
    pub async fn create(&self, input: NewContact) -> SalakResult<Contact> {
        let display_name = normalize_name(&input.display_name)?;
        let email = normalize_email(input.email.as_deref())?;
        let phone = normalize_text("phone", input.phone.as_deref())?;
        let tax_id = normalize_text("tax_id", input.tax_id.as_deref())?;
        let address = normalize_text("address", input.address.as_deref())?;
        let external_ref = normalize_text("external_ref", input.external_ref.as_deref())?;

        if let Some(email) = &email {
            let exists = Contact::query()
                .filter(Contact::kind.eq(input.kind))
                .filter(Contact::email.eq(email.as_str()))
                .exists()
                .await?;

            if exists {
                return Err(SalakError::DuplicateEmail {
                    kind: SalakError::kind_label(input.kind),
                    email: email.clone(),
                });
            }
        }

        let contact = create!(Contact {
            kind: input.kind,
            display_name,
            email,
            phone,
            tax_id,
            address,
            external_ref,
            active: input.active,
            ..
        })
        .await?;

        ContactCreated { contact_id: contact.id }.dispatch().await?;

        Ok(contact)
    }
}
