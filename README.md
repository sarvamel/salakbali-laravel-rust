# salakbali-laravel-rust

Package Laravel for Rust untuk kontak pada backend kafe `kedondongmasam`. Satu tabel
`salak_contacts` menyimpan customer, supplier, dan staf.

- Crate: `salakbali-laravel`
- Provider: `SalakBaliServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Tipe

- `Contact`, `ContactKind` (`Customer`, `Supplier`, `Staff`).
- `NewContact`, `UpdateContact`, `ContactQuery`.
- `Contacts`: `create`, `update`, `find`, `by_kind`, `deactivate`.
- `SalakError`.

```rust
use salakbali_laravel::{ContactKind, Contacts, NewContact};

let contact = Contacts::new()
    .create(NewContact::new(ContactKind::Customer, "Ayu").email("ayu@example.com"))
    .await?;
```

Aturan:

- Email unik per `kind`, bukan global.
- Email dinormalisasi ke huruf kecil.
- Kontak tidak dihapus; gunakan `deactivate`.
- Staf adalah kontak dengan `kind = staff`; tidak ada tabel staf terpisah.

## Test

```sh
cargo test -p salakbali-laravel --all-targets --features sqlite
cargo clippy -p salakbali-laravel --all-targets --features sqlite -- -D warnings
```
