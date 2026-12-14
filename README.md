# salakbali-laravel

`salakbali-laravel` is a Laravel for Rust package that stores customers, suppliers, and staff as
contacts in one table, `salakbali_contacts`. It keeps a service provider and a `Contacts`
service; it does not know about users, roles, or HTTP.

The crate name is `salakbali-laravel`; the library name is `salakbali_laravel`.

## Status

| Field | Value |
| --- | --- |
| Version | `0.1.1` (`Cargo.toml:3`) |
| Runtime | Rust 1.99 or newer, edition 2024 (`Cargo.toml:4-5`) |
| Maintenance | Unknown; the repository states no policy. Latest release is `0.1.1`. |
| License | MIT (`Cargo.toml:7`, `LICENSE.md:1`) |

## What it is

The package owns one table and one service:

- `Contact` — a customer, supplier, or staff member, mapped to `salakbali_contacts`
  (`src/models/contact.rs:30-55`).
- `ContactKind` — `Customer`, `Supplier`, or `Staff`, stored as `customer`, `supplier`, or
  `staff` (`src/models/contact.rs:7-27`).
- `Contacts` — `create`, `update`, `find`, `by_kind`, `deactivate`, and the typed-ID helpers
  `find_by_id`, `for_owner`, and `by_ids` (`src/services/contacts/`).
- `NewContact`, `UpdateContact`, `ContactQuery` — input and filter builders
  (`src/support/new_contact.rs:5`, `src/support/update_contact.rs:6`,
  `src/support/contact_query.rs:3`).
- `ContactCreated`, `ContactArchived` — events dispatched after a write
  (`src/events.rs:5-17`).
- `ContactId`, `HasContact`, `contact_column` — the integration surface for a higher-level
  package that refers to a contact without knowing this table (`src/integration.rs:14-60`).
- `SalakError` — the single error type (`src/error.rs:8-43`).

The rules the package enforces:

- An email is unique per kind, not globally. A customer and a supplier may share an address
  (`src/services/contacts/create.rs:22-35`, `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:18`).
- An email is trimmed and lowercased before it is stored
  (`src/support/mod.rs:19-46`).
- A contact is never deleted; `deactivate` sets `active = false`
  (`src/services/contacts/deactivate.rs:7-25`).
- Staff is a contact with `kind = staff`; there is no separate staff table
  (`src/models/contact.rs:14-16`).

It fits an application that needs one address book for buyers, roasters, and employees, and
wants the same row shape for each. It does not model orders, payments, or authentication.

## Install

```toml
[dependencies]
salakbali-laravel = "0.1"
```

Keep `laravel-rust = "0.3.0"` in the application and choose the database driver there. The
`sqlite`, `postgres`, and `mysql` features on this crate exist so the package can build, test,
and publish on its own (`Cargo.toml:46-51`).

Register the provider so the package migration runs:

```rust
use laravel::Application;
use salakbali_laravel::SalakbaliServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SalakbaliServiceProvider);
    })
    .create();
```

`register` adds `database/migrations` and calls `discover` (`src/provider.rs:4-14`). The
migration creates `salakbali_contacts`, its unique index, and its listing index
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:4-22`).

## Quick start

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakResult};

async fn add_customer() -> SalakResult<()> {
    let contact = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "  Ayu  ").email("  AYU@Example.COM "))
        .await?;

    assert_eq!(contact.display_name, "Ayu");
    assert_eq!(contact.email.as_deref(), Some("ayu@example.com"));
    Ok(())
}
```

The service is a zero-sized value; build it with `Contacts::new()` at each call site
(`src/services/contacts/mod.rs:10-19`).

## Create a contact

`NewContact::new` takes the kind and the display name; the rest are optional builders
(`src/support/new_contact.rs:24-74`).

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

`create` normalizes the name and the optional text fields, rejects a duplicate email within the
kind, inserts the row, and dispatches `ContactCreated`
(`src/services/contacts/create.rs:14-53`).

| Rule | Value | Source |
| --- | --- | --- |
| Display name | Trimmed, 1 to 255 bytes | `src/support/mod.rs:11-17` |
| Email | Trimmed, lowercased, optional; when set it needs one `@`, a non-empty local part, a domain with a dot, and no leading, trailing, or doubled dot | `src/support/mod.rs:19-46` |
| Phone, tax ID, address, external reference | Trimmed, optional, at most 255 bytes | `src/support/mod.rs:48-66` |
| Duplicate email | Unique among contacts of the same kind | `src/services/contacts/create.rs:22-35` |
| Active | `true` unless the builder sets `active(false)` | `src/support/new_contact.rs:35` |

The address column is `text` while the 255-byte limit comes from `normalize_text`; the limit is
a package rule, not a column type (`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:13`,
`src/support/mod.rs:58-63`).

## Read a contact

`find` returns `None` when the ID does not exist (`src/services/contacts/find.rs:8-10`).

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult};

async fn show(id: i64) -> SalakResult<()> {
    if let Some(contact) = Contacts::new().find(id).await? {
        println!("{} ({})", contact.display_name, contact.kind.as_str());
    }
    Ok(())
}
```

`ContactKind::as_str` returns the stored label (`src/models/contact.rs:18-27`).

## List by kind

`by_kind` filters on kind, optionally on `active`, applies a limit, and orders by
`display_name` ascending (`src/services/contacts/by_kind.rs:9-21`).

```rust,no_run
use salakbali_laravel::{ContactKind, ContactQuery, Contacts, SalakResult};

async fn active_customers() -> SalakResult<Vec<String>> {
    let customers = Contacts::new()
        .by_kind(ContactKind::Customer, ContactQuery::new().active(true).limit(50))
        .await?;

    Ok(customers.into_iter().map(|contact| contact.display_name).collect())
}
```

The migration adds an index on `(kind, active, display_name)` for this query
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:19`).

## Update a contact

`UpdateContact` is a partial update. A `None` field is left unchanged; a nullable field uses
`Option<Option<T>>`, so `Some(Some(value))` sets it, `Some(None)` clears it, and `None` leaves it
(`src/support/update_contact.rs:1-21`).

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult, UpdateContact};

async fn rename_and_clear_phone(id: i64) -> SalakResult<()> {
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
    Ok(())
}
```

`update` returns `SalakError::NotFound` when the ID does not exist, checks the new email against
the same kind, and applies the change (`src/services/contacts/update.rs:11-82`). The kind is not
updatable; the builder has no `kind` field.

## Deactivate instead of delete

```rust,no_run
use salakbali_laravel::{Contacts, SalakResult};

async fn retire(id: i64) -> SalakResult<()> {
    Contacts::new().deactivate(id).await
}
```

`deactivate` checks that the row exists, sets `active = false`, and dispatches
`ContactArchived` (`src/services/contacts/deactivate.rs:9-25`). There is no `delete` method and
no delete path in the migration.

## Typed IDs for a higher-level package

A package that stores a contact reference implements `HasContact` on its own model and keeps a
`ContactId`. The contact package never names that model or package
(`src/integration.rs:1-60`).

```rust,no_run
use salakbali_laravel::{
    contact_column, Contact, ContactId, Contacts, HasContact, SalakResult,
};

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

In the consumer migration, call `contact_column(table)` inside `Schema::create`
(`src/integration.rs:53-60`). It adds a nullable, indexed `contact_id` big integer and no
cross-package foreign key. `CONTACT_TABLE` and `CONTACT_COLUMN` expose the owner names when a
consumer needs them for a check (`src/integration.rs:8-12`).

## API

### Types

| Type | Kind | Purpose | Source |
| --- | --- | --- | --- |
| `Contact` | model | Contact row | `src/models/contact.rs:29-55` |
| `ContactKind` | enum | `Customer`, `Supplier`, `Staff` | `src/models/contact.rs:6-27` |
| `Contacts` | service | Create, read, update, deactivate | `src/services/contacts/mod.rs:10-19` |
| `NewContact` | builder | Create input | `src/support/new_contact.rs:3-74` |
| `UpdateContact` | builder | Partial update | `src/support/update_contact.rs:1-76` |
| `ContactQuery` | builder | List filters | `src/support/contact_query.rs:1-27` |
| `ContactCreated` | event | After create | `src/events.rs:5-10` |
| `ContactArchived` | event | After deactivate | `src/events.rs:12-17` |
| `ContactId` | newtype | Typed contact reference | `src/integration.rs:14-30` |
| `HasContact` | trait | Consumer model contract | `src/integration.rs:44-51` |
| `SalakError` | enum | All failures | `src/error.rs:6-43` |
| `SalakResult<T>` | alias | `Result<T, SalakError>` | `src/error.rs:3-4` |
| `SalakbaliServiceProvider` | provider | Registers the migration | `src/provider.rs:6-15` |

### Methods

| Method | Signature | Returns | Failures | Source |
| --- | --- | --- | --- | --- |
| `Contacts::create` | `(NewContact) -> SalakResult<Contact>` | stored contact | `InvalidName`, `InvalidEmail`, `TooLong`, `DuplicateEmail`, `Database` | `src/services/contacts/create.rs:14` |
| `Contacts::update` | `(i64, UpdateContact) -> SalakResult<Contact>` | updated contact | `NotFound`, `InvalidName`, `InvalidEmail`, `TooLong`, `DuplicateEmail`, `Database` | `src/services/contacts/update.rs:11` |
| `Contacts::find` | `(i64) -> SalakResult<Option<Contact>>` | contact or `None` | `Database` | `src/services/contacts/find.rs:8` |
| `Contacts::by_kind` | `(ContactKind, ContactQuery) -> SalakResult<Vec<Contact>>` | ordered list | `Database` | `src/services/contacts/by_kind.rs:9` |
| `Contacts::deactivate` | `(i64) -> SalakResult<()>` | — | `NotFound`, `Database` | `src/services/contacts/deactivate.rs:9` |
| `Contacts::find_by_id` | `(ContactId) -> SalakResult<Option<Contact>>` | contact or `None` | `Database` | `src/services/contacts/integration.rs:9` |
| `Contacts::for_owner` | `(&impl HasContact) -> SalakResult<Option<Contact>>` | contact or `None` | `Database` | `src/services/contacts/integration.rs:14` |
| `Contacts::by_ids` | `(&[ContactId]) -> SalakResult<Vec<Contact>>` | ordered list, empty for empty input | `Database` | `src/services/contacts/integration.rs:22` |

The changelog has one release entry that names the whole type list and no per-method history
(`CHANGELOG.md:7-12`); treat the surface above as the `0.1.1` contract. The integration types
(`ContactId`, `HasContact`, `contact_column`) and the events are not named in that entry even
though they exist in the source.

## Errors

`SalakError` implements `std::error::Error` through `thiserror`; it derives `Clone` and `Debug`
and does not implement `PartialEq` (`src/error.rs:6-7`). Match on the variant, not the message.

| Variant | Cause | Recovery | Source |
| --- | --- | --- | --- |
| `InvalidName` | Name is empty or over 255 bytes after trimming. | Pass a shorter, non-empty name. | `src/error.rs:9-14` |
| `InvalidEmail` | Email fails the shape check. | Pass one `@`, a local part, and a dotted domain. | `src/error.rs:15-20` |
| `DuplicateEmail` | Another contact of the same kind has the address. | Reuse the contact or use another address. | `src/error.rs:21-28` |
| `TooLong` | Phone, tax ID, address, or external reference is over 255 bytes. | Shorten the field. | `src/error.rs:29-36` |
| `NotFound` | No contact has the ID. | Check the ID. | `src/error.rs:37-39` |
| `Database` | A `laravel::Error` was converted. | Handle or display the framework error. | `src/error.rs:40-49` |

Only `Database` wraps an error that can be transient, and that depends on the wrapped
framework error. The contact operations themselves do no network I/O.

## Test and verify

```sh
cargo test -p salakbali-laravel --all-targets --features sqlite
cargo test -p salakbali-laravel --doc --features sqlite
cargo clippy -p salakbali-laravel --all-targets --features sqlite -- -D warnings
```

At `0.1.1` (commit `8f11d8c`) the first command reports 6 contact tests and 2 integration
tests; the second compiles the two `no_run` examples in `src/lib.rs` and reports 2 doctests
(`tests/contacts.rs:13-128`, `tests/integration.rs:24-70`, `src/lib.rs:7-29`).

CI runs the same suite against SQLite, PostgreSQL, and MySQL; the `justfile` has local targets
for all three (`justfile:3-20`, `.github/workflows/ci.yml:21-120`).

## Compatibility

- Rust `1.99`, edition 2024 (`Cargo.toml:4-5`).
- `laravel-rust` `0.3.0` with the `database` feature (`Cargo.toml:42`).
- SQLite, PostgreSQL, and MySQL through the application's `laravel-rust` features
  (`Cargo.toml:48-51`).
- `CHANGELOG.md` ends at `0.1.0` while the manifest declares `0.1.1`; treat the source at
  `8f11d8c` as the `0.1.1` contract (`Cargo.toml:3`, `CHANGELOG.md:7-12`).

## Sources

- `src/lib.rs:1-45` — crate doc, module list, re-exports.
- `src/models/contact.rs:6-55` — kind and model.
- `src/services/contacts/*.rs` — the service methods.
- `src/support/*.rs` — input builders and normalization.
- `src/integration.rs:1-60` — typed ID, trait, and column fragment.
- `src/error.rs:2-56` — error contract.
- `src/provider.rs:1-15` — migration registration.
- `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:1-22` — schema.
- `tests/contacts.rs:1-128`, `tests/integration.rs:1-70` — behavior evidence.
