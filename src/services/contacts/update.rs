use laravel::model::update;

use crate::error::{SalakError, SalakResult};
use crate::models::Contact;
use crate::support::{UpdateContact, normalize_email, normalize_name, normalize_text};

use super::Contacts;

impl Contacts {
    /// Applies a partial update and returns the stored contact.
    pub async fn update(&self, id: i64, input: UpdateContact) -> SalakResult<Contact> {
        let mut contact = Contact::query()
            .filter(Contact::id.eq(id))
            .first()
            .await?
            .ok_or(SalakError::NotFound(id))?;

        if let Some(name) = &input.display_name {
            contact.display_name = normalize_name(name)?;
        }

        if let Some(email) = &input.email {
            contact.email = normalize_email(email.as_deref())?;
        }

        if let Some(phone) = &input.phone {
            contact.phone = normalize_text("phone", phone.as_deref())?;
        }

        if let Some(tax_id) = &input.tax_id {
            contact.tax_id = normalize_text("tax_id", tax_id.as_deref())?;
        }

        if let Some(address) = &input.address {
            contact.address = normalize_text("address", address.as_deref())?;
        }

        if let Some(reference) = &input.external_ref {
            contact.external_ref = normalize_text("external_ref", reference.as_deref())?;
        }

        if let Some(active) = input.active {
            contact.active = active;
        }

        if let Some(email) = &contact.email {
            let duplicate = Contact::query()
                .filter(Contact::kind.eq(contact.kind))
                .filter(Contact::email.eq(email.as_str()))
                .filter(Contact::id.ne(contact.id))
                .exists()
                .await?;

            if duplicate {
                return Err(SalakError::DuplicateEmail {
                    kind: SalakError::kind_label(contact.kind),
                    email: email.clone(),
                });
            }
        }

        let display_name = contact.display_name.clone();
        let email = contact.email.clone();
        let phone = contact.phone.clone();
        let tax_id = contact.tax_id.clone();
        let address = contact.address.clone();
        let external_ref = contact.external_ref.clone();
        let active = contact.active;

        update!(contact {
            display_name: display_name,
            email: email,
            phone: phone,
            tax_id: tax_id,
            address: address,
            external_ref: external_ref,
            active: active,
        })
        .await?;

        Ok(contact)
    }
}
