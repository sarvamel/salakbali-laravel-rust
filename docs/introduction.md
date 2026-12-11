# salakbali-laravel

`salakbali-laravel` menyimpan customer, supplier, dan staf sebagai kontak untuk
package Laravel for Rust di backend kafe `kedondongmasam`.

Provider `SalakBaliServiceProvider` mendaftarkan tabel `salak_contacts`:

```rust
use laravel::Application;
use salakbali_laravel::SalakBaliServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SalakBaliServiceProvider);
    })
    .create();
```

## Service

```rust
use salakbali_laravel::{ContactKind, ContactQuery, Contacts, NewContact, UpdateContact};

let contacts = Contacts::new();

let supplier = contacts
    .create(
        NewContact::new(ContactKind::Supplier, "Roaster")
            .email("order@example.com")
            .phone("0812"),
    )
    .await?;

let updated = contacts
    .update(supplier.id, UpdateContact::new().clear_phone().active(false))
    .await?;

assert!(updated.phone.is_none());
assert!(!updated.active);

let active = contacts
    .by_kind(ContactKind::Supplier, ContactQuery::new().active(true))
    .await?;
```

## Aturan

- `email` unik per `kind`. Supplier dan customer boleh memakai email yang sama.
- Menghapus kontak tidak dianjurkan. Gunakan `deactivate` agar dokumen lama tetap
  bisa merujuk kontak itu.
- Tidak ada otorisasi atau model user di package ini. Konsumen memvalidasi akses
  sebelum memanggil service.

## Instalasi

Selama package belum dipublikasikan, gunakan path dependency ke direktori sibling:

```toml
[dependencies]
salakbali-laravel = { path = "../salakbali-laravel-rust" }
```
