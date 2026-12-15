# Errors

Every fallible operation returns `Result<T, SalakError>`. `SalakError` implements
`std::error::Error` through `thiserror`, derives `Clone` and `Debug`, and does not implement
`PartialEq`; compare variants with `matches!` (`src/error.rs:6-7`).

Package `salakbali-laravel` `0.1.8`, commit `8f11d8c`.

## Error shape

```rust,no_run
use salakbali_laravel::{ContactKind, Contacts, NewContact, SalakError, SalakResult};

async fn reject_bad_email() -> SalakResult<()> {
    let error = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Ayu").email("not-an-email"))
        .await
        .unwrap_err();

    assert!(matches!(error, SalakError::InvalidEmail { .. }));
    Ok(())
}
```

`Display` prints the message declared on each variant. The variant, not the message text, is the
stable contract. The package carries no HTTP status and no error code.

`SalakResult<T>` is an alias for `Result<T, SalakError>` (`src/error.rs:3-4`).

## Errors

### `InvalidName`

| Item | Value |
| --- | --- |
| Cause | The display name is empty after trimming or longer than 255 bytes. |
| Retryable | No |
| Recovery | Pass a non-empty name of at most 255 bytes. |
| Message | `a display name must be 1 to 255 bytes, found \`{name}\`` |
| Source | `src/error.rs:9-14`, `src/support/mod.rs:11-17` |

The limit counts bytes, not characters, so a multi-byte name can fail below 255 visible
characters.

### `InvalidEmail`

| Item | Value |
| --- | --- |
| Cause | The address is longer than 255 bytes, contains whitespace, has no `@`, has more than one `@`, has an empty local part or domain, has a domain without `.`, or has a leading, trailing, or doubled dot in the domain. |
| Retryable | No |
| Recovery | Pass a plain `local@domain.tld` address or leave the email unset. |
| Message | `\`{email}\` is not a valid email address` |
| Source | `src/error.rs:15-20`, `src/support/mod.rs:19-46` |

The check runs after trimming and lowercasing, so the message shows the normalized value. An
empty string is not an error; it becomes `None`.

### `DuplicateEmail`

| Item | Value |
| --- | --- |
| Cause | Another contact of the same kind already uses the address. |
| Retryable | No |
| Recovery | Reuse the existing contact or use another address; another kind may use it. |
| Message | `a {kind} contact already uses \`{email}\`` |
| Source | `src/error.rs:21-28`, `src/services/contacts/create.rs:22-35`, `src/services/contacts/update.rs:46-60` |

The `kind` field is the lowercase label, for example `supplier`, not the enum name. A write that
races past this check fails with `Database` from the unique index instead.

### `TooLong`

| Item | Value |
| --- | --- |
| Cause | A phone number, tax ID, address, or external reference is longer than 255 bytes after trimming. |
| Retryable | No |
| Recovery | Shorten the field. |
| Message | `{field} can be at most 255 bytes, found {length}` |
| Source | `src/error.rs:29-36`, `src/support/mod.rs:48-66` |

`field` is one of `phone`, `tax_id`, `address`, or `external_ref`. The address column is `text`,
so the limit is a package rule rather than a column constraint
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:13`).

### `NotFound`

| Item | Value |
| --- | --- |
| Cause | `update` or `deactivate` received an ID with no row. |
| Retryable | No |
| Recovery | Check the ID with `find`, which returns `Ok(None)` instead. |
| Message | `contact {0} does not exist` |
| Source | `src/error.rs:37-39`, `src/services/contacts/update.rs:12-16`, `src/services/contacts/deactivate.rs:10-14` |

`find`, `find_by_id`, `for_owner`, and `by_ids` do not return this variant; they return an empty
`Option` or `Vec`.

### `Database`

| Item | Value |
| --- | --- |
| Cause | A `laravel::Error` was converted with `From<laravel::Error>`. |
| Retryable | Depends on the wrapped framework error. |
| Recovery | Match the wrapped error, or surface it. |
| Message | `the contact store failed: {0}` |
| Source | `src/error.rs:40-49` |

Every service method can return it: the queries and the `create!`/`update!` macros propagate
framework errors. This is also the variant a caller sees when the unique index rejects a
duplicate that another writer inserted after the service check.

## Retry summary

| Variant | Retry helps? | Why |
| --- | --- | --- |
| `InvalidName`, `InvalidEmail`, `DuplicateEmail`, `TooLong` | No | The input must change. |
| `NotFound` | No | The row does not exist. |
| `Database` | Sometimes | It wraps a driver or framework error, which may describe a transient condition. |

The package performs no retry, no backoff, and no transaction of its own.

## Sources

- `src/error.rs:1-56` — alias, enum, and framework conversion.
- `src/support/mod.rs:1-66` — normalization sites.
- `src/services/contacts/create.rs`, `src/services/contacts/update.rs`,
  `src/services/contacts/deactivate.rs` — the error sites.
- `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:1-22` — schema.
