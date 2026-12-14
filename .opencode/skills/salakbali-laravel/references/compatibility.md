# Compatibility

Scope: versions, features, and drivers for `salakbali-laravel`. Version: `0.1.1` (`8f11d8c`).
Mirrors: `docs/compatibility.md`.

## Supported

| Item | Range | Evidence |
| --- | --- | --- |
| Rust | `1.99` or newer | `Cargo.toml:5` `rust-version` |
| Edition | 2024 | `Cargo.toml:4` |
| `laravel-rust` | `0.3.0` | `Cargo.toml:42` |
| SQLite | `sqlite` feature | `justfile:3-6` test command |
| PostgreSQL | `postgres` feature | `justfile:12-15` |
| MySQL | `mysql` feature | `justfile:17-20` |

## Features

| Feature | Effect | When to enable |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | Standalone build, local tests, docs.rs |
| `postgres` | `laravel-rust/database-postgres` | Standalone build against PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | Standalone build against MySQL |

An application normally does not enable these on `salakbali-laravel`; it selects the driver on
its own `laravel-rust` dependency (`Cargo.toml:46-51`).

## Database

One table, `salakbali_contacts`. The schema uses portable column types only: `string`, `text`,
`boolean`, and `timestamps`
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:4-22`). The
`(kind, email)` unique index allows many rows with no email, because a missing value is not
equal to another missing value in a unique index on the supported drivers.

## Version notes

- Crate version `0.1.1`; `CHANGELOG.md` records `0.1.0` only
  (`Cargo.toml:3`, `CHANGELOG.md:7-12`).
- The changelog entry names `Contact`, `ContactKind`, `NewContact`, `UpdateContact`,
  `ContactQuery`, and `Contacts`, but not `ContactId`, `HasContact`, `contact_column`,
  `ContactCreated`, or `ContactArchived`. Those items exist in the source at `0.1.1`, so the
  changelog is incomplete rather than authoritative for the whole surface.
- No deprecation is declared in the source or changelog.

## CI matrix

`.github/workflows/ci.yml` runs the suite on SQLite (`:21-53`), PostgreSQL (`:55-87`), MySQL
(`:89-121`), the playground (`:123-136`), an MSRV check with `1.99` (`:138-153`), and a package
listing (`:156-164`).

## Sources

- `Cargo.toml:3-5`, `Cargo.toml:42`, `Cargo.toml:46-51` — version, MSRV, edition, features.
- `CHANGELOG.md:1-12` — release entries.
- `.github/workflows/ci.yml:21-164` — CI jobs.
- `justfile:3-20` — local test commands.
- `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:1-22` — schema.
