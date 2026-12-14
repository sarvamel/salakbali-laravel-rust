# API

Scope: the public surface of `salakbali-laravel`. Version: `0.1.1` (`8f11d8c`).
Mirrors: `README.md#api` and `docs/usage.md`.

## Types

### `ContactKind`

| Item | Value |
| --- | --- |
| Shape | `enum ContactKind { Customer, Supplier, Staff }` |
| Stored labels | `customer`, `supplier`, `staff` |
| Method | `as_str(self) -> &'static str` |
| Traits | `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`, `Serialize`, `Deserialize`, `Enum` |
| Source | `src/models/contact.rs:6-27` |

`Enum` is the `laravel-rust` derive; `as_str` is the package's own mapping from variant to
stored label.

### `Contact`

| Item | Value |
| --- | --- |
| Shape | `#[model(table = "salakbali_contacts")] pub struct Contact` |
| Fields | `id: i64`, `kind: ContactKind`, `display_name: String`, `email: Option<String>`, `phone: Option<String>`, `tax_id: Option<String>`, `address: Option<String>`, `external_ref: Option<String>`, `active: bool`, `created_at: Timestamp`, `updated_at: Timestamp` |
| Default | `active` is `true` |
| Source | `src/models/contact.rs:29-55` |

### `Contacts`

| Item | Value |
| --- | --- |
| Shape | `pub struct Contacts;` |
| Traits | `Clone`, `Copy`, `Debug`, `Default` |
| Constructor | `Contacts::new() -> Self` |
| Source | `src/services/contacts/mod.rs:10-19` |

The service is stateless; the same instance can serve every call.

### `NewContact`

| Item | Value |
| --- | --- |
| Shape | `pub struct NewContact` with public fields |
| Constructor | `NewContact::new(kind: ContactKind, display_name: impl Into<String>) -> Self` |
| Builders | `email`, `phone`, `tax_id`, `address`, `external_ref`, `active` |
| Defaults | `active: true`, every optional field `None` |
| Source | `src/support/new_contact.rs:3-74` |

### `UpdateContact`

| Item | Value |
| --- | --- |
| Shape | `pub struct UpdateContact` with public fields |
| Nullable field type | `Option<Option<String>>`: `None` leaves, `Some(Some(v))` sets, `Some(None)` clears |
| Constructor | `UpdateContact::new()` (same as `Default`) |
| Builders | `display_name`, `email`, `clear_email`, `phone`, `clear_phone`, `tax_id`, `address`, `active` |
| Missing builders | No `kind`, no `clear_tax_id`, no `clear_address`, no `clear_external_ref` |
| Source | `src/support/update_contact.rs:1-76` |

### `ContactQuery`

| Item | Value |
| --- | --- |
| Shape | `pub struct ContactQuery { active: Option<bool>, limit: Option<u64> }` |
| Constructor | `ContactQuery::new()` (same as `Default`) |
| Builders | `active(bool)`, `limit(u64)` |
| Source | `src/support/contact_query.rs:1-27` |

### Events

| Type | Field | Dispatched by | Source |
| --- | --- | --- | --- |
| `ContactCreated` | `contact_id: i64` | `Contacts::create` | `src/events.rs:5-10` |
| `ContactArchived` | `contact_id: i64` | `Contacts::deactivate` | `src/events.rs:12-17` |

### Integration surface

| Item | Value | Source |
| --- | --- | --- |
| `ContactId` | Newtype over `i64`; `new`, `get`, `From<i64>`, `From<ContactId> for i64`; derives `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord` | `src/integration.rs:14-42` |
| `HasContact` | `fn contact_id(&self) -> Option<ContactId>`; implement on the consumer model | `src/integration.rs:44-51` |
| `CONTACT_TABLE` | `"salakbali_contacts"` | `src/integration.rs:8-9` |
| `CONTACT_COLUMN` | `"contact_id"` | `src/integration.rs:11-12` |
| `contact_column` | `fn(&mut Blueprint)`; nullable big integer plus index | `src/integration.rs:53-60` |

### `SalakError` and `SalakResult`

| Item | Value |
| --- | --- |
| Shape | `enum SalakError` with 6 variants; `type SalakResult<T> = Result<T, SalakError>` |
| Variants | `InvalidName`, `InvalidEmail`, `DuplicateEmail`, `TooLong`, `NotFound`, `Database` |
| Traits | `Clone`, `Debug`, `Error`; no `PartialEq` |
| Source | `src/error.rs:2-49` |

### `SalakbaliServiceProvider`

| Item | Value |
| --- | --- |
| Shape | `pub struct SalakbaliServiceProvider;` |
| Implements | `ServiceProvider`; `register` adds `database/migrations` and calls `discover` |
| Source | `src/provider.rs:6-15` |

## Methods

| Method | Signature | Returns | Failures | Source |
| --- | --- | --- | --- | --- |
| `Contacts::create` | `(&self, NewContact) -> SalakResult<Contact>` | stored contact | `InvalidName`, `InvalidEmail`, `TooLong`, `DuplicateEmail`, `Database` | `src/services/contacts/create.rs:14` |
| `Contacts::update` | `(&self, i64, UpdateContact) -> SalakResult<Contact>` | updated contact | `NotFound`, `InvalidName`, `InvalidEmail`, `TooLong`, `DuplicateEmail`, `Database` | `src/services/contacts/update.rs:11` |
| `Contacts::find` | `(&self, i64) -> SalakResult<Option<Contact>>` | contact or `None` | `Database` | `src/services/contacts/find.rs:8` |
| `Contacts::by_kind` | `(&self, ContactKind, ContactQuery) -> SalakResult<Vec<Contact>>` | ordered list | `Database` | `src/services/contacts/by_kind.rs:9` |
| `Contacts::deactivate` | `(&self, i64) -> SalakResult<()>` | — | `NotFound`, `Database` | `src/services/contacts/deactivate.rs:9` |
| `Contacts::find_by_id` | `(&self, ContactId) -> SalakResult<Option<Contact>>` | contact or `None` | `Database` | `src/services/contacts/integration.rs:9` |
| `Contacts::for_owner` | `(&self, &impl HasContact) -> SalakResult<Option<Contact>>` | contact or `None` | `Database` | `src/services/contacts/integration.rs:14` |
| `Contacts::by_ids` | `(&self, &[ContactId]) -> SalakResult<Vec<Contact>>` | ordered list; empty for empty input | `Database` | `src/services/contacts/integration.rs:22` |

## Example

```rust,no_run
use salakbali_laravel::{ContactKind, ContactQuery, Contacts, SalakResult};

async fn customers() -> SalakResult<Vec<String>> {
    let list = Contacts::new()
        .by_kind(ContactKind::Customer, ContactQuery::new().active(true))
        .await?;

    Ok(list.into_iter().map(|contact| contact.display_name).collect())
}
```

## Sources

- `src/lib.rs:31-45` — module list and re-exports.
- `src/models/contact.rs:1-55` — kind and model.
- `src/support/*.rs` — input and filter builders.
- `src/services/contacts/*.rs` — methods.
- `src/integration.rs:1-60` — integration surface.
- `src/events.rs:1-17` — events.
- `src/error.rs:1-56` — errors and provider.
