//! Contract test for the consumer integration surface.
//!
//! The test imports only the package's public API. It defines its own model, implements the
//! reference trait, and resolves the owner record through the package service.

mod common;

use laravel::Application;

use salakbali_laravel::{
    CONTACT_COLUMN, CONTACT_TABLE, Contact, ContactId, ContactKind, Contacts, HasContact, NewContact,
};

struct ConsumerOrder {
    contact_id: Option<i64>,
}

impl HasContact for ConsumerOrder {
    fn contact_id(&self) -> Option<ContactId> {
        self.contact_id.map(ContactId::new)
    }
}

#[laravel::test(app = common::create)]
async fn resolves_a_contact_through_the_consumer_trait(_app: Application) -> laravel::Result<()> {
    let contact = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Ayu"))
        .await?;

    let order = ConsumerOrder {
        contact_id: Some(contact.id),
    };

    let stored = Contacts::new().for_owner(&order).await?.expect("contact for owner");

    assert_eq!(stored.id, contact.id);

    let by_id = Contacts::new()
        .find_by_id(ContactId::new(contact.id))
        .await?
        .expect("contact by typed ID");

    assert_eq!(by_id.display_name, "Ayu");
    assert_eq!(CONTACT_TABLE, "salakbali_contacts");
    assert_eq!(CONTACT_COLUMN, "contact_id");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn loads_several_contacts_by_typed_id(_app: Application) -> laravel::Result<()> {
    let first = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Ayu"))
        .await?;
    let second = Contacts::new()
        .create(NewContact::new(ContactKind::Supplier, "Roaster"))
        .await?;

    let contacts = Contacts::new()
        .by_ids(&[ContactId::new(first.id), ContactId::new(second.id)])
        .await?;

    assert_eq!(contacts.len(), 2);

    let empty: Vec<Contact> = Contacts::new().by_ids(&[]).await?;

    assert!(empty.is_empty());

    Ok(())
}
