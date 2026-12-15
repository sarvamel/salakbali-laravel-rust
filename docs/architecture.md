# Architecture

The package is a table plus a stateless service inside a Laravel for Rust package shell. The
only framework-facing files are the provider, the model, the events, and the error bridge.

Package `salakbali-laravel` `0.1.8`, commit `8f11d8c`.

## Module layout

```text
src/
├── lib.rs                     re-exports
├── error.rs                   SalakError, SalakResult
├── events.rs                  ContactCreated, ContactArchived
├── integration.rs             ContactId, HasContact, contact_column
├── provider.rs                SalakbaliServiceProvider
├── models/
│   ├── mod.rs
│   └── contact.rs             Contact, ContactKind
├── services/
│   ├── mod.rs
│   └── contacts/
│       ├── mod.rs             Contacts
│       ├── create.rs
│       ├── update.rs
│       ├── find.rs
│       ├── by_kind.rs
│       ├── deactivate.rs
│       └── integration.rs
└── support/
    ├── mod.rs                 normalize_name, normalize_email, normalize_text
    ├── new_contact.rs
    ├── update_contact.rs
    └── contact_query.rs

build.rs                       rerun paths for migrations
database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs
```

`src/lib.rs` re-exports `SalakError`, `SalakResult`, `ContactArchived`, `ContactCreated`,
`CONTACT_COLUMN`, `CONTACT_TABLE`, `ContactId`, `HasContact`, `contact_column`, `Contact`,
`ContactKind`, `SalakbaliServiceProvider`, `Contacts`, `ContactQuery`, `NewContact`, and
`UpdateContact`, and keeps the modules private (`src/lib.rs:31-45`).

## Public surface

| Kind | Names |
| --- | --- |
| Model | `Contact`, `ContactKind` |
| Service | `Contacts` |
| Inputs | `NewContact`, `UpdateContact`, `ContactQuery` |
| Events | `ContactCreated`, `ContactArchived` |
| Integration | `ContactId`, `HasContact`, `contact_column`, `CONTACT_TABLE`, `CONTACT_COLUMN` |
| Errors | `SalakError`, `SalakResult<T>` |
| Provider | `SalakbaliServiceProvider` |

## Schema

The migration creates one table
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:4-22`):

| Column | Type | Notes |
| --- | --- | --- |
| `id` | big integer | Primary key |
| `kind` | string | `customer`, `supplier`, or `staff` |
| `display_name` | string | Required, 1–255 bytes |
| `email` | string, nullable | Unique with `kind` |
| `phone` | string, nullable | At most 255 bytes |
| `tax_id` | string, nullable | At most 255 bytes |
| `address` | text, nullable | At most 255 bytes by package rule |
| `external_ref` | string, nullable | At most 255 bytes |
| `active` | boolean | Defaults to `true` |
| `created_at`, `updated_at` | timestamps | Managed by the framework |

Indexes: unique `(kind, email)` and non-unique `(kind, active, display_name)`
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:18-19`).

## Invariants

| Invariant | Failure when broken | Enforced by |
| --- | --- | --- |
| Kind is one of three labels. | A query by kind would miss rows. | `ContactKind` and `Enum` (`src/models/contact.rs:6-27`) |
| Email is unique per kind. | Two contacts of one kind would share an address. | Service check and unique index (`src/services/contacts/create.rs:22-35`) |
| Email is stored lowercased and trimmed. | The same address would appear as two values. | `normalize_email` (`src/support/mod.rs:19-46`) |
| A contact is never deleted. | Historical references would break. | No delete path; `deactivate` only (`src/services/contacts/deactivate.rs:7-25`) |
| Kind never changes. | A contact would silently move between audiences. | `UpdateContact` has no `kind` (`src/support/update_contact.rs:6-21`) |
| Text fields are at most 255 bytes. | Data would exceed the column contract. | `normalize_text`, `normalize_name` (`src/support/mod.rs:11-66`) |

The service check and the unique index overlap on purpose. The check gives a typed
`DuplicateEmail` before the write; the index is the last line of defence when two writers race
between the check and the insert.

## Service flow

`Contacts` is a zero-sized value; every call builds a fresh query from the model
(`src/services/contacts/mod.rs:10-19`).

```text
create(input)
  normalize name, email, phone, tax_id, address, external_ref
  if email is set: query kind + email, return DuplicateEmail when found
  insert the row
  dispatch ContactCreated
  return the stored contact

update(id, input)
  load row by id, return NotFound when missing
  apply each Some(...) field through the matching normalizer
  if email is set: query kind + email + id != current, return DuplicateEmail when found
  write the row
  return the in-memory contact

find(id)
  query by id, return Option

by_kind(kind, filter)
  filter kind; optional active; optional limit; order by display_name

deactivate(id)
  exists check, return NotFound when missing
  set active = false
  dispatch ContactArchived
```

## Concurrency and persistence

The package adds no cache, queue, lock, or background task. Each call is one or more queries
through the framework's model API. Two writers can both pass the duplicate-email check; the
unique index decides which write wins, and the loser receives `SalakError::Database` wrapping
the driver error rather than `DuplicateEmail`. Callers that need a typed duplicate error under
concurrency should serialize writes or retry on the database error.

`deactivate` is idempotent in effect: setting `active = false` twice leaves the same state and
dispatches `ContactArchived` twice.

## Boundary with Laravel for Rust

| File | Framework use |
| --- | --- |
| `src/models/contact.rs` | `#[model]`, `Enum`, `Timestamp` |
| `src/provider.rs` | `ServiceProvider`, `Registrar`, `migrations!` |
| `src/events.rs` | `Event` |
| `src/integration.rs` | `Blueprint` |
| `src/error.rs` | wraps `laravel::Error` |
| `src/services/contacts/*.rs` | `laravel::model::{create, update}` and the query builder |

No file in the package knows about HTTP, routing, authentication, or a higher-level package.
The consumer integration surface is defined in `src/integration.rs` and tested with a local
model in `tests/integration.rs:14-48`; the package never imports a consumer.

## Build script

`build.rs` prints `cargo::rerun-if-changed` for `database/migrations` and
`tests/database/migrations`, so an edited migration rebuilds the crate (`build.rs:3-6`).

## Sources

- `src/lib.rs:31-45` — module list and re-exports.
- `src/models/contact.rs:1-55` — model and kind.
- `src/services/contacts/*.rs` — service flow.
- `src/support/mod.rs:1-66` — normalization.
- `src/integration.rs:1-60` — integration surface.
- `src/provider.rs:1-15` — provider.
- `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:1-22` — schema.
- `build.rs:1-7` — rebuild paths.
