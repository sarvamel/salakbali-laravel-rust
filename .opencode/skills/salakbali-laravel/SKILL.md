---
name: salakbali-laravel
description: Use when adding contacts to a Laravel for Rust application with salakbali-laravel 0.1.1: create, list, update, or deactivate customers, suppliers, and staff in the salakbali_contacts table with per-kind unique email, or expose a typed contact reference to a higher-level package.
---

# salakbali-laravel usage

Package `salakbali-laravel` `0.1.1` (commit `8f11d8c`), Rust `1.99`, analyzed `2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application needs one address book for
customers, suppliers, and staff. The package supplies `Contact`, `ContactKind`, `Contacts`,
`NewContact`, `UpdateContact`, `ContactQuery`, `ContactCreated`, `ContactArchived`, the
`ContactId`/`HasContact` integration surface, and `SalakError`.

Do not use it for authentication, roles, order history, structured addresses, or delete/restore.
Those are outside the package.

## 2. Fast path

1. Install `salakbali-laravel = "0.1"` and keep `laravel-rust = "0.3.0"` in the application.
2. Register `SalakbaliServiceProvider` and run migrations so `salakbali_contacts` exists
   (`src/provider.rs:4-14`).
3. Build a contact with `NewContact::new(kind, name)` and call `Contacts::new().create(input)`
   (`src/support/new_contact.rs:26-37`, `src/services/contacts/create.rs:14`).
4. List with `by_kind`, update with `UpdateContact`, retire with `deactivate`
   (`src/services/contacts/by_kind.rs:9`, `src/services/contacts/update.rs:11`,
   `src/services/contacts/deactivate.rs:9`).
5. Verify with `cargo test -p salakbali-laravel --all-targets --features sqlite`.

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn add_customer() -> SalakResult<()> {
    let contact = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Ayu").email("ayu@example.com"))
        .await?;

    assert_eq!(contact.display_name, "Ayu");
    Ok(())
}
```

## 3. Non-negotiable rules

- Email is unique per kind, not globally; the migration enforces it with a unique index on
  `(kind, email)` (`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:18`).
- Emails are trimmed and lowercased before the uniqueness check and the insert
  (`src/support/mod.rs:19-46`).
- Contacts are never deleted. Call `deactivate`; the row stays and `find` still returns it
  (`src/services/contacts/deactivate.rs:7-25`).
- Staff is `ContactKind::Staff`; there is no staff table (`src/models/contact.rs:6-27`).
- The kind is immutable. `UpdateContact` has no `kind` field (`src/support/update_contact.rs:6-21`).
- Name, phone, tax ID, address, and external reference must be at most 255 bytes
  (`src/support/mod.rs:11-66`).
- Keep `laravel-rust` at `0.3.0`; the manifest requires it (`Cargo.toml:42`).

## 4. Footguns

- **Empty string clears a field:** `normalize_text` maps `""` to `None`, so
  `.tax_id("")` clears the tax ID even though `UpdateContact` has no `clear_tax_id`
  (`src/support/mod.rs:53-56`).
- **Missing email is allowed:** the email is optional, and a unique index treats missing values
  as distinct, so many contacts can have no email
  (`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:10`).
- **Duplicate check is not a lock:** two writers can pass the service check; the unique index
  then fails one with `SalakError::Database`, not `DuplicateEmail`
  (`src/services/contacts/create.rs:22-35`).
- **`find` hides a missing row:** `find` returns `Ok(None)`; only `update` and `deactivate`
  return `NotFound` (`src/services/contacts/find.rs:8-10`).
- **Update returns memory:** `update` returns the value it wrote, not a re-read row
  (`src/services/contacts/update.rs:70-82`).
- **Order has no tie-break:** `by_kind` orders by `display_name` only; equal names have no
  guaranteed order (`src/services/contacts/by_kind.rs:20`).
- **Address limit is a rule:** the column is `text`, the 255-byte limit comes from
  `normalize_text` (`src/support/mod.rs:58-63`).
- **No cross-package foreign key:** `contact_column` adds a nullable indexed `contact_id` and
  nothing else (`src/integration.rs:53-60`).

## 5. Reference map

| Need | Read |
| --- | --- |
| Signatures, returns, failures | [references/api.md](references/api.md) |
| Task recipes | [references/recipes.md](references/recipes.md) |
| Errors and integration pitfalls | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Schema, invariants, concurrency | [references/internals.md](references/internals.md) |
| Versions, drivers, features | [references/compatibility.md](references/compatibility.md) |
| Coverage, drift, probes | [references/evidence.md](references/evidence.md) |
| Canonical docs | [../../../docs/introduction.md](../../../docs/introduction.md), [../../../docs/usage.md](../../../docs/usage.md) |

## 6. Verification

Run from the package root:

```sh
cargo test -p salakbali-laravel --all-targets --features sqlite
cargo test -p salakbali-laravel --doc --features sqlite
```

Expected: 6 contact tests, 2 integration tests, and 2 doctests pass. For an application
integration, assert a known behavior: creating a supplier and then a customer with the same
address succeeds, while a second supplier with that address fails with `DuplicateEmail`
(`tests/contacts.rs:31-49`).
