# Recipes

Scope: complete tasks with `salakbali-laravel`. Version: `0.1.1` (`8f11d8c`).
Mirrors: `docs/usage.md`.

## Create a customer

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn add_customer() -> SalakResult<()> {
    let contact = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "  Ayu  ").email("  AYU@Example.COM "))
        .await?;

    assert_eq!(contact.display_name, "Ayu");
    assert_eq!(contact.email.as_deref(), Some("ayu@example.com"));
    assert!(contact.active);
    Ok(())
}
```

## Create a supplier with every optional field

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn add_supplier() -> SalakResult<i64> {
    let supplier = Contacts::new()
        .create(
            NewContact::new(ContactKind::Supplier, "Roaster")
                .email("order@example.com")
                .phone("0812")
                .tax_id("01.234.567.8-901.000")
                .address("Jl. Merdeka 1")
                .external_ref("SUP-17"),
        )
        .await?;

    Ok(supplier.id)
}
```

## Create an inactive contact

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn import_old_customer() -> SalakResult<()> {
    Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Old").active(false))
        .await?;

    Ok(())
}
```

`active(false)` makes the row start inactive; `by_kind` can filter it out immediately
(`src/support/new_contact.rs:69-73`).

## List active customers

```rust,no_run
use salakbali_laravel::{ContactKind, ContactQuery, Contacts, SalakResult};

async fn active_customers() -> SalakResult<Vec<String>> {
    let customers = Contacts::new()
        .by_kind(ContactKind::Customer, ContactQuery::new().active(true).limit(50))
        .await?;

    Ok(customers.into_iter().map(|contact| contact.display_name).collect())
}
```

`by_kind` orders by `display_name` ascending; a `limit` caps the returned rows
(`src/services/contacts/by_kind.rs:9-21`).

## Rename a contact and clear the phone

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult, UpdateContact};

async fn rename(id: i64) -> SalakResult<()> {
    let updated = Contacts::new()
        .update(id, UpdateContact::new().display_name("Budi Santoso").clear_phone())
        .await?;

    assert_eq!(updated.display_name, "Budi Santoso");
    assert!(updated.phone.is_none());
    Ok(())
}
```

## Clear a field that has no `clear_*` builder

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult, UpdateContact};

async fn clear_tax_id(id: i64) -> SalakResult<()> {
    let updated = Contacts::new()
        .update(id, UpdateContact::new().tax_id(""))
        .await?;

    assert!(updated.tax_id.is_none());
    Ok(())
}
```

`normalize_text` maps an empty or whitespace-only value to `None`
(`src/support/mod.rs:53-56`).

## Change an email and keep it unique per kind

```rust,no_run
use salakbali_laravel::{Contacts, SalakError, SalakResult, UpdateContact};

async fn move_email(id: i64, new_email: &str) -> SalakResult<()> {
    let result = Contacts::new()
        .update(id, UpdateContact::new().email(new_email))
        .await;

    if let Err(SalakError::DuplicateEmail { kind, email }) = result {
        eprintln!("{kind} already uses {email}");
    }

    Ok(())
}
```

The update excludes the current row from the duplicate check, so keeping the same email is not
a conflict (`src/services/contacts/update.rs:46-60`).

## Retire a contact

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult};

async fn retire(id: i64) -> SalakResult<()> {
    Contacts::new().deactivate(id).await
}
```

The row stays in the table and `find` still returns it with `active == false`
(`src/services/contacts/deactivate.rs:9-25`).

## Resolve a consumer reference

```rust,no_run
use salakbali_laravel::{Contact, ContactId, Contacts, HasContact, SalakResult};

struct Order {
    contact_id: Option<i64>,
}

impl HasContact for Order {
    fn contact_id(&self) -> Option<ContactId> {
        self.contact_id.map(ContactId::new)
    }
}

async fn buyer(order: &Order) -> SalakResult<Option<Contact>> {
    Contacts::new().for_owner(order).await
}
```

## Load a page of contacts by typed ID

```rust,no_run
use salakbali_laravel::{Contact, ContactId, Contacts, SalakResult};

async fn load(ids: &[i64]) -> SalakResult<Vec<Contact>> {
    let typed: Vec<ContactId> = ids.iter().copied().map(ContactId::new).collect();
    Contacts::new().by_ids(&typed).await
}
```

`by_ids` returns an empty `Vec` for an empty slice and orders the result by `display_name`
(`src/services/contacts/integration.rs:21-34`).

## Add the contact column to a consumer table

```rust,no_run
use laravel::db::schema::Blueprint;
use salakbali_laravel::contact_column;

fn orders(table: &mut Blueprint) {
    table.id();
    contact_column(table);
    table.timestamps();
}
```

The fragment adds a nullable `contact_id` big integer and an index, with no cross-package
foreign key (`src/integration.rs:53-60`).

## Sources

- `docs/usage.md` — canonical recipes.
- `src/services/contacts/*.rs` — every method.
- `src/support/*.rs` — builders and normalization.
- `src/integration.rs:1-60` — typed-ID surface.
