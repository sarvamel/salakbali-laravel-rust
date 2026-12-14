# Errors and pitfalls

Scope: failure modes of `salakbali-laravel` and integration mistakes. Version: `0.1.1`
(`8f11d8c`). Mirrors: `docs/errors.md`.

## Error contract

`SalakError` is the only error type. Match on the variant, not on the `Display` message
(`src/error.rs:8-43`). The package has no error code and no HTTP status. `SalakError` does not
implement `PartialEq`, so compare variants with `matches!`.

| Variant | Trigger | Recovery | Source |
| --- | --- | --- | --- |
| `InvalidName` | Name is empty or over 255 bytes. | Pass a shorter, non-empty name. | `src/error.rs:9-14` |
| `InvalidEmail` | Email fails the shape check. | Pass `local@domain.tld` or leave it unset. | `src/error.rs:15-20` |
| `DuplicateEmail` | Another contact of the same kind uses the address. | Reuse the contact or change the address. | `src/error.rs:21-28` |
| `TooLong` | Phone, tax ID, address, or external reference is over 255 bytes. | Shorten the field. | `src/error.rs:29-36` |
| `NotFound` | `update` or `deactivate` received an unknown ID. | Check the ID with `find`. | `src/error.rs:37-39` |
| `Database` | A `laravel::Error` was converted. | Read the wrapped error. | `src/error.rs:40-49` |

## Pitfalls

### Matching the message

The messages include the rejected value, so they are useful for logs and useless as a contract.
`DuplicateEmail` reports the lowercase kind label, not the enum name
(`src/error.rs:21-28`).

### Expecting a global unique email

The unique index is `(kind, email)`, and the service check filters on `kind` as well. A customer
and a supplier can share `order@example.com`; two suppliers cannot
(`src/services/contacts/create.rs:22-35`).

### Sending a mixed-case email and expecting a duplicate

Both sides are lowercased before comparison, so `AYU@Example.COM` and `ayu@example.com` are the
same address within a kind (`src/support/mod.rs:24`).

### Clearing a field the builder cannot clear

`UpdateContact` has `clear_email` and `clear_phone` only. For `tax_id`, `address`, and
`external_ref`, pass an empty string; `normalize_text` turns it into `None`
(`src/support/mod.rs:53-56`).

### Assuming `find` reports a missing row

`find` returns `Ok(None)`. Only `update` and `deactivate` return `NotFound`
(`src/services/contacts/find.rs:8-10`).

### Assuming `update` re-reads the row

`update` writes the row and returns the in-memory `Contact`
(`src/services/contacts/update.rs:62-82`). It does not issue a second read, so the returned
value reflects what the update set, not a fresh row.

### Racing the duplicate check

The check and the insert are separate statements. Two concurrent creates can both pass the
check; the unique index then fails one with `SalakError::Database`, not `DuplicateEmail`
(`src/services/contacts/create.rs:22-48`).

### Expecting a delete

There is no delete method and no delete path. `deactivate` sets `active = false` and dispatches
`ContactArchived` (`src/services/contacts/deactivate.rs:7-25`).

### Treating `address` as unbounded

The column is `text`, but `normalize_text` rejects more than 255 bytes with `TooLong`
(`src/support/mod.rs:58-63`).

### Assuming a foreign key

`contact_column` adds a nullable indexed `contact_id` and nothing else. The package does not
know the consumer table, so there is no cross-package foreign key
(`src/integration.rs:53-60`).

### Using `contact_column` outside `Schema::create`

The fragment takes a `Blueprint` and is meant to run inside a create closure, next to the
consumer's own columns (`src/integration.rs:53-60`).

## Sources

- `src/error.rs:1-56` — all variants and the framework conversion.
- `src/support/mod.rs:1-66` — normalization and its limits.
- `src/services/contacts/*.rs` — the sites that return each variant.
- `docs/errors.md` — the long-form table.
