# Introduction

`salakbali-laravel` stores customers, suppliers, and staff as contacts in one table,
`salakbali_contacts`. It is a Laravel for Rust package with a service provider, a model, and a
`Contacts` service.

Package `salakbali-laravel` `0.1.8`, commit `8f11d8c`, Rust `1.99`, analyzed `2026-12-14`.

## Who this is for

Use the package when one application needs a single address book for three audiences that
share a row shape: a customer who buys from the cafe, a supplier who sells ingredients, and a
staff member. The reader is expected to know Rust and the
[`laravel-rust`](https://crates.io/crates/laravel-rust) `0.3.0` application builder, and to have
a database configured in the application.

## The model

- `Contact`: one row in `salakbali_contacts`, with `id`, `kind`, `display_name`, optional
  `email`, `phone`, `tax_id`, `address`, `external_ref`, `active`, and `created_at` /
  `updated_at` timestamps (`src/models/contact.rs:29-55`).
- `ContactKind`: `Customer`, `Supplier`, or `Staff`, stored as `customer`, `supplier`, or
  `staff` (`src/models/contact.rs:6-27`).
- `Contacts`: a zero-sized service with `create`, `update`, `find`, `by_kind`, `deactivate`,
  and three typed-ID helpers (`src/services/contacts/mod.rs:10-19`).
- `NewContact`, `UpdateContact`, `ContactQuery`: builders for input and listing
  (`src/support/`).
- `SalakError`: the single error type (`src/error.rs:8-43`).

The schema adds a unique index on `(kind, email)` and an index on
`(kind, active, display_name)`
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:18-19`).

## The rules

| Rule | Behavior | Source |
| --- | --- | --- |
| Email is unique per kind | A customer and a supplier may share an address; two customers may not. | `src/services/contacts/create.rs:22-35` |
| Email is normalized | Trimmed and lowercased before the uniqueness check and the insert. | `src/support/mod.rs:19-46` |
| Contacts are not deleted | `deactivate` sets `active = false`; there is no delete method. | `src/services/contacts/deactivate.rs:7-25` |
| Staff is a kind | `kind = staff` marks a staff contact; no separate table exists. | `src/models/contact.rs:14-16` |
| Kind is immutable | `UpdateContact` has no `kind` field. | `src/support/update_contact.rs:6-21` |
| Text fields are bounded | Name, phone, tax ID, address, and external reference are at most 255 bytes. | `src/support/mod.rs:11-17`, `src/support/mod.rs:48-66` |

## When not to use it

- The application needs per-contact authentication, passwords, or roles. This package stores
  contact details only.
- The application needs a customer and a supplier to share one identity with different
  profiles. The package stores them as separate rows with independent emails per kind.
- The application needs addresses as structured fields or multiple addresses per contact. The
  package stores one optional `text` address.
- The application needs soft-delete history with restore. `deactivate` only flips a flag.

## First call

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn add_customer() -> SalakResult<()> {
    let contact = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Ayu").email("ayu@example.com"))
        .await?;

    assert_eq!(contact.display_name, "Ayu");
    assert_eq!(contact.email.as_deref(), Some("ayu@example.com"));
    assert!(contact.active);
    Ok(())
}
```

See [Installation](installation.md) for the provider and migration, and [Usage](usage.md) for
create, list, update, deactivate, and typed-ID recipes.

## Sources

- `src/lib.rs:1-45` — crate doc and re-exports.
- `src/models/contact.rs:1-55` — kind and model.
- `src/provider.rs:1-15` — migration registration.
- `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:1-22` — schema.
- `src/error.rs:1-56` — error type.
