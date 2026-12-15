# Compatibility

Package `salakbali-laravel` `0.1.8`, commit `8f11d8c`, analyzed `2026-12-14`.

## Supported versions

| Item | Range | Status |
| --- | --- | --- |
| Rust | `1.99` or newer | supported |
| Edition | 2024 | required |
| `laravel-rust` | `0.3.0` | required |
| SQLite | `sqlite` feature | tested locally and in CI |
| PostgreSQL | `postgres` feature | tested in CI |
| MySQL | `mysql` feature | tested in CI |

The MSRV and edition come from `Cargo.toml:4-5`. CI runs the suite on all three drivers and a
separate MSRV job (`.github/workflows/ci.yml:21-153`); the `justfile:12-20` has local Docker
equivalents, and the test harness switches driver from `TEST_DATABASE_URL`
(`tests/common/mod.rs:16-31`).

## Peer dependencies

| Dependency | Range | Required | Use |
| --- | --- | --- | --- |
| `laravel-rust` | `0.3.0` | Yes | Model, provider, events, query builder, error type, migration |
| `serde` | `1` | Yes | Derives on `ContactKind` |
| `thiserror` | `2` | Yes | `SalakError` implementation |

## Features

| Feature | Effect | Used by |
| --- | --- | --- |
| `sqlite` | Enables `laravel-rust/database-sqlite`. | Standalone build, tests, docs.rs. |
| `postgres` | Enables `laravel-rust/database-postgres`. | Standalone build and CI PostgreSQL job. |
| `mysql` | Enables `laravel-rust/database-mysql`. | Standalone build and CI MySQL job. |

An application does not need these features on `salakbali-laravel`; it selects the driver on its
own `laravel-rust` dependency (`Cargo.toml:46-51`).

## Database support

The package owns one table, `salakbali_contacts`
(`database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:4-22`):

- The unique index on `(kind, email)` relies on SQLite, PostgreSQL, and MySQL all treating
  `NULL` values as distinct, which allows many contacts without an email.
- No PostgreSQL enum, MySQL enum, or SQLite-specific type is used; `kind` is a `string` and
  `active` is a `boolean`.
- The model, the query builder, and the events are driver-independent.

## Deprecations

None at `0.1.1`. The changelog records only `0.1.0`; the `0.1.1` manifest version has no
matching changelog entry (`CHANGELOG.md:7-12`). Treat the source and this documentation as the
`0.1.1` contract.

## Migrations between versions

### `0.1.0` to `0.1.1`

No public API change is documented in the repository. The type list in `CHANGELOG.md:12` names
`Contact`, `ContactKind`, `NewContact`, `UpdateContact`, `ContactQuery`, and `Contacts`, which
matches the surface at `8f11d8c`. The integration surface (`ContactId`, `HasContact`,
`contact_column`) is not named in the changelog entry; it exists in the source at `0.1.1`, so
treat the changelog entry as incomplete rather than authoritative for the whole surface.

## Sources

- `Cargo.toml:3-5`, `Cargo.toml:42`, `Cargo.toml:46-51` — version, MSRV, edition, dependency,
  features.
- `CHANGELOG.md:1-12` — release notes.
- `.github/workflows/ci.yml:21-153` — test and MSRV jobs.
- `justfile:3-20` — local test commands.
- `tests/common/mod.rs:16-31` — driver switch.
- `database/migrations/2027_01_10_000100_salakbali_create_contacts_table.rs:1-22` — schema.
