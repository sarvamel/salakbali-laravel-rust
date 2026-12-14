# Internals

Scope: the model a caller needs to predict public results. Version: `0.1.1` (`8f11d8c`).
Mirrors: `docs/architecture.md`.

## Representation

`Contact` is a `#[model(table = "salakbali_contacts")]` struct with public fields and framework
timestamps (`src/models/contact.rs:29-55`). `ContactKind` derives `Enum` and stores its label
through `as_str` (`src/models/contact.rs:6-27`). `NewContact`, `UpdateContact`, and
`ContactQuery` are plain structs with public fields and chained builders
(`src/support/new_contact.rs:3-74`, `src/support/update_contact.rs:1-76`,
`src/support/contact_query.rs:1-27`).

`Contacts` is a zero-sized service; every method builds a query from the model
(`src/services/contacts/mod.rs:10-19`).

## Schema

The migration creates `salakbali_contacts`
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:4-22`):

| Column | Type | Nullable | Notes |
| --- | --- | --- | --- |
| `id` | big integer | no | Primary key |
| `kind` | string | no | `customer`, `supplier`, `staff` |
| `display_name` | string | no | 1–255 bytes by rule |
| `email` | string | yes | Unique with `kind` |
| `phone` | string | yes | 255 bytes by rule |
| `tax_id` | string | yes | 255 bytes by rule |
| `address` | text | yes | 255 bytes by rule |
| `external_ref` | string | yes | 255 bytes by rule |
| `active` | boolean | no | Default `true` |
| `created_at`, `updated_at` | timestamps | no | Framework-managed |

Indexes: unique `(kind, email)` and non-unique `(kind, active, display_name)`
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:18-19`).

## Normalization

All normalization is in `src/support/mod.rs` and runs before any query:

- `normalize_name`: trim, then require 1 to 255 bytes (`src/support/mod.rs:11-17`).
- `normalize_email`: trim and lowercase; empty becomes `None`; reject over 255 bytes or any
  whitespace; split on `@` and require exactly one, with a non-empty local part and a domain
  that contains `.` and has no leading, trailing, or doubled dot (`src/support/mod.rs:19-46`).
- `normalize_text`: trim; empty becomes `None`; reject over 255 bytes (`src/support/mod.rs:48-66`).

The byte limits use Rust's `str::len`, so they count UTF-8 bytes rather than characters
(`src/support/mod.rs:13`, `src/support/mod.rs:29`, `src/support/mod.rs:58`).

## Write paths

`create` normalizes six fields, checks the email pair when an email is present, inserts the row
with `create!`, dispatches `ContactCreated`, and returns the stored contact
(`src/services/contacts/create.rs:14-53`).

`update` loads the row, returns `NotFound` when missing, applies each field whose outer
`Option` is `Some`, re-checks the email excluding the current ID, writes with `update!`, and
returns the in-memory contact (`src/services/contacts/update.rs:11-82`).

`deactivate` checks existence, updates `active` to `false` in place, dispatches
`ContactArchived`, and returns `()` (`src/services/contacts/deactivate.rs:9-25`).

## Read paths

`find` filters by ID and returns the first row as `Option` (`src/services/contacts/find.rs:8-10`).
`by_kind` filters by kind, adds `active` and `limit` when present, and orders by `display_name`
(`src/services/contacts/by_kind.rs:9-21`). `by_ids` maps `ContactId` to `i64`, returns early for
an empty slice, filters with `is_in`, and orders by `display_name`
(`src/services/contacts/integration.rs:22-34`).

## Concurrency

The package keeps no state and opens no transaction of its own. The duplicate-email check and
the insert are two statements, so a concurrent writer can insert between them. The unique index
is the final guard: the loser receives `SalakError::Database` wrapping the driver error, not
`DuplicateEmail` (`src/services/contacts/create.rs:22-48`,
`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:18`).

`deactivate` is idempotent in effect but dispatches `ContactArchived` on every successful call
(`src/services/contacts/deactivate.rs:16-24`).

## Events

`ContactCreated` and `ContactArchived` are `Event` derives with a single `contact_id`
(`src/events.rs:5-17`). Dispatch happens after the write call returns, and the `laravel-rust`
dispatcher awaits listeners and returns the first failure; the service propagates that failure
through `SalakError::Database` (`src/services/contacts/create.rs:50`,
`src/services/contacts/deactivate.rs:22`, `src/error.rs:45-49`).

## Framework boundary

`src/models/contact.rs`, `src/provider.rs`, `src/events.rs`, `src/integration.rs`,
`src/error.rs`, and the service files use `laravel-rust`. No file knows about HTTP,
authentication, a consumer package, or a consumer model. The consumer integration contract is
tested with a local struct in `tests/integration.rs:14-48`.

## Build script

`build.rs` reruns the crate build when `database/migrations` or `tests/database/migrations`
change (`build.rs:3-6`).

## Sources

- `src/models/contact.rs:1-55` — model and kind.
- `src/support/mod.rs:1-66` — normalization.
- `src/services/contacts/*.rs` — read and write paths.
- `src/events.rs:1-17` — events.
- `src/integration.rs:1-60` — integration surface.
- `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:1-22` — schema.
- `build.rs:1-7` — rebuild paths.
