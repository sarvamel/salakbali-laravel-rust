//! Integration tests for contacts and their migrations.

mod common;

use laravel::Application;

use salakbali_laravel::{ContactKind, ContactQuery, Contacts, NewContact, SalakError, UpdateContact};

fn contacts() -> Contacts {
    Contacts::new()
}

#[laravel::test(app = common::create)]
async fn creates_and_finds_a_contact(_app: Application) -> laravel::Result<()> {
    let created = contacts()
        .create(NewContact::new(ContactKind::Customer, "  Ayu  ").email("  AYU@Example.COM "))
        .await?;

    assert_eq!(created.display_name, "Ayu");
    assert_eq!(created.email.as_deref(), Some("ayu@example.com"));
    assert!(created.active);

    let stored = contacts().find(created.id).await?.expect("contact");

    assert_eq!(stored.id, created.id);
    assert_eq!(stored.display_name, "Ayu");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_duplicate_email_within_a_kind(_app: Application) -> laravel::Result<()> {
    contacts()
        .create(NewContact::new(ContactKind::Supplier, "Roaster").email("order@example.com"))
        .await?;

    let error = contacts()
        .create(NewContact::new(ContactKind::Supplier, "Other").email("ORDER@example.com"))
        .await
        .unwrap_err();

    assert!(matches!(error, SalakError::DuplicateEmail { .. }));

    contacts()
        .create(NewContact::new(ContactKind::Customer, "Buyer").email("order@example.com"))
        .await?;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_malformed_email(_app: Application) -> laravel::Result<()> {
    let error = contacts()
        .create(NewContact::new(ContactKind::Customer, "Ayu").email("not-an-email"))
        .await
        .unwrap_err();

    assert!(matches!(error, SalakError::InvalidEmail { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn updates_and_clears_optional_fields(_app: Application) -> laravel::Result<()> {
    let created = contacts()
        .create(
            NewContact::new(ContactKind::Staff, "Budi")
                .email("budi@example.com")
                .phone("0812"),
        )
        .await?;

    let updated = contacts()
        .update(
            created.id,
            UpdateContact::new()
                .display_name("Budi Santoso")
                .clear_phone()
                .active(false),
        )
        .await?;

    assert_eq!(updated.display_name, "Budi Santoso");
    assert_eq!(updated.email.as_deref(), Some("budi@example.com"));
    assert!(updated.phone.is_none());
    assert!(!updated.active);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn lists_by_kind_ordered_and_filtered(_app: Application) -> laravel::Result<()> {
    contacts()
        .create(NewContact::new(ContactKind::Customer, "Zaki"))
        .await?;
    contacts().create(NewContact::new(ContactKind::Customer, "Ayu")).await?;
    contacts()
        .create(NewContact::new(ContactKind::Customer, "Old").active(false))
        .await?;
    contacts()
        .create(NewContact::new(ContactKind::Supplier, "Supplier"))
        .await?;

    let customers = contacts()
        .by_kind(ContactKind::Customer, ContactQuery::new().active(true))
        .await?;

    assert_eq!(customers.len(), 2);
    assert_eq!(customers[0].display_name, "Ayu");
    assert_eq!(customers[1].display_name, "Zaki");

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivating_keeps_the_row(_app: Application) -> laravel::Result<()> {
    let created = contacts()
        .create(NewContact::new(ContactKind::Supplier, "Roaster"))
        .await?;

    contacts().deactivate(created.id).await?;

    let stored = contacts().find(created.id).await?.expect("contact");

    assert!(!stored.active);

    Ok(())
}
