# Usage

Each section solves one task. The examples use `salakbali-laravel` `0.1.8` and assume a booted
application with the package migration applied.

## Create a contact

`NewContact::new` sets the kind and the display name; the other fields have builders
(`src/support/new_contact.rs:24-74`).

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn create_supplier() -> SalakResult<i64> {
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

`create` normalizes the name and optional text, rejects a duplicate email within the kind,
inserts the row, and dispatches `ContactCreated` (`src/services/contacts/create.rs:14-53`).
The new contact is active unless `active(false)` was set (`src/support/new_contact.rs:35`).

## Normalization rules

The rules run before the uniqueness check, so they define what "duplicate" means:

| Field | Rule | Source |
| --- | --- | --- |
| Display name | Trimmed; must be 1 to 255 bytes. | `src/support/mod.rs:11-17` |
| Email | Trimmed and lowercased; empty becomes `None`; at most 255 bytes; no whitespace; exactly one `@`; non-empty local part; domain contains `.` and has no leading dot, trailing dot, or `..`. | `src/support/mod.rs:19-46` |
| Phone, tax ID, address, external reference | Trimmed; empty becomes `None`; at most 255 bytes. | `src/support/mod.rs:48-66` |

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn normalized() -> SalakResult<()> {
    let contact = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "  Ayu  ").email("  AYU@Example.COM "))
        .await?;

    assert_eq!(contact.display_name, "Ayu");
    assert_eq!(contact.email.as_deref(), Some("ayu@example.com"));
    Ok(())
}
```

The email check is deliberately small: it rejects `not-an-email` and accepts ordinary
`local@domain.tld` addresses, but it does not implement RFC 5322
(`tests/contacts.rs:51-61`).

## Uniqueness per kind

The duplicate check filters on both `kind` and `email`, and the migration enforces the same pair
with a unique index (`src/services/contacts/create.rs:22-35`,
`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:18`).

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakError, SalakResult};

async fn two_kinds_one_address() -> SalakResult<()> {
    Contacts::new()
        .create(NewContact::new(ContactKind::Supplier, "Roaster").email("order@example.com"))
        .await?;

    let error = Contacts::new()
        .create(NewContact::new(ContactKind::Supplier, "Other").email("ORDER@example.com"))
        .await
        .unwrap_err();

    assert!(matches!(error, SalakError::DuplicateEmail { .. }));

    Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Buyer").email("order@example.com"))
        .await?;

    Ok(())
}
```

A contact without an email is always allowed, and the unique index treats missing emails as
distinct values (`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:10`).

## Find one contact

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult};

async fn name_of(id: i64) -> SalakResult<Option<String>> {
    Ok(Contacts::new()
        .find(id)
        .await?
        .map(|contact| contact.display_name))
}
```

`find` returns `Ok(None)` for an unknown ID (`src/services/contacts/find.rs:8-10`). Use
`update` or `deactivate` when the ID must exist, because those return `NotFound`.

## List contacts of a kind

```rust,no_run
use salakbali_laravel::{ContactKind, ContactQuery, Contacts, SalakResult};

async fn first_page_of_customers() -> SalakResult<Vec<String>> {
    let customers = Contacts::new()
        .by_kind(ContactKind::Customer, ContactQuery::new().active(true).limit(50))
        .await?;

    Ok(customers.into_iter().map(|contact| contact.display_name).collect())
}
```

`by_kind` filters on kind, applies `active` and `limit` when set, and orders by `display_name`
ascending (`src/services/contacts/by_kind.rs:9-21`). The order is deterministic only when
display names differ; there is no secondary sort key.

## Update a contact

`UpdateContact` distinguishes "leave unchanged" from "clear":

| Field value | Effect | Source |
| --- | --- | --- |
| `None` | Leave the field unchanged. | `src/support/update_contact.rs:1-21` |
| `Some(Some(value))` | Set the field. | `src/services/contacts/update.rs:22-40` |
| `Some(None)` | Clear the nullable field. | `src/services/contacts/update.rs:22-40` |

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult, UpdateContact};

async fn update_staff(id: i64) -> SalakResult<()> {
    let updated = Contacts::new()
        .update(
            id,
            UpdateContact::new()
                .display_name("Budi Santoso")
                .clear_phone()
                .active(false),
        )
        .await?;

    assert_eq!(updated.display_name, "Budi Santoso");
    assert!(updated.phone.is_none());
    assert!(!updated.active);
    Ok(())
}
```

`update` loads the row first and returns `NotFound` when it is missing. It then normalizes every
provided field, re-checks the email against the same kind excluding the current row, writes the
row, and returns the in-memory contact (`src/services/contacts/update.rs:11-82`). The `kind`
column is never written.

Note that `UpdateContact` has no `clear_*` builder for `tax_id`, `address`, or `external_ref`;
set the field to an empty string to clear it, because `normalize_text` maps an empty value to
`None` (`src/support/mod.rs:54-56`).

## Deactivate a contact

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult};

async fn retire(id: i64) -> SalakResult<()> {
    Contacts::new().deactivate(id).await
}
```

`deactivate` checks that the row exists, sets `active = false`, and dispatches
`ContactArchived` (`src/services/contacts/deactivate.rs:9-25`). The row stays in the table and
`find` still returns it; `by_kind` can filter it out with `ContactQuery::active(false)` or
`active(true)`.

## Load contacts through a typed ID

A higher-level package keeps a `ContactId` and implements `HasContact`; it then asks this
package to resolve the row (`src/integration.rs:1-60`).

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

async fn contact_for(order: &Order) -> SalakResult<Option<Contact>> {
    Contacts::new().for_owner(order).await
}
```

`for_owner` returns `Ok(None)` when the owner stores no contact; `find_by_id` accepts the typed
ID directly, and `by_ids` loads several in one query with an empty result for an empty input
(`src/services/contacts/integration.rs:7-35`).

## React to a write

`ContactCreated` and `ContactArchived` carry only the contact ID
(`src/events.rs:5-17`). The events are dispatched after the write call returns
(`src/services/contacts/create.rs:50`, `src/services/contacts/deactivate.rs:22`).

```rust,no_run
use laravel::event::Event;
use salakbali_laravel::ContactCreated;

async fn index_new_contact(event: Event<ContactCreated>) {
    let _ = event.contact_id;
}
```

Register the function with `ApplicationBuilder::with_events`, or use the `#[listener]`
attribute that `laravel-rust` `0.3.0` discovers in the `app` crate
(`laravel::event` module docs). The package only defines the events and dispatches them.

## Failure modes

| Symptom | Cause | Fix |
| --- | --- | --- |
| `InvalidName` | Name is empty or over 255 bytes. | Pass a shorter name. |
| `InvalidEmail` | Email fails the shape check. | Fix the local part or the domain. |
| `DuplicateEmail` | Another contact of the same kind has the address. | Reuse the contact or change the address. |
| `TooLong` | A text field is over 255 bytes. | Shorten the field. |
| `NotFound` | `update` or `deactivate` received an unknown ID. | Check the ID with `find`. |
| `Database` | The framework failed. | Read the wrapped `laravel::Error`. |

## Sources

- `src/services/contacts/*.rs` — every method.
- `src/support/*.rs` — builders and normalization.
- `src/integration.rs:1-60` — typed-ID surface.
- `src/events.rs:1-17` — events.
- `tests/contacts.rs:1-128`, `tests/integration.rs:1-70` — the expected values above.
- `docs/errors.md` — the long-form error table.
